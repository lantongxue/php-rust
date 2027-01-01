#![forbid(unsafe_code)]

//! Safe kernels for ext/standard url.c encode/decode. The unsafe
//! adapters in ext_standard_url.rs own zend_string allocation and
//! the locale ctype table lookup, and hand plain slices in here.

const HEXCHARS: &[u8; 16] = b"0123456789ABCDEF";

/// php_url_encode_impl write core: percent-encode `src` into `out`
/// (adapter sized it 3*len) and return the written length. `raw`
/// selects rawurlencode rules (`~` unescaped, space percent-encoded)
/// over urlencode rules (space becomes `+`, `~` encoded).
pub fn url_encode(src: &[u8], raw: bool, out: &mut [u8]) -> usize {
    let mut pos = 0usize;
    for &c in src {
        if !raw && c == b' ' {
            out[pos] = b'+';
            pos += 1;
        } else if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.') || (raw && c == b'~')
        {
            out[pos] = c;
            pos += 1;
        } else {
            out[pos] = b'%';
            out[pos + 1] = HEXCHARS[(c >> 4) as usize];
            out[pos + 2] = HEXCHARS[(c & 0xf) as usize];
            pos += 3;
        }
    }
    pos
}

/// php_htoi_single: hex digit value via the original branchless
/// arithmetic (valid for bytes the caller checked as xdigit).
pub fn htoi_single(x: u8) -> u32 {
    9 * ((x >> 6) as u32) + ((x & 0xf) as u32)
}

/// php_url_decode_ex core, in place: `buf` holds the source on
/// entry; decoded bytes are compacted to the front (write index
/// never passes read index, mirroring the C dest<=src invariant)
/// and the decoded length returned. `is_xdigit` is the adapter's
/// locale ctype-table predicate, kept out of the safe core so
/// locale behaviour is unchanged. `plus_as_space` selects
/// urldecode over rawurldecode. A NUL terminator is written at
/// the returned length when the buffer has room, as in C.
pub fn url_decode_in_place(
    buf: &mut [u8],
    plus_as_space: bool,
    is_xdigit: impl Fn(u8) -> bool,
) -> usize {
    let len = buf.len();
    let mut read = 0usize;
    let mut write = 0usize;
    while read < len {
        let c = buf[read];
        if plus_as_space && c == b'+' {
            buf[write] = b' ';
            read += 1;
        } else if c == b'%'
            && len - read >= 3
            && is_xdigit(buf[read + 1])
            && is_xdigit(buf[read + 2])
        {
            buf[write] = (htoi_single(buf[read + 1]) * 16 + htoi_single(buf[read + 2])) as u8;
            read += 3;
        } else {
            buf[write] = c;
            read += 1;
        }
        write += 1;
    }
    if write < len {
        buf[write] = 0;
    }
    write
}


/// php_replace_controlchars core: control bytes (adapter's locale
/// ctype predicate) become '_', in place.
pub fn replace_controlchars(buf: &mut [u8], is_cntrl: impl Fn(u8) -> bool) {
    for b in buf.iter_mut() {
        if is_cntrl(*b) {
            *b = b'_';
        }
    }
}

/// One php_url component as a byte range into the parsed input.
/// `Empty` is the C zend_empty_string.get() case (trailing '?' or '#'
/// with nothing after it), distinct from an absent component.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UrlPart {
    Absent,
    Empty,
    Range(usize, usize),
}

/// php_url components as ranges; the adapter materialises each
/// range into a zend_string (and runs replace_controlchars on it,
/// as C does) only for a successful parse.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UrlParts {
    pub scheme: Option<(usize, usize)>,
    pub user: Option<(usize, usize)>,
    pub pass: Option<(usize, usize)>,
    pub host: Option<(usize, usize)>,
    pub port: u16,
    pub path: Option<(usize, usize)>,
    pub query: UrlPart,
    pub fragment: UrlPart,
}

fn binary_strcspn(src: &[u8], s: usize, chars: &[u8]) -> usize {
    let mut e = src.len();
    for &c in chars {
        if let Some(i) = src[s..].iter().position(|&b| b == c) {
            e = e.min(s + i);
        }
    }
    e
}

/// strtoll(port_buf, &end, 10) as used for the host port: locale
/// whitespace skipped (adapter predicate), optional sign, ASCII
/// digits; None when no digit was consumed (end == buf in C).
/// Input is at most 5 bytes here, so no overflow is possible.
fn strtoll_port(src: &[u8], is_space: &impl Fn(u8) -> bool) -> Option<i64> {
    let mut i = 0;
    while i < src.len() && is_space(src[i]) {
        i += 1;
    }
    let neg = i < src.len() && src[i] == b'-';
    if i < src.len() && (src[i] == b'-' || src[i] == b'+') {
        i += 1;
    }
    let digits = i;
    let mut val: i64 = 0;
    while i < src.len() && src[i].is_ascii_digit() {
        val = val * 10 + (src[i] - b'0') as i64;
        i += 1;
    }
    if i == digits {
        None
    } else if neg {
        Some(-val)
    } else {
        Some(val)
    }
}

/// php_url_parse_ex2 state machine over byte indices, branch for
/// branch. Returns the components (None where C frees and returns
/// NULL) plus has_port, which C may already have set to true on a
/// later failure path. Locale ctype predicates come from the
/// adapter so non-C-locale behaviour is unchanged; the "file"
/// scheme check is ASCII case-insensitive exactly like
/// zend_binary_strcasecmp's tolower map (scheme bytes reaching it
/// were already validated as alpha/digit/'+'/'.'/'-').
pub fn parse_url(
    src: &[u8],
    is_alpha: impl Fn(u8) -> bool,
    is_digit: impl Fn(u8) -> bool,
    is_space: impl Fn(u8) -> bool,
) -> (Option<UrlParts>, bool) {
    #[derive(Clone, Copy, PartialEq)]
    enum Stage {
        PortCheck(usize),
        Host,
        Path,
    }
    let ue = src.len();
    let mut parts = UrlParts {
        scheme: None,
        user: None,
        pass: None,
        host: None,
        port: 0,
        path: None,
        query: UrlPart::Absent,
        fragment: UrlPart::Absent,
    };
    let mut has_port = false;
    let mut s = 0usize;
    let starts_slashes = |s: usize| s + 1 < ue && src[s] == b'/' && src[s + 1] == b'/';
    let stage;
    let e = src.iter().position(|&b| b == b':');
    match e {
        Some(e) if e != s => {
            let mut bad = false;
            let mut st = None;
            for p in s..e {
                let c = src[p];
                if !is_alpha(c) && !is_digit(c) && c != b'+' && c != b'.' && c != b'-' {
                    bad = true;
                    if e + 1 < ue && e < binary_strcspn(src, s, b"?#") {
                        st = Some(Stage::PortCheck(e));
                    } else if !starts_slashes(s) {
                        st = Some(Stage::Path);
                    } else {
                        s += 2;
                        st = Some(Stage::Host);
                    }
                    break;
                }
            }
            if bad {
                stage = st.unwrap();
            } else if e + 1 == ue {
                parts.scheme = Some((s, e));
                return (Some(parts), has_port);
            } else if src[e + 1] != b'/' {
                let mut p = e + 1;
                while p < ue && is_digit(src[p]) {
                    p += 1;
                }
                if (p == ue || src[p] == b'/') && p - e < 7 {
                    stage = Stage::PortCheck(e);
                } else {
                    parts.scheme = Some((s, e));
                    s = e + 1;
                    stage = Stage::Path;
                }
            } else {
                parts.scheme = Some((s, e));
                if e + 2 < ue && src[e + 2] == b'/' {
                    s = e + 3;
                    let (sa, sb) = parts.scheme.unwrap();
                    if sb - sa == 4 && src[sa..sb].eq_ignore_ascii_case(b"file") {
                        if e + 3 < ue && src[e + 3] == b'/' {
                            if e + 5 < ue && src[e + 5] == b':' {
                                s = e + 4;
                            }
                            stage = Stage::Path;
                        } else {
                            stage = Stage::Host;
                        }
                    } else {
                        stage = Stage::Host;
                    }
                } else {
                    s = e + 1;
                    stage = Stage::Path;
                }
            }
        }
        Some(e) => stage = Stage::PortCheck(e),
        None if starts_slashes(s) => {
            s += 2;
            stage = Stage::Host;
        }
        None => stage = Stage::Path,
    }
    let mut stage = stage;
    if let Stage::PortCheck(e) = stage {
        let p = e + 1;
        let mut pp = p;
        while pp < ue && pp - p < 6 && is_digit(src[pp]) {
            pp += 1;
        }
        if pp > p && pp - p < 6 && (pp == ue || src[pp] == b'/') {
            let port: i64 = src[p..pp]
                .iter()
                .fold(0, |v, &c| v * 10 + (c - b'0') as i64);
            if (0..=65535).contains(&port) {
                has_port = true;
                parts.port = port as u16;
                if starts_slashes(s) {
                    s += 2;
                }
            } else {
                return (None, has_port);
            }
            stage = Stage::Host;
        } else if p == pp && pp == ue {
            return (None, has_port);
        } else if starts_slashes(s) {
            s += 2;
            stage = Stage::Host;
        } else {
            stage = Stage::Path;
        }
    }
    if stage == Stage::Host {
        let e = binary_strcspn(src, s, b"/?#");
        if let Some(p) = src[s..e].iter().rposition(|&b| b == b'@').map(|i| s + i) {
            if let Some(pp) = src[s..p].iter().position(|&b| b == b':').map(|i| s + i) {
                parts.user = Some((s, pp));
                parts.pass = Some((pp + 1, p));
            } else {
                parts.user = Some((s, p));
            }
            s = p + 1;
        }
        let mut p = if s < ue && src[s] == b'[' && src[e - 1] == b']' {
            None
        } else {
            src[s..e].iter().rposition(|&b| b == b':').map(|i| s + i)
        };
        if let Some(colon) = p {
            if php_zend_type_core::value_is_zero(parts.port) {
                let pp = colon + 1;
                if e - pp > 5 {
                    return (None, has_port);
                } else if e > pp {
                    match strtoll_port(&src[pp..e], &is_space) {
                        Some(port) if (0..=65535).contains(&port) => {
                            has_port = true;
                            parts.port = port as u16;
                        }
                        _ => return (None, has_port),
                    }
                }
            }
        } else {
            p = Some(e);
        }
        let p = p.unwrap();
        if p < s + 1 {
            return (None, has_port);
        }
        parts.host = Some((s, p));
        if e == ue {
            return (Some(parts), has_port);
        }
        s = e;
    }
    let mut e = ue;
    if let Some(p) = src[s..e].iter().position(|&b| b == b'#').map(|i| s + i + 1) {
        parts.fragment = if p < e {
            UrlPart::Range(p, e)
        } else {
            UrlPart::Empty
        };
        e = p - 1;
    }
    if let Some(p) = src[s..e].iter().position(|&b| b == b'?').map(|i| s + i + 1) {
        parts.query = if p < e {
            UrlPart::Range(p, e)
        } else {
            UrlPart::Empty
        };
        e = p - 1;
    }
    if s < e || s == ue {
        parts.path = Some((s, e));
    }
    (Some(parts), has_port)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc(src: &[u8], raw: bool) -> Vec<u8> {
        let mut out = vec![0u8; src.len() * 3];
        let n = url_encode(src, raw, &mut out);
        out.truncate(n);
        out
    }

    fn dec(src: &[u8]) -> Vec<u8> {
        let mut buf = src.to_vec();
        let n = url_decode_in_place(&mut buf, true, |c| c.is_ascii_hexdigit());
        buf.truncate(n);
        buf
    }

    #[test]
    fn encode_rules() {
        assert_eq!(enc(b"a b~c/d", false), b"a+b%7Ec%2Fd");
        assert_eq!(enc(b"a b~c/d", true), b"a%20b~c%2Fd");
        assert_eq!(enc(b"AZaz09-_.", false), b"AZaz09-_.");
        assert_eq!(enc(&[0, 255, b'\n'], true), b"%00%FF%0A");
        assert_eq!(enc(b"", false), b"");
    }

    #[test]
    fn decode_rules() {
        assert_eq!(dec(b"a+b%7Ec%2fd"), b"a b~c/d");
        assert_eq!(dec(b"%41%4a%4A"), b"AJJ");
        assert_eq!(dec(b"%"), b"%");
        assert_eq!(dec(b"%4"), b"%4");
        assert_eq!(dec(b"%zz%4z"), b"%zz%4z");
        assert_eq!(dec(b"100%25"), b"100%");
        assert_eq!(dec(b""), b"");
        // roundtrip all byte values both modes
        let all: Vec<u8> = (0..=255u8).collect();
        assert_eq!(dec(&enc(&all, false)), all);
        assert_eq!(dec(&enc(&all, true)), all);
    }

    #[test]
    fn parse_url_rules() {
        let parse = |u: &[u8]| {
            parse_url(
                u,
                |c| c.is_ascii_alphabetic(),
                |c| c.is_ascii_digit(),
                |c| c.is_ascii_whitespace(),
            )
        };
        let (p, hp) = parse(b"http://user:pass@host:8080/path?q=1#frag");
        let p = p.unwrap();
        assert!(hp && p.port == 8080);
        assert_eq!(p.scheme, Some((0, 4)));
        assert_eq!(p.user, Some((7, 11)));
        assert_eq!(p.pass, Some((12, 16)));
        assert_eq!(p.host, Some((17, 21)));
        assert_eq!(p.path, Some((26, 31)));
        assert_eq!(p.query, UrlPart::Range(32, 35));
        assert_eq!(p.fragment, UrlPart::Range(36, 40));
        // scheme only, empty query/fragment, file drive letter
        let (p, _) = parse(b"mailto:");
        assert_eq!(p.unwrap().scheme, Some((0, 6)));
        let (p, _) = parse(b"http://h/p?#");
        let p = p.unwrap();
        assert_eq!(p.query, UrlPart::Empty);
        assert_eq!(p.fragment, UrlPart::Empty);
        let (p, _) = parse(b"file:///c:/x");
        let p = p.unwrap();
        assert_eq!(p.path, Some((8, 12)));
        assert_eq!(p.host, None);
        // host:port strtoll quirks and failures
        let (p, hp) = parse(b"http://h:80abc/");
        assert!(hp && p.unwrap().port == 80);
        assert_eq!(parse(b"http://h:abc/").0, None);
        assert_eq!(parse(b"http://h:99999/").0, None);
        assert_eq!(parse(b"http://h:123456/").0, None);
        let (p, hp) = parse(b"http://h:/");
        assert!(!hp && p.unwrap().host == Some((7, 8)));
        // bare host:port and invalid
        let (p, hp) = parse(b"localhost:8000/x");
        let p = p.unwrap();
        assert!(hp && p.port == 8000 && p.host == Some((0, 9)));
        assert_eq!(parse(b"http://:80/"), (None, true));
        assert_eq!(parse(b":"), (None, false));
        // relative path with query
        let (p, _) = parse(b"/a/b?c#d");
        let p = p.unwrap();
        assert_eq!(p.path, Some((0, 4)));
        assert_eq!(p.query, UrlPart::Range(5, 6));
        // ipv6 host keeps brackets, no port split
        let (p, _) = parse(b"http://[::1]/x");
        assert_eq!(p.unwrap().host, Some((7, 12)));
    }
}
