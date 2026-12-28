#![forbid(unsafe_code)]
//! Pure MIME-sniff byte predicates for ext/libxml, extracted
//! on the pure-Rust line. The adapter owns the input pointers
//! and zend_string allocation; this kernel is the exact
//! upstream `mime_sniff.c` character classification (signed
//! c_char comparisons, so bytes >= 0x80 are negative and fail
//! every range, as upstream).

pub fn is_not_slash(c: i8) -> bool {
    c != b'/' as i8
}

pub fn is_not_semicolon(c: i8) -> bool {
    c != b';' as i8
}

pub fn is_not_semicolon_or_equals(c: i8) -> bool {
    c != b';' as i8 && c != b'=' as i8
}

pub fn is_not_quote_or_backslash(c: i8) -> bool {
    c != b'"' as i8 && c != b'\\' as i8
}

pub fn is_http_tab_or_space(c: i8) -> bool {
    c == 0x9 || c == 0x20
}

pub fn is_http_whitespace(c: i8) -> bool {
    c == 0xa || c == 0xd || is_http_tab_or_space(c)
}

/// Unsigned byte, as upstream: tab, or >= 0x20 except DEL;
/// high bytes pass here (unlike the signed predicates).
pub fn is_http_quoted_string_token(c: u8) -> bool {
    c == 0x9 || (c >= 0x20 && c != 0x7f)
}

pub fn is_ascii_alpha_numeric(c: i8) -> bool {
    (b'0' as i8..=b'9' as i8).contains(&c)
        || (b'a' as i8..=b'z' as i8).contains(&c)
        || (b'A' as i8..=b'Z' as i8).contains(&c)
}

pub fn is_http_token(c: i8) -> bool {
    c == 0x21
        || (0x23..=0x27).contains(&c)
        || c == 0x2a
        || c == 0x2b
        || c == 0x2d
        || c == 0x2e
        || c == 0x5e
        || c == 0x5f
        || c == 0x60
        || c == 0x7c
        || c == 0x7e
        || is_ascii_alpha_numeric(c)
}

/// Empty, or any byte not an HTTP token code point.
pub fn is_empty_or_not_solely_http_token(bytes: &[i8]) -> bool {
    bytes.is_empty() || bytes.iter().any(|&c| !is_http_token(c))
}

pub fn solely_http_quoted_string_tokens(bytes: &[u8]) -> bool {
    bytes.iter().all(|&c| is_http_quoted_string_token(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert!(is_http_whitespace(b'\t' as i8));
        assert!(is_http_whitespace(b'\n' as i8));
        assert!(is_http_whitespace(b'\r' as i8));
        assert!(is_http_whitespace(b' ' as i8));
        assert!(!is_http_whitespace(0x0b));
        assert!(!is_http_whitespace(-1));
        assert!(is_http_token(b'!' as i8));
        assert!(is_http_token(b'~' as i8));
        assert!(is_http_token(b'Z' as i8));
        assert!(!is_http_token(b'(' as i8));
        assert!(!is_http_token(b'/' as i8));
        assert!(!is_http_token(-128));
        assert!(is_http_quoted_string_token(0x80));
        assert!(!is_http_quoted_string_token(0x7f));
        assert!(is_http_quoted_string_token(b'\t'));
        assert!(is_empty_or_not_solely_http_token(&[]));
        assert!(!is_empty_or_not_solely_http_token(b"text".map(|b| b as i8).as_slice()));
        assert!(is_empty_or_not_solely_http_token(b"te xt".map(|b| b as i8).as_slice()));
        assert!(solely_http_quoted_string_tokens(b"utf-8"));
        assert!(!solely_http_quoted_string_tokens(b"ut\x7ff"));
        assert!(is_not_slash(b'a' as i8) && !is_not_slash(b'/' as i8));
        assert!(!is_not_semicolon_or_equals(b'=' as i8));
        assert!(!is_not_quote_or_backslash(b'\\' as i8));
    }
}
