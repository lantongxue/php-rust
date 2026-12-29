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


/// Fetch result type: PGSQL_ASSOC(1)/NUM(2) bits, at least one
/// must be set (upstream accepts stray high bits, e.g. 5).
pub fn fetch_type_valid(t: i64) -> bool { t & 3 != 0 }
/// pg_last_notice option: LAST(1)/ALL(2)/CLEAR(3).
pub fn notice_option_valid(option: i64) -> bool { (1..=3).contains(&option) }
/// pg_trace mode: non-positive passes upstream; positive must
/// carry SUPPRESS_TIMESTAMPS(1) and/or REGRESS_MODE(2) bit.
pub fn trace_mode_valid(mode: i64) -> bool { mode <= 0 || mode & 3 != 0 }
/// pg_lo_open mode string -> (INV_READ 0x40000 / INV_WRITE
/// 0x20000 bits, create flag); None for anything else.
pub fn lo_mode(mode: &[u8]) -> Option<(i32, bool)> {
    match mode {
        b"r" => Some((0x40000, false)),
        b"w" => Some((0x20000, true)),
        b"r+" => Some((0x40000 | 0x20000, false)),
        b"w+" => Some((0x40000 | 0x20000, true)),
        _ => None,
    }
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
        assert!(identifier_is_escaped(b"\"a\"\"\""));
        assert!(identifier_is_escaped(b"\"\"\"\""));
        assert!(!identifier_is_escaped(b"\"abc"));
        assert!(fetch_type_valid(1) && fetch_type_valid(2) && fetch_type_valid(3) && fetch_type_valid(5));
        assert!(!fetch_type_valid(0) && !fetch_type_valid(4));
        assert!(notice_option_valid(1) && notice_option_valid(3));
        assert!(!notice_option_valid(0) && !notice_option_valid(4));
        assert!(trace_mode_valid(0) && trace_mode_valid(-4) && trace_mode_valid(1) && trace_mode_valid(3) && trace_mode_valid(5));
        assert!(!trace_mode_valid(4));
        assert_eq!(lo_mode(b"r"), Some((0x40000, false)));
        assert_eq!(lo_mode(b"w"), Some((0x20000, true)));
        assert_eq!(lo_mode(b"r+"), Some((0x60000, false)));
        assert_eq!(lo_mode(b"w+"), Some((0x60000, true)));
        assert_eq!(lo_mode(b"x"), None);
        assert_eq!(lo_mode(b""), None);
    }
}
