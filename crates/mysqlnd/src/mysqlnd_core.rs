#![forbid(unsafe_code)]
//! Pure mysqlnd charset escaping predicates.

/// Whether a byte may start a multibyte sequence and needs the
/// mb-valid dispatch before escaping decisions.
pub fn needs_mb_check(byte: u8, lowest_mb_byte: u32) -> bool {
    byte as u32 >= lowest_mb_byte
}

/// Escape-slashes replacement byte, or 0 when the byte is copied
/// as-is. Upstream mapping: NUL->0, LF->n, CR->r, Ctrl-Z->Z, and
/// backslash/single-quote/double-quote escape themselves.
pub fn slash_escape(byte: u8) -> u8 {
    match byte {
        0 => b'0',
        10 => b'n',
        13 => b'r',
        92 | 39 | 34 => byte,
        26 => b'Z',
        _ => 0,
    }
}

/// Escape-quotes doubling predicate.
pub fn quote_doubles(byte: u8) -> bool { byte == b'\'' }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mysqlnd_core_vectors() {
        assert!(needs_mb_check(0x80, 0x80));
        assert!(!needs_mb_check(0x7f, 0x80));
        assert!(!needs_mb_check(0xff, 0x100));
        assert_eq!(slash_escape(0), b'0');
        assert_eq!(slash_escape(10), b'n');
        assert_eq!(slash_escape(13), b'r');
        assert_eq!(slash_escape(26), b'Z');
        assert_eq!(slash_escape(b'\\'), b'\\');
        assert_eq!(slash_escape(b'\''), b'\'');
        assert_eq!(slash_escape(b'"'), b'"');
        assert_eq!(slash_escape(b'a'), 0);
        assert!(quote_doubles(b'\''));
        assert!(!quote_doubles(b'"'));
    }
}
