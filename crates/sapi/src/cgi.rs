// Round 547: the CGI SAPI (sapi/cgi/cgi_main.c, 2,679 C lines),
// hand-translated like the cli-server SAPI in cli_server.rs (the
// CLI driver in src/bin/php.rs is the same precedent: a SAPI
// front-end is hand-written over the translated engine in
// harness.rs, not c2rust output). This module carries the SAPI
// callbacks, the cgi-fcgi module's ini table/globals, the
// apache_* functions, init_request_info and the per-dir/per-host/
// user.ini activation; src/bin/php-cgi.rs carries main()'s
// getopt scans and dispatch, mirroring cgi_main.c's main.
//
// Round 552: the FastCGI accept loop (-b bindpath / a FastCGI
// socket on stdin) is wired over main/fastcgi.c (translated
// round 551 as src/main_fastcgi.rs, shared with FPM): every
// callback below carries its sapi_fcgi_* arm from cgi_main.c,
// and src/bin/php-cgi.rs carries the do_bind / accept /
// pre-fork loop. Everything the 25 sapi/cgi .phpt exercise
// runs through here too.

use std::ffi::{c_char, c_int, c_void, CString};
use php_zend_helpers::sys::{environ};

use crate::ext_opcache_zend_accelerator::{
    sapi_header_struct, sapi_headers_struct,
};
use crate::zend_alloc_shim_generated::{sapi_globals, sapi_module};

/// php_cgi_globals_struct (cgi_main.c:148-163, non-Windows).
/// user_config_cache is the .user.ini cache HashTable, init'd by
/// the ctor below (persistent, user_config_cache_entry_dtor).
#[repr(C)]
pub struct CgiGlobals {
    pub user_config_cache: crate::zend_hash::HashTable,
    pub redirect_status_env: *mut c_char,
    pub rfc2616_headers: bool,
    pub nph: bool,
    pub check_shebang_line: bool,
    pub fix_pathinfo: bool,
    pub force_redirect: bool,
    pub discard_path: bool,
    pub fcgi_logging: bool,
}

pub static CGI_GLOBALS: php_zend_helpers::SyncCell<CgiGlobals> = php_zend_helpers::SyncCell::new(CgiGlobals {
    user_config_cache: unsafe { std::mem::zeroed() },
    redirect_status_env: std::ptr::null_mut(),
    rfc2616_headers: false,
    nph: false,
    check_shebang_line: true,
    fix_pathinfo: true,
    force_redirect: true,
    discard_path: false,
    fcgi_logging: true,
});

/// user_config_cache_entry (cgi_main.c:176-179).
#[repr(C)]
struct UserConfigCacheEntry {
    expires: libc::time_t,
    user_config: *mut crate::zend_hash::HashTable,
}

/// user_config_cache_entry_dtor (cgi_main.c:181-188).
fn user_config_cache_entry_dtor(el: *mut crate::zend_hash::zval) {
    unsafe {
    let entry = (*el).value.ptr as *mut UserConfigCacheEntry;
    crate::zend_hash::zend_hash_destroy(std::mem::transmute(
        (*entry).user_config,
    ));
    libc::free((*entry).user_config as *mut c_void);
    libc::free(entry as *mut c_void);
    }
}

/// php_cgi_globals_ctor (cgi_main.c:1586-1600): the defaults are
/// in the static above; the cache hash inits here. Once per
/// process (the harness calls it before registering the ini
/// table, like readline's globals init).
pub fn cgi_globals_ctor() {
    unsafe {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        crate::zend_hash::_zend_hash_init(
            &raw mut (*CGI_GLOBALS.as_ptr()).user_config_cache,
            8,
            Some(user_config_cache_entry_dtor),
            true,
        );
    });
    }
}

/// The cgi-fcgi ini table (cgi_main.c:1569-1583). modifiable:
/// PHP_INI_ALL=7, PHP_INI_SYSTEM=4 (Zend/zend_ini.h). The
/// displayer is the boolean one for the STD_PHP_INI_BOOLEAN
/// entries; redirect_status_env (STD_PHP_INI_ENTRY, default
/// NULL) has none.
pub static CGI_INI_ENTRIES: php_zend_helpers::SyncStatic<[crate::zend_ini::zend_ini_entry_def; 9]> = php_zend_helpers::SyncStatic({
    use crate::zend_ini::zend_ini_entry_def as E;
    const fn boolean(
        name: &'static [u8],
        offset: usize,
        value: &'static [u8],
        modifiable: c_int,
    ) -> E {
        E {
            name: name.as_ptr() as *const c_char,
            on_modify: Some(crate::zend_ini::OnUpdateBool),
            mh_arg1: offset as *mut c_void,
            mh_arg2: CGI_GLOBALS.as_ptr() as *mut c_void,
            mh_arg3: std::ptr::null_mut(),
            value: value.as_ptr() as *const c_char,
            displayer: Some(crate::zend_ini::zend_ini_boolean_displayer_cb),
            value_length: (value.len() - 1) as u32,
            name_length: (name.len() - 1) as u16,
            modifiable: modifiable as u8,
        }
    }
    [
        boolean(
            b"cgi.rfc2616_headers\0",
            std::mem::offset_of!(CgiGlobals, rfc2616_headers),
            b"0\0",
            7,
        ),
        boolean(
            b"cgi.nph\0",
            std::mem::offset_of!(CgiGlobals, nph),
            b"0\0",
            7,
        ),
        boolean(
            b"cgi.check_shebang_line\0",
            std::mem::offset_of!(CgiGlobals, check_shebang_line),
            b"1\0",
            4,
        ),
        boolean(
            b"cgi.force_redirect\0",
            std::mem::offset_of!(CgiGlobals, force_redirect),
            b"1\0",
            4,
        ),
        E {
            name: b"cgi.redirect_status_env\0" as *const u8 as *const c_char,
            on_modify: Some(crate::zend_ini::OnUpdateString),
            mh_arg1: std::mem::offset_of!(CgiGlobals, redirect_status_env)
                as *mut c_void,
            mh_arg2: CGI_GLOBALS.as_ptr() as *mut c_void,
            mh_arg3: std::ptr::null_mut(),
            value: std::ptr::null(),
            displayer: None,
            value_length: 0,
            name_length: 23,
            modifiable: 4,
        },
        boolean(
            b"cgi.fix_pathinfo\0",
            std::mem::offset_of!(CgiGlobals, fix_pathinfo),
            b"1\0",
            4,
        ),
        boolean(
            b"cgi.discard_path\0",
            std::mem::offset_of!(CgiGlobals, discard_path),
            b"0\0",
            4,
        ),
        boolean(
            b"fastcgi.logging\0",
            std::mem::offset_of!(CgiGlobals, fcgi_logging),
            b"1\0",
            4,
        ),
        E {
            name: std::ptr::null(),
            on_modify: None,
            mh_arg1: std::ptr::null_mut(),
            mh_arg2: std::ptr::null_mut(),
            mh_arg3: std::ptr::null_mut(),
            value: std::ptr::null(),
            displayer: None,
            value_length: 0,
            name_length: 0,
            modifiable: 0,
        },
    ]
});

/// Round 552: the current FastCGI request (cgi_main.c
/// SG(server_context) in fastcgi mode) and the pre-fork parent
/// flag (cgi_main.c `parent`, 1 until the serving process is
/// known not to be the pre-fork parent). The driver sets both;
/// the sapi_fcgi_* callbacks read them. NULL request = no
/// FastCGI request in flight (plain CGI, or between requests),
/// which is also the harness output router's gate.
pub static FCGI_REQUEST: php_zend_helpers::SyncCell<*mut crate::main_fastcgi::fcgi_request> = php_zend_helpers::SyncCell::new(std::ptr::null_mut());
pub static FCGI_PARENT: php_zend_helpers::SyncCell<bool> = php_zend_helpers::SyncCell::new(true);

pub fn set_fcgi_request(
    req: *mut crate::main_fastcgi::fcgi_request,
) {
    unsafe {
    FCGI_REQUEST.set(req);
    }
}
pub fn set_fcgi_parent(parent: bool) {
    unsafe {
    FCGI_PARENT.set(parent);
    }
}
/// fcgi_is_fastcgi() (main/fastcgi.c): a listening socket on
/// stdin, or fcgi_listen() has run. The driver calls this at
/// startup exactly like cgi_main.c main, so the init (stdin
/// probe + signal setup) has happened before any callback.
pub fn is_fastcgi() -> bool {
    unsafe {
    crate::main_fastcgi::fcgi_is_fastcgi() != 0
    }
}
fn fcgi_request() -> *mut crate::main_fastcgi::fcgi_request {
    unsafe { FCGI_REQUEST.get() }
}

/// sapi_fcgi_ub_write (cgi_main.c:328-347): write the whole
/// buffer as FCGI_STDOUT records; a failed write is an aborted
/// connection. Returns false when no FastCGI request is in
/// flight, so the harness output router falls through to its
/// plain-CGI stdout/capture handling.
pub fn fcgi_ub_write(bytes: &[u8]) -> bool {
    let request = fcgi_request();
    if crate::zend_type_core::ptr_is_absent(request.is_null()) {
        return false;
    }
    let mut remaining = bytes.len();
    let mut ptr = bytes.as_ptr() as *const c_char;
    while crate::zend_type_core::value_is_positive(remaining) {
        let to_write = remaining.min(i32::MAX as usize) as c_int;
        let ret = unsafe {
            crate::main_fastcgi::fcgi_write(
                request,
                crate::main_fastcgi::FCGI_STDOUT,
                ptr,
                to_write,
            )
        };
        if crate::zend_type_core::value_is_nonpositive(ret) {
            unsafe { crate::main_main::php_handle_aborted_connection() };
            return true;
        }
        ptr = unsafe { ptr.add(ret as usize) };
        remaining -= ret as usize;
    }
    true
}

/// sapi_fcgi_flush (cgi_main.c:356-366).
pub fn sapi_fcgi_flush(
    server_context: *mut c_void,
) {
    unsafe {
    let request =
        server_context as *mut crate::main_fastcgi::fcgi_request;
    if !FCGI_PARENT.get() && crate::zend_type_core::ptr_is_present(request.is_null()) {
        crate::zend_alloc_shim::sapi_send_headers();
        if crate::main_fastcgi::fcgi_flush(request, 0) == 0 {
            crate::main_main::php_handle_aborted_connection();
        }
    }
    }
}

/// sapi_fcgi_read_post (cgi_main.c:505-526).
pub fn sapi_fcgi_read_post(
    buffer: *mut c_char,
    count_bytes: usize,
) -> usize {
    unsafe {
    let sg = sapi_globals.as_ptr();
    let request =
        (*sg).server_context as *mut crate::main_fastcgi::fcgi_request;
    let remaining =
        ((*sg).request_info.content_length - (*sg).read_post_bytes)
            as usize;
    let count_bytes = count_bytes.min(remaining);
    let mut read_bytes: usize = 0;
    while read_bytes < count_bytes {
        let diff = count_bytes - read_bytes;
        let to_read = diff.min(i32::MAX as usize) as c_int;
        let tmp = crate::main_fastcgi::fcgi_read(
            request,
            buffer.add(read_bytes),
            to_read,
        );
        if crate::zend_type_core::value_is_nonpositive(tmp) {
            break;
        }
        read_bytes += tmp as usize;
    }
    read_bytes
    }
}

/// sapi_fcgi_getenv (cgi_main.c:571-596, non-Windows): the
/// FastCGI params first, then the regular environment.
pub fn sapi_fcgi_getenv(
    name: *const c_char,
    name_len: usize,
) -> *mut c_char {
    unsafe {
    let sg = sapi_globals.as_ptr();
    let request =
        (*sg).server_context as *mut crate::main_fastcgi::fcgi_request;
    let ret = crate::main_fastcgi::fcgi_getenv(
        request,
        name,
        name_len as c_int,
    );
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        return ret;
    }
    libc::getenv(name)
    }
}

/// sapi_fcgi_read_cookies (cgi_main.c:648-653).
pub fn sapi_fcgi_read_cookies() -> *mut c_char {
    unsafe {
    let sg = sapi_globals.as_ptr();
    let request =
        (*sg).server_context as *mut crate::main_fastcgi::fcgi_request;
    crate::main_fastcgi::fcgi_getenv(
        request,
        b"HTTP_COOKIE\0".as_ptr() as *const c_char,
        11,
    )
    }
}

pub fn check_shebang_line() -> bool {
    unsafe {
    (*CGI_GLOBALS.as_ptr()).check_shebang_line
    }
}
pub fn force_redirect() -> bool {
    unsafe {
    (*CGI_GLOBALS.as_ptr()).force_redirect
    }
}
pub fn redirect_status_env() -> *mut c_char {
    unsafe {
    (*CGI_GLOBALS.as_ptr()).redirect_status_env
    }
}

/// PHPWRITE_H (main/php_output.h:159): unbuffered output write.
fn phpwrite_h(bytes: &[u8]) {
    unsafe {
    crate::main_output::php_output_write_unbuffered(
        bytes.as_ptr() as *const c_char,
        bytes.len(),
    );
    }
}

/// Reason phrases (main/http_status_codes.h http_status_map);
/// None for a code outside the map (C then prints "Status: %d"
/// with no phrase — unlike the cli-server's "Unknown Status
/// Code" fallback).
fn status_phrase(code: c_int) -> Option<&'static str> {
    Some(match code {
        100 => "Continue",
        101 => "Switching Protocols",
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        203 => "Non-Authoritative Information",
        204 => "No Content",
        205 => "Reset Content",
        206 => "Partial Content",
        300 => "Multiple Choices",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        304 => "Not Modified",
        305 => "Use Proxy",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        402 => "Payment Required",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        406 => "Not Acceptable",
        407 => "Proxy Authentication Required",
        408 => "Request Timeout",
        409 => "Conflict",
        410 => "Gone",
        411 => "Length Required",
        412 => "Precondition Failed",
        413 => "Request Entity Too Large",
        414 => "Request-URI Too Long",
        415 => "Unsupported Media Type",
        416 => "Requested Range Not Satisfiable",
        417 => "Expectation Failed",
        426 => "Upgrade Required",
        428 => "Precondition Required",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        451 => "Unavailable For Legal Reasons",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        505 => "HTTP Version Not Supported",
        506 => "Variant Also Negotiates",
        511 => "Network Authentication Required",
        _ => return None,
    })
}

const SAPI_CGI_MAX_HEADER_LENGTH: usize = 1024;

/// sapi_cgi_send_headers (cgi_main.c:371-479). The status line
/// buffer is 1024 bytes and slprintf truncates into it (the
/// bug80849 201 + 1014 A's case); the header list then prints
/// with the first Status: line winning (ignore_status), and a
/// 304 response drops Content-Type.
pub fn sapi_cgi_send_headers(
    sapi_headers: *mut sapi_headers_struct,
) -> c_int {
    unsafe {
    let sg = sapi_globals.as_ptr();
    let mut ignore_status = false;
    let mut response_status = (*sg).sapi_headers.http_response_code;

    if (*sg).request_info.no_headers {
        // SAPI_HEADER_SENT_SUCCESSFULLY
        return 1;
    }

    if (*CGI_GLOBALS.as_ptr()).nph || (*sg).sapi_headers.http_response_code != 200 {
        let mut has_status = false;
        // buf[SAPI_CGI_MAX_HEADER_LENGTH], len from slprintf.
        let mut buf: Vec<u8> = Vec::new();
        if (*CGI_GLOBALS.as_ptr()).rfc2616_headers
            && crate::zend_type_core::ptr_is_present((*sg).sapi_headers.http_status_line.is_null())
        {
            let line = std::ffi::CStr::from_ptr(
                (*sg).sapi_headers.http_status_line,
            )
            .to_bytes();
            buf = line.to_vec();
            if let Some(sp) = line.iter().position(|&b| b == b' ') {
                response_status = libc::atoi(
                    (*sg).sapi_headers.http_status_line.add(sp + 1),
                );
            }
            if buf.len() > SAPI_CGI_MAX_HEADER_LENGTH {
                buf.truncate(SAPI_CGI_MAX_HEADER_LENGTH - 1);
            }
        } else {
            let status_line = (*sg).sapi_headers.http_status_line;
            let sp = if crate::zend_type_core::ptr_is_absent(status_line.is_null()) {
                None
            } else {
                let line = std::ffi::CStr::from_ptr(status_line).to_bytes();
                line.iter().position(|&b| b == b' ').filter(|&sp| {
                    sp >= 5
                        && line[..5].eq_ignore_ascii_case(b"HTTP/")
                })
            };
            if let Some(sp) = sp {
                // slprintf(buf, sizeof(buf), "Status:%s", s)
                let line =
                    std::ffi::CStr::from_ptr(status_line).to_bytes();
                buf = b"Status:".to_vec();
                buf.extend_from_slice(&line[sp..]);
                buf.truncate(SAPI_CGI_MAX_HEADER_LENGTH - 1);
                response_status = libc::atoi(status_line.add(sp + 1));
            } else {
                // Scan for an existing Status: header.
                let mut pos: crate::zend_llist::zend_llist_position =
                    std::mem::zeroed();
                let list = std::mem::transmute::<
                    *mut crate::ext_opcache_zend_accelerator::zend_llist,
                    *mut crate::zend_llist::zend_llist,
                >(&raw mut (*sapi_headers).headers);
                let mut h = crate::zend_llist::zend_llist_get_first_ex(
                    list,
                    &raw mut pos,
                ) as *mut sapi_header_struct;
                while crate::zend_type_core::ptr_is_present(h.is_null()) {
                    if (*h).header_len > 7
                        && std::slice::from_raw_parts(
                            (*h).header as *const u8,
                            7,
                        )
                        .eq_ignore_ascii_case(b"Status:")
                    {
                        has_status = true;
                        break;
                    }
                    h = crate::zend_llist::zend_llist_get_next_ex(
                        list,
                        &raw mut pos,
                    ) as *mut sapi_header_struct;
                }
                if !has_status {
                    let code = (*sg).sapi_headers.http_response_code;
                    buf = match status_phrase(code) {
                        Some(phrase) => {
                            format!("Status: {code} {phrase}").into_bytes()
                        }
                        None => format!("Status: {code}").into_bytes(),
                    };
                    buf.truncate(SAPI_CGI_MAX_HEADER_LENGTH - 1);
                }
            }
        }

        if !has_status {
            phpwrite_h(&buf);
            phpwrite_h(b"\r\n");
            ignore_status = true;
        }
    }

    let mut pos: crate::zend_llist::zend_llist_position =
        std::mem::zeroed();
    let list = std::mem::transmute::<
        *mut crate::ext_opcache_zend_accelerator::zend_llist,
        *mut crate::zend_llist::zend_llist,
    >(&raw mut (*sapi_headers).headers);
    let mut h = crate::zend_llist::zend_llist_get_first_ex(
        list,
        &raw mut pos,
    ) as *mut sapi_header_struct;
    while crate::zend_type_core::ptr_is_present(h.is_null()) {
        // prevent CRLFCRLF
        if crate::zend_type_core::value_is_positive((*h).header_len) {
            let header = std::slice::from_raw_parts(
                (*h).header as *const u8,
                (*h).header_len,
            );
            if (*h).header_len > 7
                && header[..7].eq_ignore_ascii_case(b"Status:")
            {
                if !ignore_status {
                    ignore_status = true;
                    phpwrite_h(header);
                    phpwrite_h(b"\r\n");
                }
            } else if response_status == 304
                && (*h).header_len > 13
                && header[..13].eq_ignore_ascii_case(b"Content-Type:")
            {
                // skip
            } else {
                phpwrite_h(header);
                phpwrite_h(b"\r\n");
            }
        }
        h = crate::zend_llist::zend_llist_get_next_ex(list, &raw mut pos)
            as *mut sapi_header_struct;
    }
    phpwrite_h(b"\r\n");
    // SAPI_HEADER_SENT_SUCCESSFULLY
    1
    }
}

/// sapi_cgi_flush (cgi_main.c:351-356): fflush(stdout); on EOF
/// the connection counts as aborted. The harness streams script
/// output to the real stdout already, so this is the C fflush.
pub fn sapi_cgi_flush(_server_context: *mut c_void) {
    unsafe {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    if libc::fflush(std::ptr::null_mut()) == libc::EOF {
        crate::main_main::php_handle_aborted_connection();
    }
    }
}

/// sapi_cgi_read_post (cgi_main.c:486-510): read(STDIN) bounded
/// by the remaining content_length.
pub fn sapi_cgi_read_post(
    buffer: *mut c_char,
    count_bytes: usize,
) -> usize {
    unsafe {
    let sg = sapi_globals.as_ptr();
    let remaining =
        ((*sg).request_info.content_length - (*sg).read_post_bytes)
            as usize;
    let count_bytes = count_bytes.min(remaining);
    let mut read_bytes: usize = 0;
    while read_bytes < count_bytes {
        let tmp = libc::read(
            libc::STDIN_FILENO,
            buffer.add(read_bytes) as *mut c_void,
            count_bytes - read_bytes,
        );
        if crate::zend_type_core::value_is_nonpositive(tmp) {
            break;
        }
        read_bytes += tmp as usize;
    }
    read_bytes
    }
}

/// sapi_cgi_getenv (cgi_main.c:545-552, non-Windows).
pub fn sapi_cgi_getenv(
    name: *const c_char,
    _name_len: usize,
) -> *mut c_char {
    unsafe {
    libc::getenv(name)
    }
}

/// _sapi_cgi_putenv (cgi_main.c:576-603, HAVE_SETENV +
/// HAVE_UNSETENV): setenv/unsetenv, return getenv(name).
fn sapi_cgi_putenv(
    name: *const c_char,
    value: Option<*const c_char>,
) -> *mut c_char {
    unsafe {
    match value {
        Some(v) => {
            libc::setenv(name, v, 1);
        }
        None => {
            libc::unsetenv(name);
        }
    }
    libc::getenv(name)
    }
}

/// sapi_cgi_read_cookies (cgi_main.c:605-608).
pub fn sapi_cgi_read_cookies() -> *mut c_char {
    unsafe {
    libc::getenv(b"HTTP_COOKIE\0".as_ptr() as *const c_char)
    }
}

/// sapi_cgi_log_message (cgi_main.c:756-780): under FastCGI
/// with fastcgi.logging, the message goes to the client as an
/// FCGI_STDERR record; otherwise fprintf(stderr, "%s\n", ...).
pub fn sapi_cgi_log_message(
    message: *const c_char,
    _syslog_type: c_int,
) {
    unsafe {
    if crate::zend_type_core::ptr_is_absent(message.is_null()) {
        return;
    }
    if is_fastcgi() && (*CGI_GLOBALS.as_ptr()).fcgi_logging {
        let sg = sapi_globals.as_ptr();
        let request = (*sg).server_context
            as *mut crate::main_fastcgi::fcgi_request;
        if crate::zend_type_core::ptr_is_present(request.is_null()) {
            let bytes = std::ffi::CStr::from_ptr(message).to_bytes();
            let mut buf = bytes.to_vec();
            buf.push(b'\n');
            let ret = crate::main_fastcgi::fcgi_write(
                request,
                crate::main_fastcgi::FCGI_STDERR,
                buf.as_ptr() as *const c_char,
                buf.len() as c_int,
            );
            if crate::zend_type_core::value_is_negative(ret) {
                crate::main_main::php_handle_aborted_connection();
            }
            return;
        }
    }
    eprintln!(
        "{}",
        std::ffi::CStr::from_ptr(message).to_string_lossy()
    );
    }
}

/// The original php_import_environment_variables.get(), saved before
/// the CGI override is installed (cgi_main.c:1978-1980).
static mut ORIG_IMPORT_ENV: Option<
    unsafe extern "C" fn(*mut crate::main_variables::zval),
> = None;

/// cgi_php_import_environment_variables (cgi_main.c:625-647,
/// non-FastCGI arm): with 'E' in variables_order, $_SERVER gets
/// a dup of the already-built $_ENV instead of a second import.
fn cgi_import_environment_variables(
    array_ptr: *mut crate::main_variables::zval,
) {
    unsafe {
    let pg = crate::main_main::core_globals.as_ptr();
    let order = (*pg).variables_order;
    if crate::zend_type_core::ptr_is_present(order.is_null()) {
        let order_bytes = std::ffi::CStr::from_ptr(order).to_bytes();
        if order_bytes.contains(&b'E') || order_bytes.contains(&b'e') {
            let env_zval = (&raw mut (*pg).http_globals
                as *mut crate::main_main::zval)
                .add(crate::main_variables::TRACK_VARS_ENV as usize);
            // Z_TYPE == IS_ARRAY (type_info low byte; the
            // array zval carries IS_ARRAY_EX GC flag bits).
            if crate::zend_type_core::TypeInfo::new((*env_zval).u1.type_info).type_tag()
                != crate::zend::IS_ARRAY as u8
            {
                // zend_is_auto_global(ZSTR_KNOWN(ZEND_STR_AUTOGLOBAL_ENV))
                let name = crate::zend_string::zend_string_init_interned_request(
                    b"_ENV\0".as_ptr() as *const c_char,
                    4,
                    false,
                );
                crate::zend_compile::zend_is_auto_global(
                    std::mem::transmute(name),
                );
            }
            if crate::zend_type_core::TypeInfo::new((*env_zval).u1.type_info).type_tag()
                == crate::zend::IS_ARRAY as u8
                && (*array_ptr).value.arr
                    != (*env_zval).value.arr
                        as *mut crate::main_variables::zend_array
            {
                crate::zend_hash::zend_array_destroy(std::mem::transmute(
                    (*array_ptr).value.arr,
                ));
                (*array_ptr).value.arr =
                    crate::zend_hash::zend_array_dup(std::mem::transmute(
                        (*env_zval).value.arr,
                    )) as *mut crate::main_variables::zend_array;
                return;
            }
        }
    }
    if let Some(orig) = ORIG_IMPORT_ENV {
        orig(array_ptr);
    }
    // cgi_main.c:684-687: the FastCGI params load on top of the
    // regular environment import.
    if is_fastcgi() {
        let sg = sapi_globals.as_ptr();
        let request = (*sg).server_context
            as *mut crate::main_fastcgi::fcgi_request;
        crate::main_fastcgi::fcgi_loadenv(
            request,
            Some(cgi_php_load_env_var),
            std::mem::transmute(array_ptr),
        );
    }
    }
}

/// cgi_php_load_env_var (cgi_main.c:655-664): register one
/// FastCGI param into $_ENV/$_SERVER through the input filter
/// (PARSE_ENV=4 when the target is $_ENV, else PARSE_SERVER=5; main/php_variables.h).
fn cgi_php_load_env_var(
    var: *const c_char,
    var_len: u32,
    val: *mut c_char,
    _val_len: u32,
    arg: *mut c_void,
) {
    unsafe {
    let array_ptr = arg as *mut crate::main_variables::zval;
    let pg = crate::main_main::core_globals.as_ptr();
    let env_zval = (&raw mut (*pg).http_globals
        as *mut crate::main_main::zval)
        .add(crate::main_variables::TRACK_VARS_ENV as usize);
    let filter_arg = if (*array_ptr).value.arr
        == (*env_zval).value.arr
            as *mut crate::main_variables::zend_array
    {
        4
    } else {
        5
    };
    let module = sapi_module.as_ptr();
    let mut val_ptr = val;
    let mut new_val_len: usize = 0;
    let pass = match (*module).input_filter {
        Some(f) => {
            f(
                filter_arg,
                var,
                &raw mut val_ptr,
                libc::strlen(val),
                &raw mut new_val_len,
            ) != 0
        }
        None => false,
    };
    let _ = var_len;
    if pass {
        crate::main_variables::php_register_variable_safe(
            var,
            val_ptr,
            new_val_len,
            array_ptr,
        );
    }
    }
}

/// Install the CGI import override (cgi_main.c:1978-1980). The
/// harness calls this in CGI mode before php_hash_environment.
pub fn install_import_env_override() {
    unsafe {
    if ORIG_IMPORT_ENV.is_none() {
        ORIG_IMPORT_ENV = php_zend_helpers::transmute_const(crate::main_variables::php_import_environment_variables.get());
    }
    crate::main_variables::php_import_environment_variables.set(Some(cgi_import_environment_variables));
    }
}

/// sapi_cgi_register_variables (cgi_main.c:649-753): import the
/// environment, then register PHP_SELF (request_uri + PATH_INFO
/// under fix_pathinfo, request_uri alone otherwise).
pub fn sapi_cgi_register_variables(
    track_vars_array: *mut crate::ext_opcache_zend_accelerator::zval,
) {
    unsafe {
    if let Some(import_env) =
        crate::main_variables::php_import_environment_variables.get()
    {
        import_env(std::mem::transmute(track_vars_array));
    }
    let sg = sapi_globals.as_ptr();
    let module = sapi_module.as_ptr();
    let php_self: Vec<u8> = if (*CGI_GLOBALS.as_ptr()).fix_pathinfo {
        let script_name = (*sg).request_info.request_uri;
        // cgi_main.c:706-712: PATH_INFO from the FastCGI params
        // under FastCGI, the environment otherwise.
        let path_info = if is_fastcgi() {
            let request = (*sg).server_context
                as *mut crate::main_fastcgi::fcgi_request;
            crate::main_fastcgi::fcgi_getenv(
                request,
                b"PATH_INFO\0".as_ptr() as *const c_char,
                9,
            )
        } else {
            libc::getenv(b"PATH_INFO\0".as_ptr() as *const c_char)
        };
        if crate::zend_type_core::ptr_is_present(path_info.is_null()) {
            let pi = std::ffi::CStr::from_ptr(path_info).to_bytes();
            if crate::zend_type_core::ptr_is_present(script_name.is_null()) {
                let sn =
                    std::ffi::CStr::from_ptr(script_name).to_bytes();
                let mut v = sn.to_vec();
                v.extend_from_slice(pi);
                v
            } else {
                pi.to_vec()
            }
        } else if crate::zend_type_core::ptr_is_present(script_name.is_null()) {
            std::ffi::CStr::from_ptr(script_name).to_bytes().to_vec()
        } else {
            Vec::new()
        }
    } else {
        let uri = (*sg).request_info.request_uri;
        if crate::zend_type_core::ptr_is_absent(uri.is_null()) {
            Vec::new()
        } else {
            std::ffi::CStr::from_ptr(uri).to_bytes().to_vec()
        }
    };
    // input_filter(PARSE_SERVER=5, "PHP_SELF", ...) then
    // php_register_variable_safe.
    let mut value = CString::new(php_self.clone())
        .unwrap_or_else(|_| CString::new("").unwrap());
    let mut value_ptr = value.as_ptr() as *mut c_char;
    let mut len = php_self.len();
    let pass = match (*module).input_filter {
        Some(f) => {
            f(
                5,
                b"PHP_SELF\0".as_ptr() as *const c_char,
                &raw mut value_ptr,
                len,
                &raw mut len,
            ) != 0
        }
        None => false,
    };
    if pass {
        crate::main_variables::php_register_variable_safe(
            b"PHP_SELF\0".as_ptr() as *const c_char,
            value_ptr,
            len,
            std::mem::transmute(track_vars_array),
        );
    }
    }
}

/// php_cgi_ini_activate_user_config (cgi_main.c:782-863): the
/// .user.ini scan from DOCUMENT_ROOT down to the script dir,
/// cached per directory with user_ini_cache_ttl expiry.
fn php_cgi_ini_activate_user_config(
    path: &[u8],
    doc_root: &[u8],
) {
    unsafe {
    let request_time =
        crate::zend_alloc_shim::sapi_get_request_time() as libc::time_t;
    // Find or create the cache entry keyed by path.
    let cache = &raw mut (*CGI_GLOBALS.as_ptr()).user_config_cache;
    let mut entry = crate::zend_hash::zend_hash_str_find_ptr(
        std::mem::transmute(cache),
        path.as_ptr() as *const c_char,
        path.len(),
    ) as *mut UserConfigCacheEntry;
    if crate::zend_type_core::ptr_is_absent(entry.is_null()) {
        let new_entry = libc::malloc(
            std::mem::size_of::<UserConfigCacheEntry>(),
        ) as *mut UserConfigCacheEntry;
        (*new_entry).expires = 0;
        (*new_entry).user_config = libc::malloc(
            std::mem::size_of::<crate::zend_hash::HashTable>(),
        ) as *mut crate::zend_hash::HashTable;
        crate::zend_hash::_zend_hash_init(
            (*new_entry).user_config,
            8,
            Some(std::mem::transmute::<
                unsafe fn(*mut crate::main_php_ini::zval),
                unsafe fn(*mut crate::zend_hash::zval),
            >(crate::main_php_ini::config_zval_dtor)),
            true,
        );
        // zend_hash_str_update_ptr (Zend/zend_hash.h inline).
        let mut tmp: crate::zend_hash::zval =
            std::mem::zeroed();
        tmp.value.ptr = new_entry as *mut c_void;
        tmp.u1.type_info = 13; // IS_PTR (Zend/zend_types.h)
        let zv = crate::zend_hash::zend_hash_str_update(
            std::mem::transmute(cache),
            path.as_ptr() as *const c_char,
            path.len(),
            &raw mut tmp,
        );
        entry = (*zv).value.ptr as *mut UserConfigCacheEntry;
    }
    if request_time > (*entry).expires {
        crate::zend_hash::zend_hash_clean(std::mem::transmute(
            (*entry).user_config,
        ));
        // realpath when the path is not absolute.
        let mut path_buf: Vec<u8> = path.to_vec();
        if !(path_buf.first() == Some(&b'/')) {
            let cpath = CString::new(path_buf.clone()).unwrap();
            let real = libc::realpath(cpath.as_ptr(), std::ptr::null_mut());
            if crate::zend_type_core::ptr_is_absent(real.is_null()) {
                return;
            }
            path_buf =
                std::ffi::CStr::from_ptr(real).to_bytes().to_vec();
            libc::free(real as *mut c_void);
        }
        let path_len = path_buf.len();
        let doc_root_len = doc_root.len();
        let (s1, s2, s_len): (&[u8], &[u8], usize) =
            if path_len > doc_root_len {
                (doc_root, &path_buf, doc_root_len)
            } else {
                (&path_buf, doc_root, path_len)
            };
        if s1[..s_len] == s2[..s_len] {
            // Scan each directory from doc_root down to path.
            let mut work = path_buf.clone();
            work.push(0);
            let mut idx = doc_root_len;
            loop {
                // strchr(ptr, '/') from idx
                let rest = &work[idx..path_len];
                let Some(rel) = rest.iter().position(|&b| b == b'/')
                else {
                    break;
                };
                let slash = idx + rel;
                work[slash] = 0;
                crate::main_php_ini::php_parse_user_ini_file(
                    work.as_ptr() as *mut c_char,
                    (*crate::main_main::core_globals.as_ptr()).user_ini_filename,
                    std::mem::transmute((*entry).user_config),
                );
                work[slash] = b'/';
                idx = slash + 1;
            }
        } else {
            let mut work = path_buf.clone();
            work.push(0);
            crate::main_php_ini::php_parse_user_ini_file(
                work.as_mut_ptr() as *mut c_char,
                (*crate::main_main::core_globals.as_ptr()).user_ini_filename,
                std::mem::transmute((*entry).user_config),
            );
        }
        (*entry).expires = request_time
            + (*crate::main_main::core_globals.as_ptr()).user_ini_cache_ttl
                as libc::time_t;
    }
    // PHP_INI_PERDIR=2, PHP_INI_STAGE_HTACCESS=4
    crate::main_php_ini::php_ini_activate_config(
        std::mem::transmute((*entry).user_config),
        2,
        4,
    );
    }
}

/// sapi_cgi_activate (cgi_main.c:865-940): per-host config,
/// per-dir config and .user.ini activation. FAILURE (-1) when
/// path_translated is NULL (sapi_activate ignores the result).
pub fn sapi_cgi_activate() -> c_int {
    unsafe {
    let sg = sapi_globals.as_ptr();
    if crate::zend_type_core::ptr_is_absent((*sg).request_info.path_translated.is_null()) {
        return -1;
    }
    if crate::main_php_ini::php_ini_has_per_host_config() {
        // cgi_main.c:873-879.
        let server_name = if is_fastcgi() {
            let request = (*sg).server_context
                as *mut crate::main_fastcgi::fcgi_request;
            crate::main_fastcgi::fcgi_getenv(
                request,
                b"SERVER_NAME\0".as_ptr() as *const c_char,
                11,
            )
        } else {
            libc::getenv(b"SERVER_NAME\0".as_ptr() as *const c_char)
        };
        if crate::zend_type_core::ptr_is_present(server_name.is_null()) {
            let mut name =
                std::ffi::CStr::from_ptr(server_name).to_bytes().to_vec();
            name.make_ascii_lowercase();
            crate::main_php_ini::php_ini_activate_per_host_config(
                name.as_ptr() as *const c_char,
                name.len(),
            );
        }
    }
    let pg = crate::main_main::core_globals.as_ptr();
    if crate::main_php_ini::php_ini_has_per_dir_config()
        || (crate::zend_type_core::ptr_is_present((*pg).user_ini_filename.is_null())
            && *(*pg).user_ini_filename != 0)
    {
        // Prepare search path: dirname(path_translated) + '/'.
        let pt = std::ffi::CStr::from_ptr(
            (*sg).request_info.path_translated,
        )
        .to_bytes()
        .to_vec();
        let mut path = pt.clone();
        path.push(0);
        let mut path_len = crate::zend_compile::zend_dirname(
            path.as_mut_ptr() as *mut c_char,
            pt.len(),
        );
        if pt.last() != Some(&b'/') {
            path[path_len] = b'/';
            path_len += 1;
        }
        path.truncate(path_len);
        let mut path_c = path.clone();
        path_c.push(0);
        crate::main_php_ini::php_ini_activate_per_dir_config(
            path_c.as_mut_ptr() as *mut c_char,
            path_len,
        );
        if crate::zend_type_core::ptr_is_present((*pg).user_ini_filename.is_null())
            && *(*pg).user_ini_filename != 0
        {
            // cgi_main.c:918-924.
            let doc_root = if is_fastcgi() {
                let request = (*sg).server_context
                    as *mut crate::main_fastcgi::fcgi_request;
                crate::main_fastcgi::fcgi_getenv(
                    request,
                    b"DOCUMENT_ROOT\0".as_ptr() as *const c_char,
                    13,
                )
            } else {
                libc::getenv(
                    b"DOCUMENT_ROOT\0".as_ptr() as *const c_char,
                )
            };
            if crate::zend_type_core::ptr_is_present(doc_root.is_null()) {
                let mut dr =
                    std::ffi::CStr::from_ptr(doc_root).to_bytes().to_vec();
                if dr.last() == Some(&b'/') {
                    dr.pop();
                }
                php_cgi_ini_activate_user_config(&path, &dr);
            }
        }
    }
    0
    }
}

/// sapi_cgi_deactivate (cgi_main.c:950-968): flush only when
/// the SAPI was started (the first call, from module init, has
/// no request set up and FastCGI flush would fail). Under
/// FastCGI the serving child finishes the request
/// (fcgi_finish_request: END_REQUEST record + close unless
/// keep-alive); plain CGI fflushes stdout. The driver calls
/// this at request end through sapi_deactivate_module, like
/// C's php_request_shutdown.
pub fn sapi_cgi_deactivate() -> c_int {
    unsafe {
    let sg = sapi_globals.as_ptr();
    if (*sg).sapi_started {
        if is_fastcgi() {
            if !FCGI_PARENT.get()
                && crate::main_fastcgi::fcgi_finish_request(
                    (*sg).server_context
                        as *mut crate::main_fastcgi::fcgi_request,
                    0,
                ) == 0
            {
                crate::main_main::php_handle_aborted_connection();
            }
        } else {
            sapi_cgi_flush((*sg).server_context);
        }
    }
    0
    }
}

/// is_valid_path (cgi_main.c:1120-1148): refuse ".." components.
fn is_valid_path(path: *const c_char) -> bool {
    if crate::zend_type_core::ptr_is_absent(path.is_null()) {
        return false;
    }
    let p = unsafe { std::ffi::CStr::from_ptr(path) }.to_bytes();
    let is_slash = |b: u8| b == b'/';
    if p.len() >= 2
        && p[0] == b'.'
        && p[1] == b'.'
        && (p.len() == 2 || is_slash(p[2]))
    {
        return false;
    }
    let mut i = 0;
    while i < p.len() {
        if is_slash(p[i]) {
            i += 1;
            if i < p.len() && p[i] == b'.' {
                i += 1;
                if i < p.len() && p[i] == b'.' {
                    i += 1;
                    if i >= p.len() || is_slash(p[i]) {
                        return false;
                    }
                }
            }
        }
        i += 1;
    }
    true
}

/// CGI_GETENV (cgi_main.c:1083-1086): the FastCGI params when
/// the request carries an env, the process environment
/// otherwise. `name` is NUL-terminated.
fn getenv_c(
    request: *mut crate::main_fastcgi::fcgi_request,
    has_env: bool,
    name: &[u8],
) -> *mut c_char {
    unsafe {
    if has_env {
        crate::main_fastcgi::fcgi_getenv(
            request,
            name.as_ptr() as *const c_char,
            (name.len() - 1) as c_int,
        )
    } else {
        libc::getenv(name.as_ptr() as *const c_char)
    }
    }
}

/// CGI_PUTENV (cgi_main.c:1088-1091).
fn putenv_c(
    request: *mut crate::main_fastcgi::fcgi_request,
    has_env: bool,
    name: &[u8],
    value: Option<*const c_char>,
) -> *mut c_char {
    unsafe {
    // CGI_PUTENV(name, NULL) unsets (cgi_main.c _sapi_cgi_putenv
    // with a NULL value); callers pass env pointers that may be
    // NULL (e.g. SCRIPT_NAME unset in 009.phpt).
    let value = value.filter(|v| crate::zend_type_core::ptr_is_present(v.is_null()));
    if has_env {
        crate::main_fastcgi::fcgi_putenv(
            request,
            name.as_ptr() as *mut c_char,
            (name.len() - 1) as c_int,
            value.unwrap_or(std::ptr::null()) as *mut c_char,
        )
    } else {
        sapi_cgi_putenv(name.as_ptr() as *const c_char, value)
    }
    }
}

/// init_request_info (cgi_main.c:1159-1451): derive
/// path_translated / request_uri / method / query / content
/// from the CGI environment (or the FastCGI params when
/// `request` carries an env), with the fix_pathinfo PATH_INFO
/// extraction. Runs after module startup (the ini values it
/// reads are registered) and before request startup. Plain
/// CGI passes a NULL request (fcgi_has_env(NULL) is 0).
pub fn init_request_info(
    request: *mut crate::main_fastcgi::fcgi_request,
) {
    unsafe {
    let sg = sapi_globals.as_ptr();
    let has_env =
        crate::main_fastcgi::fcgi_has_env(request) != 0;
    let env_script_filename =
        getenv_c(request, has_env, b"SCRIPT_FILENAME\0");
    let mut env_path_translated =
        getenv_c(request, has_env, b"PATH_TRANSLATED\0");
    let mut script_path_translated = env_script_filename;
    if crate::zend_type_core::ptr_is_absent(script_path_translated.is_null()) && crate::zend_type_core::ptr_is_present(env_path_translated.is_null()) {
        script_path_translated = env_path_translated;
    }

    (*sg).request_info.path_translated = std::ptr::null_mut();
    (*sg).request_info.request_method = std::ptr::null();
    (*sg).request_info.proto_num = 1000;
    (*sg).request_info.query_string = std::ptr::null_mut();
    (*sg).request_info.request_uri = std::ptr::null_mut();
    (*sg).request_info.content_type = std::ptr::null();
    (*sg).request_info.content_length = 0;
    (*sg).sapi_headers.http_response_code = 200;

    if crate::zend_type_core::ptr_is_absent(script_path_translated.is_null()) {
        return;
    }
    let content_length = getenv_c(request, has_env, b"CONTENT_LENGTH\0");
    let content_type = getenv_c(request, has_env, b"CONTENT_TYPE\0");
    let mut env_path_info = getenv_c(request, has_env, b"PATH_INFO\0");
    let mut env_script_name = getenv_c(request, has_env, b"SCRIPT_NAME\0");

    if (*CGI_GLOBALS.as_ptr()).fix_pathinfo {
        let env_redirect_url = getenv_c(request, has_env, b"REDIRECT_URL\0");
        let mut env_document_root = getenv_c(request, has_env, b"DOCUMENT_ROOT\0");
        let orig_path_translated = env_path_translated;
        let orig_path_info = env_path_info;
        let orig_script_name = env_script_name;
        let orig_script_filename = env_script_filename;

        if crate::zend_type_core::ptr_is_absent(env_document_root.is_null())
            && crate::zend_type_core::ptr_is_present((*crate::main_main::core_globals.as_ptr()).doc_root.is_null())
        {
            env_document_root = putenv_c(request, has_env, b"DOCUMENT_ROOT\0",
                Some((*crate::main_main::core_globals.as_ptr()).doc_root),
            );
        }

        if crate::zend_type_core::ptr_is_present(env_path_translated.is_null())
            && crate::zend_type_core::ptr_is_present(env_redirect_url.is_null())
            && env_path_translated != script_path_translated
            && libc::strcmp(env_path_translated, script_path_translated)
                != 0
        {
            script_path_translated = env_path_translated;
            env_script_name = env_redirect_url;
        }

        let spt_len = libc::strlen(script_path_translated);
        let real_path = if crate::zend_type_core::value_is_positive(spt_len) {
            libc::realpath(script_path_translated, std::ptr::null_mut())
        } else {
            std::ptr::null_mut()
        };
        let needs_fix = crate::zend_type_core::value_is_positive(spt_len)
            && (*script_path_translated.add(spt_len - 1) == b'/' as c_char
                || crate::zend_type_core::ptr_is_absent(real_path.is_null()));
        if needs_fix {
            // Stat back through the '/'s for the base script.
            let mut pt = std::ffi::CStr::from_ptr(script_path_translated)
                .to_bytes()
                .to_vec();
            let len = pt.len();
            let mut found = false;
            loop {
                let Some(slash) =
                    pt.iter().rposition(|&b| b == b'/' || b == b'\\')
                else {
                    break;
                };
                pt.truncate(slash);
                let pt_c = CString::new(pt.clone()).unwrap();
                let mut st: libc::stat = std::mem::zeroed();
                if libc::stat(pt_c.as_ptr(), &raw mut st) == 0
                    && (st.st_mode & libc::S_IFMT) == libc::S_IFREG
                {
                    found = true;
                    let slen = len - pt.len();
                    let pilen = if crate::zend_type_core::ptr_is_absent(env_path_info.is_null()) {
                        0
                    } else {
                        libc::strlen(env_path_info)
                    };
                    let path_info = if crate::zend_type_core::ptr_is_present(env_path_info.is_null())
                        && pilen > slen
                    {
                        env_path_info.add(pilen - slen)
                    } else {
                        std::ptr::null_mut()
                    };
                    if crate::zend_type_core::ptr_is_present(path_info.is_null()) && orig_path_info != path_info {
                        if crate::zend_type_core::ptr_is_present(orig_path_info.is_null()) {
                            putenv_c(request, has_env, b"ORIG_PATH_INFO\0",
                                Some(orig_path_info),
                            );
                            let old = *path_info;
                            *path_info = 0;
                            if crate::zend_type_core::ptr_is_absent(orig_script_name.is_null())
                                || libc::strcmp(
                                    orig_script_name,
                                    env_path_info,
                                ) != 0
                            {
                                if crate::zend_type_core::ptr_is_present(orig_script_name.is_null()) {
                                    putenv_c(request, has_env, b"ORIG_SCRIPT_NAME\0",
                                        Some(orig_script_name),
                                    );
                                }
                                (*sg).request_info.request_uri =
                                    putenv_c(request, has_env, b"SCRIPT_NAME\0",
                                        Some(env_path_info),
                                    );
                            } else {
                                (*sg).request_info.request_uri =
                                    orig_script_name;
                            }
                            *path_info = old;
                        }
                        env_path_info =
                            putenv_c(request, has_env, b"PATH_INFO\0", Some(path_info));
                    }
                    if crate::zend_type_core::ptr_is_absent(orig_script_filename.is_null())
                        || libc::strcmp(orig_script_filename, pt_c.as_ptr())
                            != 0
                    {
                        if crate::zend_type_core::ptr_is_present(orig_script_filename.is_null()) {
                            putenv_c(request, has_env, b"ORIG_SCRIPT_FILENAME\0",
                                Some(orig_script_filename),
                            );
                        }
                        script_path_translated = putenv_c(request, has_env, b"SCRIPT_FILENAME\0",
                            Some(pt_c.as_ptr()),
                        );
                    }
                    // Figure out docroot / PATH_TRANSLATED.
                    if crate::zend_type_core::ptr_is_present(env_document_root.is_null()) {
                        let mut l = libc::strlen(env_document_root);
                        if crate::zend_type_core::value_is_positive(l)
                            && *env_document_root.add(l - 1)
                                == b'/' as c_char
                        {
                            l -= 1;
                        }
                        let mut path_translated =
                            std::slice::from_raw_parts(
                                env_document_root as *const u8,
                                l,
                            )
                            .to_vec();
                        if crate::zend_type_core::ptr_is_present(env_path_info.is_null()) {
                            path_translated.extend_from_slice(
                                std::ffi::CStr::from_ptr(env_path_info)
                                    .to_bytes(),
                            );
                        }
                        if crate::zend_type_core::ptr_is_present(orig_path_translated.is_null()) {
                            putenv_c(request, has_env, b"ORIG_PATH_TRANSLATED\0",
                                Some(orig_path_translated),
                            );
                        }
                        let pt_new =
                            CString::new(path_translated).unwrap();
                        env_path_translated = putenv_c(request, has_env, b"PATH_TRANSLATED\0",
                            Some(pt_new.as_ptr()),
                        );
                    } else if crate::zend_type_core::ptr_is_present(env_script_name.is_null())
                        && !libc::strstr(pt_c.as_ptr(), env_script_name)
                            .is_null()
                    {
                        let ptlen =
                            pt.len() - libc::strlen(env_script_name);
                        let mut path_translated = pt[..ptlen].to_vec();
                        if crate::zend_type_core::ptr_is_present(env_path_info.is_null()) {
                            path_translated.extend_from_slice(
                                std::ffi::CStr::from_ptr(env_path_info)
                                    .to_bytes(),
                            );
                        }
                        if crate::zend_type_core::ptr_is_present(orig_path_translated.is_null()) {
                            putenv_c(request, has_env, b"ORIG_PATH_TRANSLATED\0",
                                Some(orig_path_translated),
                            );
                        }
                        let pt_new =
                            CString::new(path_translated).unwrap();
                        env_path_translated = putenv_c(request, has_env, b"PATH_TRANSLATED\0",
                            Some(pt_new.as_ptr()),
                        );
                    }
                    break;
                }
            }
            if !found {
                if crate::zend_type_core::ptr_is_present(orig_script_filename.is_null()) {
                    putenv_c(request, has_env, b"ORIG_SCRIPT_FILENAME\0",
                        Some(orig_script_filename),
                    );
                }
                script_path_translated =
                    putenv_c(request, has_env, b"SCRIPT_FILENAME\0", None);
                (*sg).sapi_headers.http_response_code = 404;
            }
            if crate::zend_type_core::ptr_is_absent((*sg).request_info.request_uri.is_null()) {
                if crate::zend_type_core::ptr_is_absent(orig_script_name.is_null())
                    || libc::strcmp(orig_script_name, env_script_name) != 0
                {
                    if crate::zend_type_core::ptr_is_present(orig_script_name.is_null()) {
                        putenv_c(request, has_env, b"ORIG_SCRIPT_NAME\0",
                            Some(orig_script_name),
                        );
                    }
                    (*sg).request_info.request_uri =
                        putenv_c(request, has_env, b"SCRIPT_NAME\0", Some(env_script_name));
                } else {
                    (*sg).request_info.request_uri = orig_script_name;
                }
            }
        } else {
            if crate::zend_type_core::ptr_is_absent(orig_script_filename.is_null())
                || (script_path_translated != orig_script_filename
                    && libc::strcmp(
                        script_path_translated,
                        orig_script_filename,
                    ) != 0)
            {
                if crate::zend_type_core::ptr_is_present(orig_script_filename.is_null()) {
                    putenv_c(request, has_env, b"ORIG_SCRIPT_FILENAME\0",
                        Some(orig_script_filename),
                    );
                }
                script_path_translated = putenv_c(request, has_env, b"SCRIPT_FILENAME\0",
                    Some(script_path_translated),
                );
            }
            if crate::zend_type_core::ptr_is_present(env_redirect_url.is_null()) {
                if crate::zend_type_core::ptr_is_present(orig_path_info.is_null()) {
                    putenv_c(request, has_env, b"ORIG_PATH_INFO\0", Some(orig_path_info));
                    putenv_c(request, has_env, b"PATH_INFO\0", None);
                }
                if crate::zend_type_core::ptr_is_present(orig_path_translated.is_null()) {
                    putenv_c(request, has_env, b"ORIG_PATH_TRANSLATED\0",
                        Some(orig_path_translated),
                    );
                    putenv_c(request, has_env, b"PATH_TRANSLATED\0", None);
                }
            }
            if env_script_name != orig_script_name {
                if crate::zend_type_core::ptr_is_present(orig_script_name.is_null()) {
                    putenv_c(request, has_env, b"ORIG_SCRIPT_NAME\0",
                        Some(orig_script_name),
                    );
                }
                (*sg).request_info.request_uri =
                    putenv_c(request, has_env, b"SCRIPT_NAME\0", Some(env_script_name));
            } else {
                (*sg).request_info.request_uri = env_script_name;
            }
            if crate::zend_type_core::ptr_is_present(real_path.is_null()) {
                libc::free(real_path as *mut c_void);
            }
        }
    } else {
        // Pre-4.3 behaviour.
        if crate::zend_type_core::ptr_is_present(env_path_info.is_null()) {
            (*sg).request_info.request_uri = env_path_info;
        } else {
            (*sg).request_info.request_uri = env_script_name;
        }
        if !(*CGI_GLOBALS.as_ptr()).discard_path && crate::zend_type_core::ptr_is_present(env_path_translated.is_null()) {
            script_path_translated = env_path_translated;
        }
    }

    if is_valid_path(script_path_translated) {
        // estrdup: the harness leaks per request like elsewhere.
        let dup = CString::new(
            std::ffi::CStr::from_ptr(script_path_translated).to_bytes(),
        )
        .unwrap()
        .into_raw();
        (*sg).request_info.path_translated = dup;
    }

    (*sg).request_info.request_method = getenv_c(request, has_env, b"REQUEST_METHOD\0");
    (*sg).request_info.query_string = getenv_c(request, has_env, b"QUERY_STRING\0");
    (*sg).request_info.content_type = if crate::zend_type_core::ptr_is_absent(content_type.is_null()) {
        b"\0".as_ptr() as *const c_char
    } else {
        content_type
    };
    (*sg).request_info.content_length = if crate::zend_type_core::ptr_is_absent(content_length.is_null()) {
        0
    } else {
        libc::atol(content_length)
    };

    let auth = getenv_c(request, has_env, b"HTTP_AUTHORIZATION\0");
    crate::main_main::php_handle_auth_data(auth);
    }
}

/// PHP_FUNCTION(apache_child_terminate) (cgi_main.c:1564-1573):
/// under FastCGI, fcgi_terminate() makes the accept loop exit
/// after this request; plain CGI returns void.
pub fn zif_apache_child_terminate(
    execute_data: *mut crate::zend_execute::zend_execute_data,
    return_value: *mut crate::zend::zval,
) {
    unsafe {
    if crate::zend_API::zend_parse_parameters(
        (*execute_data).This.u2.num_args as u32,
        b"\0".as_ptr() as *const c_char,
    ) == crate::zend::FAILURE
    {
        (*return_value).u1.type_info = crate::zend::IS_NULL as u32;
        return;
    }
    if is_fastcgi() {
        crate::main_fastcgi::fcgi_terminate();
    }
    }
}

/// PHP_FUNCTION(apache_request_headers) (cgi_main.c:1576-1657):
/// under FastCGI, fcgi_loadenv with sapi_add_request_header
/// (main/SAPI.c); plain CGI scans environ for HTTP_* (name
/// munged: '_' -> '-', first char and char after '-' kept,
/// rest lowercased) plus CONTENT_TYPE/CONTENT_LENGTH.
pub fn zif_apache_request_headers_cgi(
    execute_data: *mut crate::zend_execute::zend_execute_data,
    return_value: *mut crate::zend::zval,
) {
    unsafe {
    if crate::zend_API::zend_parse_parameters(
        (*execute_data).This.u2.num_args as u32,
        b"\0".as_ptr() as *const c_char,
    ) == crate::zend::FAILURE
    {
        (*return_value).u1.type_info = crate::zend::IS_NULL as u32;
        return;
    }
    (*return_value).value.arr =
        crate::zend_hash::_zend_new_array(0) as *mut crate::zend::zend_array;
    (*return_value).u1.type_info = crate::zend_API::IS_ARRAY_EX as u32;
    if is_fastcgi() {
        let sg = sapi_globals.as_ptr();
        let request = (*sg).server_context
            as *mut crate::main_fastcgi::fcgi_request;
        crate::main_fastcgi::fcgi_loadenv(
            request,
            Some(std::mem::transmute::<
                unsafe fn(
                    *const c_char,
                    u32,
                    *mut c_char,
                    u32,
                    *mut c_void,
                ),
                unsafe fn(
                    *const c_char,
                    u32,
                    *mut c_char,
                    u32,
                    *mut c_void,
                ),
            >(crate::main_sapi::sapi_add_request_header)),
            std::mem::transmute(return_value),
        );
        return;
    }
    extern "C" {
    }
    let mut env = environ;
    while crate::zend_type_core::ptr_is_present(env.is_null()) && crate::zend_type_core::ptr_is_present((*env).is_null()) {
        let entry = std::ffi::CStr::from_ptr(*env).to_bytes();
        env = env.add(1);
        let Some(eq) = entry.iter().position(|&b| b == b'=') else {
            continue;
        };
        let (var, val) = (&entry[..eq], &entry[eq + 1..]);
        let name: Vec<u8> = if var.len() > 5 && &var[..5] == b"HTTP_" {
            let p = &var[5..];
            let mut q: Vec<u8> = Vec::with_capacity(p.len());
            // First char keep uppercase (as-is).
            q.push(p[0]);
            let mut i = 1;
            while i < p.len() {
                if p[i] == b'_' {
                    q.push(b'-');
                    i += 1;
                    if i < p.len() {
                        q.push(p[i]);
                        i += 1;
                    }
                } else if p[i].is_ascii_uppercase() {
                    q.push(p[i] - b'A' + b'a');
                    i += 1;
                } else {
                    q.push(p[i]);
                    i += 1;
                }
            }
            q
        } else if var == b"CONTENT_TYPE" {
            b"Content-Type".to_vec()
        } else if var == b"CONTENT_LENGTH" {
            b"Content-Length".to_vec()
        } else {
            continue;
        };
        crate::zend_API::add_assoc_stringl_ex(
            std::mem::transmute::<
                *mut crate::zend::zval,
                *mut crate::zend_API::zval,
            >(return_value),
            name.as_ptr() as *const c_char,
            name.len(),
            val.as_ptr() as *const c_char,
            val.len(),
        );
    }
    }
}
