#![forbid(unsafe_code)]

//! Safe kernels for Zend/zend_operators.c zend_binary_strcmp
//! family. The unsafe adapters in zend_operators.rs own the
//! pointer reads (including the s1 == s2 shortcut); the ASCII
//! tolower map / locale tolower are passed in as closures.
//! Return magnitudes match memcmp / the C loops: the difference
//! of the first differing (lowercased) bytes, else -1/0/1 by
//! the compared lengths.

fn cmp_bytes(s1: &[u8], s2: &[u8], map: &dyn Fn(u8) -> i32) -> i32 {
    let len = s1.len().min(s2.len());
    for i in 0..len {
        let c1 = map(s1[i]);
        let c2 = map(s2[i]);
        if c1 != c2 {
            return c1 - c2;
        }
    }
    match s1.len().cmp(&s2.len()) {
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Equal => 0,
        core::cmp::Ordering::Greater => 1,
    }
}

/// zend_binary_strcmp: memcmp over the shorter length, then
/// length order.
pub fn binary_strcmp(s1: &[u8], s2: &[u8]) -> i32 {
    cmp_bytes(s1, s2, &|c| c as i32)
}

/// zend_binary_strncmp: both sides truncated to `length`.
pub fn binary_strncmp(s1: &[u8], s2: &[u8], length: usize) -> i32 {
    cmp_bytes(&s1[..length.min(s1.len())], &s2[..length.min(s2.len())], &|c| {
        c as i32
    })
}

/// zend_binary_strcasecmp / _l: compare through the caller's
/// tolower mapping (zend_tolower_map, or locale tolower).
pub fn binary_strcasecmp(s1: &[u8], s2: &[u8], tolower: &dyn Fn(u8) -> i32) -> i32 {
    cmp_bytes(s1, s2, tolower)
}

/// zend_binary_strncasecmp / _l.
pub fn binary_strncasecmp(
    s1: &[u8],
    s2: &[u8],
    length: usize,
    tolower: &dyn Fn(u8) -> i32,
) -> i32 {
    cmp_bytes(
        &s1[..length.min(s1.len())],
        &s2[..length.min(s2.len())],
        tolower,
    )
}

#[cfg(test)]
mod tests {
    use super::{binary_strcasecmp, binary_strcmp, binary_strncasecmp, binary_strncmp};

    fn ascii_tolower(c: u8) -> i32 {
        c.to_ascii_lowercase() as i32
    }

    #[test]
    fn oracle_vectors() {
        // Magnitudes measured on the C oracle via strcmp family.
        assert_eq!(binary_strcmp(b"", b""), 0);
        assert_eq!(binary_strcmp(b"a", b"b"), -1);
        assert_eq!(binary_strcmp(b"abc", b"ab"), 1);
        assert_eq!(binary_strcmp(b"\xff", b"\x00"), 255);
        assert_eq!(binary_strcmp(b"A", b"a"), -32);
        assert_eq!(binary_strcmp(b"10", b"9"), -8);
        assert_eq!(binary_strncmp(b"abc", b"abd", 2), 0);
        assert_eq!(binary_strncmp(b"abc", b"ab", 2), 0);
        assert_eq!(binary_strncmp(b"a", b"b", 0), 0);
        assert_eq!(binary_strcasecmp(b"AbC", b"aBc", &ascii_tolower), 0);
        assert_eq!(binary_strcasecmp(b"Z", b"[", &ascii_tolower), 31);
        assert_eq!(binary_strcasecmp(b"\xc0", b"\xe0", &ascii_tolower), -32);
        assert_eq!(binary_strcasecmp(b"hello!", b"HELLO", &ascii_tolower), 1);
        assert_eq!(binary_strncasecmp(b"ABC", b"abd", 2, &ascii_tolower), 0);
        assert_eq!(binary_strncasecmp(b"hello!", b"HELLO", 2, &ascii_tolower), 0);
    }
}
