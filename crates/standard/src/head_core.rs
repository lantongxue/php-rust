#![forbid(unsafe_code)]
//! Pure setcookie option-key classification for ext/standard
//! head.c, extracted on the pure-Rust line. The adapter owns
//! the HashTable walk and zval conversions; this kernel is
//! the exact upstream key table, matched ASCII
//! case-insensitively (zend_binary_strcasecmp semantics).

/// setcookie options-array key kind, upstream order:
/// 0 expires, 1 path, 2 domain, 3 secure, 4 httponly,
/// 5 samesite, 6 partitioned; None is an invalid option.
pub fn cookie_option_kind(key: &[u8]) -> Option<i32> {
    Some(match key {
        _ if key.eq_ignore_ascii_case(b"expires") => 0,
        _ if key.eq_ignore_ascii_case(b"path") => 1,
        _ if key.eq_ignore_ascii_case(b"domain") => 2,
        _ if key.eq_ignore_ascii_case(b"secure") => 3,
        _ if key.eq_ignore_ascii_case(b"httponly") => 4,
        _ if key.eq_ignore_ascii_case(b"samesite") => 5,
        _ if key.eq_ignore_ascii_case(b"partitioned") => 6,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(cookie_option_kind(b"expires"), Some(0));
        assert_eq!(cookie_option_kind(b"EXPIRES"), Some(0));
        assert_eq!(cookie_option_kind(b"path"), Some(1));
        assert_eq!(cookie_option_kind(b"Domain"), Some(2));
        assert_eq!(cookie_option_kind(b"secure"), Some(3));
        assert_eq!(cookie_option_kind(b"httponly"), Some(4));
        assert_eq!(cookie_option_kind(b"samesite"), Some(5));
        assert_eq!(cookie_option_kind(b"partitioned"), Some(6));
        assert_eq!(cookie_option_kind(b"PARTITIONED"), Some(6));
        assert_eq!(cookie_option_kind(b""), None);
        assert_eq!(cookie_option_kind(b"expire"), None);
        assert_eq!(cookie_option_kind(b"expires\0"), None);
    }
}
