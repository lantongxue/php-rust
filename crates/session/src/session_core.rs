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
    }
}
