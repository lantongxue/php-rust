#![forbid(unsafe_code)]
//! Pure mode/filter-name decision logic for ext/bz2, extracted
//! on the pure-Rust line. Adapters own the C-string dereference;
//! this kernel only decides, preserving upstream semantics
//! exactly (including the wrapper-mode quirk below).

/// bzopen() mode argument: exactly "r" or "w".
pub fn is_valid_rw_mode(mode: &[u8]) -> bool {
    mode == b"r" || mode == b"w"
}

/// Stream-wrapper open mode rejection, upstream condition kept
/// verbatim: empty mode, or first byte neither 'w' nor 'r'
/// while a second byte exists. (A single non-r/w byte passes
/// upstream and fails later in BZ2_bzopen; do not "fix".)
pub fn wrapper_mode_invalid(first: u8, second: u8) -> bool {
    first == 0 || (first != b'w' && first != b'r' && second != 0)
}

/// Stream filter name, case-insensitive: 0 = bzip2.decompress,
/// 1 = bzip2.compress, 2 = unknown.
pub fn filter_kind(name: &[u8]) -> u8 {
    if name.eq_ignore_ascii_case(b"bzip2.decompress") {
        0
    } else if name.eq_ignore_ascii_case(b"bzip2.compress") {
        1
    } else {
        2
    }
}

/// bzcompress() blockSize100k range 1..=9.
pub fn block_size_valid(block_size: i64) -> bool {
    (1..=9).contains(&block_size)
}

/// bzcompress() workFactor range 0..=250.
pub fn work_factor_valid(work_factor: i64) -> bool {
    (0..=250).contains(&work_factor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert!(is_valid_rw_mode(b"r"));
        assert!(is_valid_rw_mode(b"w"));
        assert!(!is_valid_rw_mode(b""));
        assert!(!is_valid_rw_mode(b"rw"));
        assert!(!is_valid_rw_mode(b"R"));
        assert!(wrapper_mode_invalid(0, 0));
        assert!(!wrapper_mode_invalid(b'r', 0));
        assert!(!wrapper_mode_invalid(b'w', b'b'));
        assert!(!wrapper_mode_invalid(b'x', 0));
        assert!(wrapper_mode_invalid(b'x', b'b'));
        assert_eq!(filter_kind(b"bzip2.decompress"), 0);
        assert_eq!(filter_kind(b"BZIP2.COMPRESS"), 1);
        assert_eq!(filter_kind(b"bzip2"), 2);
        assert_eq!(filter_kind(b""), 2);
        assert!(!block_size_valid(0));
        assert!(block_size_valid(1));
        assert!(block_size_valid(9));
        assert!(!block_size_valid(10));
        assert!(!work_factor_valid(-1));
        assert!(work_factor_valid(0));
        assert!(work_factor_valid(250));
        assert!(!work_factor_valid(251));
    }
}
