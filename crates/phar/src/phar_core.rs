#![forbid(unsafe_code)]
//! Pure URL scheme check for ext/phar, extracted on the
//! pure-Rust line. The adapter owns URL parsing and stream
//! errors; this kernel only decides whether a scheme is
//! the phar scheme (ASCII case-insensitive, exact length).

/// True when `scheme` is "phar" in any ASCII case.
pub fn is_phar_scheme(scheme: &[u8]) -> bool {
    scheme.len() == 4
        && scheme
            .iter()
            .zip(b"phar".iter())
            .all(|(a, b)| a.eq_ignore_ascii_case(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert!(is_phar_scheme(b"phar"));
        assert!(is_phar_scheme(b"PHAR"));
        assert!(is_phar_scheme(b"PhAr"));
        assert!(!is_phar_scheme(b"phar2"));
        assert!(!is_phar_scheme(b"pha"));
        assert!(!is_phar_scheme(b"http"));
        assert!(!is_phar_scheme(b""));
    }
}
