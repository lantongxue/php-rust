#![forbid(unsafe_code)]

//! Safe kernels for ext/standard mail.c header validation: field
//! name/value checks, multiple-CRLF detection and the log CRLF
//! blanking. The unsafe adapter in ext_standard_mail.rs owns the
//! zval/zend_string access. Byte compares are signed-char compares,
//! as in C (bytes >= 0x80 compare below 33).

pub const NO_HEADER_ERROR: i32 = 0;
pub const CONTAINS_LF_ONLY: i32 = 1;
pub const CONTAINS_CR_ONLY: i32 = 2;
pub const CONTAINS_CRLF: i32 = 3;
pub const CONTAINS_NULL: i32 = 4;

pub fn check_header_field_value(value: &[u8]) -> i32 {
    let mut len = 0usize;
    while len < value.len() {
        if value[len] == b'\r' {
            // value[len + 1] is the zend_string NUL terminator when
            // len is the last byte, matching the C read
            if value.get(len + 1).copied().unwrap_or(0) != b'\n' {
                return CONTAINS_CR_ONLY;
            }
            if value.len() - len >= 3
                && (value[len + 2] == b' ' || value[len + 2] == b'\t')
            {
                len += 3;
            } else {
                return CONTAINS_CRLF;
            }
        } else if value[len] == b'\n' {
            if value.len() - len >= 2
                && (value[len + 1] == b' ' || value[len + 1] == b'\t')
            {
                len += 2;
            } else {
                return CONTAINS_LF_ONLY;
            }
        } else {
            if value[len] == 0 {
                return CONTAINS_NULL;
            }
            len += 1;
        }
    }
    NO_HEADER_ERROR
}

pub fn check_header_field_name(key: &[u8]) -> bool {
    for &c in key {
        let c = c as i8 as i32;
        if c < 33 || c > 126 || c == b':' as i32 {
            return false;
        }
    }
    true
}

/// php_mail_detect_multiple_crlf over a C string (stops at NUL,
/// reads past the end as NUL like the terminator).
pub fn detect_multiple_crlf(hdr: &[u8]) -> bool {
    let hdr = match hdr.iter().position(|&c| c == 0) {
        Some(n) => &hdr[..n],
        None => hdr,
    };
    if hdr.is_empty() {
        return false;
    }
    let at = |i: usize| hdr.get(i).copied().unwrap_or(0);
    let first = hdr[0] as i8 as i32;
    if first < 33 || first > 126 || first == b':' as i32 {
        return true;
    }
    let mut i = 0usize;
    while at(i) != 0 {
        if at(i) == b'\r' {
            if at(i + 1) == 0
                || at(i + 1) == b'\r'
                || (at(i + 1) == b'\n'
                    && (at(i + 2) == 0 || at(i + 2) == b'\n' || at(i + 2) == b'\r'))
            {
                return true;
            }
            i += 2;
        } else if at(i) == b'\n' {
            if at(i + 1) == 0 || at(i + 1) == b'\r' || at(i + 1) == b'\n' {
                return true;
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    false
}

pub fn crlf_to_spaces(message: &mut [u8]) {
    for c in message.iter_mut() {
        if *c == 0 {
            break;
        }
        if *c == b'\r' || *c == b'\n' {
            *c = b' ';
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_checks() {
        assert_eq!(check_header_field_value(b"hello"), NO_HEADER_ERROR);
        assert_eq!(check_header_field_value(b"a\rb"), CONTAINS_CR_ONLY);
        assert_eq!(check_header_field_value(b"a\r"), CONTAINS_CR_ONLY);
        assert_eq!(check_header_field_value(b"a\r\nb"), CONTAINS_CRLF);
        assert_eq!(check_header_field_value(b"a\r\n b"), NO_HEADER_ERROR);
        assert_eq!(check_header_field_value(b"a\r\n\tb"), NO_HEADER_ERROR);
        assert_eq!(check_header_field_value(b"a\nb"), CONTAINS_LF_ONLY);
        assert_eq!(check_header_field_value(b"a\n b"), NO_HEADER_ERROR);
        assert_eq!(check_header_field_value(b"a\0b"), CONTAINS_NULL);
        assert!(check_header_field_name(b"X-Custom-Header"));
        assert!(!check_header_field_name(b"Bad Name"));
        assert!(!check_header_field_name(b"Bad:Name"));
        assert!(!check_header_field_name(b"Bad\x80Name"));
        assert!(check_header_field_name(b""));
    }

    #[test]
    fn multiple_crlf() {
        assert!(!detect_multiple_crlf(b""));
        assert!(!detect_multiple_crlf(b"Subject: hi"));
        assert!(detect_multiple_crlf(b" Subject: hi"));
        assert!(detect_multiple_crlf(b":bad"));
        assert!(detect_multiple_crlf(b"a\r\n\r\nb"));
        assert!(detect_multiple_crlf(b"a\n\nb"));
        assert!(detect_multiple_crlf(b"a\r"));
        assert!(!detect_multiple_crlf(b"a\r\nb"));
        assert!(!detect_multiple_crlf(b"a\nb"));
        let mut msg = *b"a\r\nb\0c\nd";
        crlf_to_spaces(&mut msg);
        assert_eq!(&msg, b"a  b\0c\nd");
    }
}
