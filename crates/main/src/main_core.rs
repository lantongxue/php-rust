#![forbid(unsafe_code)]
//! Pure php_getopt argument-shape classification.

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ArgKind {
    /// Not an option (no leading dash, or a lone "-"): stop.
    Stop,
    /// "--" terminator or "--name" long option.
    Long,
    /// "-x" short option cluster.
    Short,
}

/// Classify by the first two bytes, exactly as upstream php_getopt:
/// stop when dash state is fresh and arg does not start with '-'
/// or is exactly "-"; long when it starts with "--".
pub fn classify_arg(first: u8, second: u8) -> ArgKind {
    if first != b'-' || second == 0 {
        ArgKind::Stop
    } else if second == b'-' {
        ArgKind::Long
    } else {
        ArgKind::Short
    }
}

/// Long-option name length / value split: given the bytes after
/// "--", returns (name_len, has_inline_value). Upstream searches
/// '=' within strlen-1 bytes from arg_start=2, i.e. the last byte
/// is excluded from the search.
pub fn long_name_split(rest: &[u8]) -> (usize, bool) {
    if rest.len() < 2 {
        return (rest.len().saturating_sub(1), false);
    }
    match rest[..rest.len() - 1].iter().position(|&b| b == b'=') {
        Some(p) => (p, true),
        None => (rest.len(), false),
    }
}


/// php_safe_bcmp kernel: -1 on length mismatch, otherwise
/// the bitwise OR of per-byte XORs (0 iff equal). The loop
/// always scans the full length, as upstream.
pub fn safe_bcmp(a: &[u8], b: &[u8]) -> i32 {
    if a.len() != b.len() {
        return -1;
    }
    let mut r: i32 = 0;
    for i in 0..a.len() {
        r |= (a[i] ^ b[i]) as i32;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn main_core_vectors() {
        assert_eq!(classify_arg(b'x', 0), ArgKind::Stop);
        assert_eq!(classify_arg(b'-', 0), ArgKind::Stop);
        assert_eq!(classify_arg(b'-', b'-'), ArgKind::Long);
        assert_eq!(classify_arg(b'-', b'v'), ArgKind::Short);
        assert_eq!(long_name_split(b"ini=foo"), (3, true));
        assert_eq!(long_name_split(b"version"), (7, false));
        assert_eq!(long_name_split(b"a="), (2, false));
        assert_eq!(long_name_split(b"ab=c"), (2, true));
        assert_eq!(safe_bcmp(b"abc", b"abc"), 0);
        assert_eq!(safe_bcmp(b"", b""), 0);
        assert_eq!(safe_bcmp(b"abc", b"abd"), 0x63 ^ 0x64);
        assert_eq!(safe_bcmp(b"abc", b"ab"), -1);
        assert_eq!(safe_bcmp(b"", b"a"), -1);
        assert_eq!(safe_bcmp(&[0, 255], &[255, 0]), 255);
    }
}
