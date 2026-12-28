#![forbid(unsafe_code)]
//! Pure cookie-parameter key mapping for ext/session,
//! extracted on the pure-Rust line. The adapter owns zval
//! iteration and ini writes; this kernel only maps an
//! option key (ASCII case-insensitive, exact length) to
//! its index, preserving upstream semantics exactly.

/// session_set_cookie_params option key index:
/// 0 lifetime, 1 path, 2 domain, 3 secure,
/// 4 partitioned, 5 httponly, 6 samesite.
pub fn cookie_key(name: &[u8]) -> Option<usize> {
    const KEYS: [&[u8]; 7] = [
        b"lifetime",
        b"path",
        b"domain",
        b"secure",
        b"partitioned",
        b"httponly",
        b"samesite",
    ];
    KEYS.iter().position(|k| {
        name.len() == k.len()
            && name
                .iter()
                .zip(k.iter())
                .all(|(a, b)| a.eq_ignore_ascii_case(b))
    })
}

/// session.sid_length range 22..=256 (PS_MAX_SID_LENGTH).
pub fn sid_length_valid(val: i64) -> bool {
    (22..=256).contains(&val)
}

/// session.sid_bits_per_character range 4..=6.
pub fn sid_bits_valid(val: i64) -> bool {
    (4..=6).contains(&val)
}

/// session.upload_progress.freq classification, upstream
/// order kept (negative rejected before the percent cap):
/// 0 ok (stored signed by percent), 1 negative,
/// 2 percent over 100.
pub fn upload_freq_class(freq: i32, percent: bool) -> u8 {
    if freq < 0 {
        1
    } else if percent && freq > 100 {
        2
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(cookie_key(b"lifetime"), Some(0));
        assert_eq!(cookie_key(b"PATH"), Some(1));
        assert_eq!(cookie_key(b"Domain"), Some(2));
        assert_eq!(cookie_key(b"secure"), Some(3));
        assert_eq!(cookie_key(b"partitioned"), Some(4));
        assert_eq!(cookie_key(b"httponly"), Some(5));
        assert_eq!(cookie_key(b"samesite"), Some(6));
        assert_eq!(cookie_key(b"expires"), None);
        assert_eq!(cookie_key(b""), None);
        assert!(!sid_length_valid(21));
        assert!(sid_length_valid(22));
        assert!(sid_length_valid(256));
        assert!(!sid_length_valid(257));
        assert!(!sid_bits_valid(3));
        assert!(sid_bits_valid(4));
        assert!(sid_bits_valid(6));
        assert!(!sid_bits_valid(7));
        assert_eq!(upload_freq_class(-1, true), 1);
        assert_eq!(upload_freq_class(101, true), 2);
        assert_eq!(upload_freq_class(101, false), 0);
        assert_eq!(upload_freq_class(100, true), 0);
        assert_eq!(upload_freq_class(0, false), 0);
    }
}
