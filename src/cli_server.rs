//! Minimal built-in development server (`php -S addr -t docroot
//! [router]`), round 19.
//!
//! A faithful-but-small reimplementation of
//! sapi/cli/php_cli_server.c's dispatch, enough for the .phpt
//! suites that spawn it via sapi/cli/tests/php_cli_server.inc:
//!
//! - Listens on one address (port 0 = let the OS pick, the banner
//!   prints the real port), serves one connection at a time.
//! - Request line + headers + Content-Length body, or a
//!   Transfer-Encoding: chunked body (round 49 — de-chunked like
//!   C's llhttp parser; see read_request for the exact rules).
//! - vpath translation walks up the path until an existing file or
//!   directory is found (php_cli_server_request_translate_vpath):
//!   a directory resolves to index.php/index.html, the remainder
//!   becomes PATH_INFO, and a missing path falls back to the
//!   docroot index with the whole path as PATH_INFO — so `/test`
//!   runs index.php with PATH_INFO=/test.
//! - With a router, every request runs the router script first
//!   (a `return false` fall-through is NOT supported: the harness
//!   does not expose a script's return value — none of the .phpt
//!   routers return false).
//! - Without a router, a `.php` (case-insensitive) path runs as a
//!   script; anything else is served as a static file (404 when
//!   missing, 405 for DELETE/PUT/PATCH on statics, HEAD sends
//!   headers only).
//! - Script responses are assembled AFTER the request completes:
//!   the harness streams output live to stdout AND captures it, so
//!   the body comes from the capture while the status code and
//!   headers come from SG(sapi_headers) (see
//!   harness::server_response_headers). C sends headers lazily on
//!   first output; the observable bytes are the same.
//! - `$_SERVER` is filled per request through the process
//!   environment (the harness imports environ into $_SERVER) plus
//!   SG(request_info) via harness::set_server_request.
//! - The connection is closed after every response (C sends
//!   `Connection: close`).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

const PHP_VERSION: &str = "8.5.14-dev";

/// Reason phrases (php_cli_server.c's http_status_map; unknown
/// codes fall back to C's "Unknown Status Code").
fn reason_phrase(code: i32) -> &'static str {
    match code {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        304 => "Not Modified",
        305 => "Use Proxy",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        _ => "Unknown Status Code",
    }
}

/// Common extensions from sapi/cli/mime_type_map.h (the full table
/// has ~1000 entries; these cover what the suites serve). Unknown
/// extensions get no Content-Type, like C.
fn mime_type(ext: &str) -> Option<&'static str> {
    Some(match ext {
        "css" => "text/css",
        "html" | "htm" | "shtml" => "text/html",
        "txt" | "text" | "log" => "text/plain",
        "xml" => "text/xml",
        "js" | "mjs" => "text/javascript",
        "json" => "application/json",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "gz" => "application/gzip",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "mp3" => "audio/mpeg",
        "wav" => "audio/x-wav",
        "ogg" => "audio/ogg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "csv" => "text/csv",
        "md" => "text/markdown",
        "php" => "text/html",
        _ => return None,
    })
}

pub struct ServerConfig {
    pub doc_root: String,
    pub bind_addr: String,
    pub router: Option<String>,
    pub ini: Vec<(String, String)>,
}

struct Ctx {
    doc_root: PathBuf,
    doc_root_str: String,
    router: Option<PathBuf>,
    router_str: Option<String>,
    ini: Vec<(String, String)>,
    host: String,
    port: u16,
}

/// "Thu, 03 Dec 2026 07:30:00 GMT" via libc gmtime (C's
/// php_format_date("D, d M Y H:i:s") + " GMT").
fn http_date() -> String {
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::gmtime_r(&now, &mut tm).is_null() {
            return "Thu, 01 Jan 1970 00:00:00 GMT".to_string();
        }
        format!(
            "{}, {:02} {} {} {:02}:{:02}:{:02} GMT",
            DAYS[(tm.tm_wday as usize).min(6)],
            tm.tm_mday,
            MONTHS[(tm.tm_mon as usize).min(11)],
            tm.tm_year + 1900,
            tm.tm_hour,
            tm.tm_min,
            tm.tm_sec
        )
    }
}

/// The startup banner the .inc polls for:
/// `PHP <version> Development Server (http://host:port) started`.
fn print_banner(host: &str, port: u16) {
    eprintln!("PHP {PHP_VERSION} Development Server (http://{host}:{port}) started");
    use std::io::Write as _;
    let _ = std::io::stderr().flush();
}

/// One request line per connection, like C's
/// php_cli_server_log_response (stderr; lands in the .inc output
/// file, only shown if the server exits non-zero).
fn log_response(method: &str, uri: &str, version: &str, status: i32, peer: &str) {
    eprintln!("[{peer}] \"{method} {uri} {version}\" {status}");
}

pub fn run_server(cfg: ServerConfig) -> i32 {
    // -t docroot: must exist and be a directory (C: "Directory %s
    // does not exist." / "%s is not a directory."); canonicalised
    // like C's realpath so SCRIPT_FILENAME matches the oracle.
    let doc_root = match std::fs::canonicalize(&cfg.doc_root) {
        Ok(p) => p,
        Err(_) => {
            eprintln!("Directory {} does not exist.", cfg.doc_root);
            return 1;
        }
    };
    if !doc_root.is_dir() {
        eprintln!("{} is not a directory.", cfg.doc_root);
        return 1;
    }
    let doc_root_str = doc_root.to_string_lossy().into_owned();

    // -S host:port: split host and port (port 0 lets the OS pick
    // — the banner prints the real port, which the .inc reads).
    let (host, port_s) = match cfg.bind_addr.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.to_string()),
        None => {
            eprintln!("Invalid address: {}", cfg.bind_addr);
            return 1;
        }
    };
    let port: u16 = match port_s.parse() {
        Ok(p) => p,
        Err(_) => {
            eprintln!("Invalid address: {}", cfg.bind_addr);
            return 1;
        }
    };
    // Bind the FIRST address getaddrinfo returns for the host —
    // exactly what C's php_network_listen_socket does. For
    // "localhost" that is ::1 on this system (verified with ss:
    // the oracle listens on [::1]:port), and the http-wrapper
    // client tries ::1 first: binding only 127.0.0.1 made the
    // first connect fail with ECONNREFUSED, which the client only
    // recovers from when the timeout leaves room to try the next
    // address — a timeout of 0 / negative (gh16810) aborts after
    // the first failure. Port 0 lets the OS pick; the banner
    // prints the real port, which the .inc reads.
    use std::net::ToSocketAddrs;
    let bind_addr = match format!("{host}:{port}").to_socket_addrs() {
        Ok(mut it) => match it.next() {
            Some(a) => a,
            None => {
                eprintln!("Invalid address: {}", cfg.bind_addr);
                return 1;
            }
        },
        Err(_) => {
            eprintln!("Invalid address: {}", cfg.bind_addr);
            return 1;
        }
    };
    let listener = match TcpListener::bind(bind_addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to listen on {}: {e}", cfg.bind_addr);
            return 1;
        }
    };
    let actual_port = match listener.local_addr() {
        Ok(a) => a.port(),
        Err(_) => port,
    };

    // The router is opened relative to the process cwd (the .inc
    // spawns the server with cwd = docroot, so a bare "index.php"
    // resolves there); fall back to docroot/<router>.
    let (router, router_str) = match &cfg.router {
        Some(r) => {
            let p = PathBuf::from(r);
            let resolved = if p.exists() {
                p
            } else {
                doc_root.join(r)
            };
            let s = resolved.to_string_lossy().into_owned();
            (Some(resolved), Some(s))
        }
        None => (None, None),
    };

    let ctx = Ctx {
        doc_root,
        doc_root_str,
        router,
        router_str,
        ini: cfg.ini,
        host: host.clone(),
        port: actual_port,
    };

    // Round 19: the harness serves as the cli-server SAPI for this
    // process (no header handler — headers are stored for us to
    // send; see harness::SERVER_MODE).
    unsafe { crate::harness::set_server_mode(true) };
    print_banner(&ctx.host, ctx.port);

    // Sequential accept loop (C's default single process). A
    // connection that closes without a request (the .inc readiness
    // probe's fsockopen) is dropped silently.
    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                let _ = s.set_nodelay(true);
                handle_connection(s, &ctx);
            }
            Err(_) => continue,
        }
    }
    0
}

struct Request {
    method: String,
    target: String,
    version: String, // "HTTP/1.1" (proto-formatted, see read_request)
    proto_num: i32,  // 101 for HTTP/1.1 (C: major*100+minor)
    // Round 51: whether the method token completed a known method
    // in C's parser trie (sapi/cli/php_http_parser.c). A token that
    // is not a known method is PHP_HTTP_NOT_IMPLEMENTED and the
    // server answers 501 — but only after the target parses, so
    // handle_connection checks the target first.
    method_implemented: bool,
    headers: Vec<(String, String)>, // (lowercased name, value)
    // Round 36: the same headers in C's `headers_original_case` form
    // (sapi/cli/php_cli_server.c:1718-1721) for apache_request_headers()
    // / getallheaders(): original-case name, first spelling kept,
    // duplicate values joined with ", " (a repeat spelled differently
    // adds a new key carrying the running joined value — gh16137).
    headers_orig: Vec<(String, String)>,
    body: Vec<u8>,
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.as_str())
}

/// Add one header to the lowercased `headers` table and the
/// original-case `headers_orig` table, joining duplicates with ", "
/// (C's php_cli_server.c `finish_header`, round 36 / gh16137).
/// Used for the head section and for chunked trailers alike.
fn add_header(
    headers: &mut Vec<(String, String)>,
    headers_orig: &mut Vec<(String, String)>,
    name: &str,
    value: &str,
) {
    let name_lc = name.to_ascii_lowercase();
    let joined = match headers.iter_mut().find(|(n, _)| *n == name_lc) {
        Some(e) => {
            e.1.push_str(", ");
            e.1.push_str(value);
            e.1.clone()
        }
        None => {
            headers.push((name_lc, value.to_string()));
            value.to_string()
        }
    };
    match headers_orig.iter_mut().find(|(n, _)| *n == name) {
        Some(e) => e.1 = joined,
        None => headers_orig.push((name.to_string(), joined)),
    }
}

/// Read one CRLF-terminated line from `rest`, refilling from `stream`
/// as needed. Returns None on EOF/error, if the line grows past
/// 64 KiB without a CRLF (the same bound as the head section), or
/// if a bare LF appears before any CRLF — C's parser errors on a
/// lone LF in chunk framing and drops the request immediately
/// (probed: LF-only chunk framing gets an empty response, not a
/// hang waiting for more data).
fn read_chunk_line(stream: &mut TcpStream, rest: &mut Vec<u8>) -> Option<Vec<u8>> {
    loop {
        if let Some(pos) = find_subslice(rest, b"\r\n") {
            let line = rest[..pos].to_vec();
            rest.drain(..pos + 2);
            return Some(line);
        }
        if let Some(nl) = rest.iter().position(|&b| b == b'\n') {
            if nl == 0 || rest[nl - 1] != b'\r' {
                return None;
            }
        }
        if rest.len() > 65536 {
            return None;
        }
        let mut chunk = [0u8; 4096];
        match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => rest.extend_from_slice(&chunk[..n]),
            Err(_) => return None,
        }
    }
}

/// Parse a Content-Length value the way C's http-parser does:
/// leading OWS is already stripped at storage; digits accumulate
/// and SP (0x20) between digits is skipped ("5 5" is 55 — probed);
/// anything else (tab, '+', '-', letters) or an empty value is an
/// error, and so is overflow. On overflow C's server dies trying to
/// allocate the body; we drop the request instead (deliberate).
fn parse_content_length(v: &str) -> Option<usize> {
    let mut n: usize = 0;
    let mut any_digit = false;
    for &b in v.as_bytes() {
        if b == b' ' {
            continue;
        }
        if !b.is_ascii_digit() {
            return None;
        }
        any_digit = true;
        n = n.checked_mul(10)?.checked_add((b - b'0') as usize)?;
    }
    if !any_digit {
        return None;
    }
    Some(n)
}

/// Parse a chunk-size line: 1+ hex digits (case-insensitive, leading
/// zeros fine), then only spaces / printable ASCII up to the end of
/// the line (the `;extension` tail, or llhttp's leniency for
/// `5 xyz`). A TAB or any other control byte after the size is
/// rejected — probed: `5\t` drops the request while `5 ` and
/// `5 xyz` are accepted.
fn parse_chunk_size(line: &[u8]) -> Option<usize> {
    let mut i = 0;
    while i < line.len() && line[i].is_ascii_hexdigit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    let size = usize::from_str_radix(std::str::from_utf8(&line[..i]).ok()?, 16).ok()?;
    for &b in &line[i..] {
        if !(0x20..=0x7e).contains(&b) {
            return None;
        }
    }
    Some(size)
}

/// C's method matcher (sapi/cli/php_http_parser.c, s_req_method):
/// the first byte selects a tentative method and each further byte
/// either matches the tentative string or re-routes to another
/// method sharing the prefix (CONNECT -> CHECKOUT/COPY,
/// MKCOL -> MOVE/MKCALENDAR/MERGE/M-SEARCH/MKACTIVITY,
/// POST -> PROPFIND/PUT/PATCH, SUBSCRIBE -> SEARCH,
/// UNLOCK -> UNSUBSCRIBE, PROPFIND -> PROPPATCH). A token that
/// ends before its matcher is complete, or that re-routes nowhere,
/// is PHP_HTTP_NOT_IMPLEMENTED -> the server answers 501
/// ("Request method not supported.", probed: FOO, ACL, PURGE,
/// QUERY, truncated GE, mixed-case Get, GETX all 501). A first
/// byte outside A-Z is a parse error instead (the connection is
/// dropped — probed: `get` and `gET` get no response at all).
fn method_is_implemented(method: &str) -> bool {
    let b = method.as_bytes();
    // First byte already validated A-Z by the caller.
    let mut matcher: &str = match b[0] {
        b'C' => "CONNECT",
        b'D' => "DELETE",
        b'G' => "GET",
        b'H' => "HEAD",
        b'L' => "LOCK",
        b'M' => "MKCOL",
        b'N' => "NOTIFY",
        b'O' => "OPTIONS",
        b'P' => "POST",
        b'R' => "REPORT",
        b'S' => "SUBSCRIBE",
        b'T' => "TRACE",
        b'U' => "UNLOCK",
        _ => return false,
    };
    for (i, &ch) in b.iter().enumerate().skip(1) {
        // index == position: C consumes the first byte in the
        // assign state with index=1, then checks each further
        // byte against matcher[index] before ++index.
        if i < matcher.len() && ch == matcher.as_bytes()[i] {
            continue;
        }
        matcher = match matcher {
            "CONNECT" if i == 1 && ch == b'H' => "CHECKOUT",
            "CONNECT" if i == 2 && ch == b'P' => "COPY",
            "MKCOL" if i == 1 && ch == b'O' => "MOVE",
            "MKCOL" if i == 3 && ch == b'A' => "MKCALENDAR",
            "MKCOL" if i == 1 && ch == b'E' => "MERGE",
            "MKCOL" if i == 1 && ch == b'-' => "M-SEARCH",
            "MKCOL" if i == 2 && ch == b'A' => "MKACTIVITY",
            "POST" if i == 1 && ch == b'R' => "PROPFIND",
            "POST" if i == 1 && ch == b'U' => "PUT",
            "POST" if i == 1 && ch == b'A' => "PATCH",
            "SUBSCRIBE" if i == 1 && ch == b'E' => "SEARCH",
            "UNLOCK" if i == 2 && ch == b'S' => "UNSUBSCRIBE",
            "PROPFIND" if i == 4 && ch == b'P' => "PROPPATCH",
            _ => return false,
        };
    }
    // End of token: an incompletely matched method is
    // NOT_IMPLEMENTED too (GE, G, POST alone).
    matcher.len() == b.len()
}

/// C's HTTP version parser (php_http_parser.c, s_req_http_major /
/// s_req_http_minor): major and minor are digits only, each at most
/// 999, major's first digit 1-9 (so HTTP/0.9, HTTP/2 and
/// HTTP/01.1 are parse errors — the connection is dropped, probed),
/// and nothing may follow the minor digits. A missing version is
/// HTTP/0.9, not an error (probed: 2-part request lines serve with
/// status line `HTTP/0.9 200 OK`).
fn parse_http_version(token: &str) -> Option<(u32, u32)> {
    let rest = token.strip_prefix("HTTP/")?;
    let (major_s, minor_s) = rest.split_once('.')?;
    if major_s.is_empty() || minor_s.is_empty() {
        return None;
    }
    if !major_s.as_bytes()[0].is_ascii_digit() || major_s.as_bytes()[0] == b'0' {
        return None;
    }
    if !major_s.bytes().all(|b| b.is_ascii_digit())
        || !minor_s.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let major: u32 = major_s.parse().ok()?;
    let minor: u32 = minor_s.parse().ok()?;
    if major > 999 || minor > 999 {
        return None;
    }
    Some((major, minor))
}

/// Read one request: headers up to \r\n\r\n, then exactly
/// Content-Length bytes of body, or a de-chunked body when
/// Transfer-Encoding: chunked. Returns None on EOF before any
/// byte (readiness probe) or on a malformed/oversized request.
fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end;
    loop {
        if buf.len() > 65536 {
            return None;
        }
        match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => return None,
        }
        if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
            head_end = pos + 4;
            break;
        }
        if let Some(pos) = find_subslice(&buf, b"\n\n") {
            head_end = pos + 2;
            break;
        }
    }
    let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let mut lines = head.lines();
    // C skips leading empty lines before the request line
    // (php_http_parser.c: a bare CRLF ahead of the request is
    // s_req_first_line, probed: an empty first line serves 200).
    let request_line = loop {
        match lines.next() {
            Some(l) if !l.is_empty() => break l,
            Some(_) => continue,
            None => return None,
        }
    };
    // The request line is scanned with space skipping, not a naive
    // split: C's parser skips spaces before the URL and before the
    // version (probed: `GET  /x HTTP/1.0` and `GET /x  HTTP/1.0`
    // both serve), while a leading space or a missing target is a
    // parse error (the connection is dropped).
    let (method, rest) = match request_line.split_once(' ') {
        Some((m, r)) => (m, r),
        None => return None,
    };
    if method.is_empty() {
        return None;
    }
    // A method whose first byte is not A-Z is a parse error in C
    // (start_req_method_assign only accepts A-Z) — the connection
    // is dropped with no response (probed: `get`, `gET`).
    if !method.as_bytes()[0].is_ascii_uppercase() {
        return None;
    }
    let method_implemented = method_is_implemented(method);
    let rest = rest.trim_start_matches(' ');
    let (target, version_token) = match rest.split_once(' ') {
        Some((t, v)) => (t, v.trim_start_matches(' ')),
        None => (rest, ""),
    };
    if target.is_empty() {
        return None;
    }
    // C's convention (php_http_parser): major*100+minor, so 101
    // for HTTP/1.1, 100 for HTTP/1.0 — and the status line and
    // SERVER_PROTOCOL are formatted back from that number
    // (php_cli_server.c:343-352), so HTTP/1.999 answers
    // `HTTP/10.99` and HTTP/1.01 answers `HTTP/1.1` (probed).
    // A missing version is HTTP/0.9 (proto 9). (The harness's
    // sapi_activate separately defaults SG proto_num to 1000; that
    // only feeds sapi_header_op's Location->303 check, where C's
    // cli server also lands below 1000 with 101 — same outcome.)
    let (major, minor) = if version_token.is_empty() {
        (0, 9)
    } else {
        parse_http_version(version_token)?
    };
    let proto_num = (major * 100 + minor) as i32;
    let version = format!("HTTP/{}.{}", proto_num / 100, proto_num % 100);
    let method = method.to_string();
    let target = target.to_string();
    // Round 53: a literal NUL byte anywhere in the method token or
    // the request target is a parse error in C's http-parser (the
    // URL and method states accept no NUL) — the connection is
    // dropped with no response (probed: `GET /du\0mp.php`,
    // `GET /dump.php?a=b\0c`, `GE\0T /dump.php` all drop on the
    // oracle). Without this the Rust side served a 404 for a NUL
    // path and a 501 for a NUL method — and worse, the NUL reached
    // a CString::new().unwrap() in set_server_request and killed
    // the whole server process (exit 101) on a NUL in the query.
    if method.contains('\0') || target.contains('\0') {
        return None;
    }
    let mut headers: Vec<(String, String)> = Vec::new();
    let mut headers_orig: Vec<(String, String)> = Vec::new();
    // Round 49: the last raw Content-Length value — duplicates are
    // NOT an error in C (last wins for the body length; $_SERVER
    // still shows the joined value, probed) — so track it here
    // instead of reading the joined `headers` entry later.
    let mut last_content_length: Option<String> = None;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            // Round 53: a NUL in a header FIELD NAME is a parse
            // error in C (the field-name state rejects it) — drop
            // the request (probed: `X-\0A: b` drops on the oracle,
            // and the Rust server died in CString::new(name) at
            // registration). A NUL in the VALUE is accepted and
            // truncated at registration instead (see
            // build_server_vars; probed: `X-A: a\0b` registers
            // "a").
            if name.contains('\0') {
                return None;
            }
            // Round 36: C joins duplicate header values with ", "
            // (php_cli_server.c `finish_header`: the lowercased
            // `headers` table updates the running value, and
            // `headers_original_case` keeps the first spelling as
            // its key with that same running value — a repeat
            // spelled differently adds a new key, gh16137).
            // Both vecs are built here so $_SERVER's HTTP_* keys
            // (which read `headers`) match C too.
            // Round 49: C strips only LEADING SPACES from a header
            // value — a leading TAB is kept (probed: `X-Foo:\tbar\t`
            // stores "\tbar\t"), and trailing spaces/tabs are kept
            // (`X-Foo: bar   ` stores "bar   ", and
            // `Content-Length: 5 ` stores "5 " while still
            // reading 5 body bytes).
            let value = value.trim_start_matches(' ');
            if name.trim().eq_ignore_ascii_case("content-length") {
                last_content_length = Some(value.to_string());
            }
            add_header(
                &mut headers,
                &mut headers_orig,
                name.trim(),
                value,
            );
        }
    }
    // Round 49: Transfer-Encoding: chunked — C de-chunks the body
    // with its llhttp parser (php_cli_server.c on_body accumulates
    // the decoded bytes; request_info.content_length is the decoded
    // length, so the existing set_server_request call below, which
    // passes req.body.len(), is already right). The TE list must
    // consist solely of "chunked" tokens (case-insensitive,
    // trimmed); anything else — gzip, identity, an empty value, a
    // stray comma — makes the oracle drop the connection with no
    // response, so return None. Chunked wins over Content-Length
    // for the body, but the Content-Length header itself stays in
    // `headers` (C still reports CONTENT_LENGTH in $_SERVER when
    // both are sent).
    let te_chunked = match header(&headers, "transfer-encoding") {
        None => false,
        Some(v) => {
            // Round 49: tokens are trimmed of SPACES only — a TAB
            // anywhere in the value drops the request (probed:
            // "\tchunked", "chunked\t", "  \tchunked" all dropped).
            let ok = !v.is_empty()
                && v.split(',').all(|t| {
                    t.trim_matches(' ').eq_ignore_ascii_case("chunked")
                });
            if !ok {
                return None;
            }
            true
        }
    };
    let mut body: Vec<u8> = buf[head_end..].to_vec();
    if te_chunked {
        // The body may already be partly in `buf`; the rest is
        // streamed in as the chunked framing demands. Chunk-size
        // lines and the chunk data itself must end with CRLF —
        // bare LF framing is rejected by C (probed), as are a
        // non-hex size, data not followed by CRLF, and EOF before
        // the terminal chunk + trailer terminator: all drop the
        // request with no response.
        let mut rest = std::mem::take(&mut body);
        let mut decoded: Vec<u8> = Vec::new();
        let mut trailers: Vec<Vec<u8>> = Vec::new();
        loop {
            let line = read_chunk_line(stream, &mut rest)?;
            let size = parse_chunk_size(&line)?;
            if size == 0 {
                loop {
                    let l = read_chunk_line(stream, &mut rest)?;
                    if l.is_empty() {
                        break;
                    }
                    trailers.push(l);
                }
                break;
            }
            let need = size.checked_add(2)?;
            while rest.len() < need {
                let mut chunk = [0u8; 4096];
                match stream.read(&mut chunk) {
                    Ok(0) => return None,
                    Ok(n) => rest.extend_from_slice(&chunk[..n]),
                    Err(_) => return None,
                }
            }
            if &rest[size..size + 2] != b"\r\n" {
                return None;
            }
            decoded.extend_from_slice(&rest[..size]);
            rest.drain(..size + 2);
        }
        // C drops the LAST trailer line: its on_message_complete
        // never flushes the pending header (probed — one trailer
        // registers none, two register the first, three the first
        // two; a garbage last line is dropped the same way). The
        // rest register like ordinary headers (same join rules),
        // and lines without ':' are ignored.
        trailers.pop();
        for l in trailers {
            let s = String::from_utf8_lossy(&l).into_owned();
            if let Some((name, value)) = s.split_once(':') {
                // Round 53: same NUL-in-field-name rule as the
                // header loop above — a NUL name drops the
                // request (C's parser rejects it in trailers too).
                if name.contains('\0') {
                    return None;
                }
                add_header(
                    &mut headers,
                    &mut headers_orig,
                    name.trim(),
                    value.trim_start_matches(' '),
                );
            }
        }
        // Round 49: bytes past the complete message in the same
        // recv drop the request (see the Content-Length branch).
        if !rest.is_empty() {
            return None;
        }
        body = decoded;
    } else {
        // Round 49: a present-but-invalid Content-Length drops the
        // request (C's parser errors: "abc", "+5", "-1", "5\t5",
        // empty — all probed); a missing one means an empty body.
        // The length comes from the LAST raw value, not the joined
        // "5, 6" entry in `headers`.
        let content_length: usize = match &last_content_length {
            None => 0,
            Some(v) => parse_content_length(v)?,
        };
        // Round 49: C does one recv() per read and drops the
        // request when that recv holds bytes past the complete
        // message (nbytes_consumed != nbytes_read — probed:
        // pipelined requests, trailing garbage, and CL:0 + junk
        // all get no response). Bytes already buffered past the
        // body, or a body read that over-delivers past the body,
        // are the same thing here: drop.
        if body.len() > content_length {
            return None;
        }
        // The body may already be partly in `buf`; read the rest.
        while body.len() < content_length {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    if body.len() + n > content_length {
                        return None;
                    }
                    body.extend_from_slice(&chunk[..n])
                }
                Err(_) => break,
            }
        }
        body.truncate(content_length);
    }
    Some(Request {
        method,
        target,
        version,
        proto_num,
        method_implemented,
        headers,
        headers_orig,
        body,
    })
}

fn find_subslice(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Percent-decode a path (%XX -> byte; '+' stays '+'), like C's
/// php_raw_url_decode in normalize_vpath.
fn url_decode(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = hex_val(bytes[i + 1]);
            let l = hex_val(bytes[i + 2]);
            if let (Some(h), Some(l)) = (h, l) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Resolve "." and ".." segments and collapse duplicate slashes
/// (C's normalize_vpath). Input/output are absolute paths starting
/// with '/'; the result never escapes the root.
fn normalize_vpath(decoded: &[u8]) -> String {
    let s = String::from_utf8_lossy(decoded);
    let mut out: Vec<&str> = Vec::new();
    for seg in s.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            _ => out.push(seg),
        }
    }
    let mut r = String::from("/");
    r.push_str(&out.join("/"));
    r
}

/// Translate a vpath to (path_translated, path_info, vpath):
/// mirror php_cli_server_request_translate_vpath. Walks up the path
/// until an existing file or directory is found; a directory
/// resolves to index.php/index.html, the remainder becomes
/// PATH_INFO. Returns path_translated=None when the docroot has no
/// index file (vpath then stays as requested).
fn translate_vpath(doc_root: &Path, vpath: &str) -> (Option<PathBuf>, Option<String>, String) {
    let mut candidate = doc_root.join(vpath.trim_start_matches('/'));
    let mut popped: Vec<String> = Vec::new();
    loop {
        match std::fs::metadata(&candidate) {
            Ok(md) => {
                if md.is_dir() {
                    for index in ["index.php", "index.html"] {
                        let idx = candidate.join(index);
                        if let Ok(imd) = std::fs::metadata(&idx) {
                            if imd.is_file() {
                                let v = format!(
                                    "/{}",
                                    idx.strip_prefix(doc_root)
                                        .unwrap_or(&idx)
                                        .to_string_lossy()
                                );
                                let path_info = if popped.is_empty() {
                                    None
                                } else {
                                    Some(format!("/{}", popped.join("/")))
                                };
                                return (Some(idx), path_info, v);
                            }
                        }
                    }
                    // Directory without an index file: C returns
                    // with path_translated NULL and vpath unchanged.
                    return (None, None, vpath.to_string());
                }
                // Regular file.
                let v = if popped.is_empty() {
                    vpath.to_string()
                } else {
                    format!(
                        "/{}",
                        candidate
                            .strip_prefix(doc_root)
                            .unwrap_or(&candidate)
                            .to_string_lossy()
                    )
                };
                let path_info = if popped.is_empty() {
                    None
                } else {
                    Some(format!("/{}", popped.join("/")))
                };
                return (Some(candidate), path_info, v);
            }
            Err(_) => {
                // C's php_sys_stat sees the path truncated at the
                // first NUL (C-string semantics), so a
                // NUL-containing candidate can still match the file
                // whose name is the truncated prefix — and then
                // dispatch 400s on the strlen/len mismatch
                // (probed: /sub/page.php%00x -> 400 on the oracle,
                // 200 here). Mirror that: retry the stat on the
                // NUL-truncated candidate.
                {
                    let bytes =
                        std::os::unix::ffi::OsStrExt::as_bytes(candidate.as_os_str());
                    if let Some(nul) = bytes.iter().position(|&b| b == 0) {
                        let truncated = std::path::PathBuf::from(
                            <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(
                                &bytes[..nul],
                            ),
                        );
                        if let Ok(md) = std::fs::metadata(&truncated) {
                            if md.is_file() {
                                let path_info = if popped.is_empty() {
                                    None
                                } else {
                                    Some(format!("/{}", popped.join("/")))
                                };
                                return (Some(candidate), path_info, vpath.to_string());
                            }
                            if md.is_dir() {
                                // C appends "/index.php" past the
                                // NUL, so the stat still sees just
                                // the directory — no index file ever
                                // resolves through a NUL, and
                                // path_translated stays NULL -> 404.
                                return (None, None, vpath.to_string());
                            }
                        }
                    }
                }
                // Pop the last segment and try the parent.
                let last = match candidate.file_name() {
                    Some(f) => f.to_string_lossy().into_owned(),
                    None => return (None, None, vpath.to_string()),
                };
                popped.insert(0, last);
                match candidate.parent() {
                    Some(p) => candidate = p.to_path_buf(),
                    None => return (None, None, vpath.to_string()),
                }
                if candidate == *doc_root {
                    // Next loop iteration stats the docroot itself.
                    continue;
                }
            }
        }
    }
}

/// HTML-escape a URI for the 404 page (C escapes the request URI).
fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#039;"),
            _ => out.push(c),
        }
    }
    out
}

const ERROR_CSS: &str = "<style>\nbody { background-color: #fcfcfc; color: #333333; margin: 0; padding:0; }\nh1 { font-size: 1.5em; font-weight: normal; background-color: #9999cc; min-height:2em; line-height:2em; border-bottom: 1px inset black; margin: 0; }\nh1, p { padding-left: 10px; }\ncode.url { background-color: #eeeeee; font-family:monospace; padding:0 2px;}\n</style>\n";

/// C's error-page body (php_cli_server_send_error_page): prologue +
/// css + template. The template takes the reason phrase (and the
/// escaped URI for 404).
fn error_body(status: i32, request_uri: &str, head_only: bool) -> Vec<u8> {
    if head_only {
        return Vec::new();
    }
    let reason = reason_phrase(status);
    let template = match status {
        400 => format!(
            "<h1>{reason}</h1><p>Your browser sent a request that this server could not understand.</p>"
        ),
        404 => format!(
            "<h1>{reason}</h1><p>The requested resource <code class=\"url\">{}</code> was not found on this server.</p>",
            escape_html(request_uri)
        ),
        405 => format!("<h1>{reason}</h1><p>Requested method not allowed.</p>"),
        500 => format!(
            "<h1>{reason}</h1><p>The server is temporarily unavailable.</p>"
        ),
        501 => format!("<h1>{reason}</h1><p>Request method not supported.</p>"),
        _ => format!("<h1>{reason}</h1>"),
    };
    format!(
        "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{status} {reason}</title>{ERROR_CSS}</head><body>{template}</body></html>"
    )
    .into_bytes()
}

/// Write one response header block: status line + Host/Date/
/// Connection + extra headers + blank line (no body). C's
/// cli-server SAPI sends the header block separately from the
/// body (sapi_cli_server_send_headers appends the block to the
/// content buffer; the body chunks follow) — a router that
/// declines to a static file after its headers were sent needs
/// its own block written before the static dispatch's block
/// (round 44; see the decline handling below).
fn send_header_block(
    stream: &mut TcpStream,
    version: &str,
    status: i32,
    host: Option<&str>,
    extra_headers: &[(String, String)],
) {
    let mut out = Vec::new();
    out.extend_from_slice(
        format!("{version} {status} {}\r\n", reason_phrase(status)).as_bytes(),
    );
    if let Some(h) = host {
        out.extend_from_slice(format!("Host: {h}\r\n").as_bytes());
    }
    out.extend_from_slice(format!("Date: {}\r\n", http_date()).as_bytes());
    out.extend_from_slice(b"Connection: close\r\n");
    for (name, value) in extra_headers {
        out.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
    }
    out.extend_from_slice(b"\r\n");
    let _ = stream.write_all(&out);
    let _ = stream.flush();
}

/// Write one full response: status line + Host/Date/Connection +
/// extra headers + blank line + body.
fn send_response(
    stream: &mut TcpStream,
    version: &str,
    status: i32,
    host: Option<&str>,
    extra_headers: &[(String, String)],
    body: &[u8],
) {
    send_header_block(stream, version, status, host, extra_headers);
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

/// Round 53: the empty 200 C's script dispatch leaves behind when
/// dispatch_script's NUL check fires: the 400 error page is queued
/// in the content sender, but request_shutdown's SAPI flush sends
/// the 200 first and the connection closes (probed: /sub/page.php%00.php
/// and /marker.php%00.php answer `HTTP/1.0 200 OK` with the default
/// headers and an empty body; the access log still records 400 —
/// the caller logs that separately). X-Powered-By follows
/// expose_php (a -d override in ctx.ini; default on — a php.ini
/// value is not visible here, only the -d list is).
fn send_empty_200(stream: &mut TcpStream, ctx: &Ctx, req: &Request) {
    let mut extra: Vec<(String, String)> = Vec::new();
    let expose = ctx
        .ini
        .iter()
        .rev()
        .find(|(k, _)| k.eq_ignore_ascii_case("expose_php"))
        .map_or(true, |(_, v)| {
            !(v == "0"
                || v.eq_ignore_ascii_case("off")
                || v.eq_ignore_ascii_case("false")
                || v.is_empty())
        });
    if expose {
        extra.push((
            "X-Powered-By".to_string(),
            format!("PHP/{PHP_VERSION}"),
        ));
    }
    extra.push((
        // Round 53: the SAPI default content-type header is spelled
        // "Content-type" (lowercase t) — the error page's
        // "Content-Type" (send_error) is a different writer.
        "Content-type".to_string(),
        "text/html; charset=UTF-8".to_string(),
    ));
    send_response(
        stream,
        &req.version,
        200,
        header(&req.headers, "host"),
        &extra,
        &[],
    );
}

/// C's error page (send_error_page): status line, essential
/// headers, X-Powered-By, Content-Type, Content-Length (0 for
/// HEAD), Allow for 405.
fn send_error(
    stream: &mut TcpStream,
    req: &Request,
    status: i32,
    head_only: bool,
) {
    let body = error_body(status, &req.target, head_only);
    let mut extra: Vec<(String, String)> = vec![
        (
            "X-Powered-By".to_string(),
            format!("PHP/{PHP_VERSION}"),
        ),
        (
            "Content-Type".to_string(),
            "text/html; charset=UTF-8".to_string(),
        ),
        ("Content-Length".to_string(), body.len().to_string()),
    ];
    if status == 405 {
        extra.push(("Allow".to_string(), "GET, HEAD, POST".to_string()));
    }
    send_response(
        stream,
        &req.version,
        status,
        header(&req.headers, "host"),
        &extra,
        &body,
    );
    log_response(
        &req.method,
        &req.target,
        &req.version,
        status,
        &stream
            .peer_addr()
            .map(|a| a.to_string())
            .unwrap_or_default(),
    );
}

/// Round 53: truncate a server-var value at its first NUL byte —
/// C's strlen semantics for the values the register function sends
/// through sapi_cli_server_register_variable (SCRIPT_FILENAME,
/// QUERY_STRING, header values) and for the two halves of PHP_SELF
/// (strpprintf "%s%s").
fn trunc_nul(s: &str) -> &str {
    match s.find('\0') {
        Some(i) => &s[..i],
        None => s,
    }
}

/// Set (and clear stale) $_SERVER variables for one request via the
/// process environment — the harness imports environ into $_SERVER
/// (sapi_cli_register_variables). Mirrors
/// sapi_cli_server_register_variables: DOCUMENT_ROOT, REMOTE_*,
/// SERVER_*, REQUEST_URI/METHOD, SCRIPT_NAME, PATH_INFO,
/// QUERY_STRING, CONTENT_*, HTTP_* for every request header. The
/// CLI registrations (PHP_SELF / SCRIPT_NAME / SCRIPT_FILENAME /
/// PATH_TRANSLATED / DOCUMENT_ROOT="") still overwrite their five
/// keys afterwards, as in the CLI harness — see the NOTES draft.
fn build_server_vars(
    ctx: &Ctx,
    req: &Request,
    vpath: &str,
    path_info: &Option<String>,
    script_path: &str,
    peer: &str,
) -> Vec<(String, String)> {
    // Round 35: the server variables for one request, in C's
    // registration order (sapi_cli_server_register_variables,
    // sapi/cli/php_cli_server.c:687-769): DOCUMENT_ROOT,
    // REMOTE_ADDR, REMOTE_PORT, SERVER_SOFTWARE, SERVER_PROTOCOL,
    // SERVER_NAME, SERVER_PORT, REQUEST_URI, REQUEST_METHOD,
    // SCRIPT_NAME, SCRIPT_FILENAME, [PATH_INFO], PHP_SELF,
    // [QUERY_STRING], then the request headers in arrival order
    // (Content-Type / Content-Length register BOTH the bare key
    // and the HTTP_ key; every other header registers only the
    // HTTP_ key — C's register_entry_cb). The old set_server_env
    // put these into the PROCESS ENVIRONMENT (std::env::set_var),
    // so they leaked into $_ENV, phpinfo's Environment table and
    // getenv() — and the register function then had to be the
    // CLI's (which imports the whole env into $_SERVER, registers
    // DOCUMENT_ROOT as "" and SCRIPT_NAME/PHP_SELF from the
    // filesystem path). The vars now travel in this Vec to the
    // harness (set_server_vars), which registers exactly them
    // into $_SERVER. A fresh Vec per request replaces the old
    // PREV-clearing logic: a missing header/query in this request
    // cannot leak the previous request's value.
    let mut vars: Vec<(String, String)> = Vec::new();
    // Round 53: C's register function is length-aware for the known
    // vars (sapi_cli_server_register_known_var_char/str, with the
    // tracked vpath_len / path_info_len) but uses strlen for the
    // rest (sapi_cli_server_register_variable: strlen(val) into the
    // input filter). So the known vars keep their NULs verbatim
    // (probed: PATH_INFO "/extra\0" is string(7), SCRIPT_NAME
    // "/sub/page.php\0.php" is string(18)) while SCRIPT_FILENAME
    // (strlen(path_translated)), QUERY_STRING and header values
    // truncate at the first NUL (probed: `X-A: a\0b` registers "a",
    // SCRIPT_FILENAME for a NUL target is the truncated path).
    // PHP_SELF is strpprintf("%s%s", vpath, path_info) when a
    // path_info exists, so each half truncates at its first NUL
    // (probed: "/pagepi.php/extra\0x" gives PHP_SELF
    // "/pagepi.php/extra", 17 chars); without a path_info it is
    // the vpath at full length, NUL included. (Before this round
    // `put` filtered every NUL out of every value — "/extra\0x"
    // became "/extrax" — to keep a CString::new().unwrap() in the
    // register function from panicking; the register function is
    // length-aware now, so the filter is gone.)
    let mut put = |name: &str, value: &str| {
        vars.push((name.to_string(), value.to_string()));
    };
    put("DOCUMENT_ROOT", &ctx.doc_root_str);
    let (remote_addr, remote_port) = match peer.rsplit_once(':') {
        Some((a, p)) => (a.to_string(), p.to_string()),
        None => (peer.to_string(), String::new()),
    };
    put("REMOTE_ADDR", &remote_addr);
    put("REMOTE_PORT", &remote_port);
    put(
        "SERVER_SOFTWARE",
        &format!("PHP/{PHP_VERSION} (Development Server)"),
    );
    put(
        "SERVER_PROTOCOL",
        &format!(
            "HTTP/{}.{}",
            req.proto_num / 100,
            req.proto_num % 100
        ),
    );
    put("SERVER_NAME", &ctx.host);
    put("SERVER_PORT", &ctx.port.to_string());
    put("REQUEST_URI", &req.target);
    put("REQUEST_METHOD", &req.method);
    put("SCRIPT_NAME", vpath);
    put("SCRIPT_FILENAME", trunc_nul(script_path));
    if let Some(pi) = path_info {
        put("PATH_INFO", pi);
        put(
            "PHP_SELF",
            &format!("{}{}", trunc_nul(vpath), trunc_nul(pi)),
        );
    } else {
        put("PHP_SELF", vpath);
    }
    let query = match req.target.split_once('?') {
        Some((_, q)) => Some(q.to_string()),
        None => None,
    };
    if let Some(q) = query {
        put("QUERY_STRING", trunc_nul(&q));
    }
    for (name, value) in &req.headers {
        let key = name.to_ascii_uppercase().replace('-', "_");
        if key == "CONTENT_TYPE" || key == "CONTENT_LENGTH" {
            put(&key, trunc_nul(value));
        }
        put(&format!("HTTP_{key}"), trunc_nul(value));
    }
    vars
}

fn handle_connection(mut stream: TcpStream, ctx: &Ctx) {
    let peer = stream
        .peer_addr()
        .map(|a| a.to_string())
        .unwrap_or_default();
    let req = match read_request(&mut stream) {
        Some(r) => r,
        None => return, // EOF / probe / malformed: just close.
    };

    // Absolute-form targets (proxies) reduce to origin-form.
    let mut target = req.target.clone();
    if let Some(rest) = target
        .strip_prefix("http://")
        .or_else(|| target.strip_prefix("https://"))
    {
        match rest.find('/') {
            Some(i) => target = rest[i..].to_string(),
            None => target = "/".to_string(),
        }
    }
    if let Some((base, _)) = target.split_once('#') {
        target = base.to_string();
    }
    // C parses the target before dispatch: a target that is neither
    // origin-form nor asterisk-form nor absolute-form is a parse
    // error and the connection is dropped with no response
    // (probed: `GET foo/bar`, `GET foo`, `FOO bar`). In C's
    // parser (s_req_spaces_before_url) both '/' and '*' start a
    // path, so any `*`-prefixed target is a path (probed: `*` and
    // `*?a=1` both 404 with the target echoed). The 501 check
    // below must come after this, for the same reason.
    if !target.starts_with('/') && !target.starts_with('*') {
        return;
    }
    // C's parser classifies the method before dispatch
    // (php_cli_server.c:2681): a token that is not a known method
    // answers 501 Not Implemented (probed: FOO, ACL, PURGE, QUERY,
    // truncated GE, mixed-case Get, GETX).
    if !req.method_implemented {
        send_error(&mut stream, &req, 501, false);
        return;
    }
    let (raw_path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), Some(q.to_string())),
        None => (target.clone(), None),
    };
    let decoded = url_decode(&raw_path);
    let vpath = normalize_vpath(&decoded);
    let (path_translated, path_info, vpath_final) = translate_vpath(&ctx.doc_root, &vpath);

    // Extension from the translated vpath (C scans back from the
    // end to the first '.').
    let ext: String = {
        let mut e = String::new();
        if let Some(dot) = vpath_final.rfind('.') {
            e = vpath_final[dot + 1..].to_string();
        }
        e
    };
    let is_static = path_translated.is_none() || !ext.eq_ignore_ascii_case("php");

    // Round 43: a router that returns false declines to the
    // translated target — its output stays in the response and
    // the target is dispatched after it. `declined_body` carries
    // the router's output into the static dispatch below when
    // the target is a static file (decline-to-script is handled
    // inside the harness request — see DeclineTarget).
    // Round 44: `declined_status` / `declined_headers` /
    // `declined_headers_sent` carry the router's response
    // headers too — the oracle's static dispatch after a
    // decline emits the router's header block first when the
    // router's headers were already sent during execution
    // (echo / warning / flush()), and the static dispatch's own
    // header block after the router output (probed — the
    // oracle duplicates its response headers into the body
    // only in the sense that the static block lands after the
    // router output; when the headers were never sent — silent
    // router, or ob_start() output flushed only at the request
    // tail — the router body precedes the static block raw,
    // with no router header block at all).
    let mut declined_body: Vec<u8> = Vec::new();
    let mut declined_status: i32 = 200;
    let mut declined_headers: Vec<(String, String)> = Vec::new();
    let mut declined_headers_sent = false;
    let mut declined_to_static = false;

    if ctx.router.is_some() || !is_static {
        // Script dispatch (router first, else the translated .php).
        // Round 43: with a router, the served script is read up
        // front too — the router may decline to it, and the
        // decline runs the served script in the SAME harness
        // request (see DeclineTarget), so both sources must be
        // available before the dispatch starts.
        // Round 53: the translated path's NUL flag, for the
        // dispatch_script check below (C: strlen(path_translated)
        // != path_translated_len).
        let path_has_nul = path_translated.as_ref().map_or(false, |p| {
            std::os::unix::ffi::OsStrExt::as_bytes(p.as_os_str()).contains(&0)
        });
        let served: Option<(String, String)> =
            if ctx.router.is_some() && !is_static {
                let p = path_translated.clone().unwrap();
                match std::fs::read(&p) {
                    Ok(b) => Some((
                        String::from_utf8_lossy(&b).into_owned(),
                        p.to_string_lossy().into_owned(),
                    )),
                    // Round 53: do NOT 500 here — C runs the router
                    // first and only dispatches the served script
                    // on decline. A read failure is (in practice) a
                    // NUL in the path, which C's dispatch_script
                    // then 400s — but the error page is queued
                    // behind the request shutdown's SAPI 200, so the
                    // client sees a 200 with just the router's
                    // output (probed). DeclineTarget::Unreachable
                    // carries that: the router runs, nothing runs
                    // on decline, the server sends the empty 200.
                    Err(_) => None,
                }
            } else {
                None
            };
        let decline = match (&ctx.router, &served) {
            (Some(_), Some((code, name))) => {
                Some(crate::harness::DeclineTarget::Script(code, name))
            }
            (Some(_), None) if !is_static => {
                Some(crate::harness::DeclineTarget::Unreachable)
            }
            (Some(_), None) => Some(crate::harness::DeclineTarget::Static),
            (None, _) => None,
        };
        let decline_to_static = matches!(decline, Some(crate::harness::DeclineTarget::Static));
        // C's dispatch_script 400s when the translated path
        // contains a NUL (strlen != tracked length) — but the 400
        // page is queued behind the request shutdown's SAPI 200
        // (probed: /sub/page.php%00.php answers 200 with an empty
        // body, and the access log still records 400), so the
        // client sees the empty 200, not the error page. With a
        // router the same happens on decline to the NUL target
        // (the router's output stays); that case is handled after
        // the router run below via DeclineTarget::Unreachable.
        if ctx.router.is_none() && path_has_nul {
            send_empty_200(&mut stream, ctx, &req);
            log_response(&req.method, &req.target, &req.version, 400, &peer);
            return;
        }
        let script_path: PathBuf = match &ctx.router {
            Some(r) => r.clone(),
            None => path_translated.clone().unwrap(),
        };
        let code = match std::fs::read(&script_path) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(_) => {
                send_error(&mut stream, &req, 500, false);
                return;
            }
        };
        let script_str = script_path.to_string_lossy().into_owned();
        // Round 53: SCRIPT_FILENAME is the TARGET's translated
        // path, not the executed script's (C's
        // populate_request_info: SG(request_info).path_translated =
        // client->request.path_translated; the register function
        // falls back to the router only when there is no translated
        // path). Probed: a handling router on /pagepi.php/extra%00
        // shows SCRIPT_FILENAME=docroot/pagepi.php, not the router.
        // build_server_vars / set_server_request truncate it at the
        // first NUL (C's strlen for SCRIPT_FILENAME).
        let script_filename: String = match &path_translated {
            Some(p) => p.to_string_lossy().into_owned(),
            None => script_str.clone(),
        };
        let request_uri = req.target.clone();
        // Round 35: the server variables travel to the harness as a
        // Vec (set_server_vars), not via the process environment.
        // C's server SAPI never sets argc/argv, so the script runs
        // with an empty argv: no $argv/$argc and no $_SERVER['argv']
        // / $_SERVER['argc'] (the old code passed [script_path],
        // which also made CLI_PHP_SELF the filesystem path — now it
        // comes from `filename` instead, the same value, so
        // CLI_SCRIPT_FILENAME for getlastmod() is unchanged).
        let vars = build_server_vars(
            ctx,
            &req,
            &vpath_final,
            &path_info,
            &script_filename,
            &peer,
        );
        unsafe {
            crate::harness::set_server_vars(vars);
            // Round 36: the original-case headers for
            // apache_request_headers() / getallheaders().
            crate::harness::set_request_headers_orig(req.headers_orig.clone());
            crate::harness::set_server_request(
                &req.method,
                &request_uri,
                &script_filename,
                query.as_deref(),
                header(&req.headers, "content-type"),
                header(&req.headers, "cookie"),
                req.body.len() as i64,
                req.method.eq_ignore_ascii_case("HEAD"),
                &req.body,
            );
        }
        let ini_refs: Vec<(&str, &str)> = ctx
            .ini
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let (body, _exit_code) = unsafe {
            // Round 38: the served script is a real file on disk, so
            // it compiles through zend_compile_file (like C's
            // php_cli_server_dispatch_script: zend_stream_init_filename
            // + primary_script + php_execute_script) — NOT the
            // compile_string path run_script_named uses. That matters
            // for zend.multibyte: open_file_for_scanning detects the
            // script encoding from the file and converts the whole
            // buffer to the internal encoding before scanning, while
            // compile_string forces the internal encoding (probed:
            // served UTF-8 scripts under a CP932 internal encoding
            // parse-errored, EUC-JP/ISO-8859-1 conversions were
            // skipped). The router script takes the same path in C
            // (php_cli_server_dispatch_router, also php_execute_script
            // with primary_script=1), so it gets the same treatment.
            // Bonus: resolve_filename=true also registers the script
            // in EG(included_files) (probed: oracle's
            // get_included_files() lists the served script, Rust's
            // was empty).
            // Round 43: chdir to the served script's directory
            // (php_execute_script_ex chdirs unless NO_CHDIR; the
            // router dispatch sets NO_CHDIR and keeps the launch
            // cwd — probed on the oracle), so relative reads in
            // served scripts resolve against the script's own
            // directory, not the server's launch cwd. The
            // `decline` target runs the served script in the
            // same request when the router returns false (see
            // DeclineTarget); a decline to a static file falls
            // through to the static dispatch below instead.
            crate::harness::run_script_file(
                &code,
                &script_str,
                &ini_refs,
                &[],
                ctx.router.is_none(),
                decline,
            )
        };
        if ctx.router.is_some() && decline_to_static && crate::harness::router_declined() {
            // Round 43: the router declined to a static file —
            // fall through to the static dispatch below with the
            // router's output kept for the response. Round 44:
            // keep the router's response headers and the
            // execute-phase headers-sent flag too — the static
            // dispatch below emits them first when the router's
            // headers were sent during execution (see the
            // prefix write there).
            let (status, headers) =
                unsafe { crate::harness::server_response_headers() };
            declined_status = status;
            declined_headers = headers;
            declined_headers_sent = crate::harness::router_headers_sent();
            declined_body = body;
            declined_to_static = true;
        } else {
            let (status, headers) =
                unsafe { crate::harness::server_response_headers() };
            send_response(
                &mut stream,
                &req.version,
                status,
                header(&req.headers, "host"),
                &headers,
                &body,
            );
            // Round 53: C logs the dispatch_script 400 for a
            // decline to a NUL target even though the client sees
            // the shutdown 200 (probed: the access log records
            // [400] for /marker.php%00.php).
            let log_status = if path_has_nul && crate::harness::router_declined() {
                400
            } else {
                status
            };
            log_response(&req.method, &req.target, &req.version, log_status, &peer);
            unsafe { crate::harness::server_after_request() };
            return;
        }
    }

    // Static file dispatch (C's begin_send_static).
    // Round 44: when a router declined to this target, the
    // router's output — and, if its headers were sent during
    // execution, its header block — precede whatever the static
    // dispatch sends (C appends everything to the same content
    // buffer in order: the router's bytes first, then the
    // static file's header block + file, or the error page).
    // The prefix is written before every send below (200 file,
    // 404/405 error pages alike): on the oracle a declining
    // echo router's output also precedes the 404 page, probed.
    // When the router's headers were never sent (silent router,
    // or ob_start() output flushed only at the request tail),
    // there is no router header block — the raw router output
    // still precedes the static block (probed: the ob content
    // sits before the static headers, and the static
    // Content-Length covers the file only).
    if declined_to_static {
        if declined_headers_sent {
            send_header_block(
                &mut stream,
                &req.version,
                declined_status,
                header(&req.headers, "host"),
                &declined_headers,
            );
        }
        let prefix = std::mem::take(&mut declined_body);
        if !prefix.is_empty() {
            let _ = stream.write_all(&prefix);
            let _ = stream.flush();
        }
    }
    if matches!(
        req.method.to_ascii_uppercase().as_str(),
        "DELETE" | "PUT" | "PATCH"
    ) {
        send_error(&mut stream, &req, 405, false);
        return;
    }
    let head_only = req.method.eq_ignore_ascii_case("HEAD");
    // C's begin_send_static 400s when the translated path contains
    // a NUL (strlen != tracked length, probed:
    // /sub/page.php%00x -> 400) — after the 405 check above, like
    // C. The decline prefix is written first, matching C (router
    // output precedes the error page).
    if path_translated.as_ref().map_or(false, |p| {
        std::os::unix::ffi::OsStrExt::as_bytes(p.as_os_str()).contains(&0)
    }) {
        send_error(&mut stream, &req, 400, false);
        return;
    }
    let file = match path_translated {
        Some(p) => p,
        None => {
            send_error(&mut stream, &req, 404, head_only);
            return;
        }
    };
    let meta = match std::fs::metadata(&file) {
        Ok(m) if m.is_file() => m,
        _ => {
            send_error(&mut stream, &req, 404, head_only);
            return;
        }
    };
    let bytes = match std::fs::read(&file) {
        Ok(b) => b,
        Err(_) => {
            send_error(&mut stream, &req, 404, head_only);
            return;
        }
    };
    let mut extra: Vec<(String, String)> = Vec::new();
    if let Some(mime) = mime_type(&ext.to_ascii_lowercase()) {
        let ct = if mime.starts_with("text/") {
            format!("{mime}; charset=UTF-8")
        } else {
            mime.to_string()
        };
        extra.push(("Content-Type".to_string(), ct));
    }
    // Round 44: the Content-Length covers the file only — the
    // router's output (if any) was already written above, ahead
    // of this block (probed: the oracle's static block after a
    // decline says Content-Length: <file size>, with the router
    // output sitting before the block).
    let full = bytes;
    extra.push(("Content-Length".to_string(), full.len().to_string()));
    let body: &[u8] = if head_only { &[] } else { &full };
    send_response(
        &mut stream,
        &req.version,
        200,
        header(&req.headers, "host"),
        &extra,
        body,
    );
    log_response(&req.method, &req.target, &req.version, 200, &peer);
    if declined_to_static {
        unsafe { crate::harness::server_after_request() };
    }
}
