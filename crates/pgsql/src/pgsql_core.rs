#![forbid(unsafe_code)]
//! Pure identifier-quoting decision for ext/pgsql, extracted
//! on the pure-Rust line. The adapter owns the raw pointer;
//! this kernel decides whether an identifier is already
//! double-quoted with embedded quotes doubled, exactly as
//! upstream `_php_pgsql_identifier_is_escaped`.

/// True when `identifier` is longer than two bytes, starts
/// and ends with `"`, and every interior `"` is doubled
/// (a lone interior quote, including one right before the
/// closing quote, rejects).
pub fn identifier_is_escaped(identifier: &[u8]) -> bool {
    let len = identifier.len();
    if len <= 2 {
        return false;
    }
    if identifier[0] != b'"' || identifier[len - 1] != b'"' {
        return false;
    }
    let mut i = 1;
    while i < len - 1 {
        if identifier[i] == b'"' {
            i += 1;
            if identifier[i] != b'"' || i == len - 1 {
                return false;
            }
        }
        i += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert!(!identifier_is_escaped(b""));
        assert!(!identifier_is_escaped(b"\"\""));
        assert!(!identifier_is_escaped(b"abc"));
        assert!(identifier_is_escaped(b"\"abc\""));
        assert!(identifier_is_escaped(b"\"a\"\"b\""));
        assert!(!identifier_is_escaped(b"\"a\"b\""));
        assert!(!identifier_is_escaped(b"\"a\"\"\""));
        assert!(identifier_is_escaped(b"\"\"\"\""));
        assert!(!identifier_is_escaped(b"\"abc"));
    }
}
