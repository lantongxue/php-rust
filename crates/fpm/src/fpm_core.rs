#![forbid(unsafe_code)]
//! Pure php-fpm config boolean parsing.

/// Parse an fpm boolean config value. True set: 1/yes/true/on.
/// False set: empty/0/no/none/false/off. Anything else is invalid.
/// Comparison is exact (case-sensitive), as upstream.
pub fn parse_boolean(value: &[u8]) -> Option<bool> {
    match value {
        b"1" | b"yes" | b"true" | b"on" => Some(true),
        b"" | b"0" | b"no" | b"none" | b"false" | b"off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fpm_core_vectors() {
        for v in [&b"1"[..], b"yes", b"true", b"on"] { assert_eq!(parse_boolean(v), Some(true)); }
        for v in [&b""[..], b"0", b"no", b"none", b"false", b"off"] { assert_eq!(parse_boolean(v), Some(false)); }
        assert_eq!(parse_boolean(b"Yes"), None);
        assert_eq!(parse_boolean(b"2"), None);
        assert_eq!(parse_boolean(b"on "), None);
    }
}
