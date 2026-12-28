#![forbid(unsafe_code)]
//! Pure phpdbg command-string predicates. Locale ctype tests are
//! passed in by the adapter so locale semantics stay upstream.

/// phpdbg_is_numeric: skip spaces and '-' signs, then the first
/// remaining byte must be a digit. Empty/all-skipped is false.
pub fn is_numeric(
    bytes: &[u8],
    is_space: impl Fn(u8) -> bool,
    is_digit: impl Fn(u8) -> bool,
) -> bool {
    for &b in bytes {
        if is_space(b) || b == b'-' {
            continue;
        }
        return is_digit(b);
    }
    false
}

/// phpdbg_is_empty: every byte is a space (empty counts as empty).
pub fn is_empty(bytes: &[u8], is_space: impl Fn(u8) -> bool) -> bool {
    bytes.iter().all(|&b| is_space(b))
}

/// phpdbg_is_addr: starts with the "0x" prefix.
pub fn is_addr(bytes: &[u8]) -> bool {
    bytes.len() >= 2 && bytes[0] == b'0' && bytes[1] == b'x'
}

/// phpdbg_is_class_method validation: reject '#' or ' ' anywhere,
/// then require a "::" separator that is neither at the start nor
/// ending one byte before the end (upstream sep+2 == end-1 check).
/// Returns the separator index.
pub fn class_method_sep(bytes: &[u8], len: usize) -> Option<usize> {
    if bytes.contains(&b'#') || bytes.contains(&b' ') {
        return None;
    }
    let sep = bytes.windows(2).position(|w| w == b"::")?;
    if sep == 0 || sep + 2 == len.wrapping_sub(1) {
        return None;
    }
    Some(sep)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sp(b: u8) -> bool { matches!(b, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') }
    fn dg(b: u8) -> bool { b.is_ascii_digit() }
    #[test]
    fn phpdbg_core_vectors() {
        assert!(is_numeric(b"42", sp, dg));
        assert!(is_numeric(b"  -7x", sp, dg));
        assert!(is_numeric(b"--3", sp, dg));
        assert!(!is_numeric(b"", sp, dg));
        assert!(!is_numeric(b"  -", sp, dg));
        assert!(!is_numeric(b"x1", sp, dg));
        assert!(!is_numeric(b"+1", sp, dg));
        assert!(is_empty(b"", sp));
        assert!(is_empty(b" \t\n", sp));
        assert!(!is_empty(b" a", sp));
        assert!(is_addr(b"0x1234"));
        assert!(!is_addr(b"0X12"));
        assert!(!is_addr(b"0"));
        assert!(!is_addr(b""));
        assert_eq!(class_method_sep(b"Foo::bar", 8), Some(3));
        assert_eq!(class_method_sep(b"\\Foo::bar", 9), Some(4));
        assert_eq!(class_method_sep(b"::bar", 5), None);
        assert_eq!(class_method_sep(b"Foo::b", 6), None);
        assert_eq!(class_method_sep(b"Foo::ba", 7), Some(3));
        assert_eq!(class_method_sep(b"Foo#::bar", 9), None);
        assert_eq!(class_method_sep(b"Foo ::bar", 9), None);
        assert_eq!(class_method_sep(b"Foobar", 6), None);
    }
}
