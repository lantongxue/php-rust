#![forbid(unsafe_code)]

//! Safe kernels for Zend/zend_operators.c zend_str_tolower /
//! zend_str_toupper family. zend_tolower_map / zend_toupper_map
//! are pure ASCII maps (verified entry by entry against the
//! tables, which stay in the adapter for other callers), so the
//! scalar kernels below match both the table loops and the SSE2
//! block-conversion paths they replace. The unsafe adapters own
//! allocation, the NUL terminator and zend_string refcounting.

/// zend_tolower_map entry.
pub fn tolower_byte(c: u8) -> u8 {
    if c.is_ascii_uppercase() {
        c + 32
    } else {
        c
    }
}

/// zend_toupper_map entry.
pub fn toupper_byte(c: u8) -> u8 {
    if c.is_ascii_lowercase() {
        c - 32
    } else {
        c
    }
}

/// zend_str_tolower_impl / zend_str_toupper_impl body: map
/// `src` into disjoint `dst` of the same length.
pub fn case_map_copy(dst: &mut [u8], src: &[u8], lower: bool) {
    debug_assert_eq!(dst.len(), src.len());
    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d = if lower { tolower_byte(s) } else { toupper_byte(s) };
    }
}

/// In-place variant for zend_str_tolower(str, str) aliasing.
pub fn case_map_in_place(buf: &mut [u8], lower: bool) {
    for b in buf.iter_mut() {
        *b = if lower { tolower_byte(*b) } else { toupper_byte(*b) };
    }
}

/// First index whose byte changes under the map, as scanned by
/// zend_str_tolower_dup_ex / _zend_string_ftolower_ex and the
/// toupper twins (which then copy the unchanged prefix verbatim
/// and map the rest). None means no allocation is needed.
pub fn first_case_change(src: &[u8], lower: bool) -> Option<usize> {
    src.iter().position(|&c| {
        if lower {
            tolower_byte(c) != c
        } else {
            toupper_byte(c) != c
        }
    })
}

/// zend_string_only_has_ascii_alphanumeric body.
pub fn only_ascii_alphanumeric(src: &[u8]) -> bool {
    src.iter().all(|c| c.is_ascii_alphanumeric())
}

/// increment_string scan (Zend/zend_operators.c): walk from
/// the last byte while it wraps (z->a, Z->A, 9->0 with carry);
/// a non-alphanumeric byte stops with no carry. Returns the
/// prefix byte to prepend when carry runs off the front
/// ('a'/'A'/'1' by the last wrapped kind), else None. The
/// adapter owns deprecation, copy-on-write and allocation.
pub fn increment_string_bytes(buf: &mut [u8]) -> Option<u8> {
    let mut pos = buf.len();
    let mut last = 0u8;
    while crate::zend_type_core::value_is_positive(pos) {
        pos -= 1;
        let ch = buf[pos];
        let (wrapped, kind) = match ch {
            b'a'..=b'y' | b'A'..=b'Y' | b'0'..=b'8' => {
                buf[pos] = ch + 1;
                return None;
            }
            b'z' => (b'a', b'a'),
            b'Z' => (b'A', b'A'),
            b'9' => (b'0', b'1'),
            _ => return None,
        };
        buf[pos] = wrapped;
        last = kind;
    }
    if buf.is_empty() {
        None
    } else {
        Some(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_maps_all_256() {
        for c in 0..=255u8 {
            let lo = if (b'A'..=b'Z').contains(&c) { c + 32 } else { c };
            let up = if (b'a'..=b'z').contains(&c) { c - 32 } else { c };
            assert_eq!(tolower_byte(c), lo);
            assert_eq!(toupper_byte(c), up);
        }
        let mut buf = *b"AbC\x00Zz\xff09";
        let src = buf;
        case_map_copy(&mut buf, &src, true);
        assert_eq!(&buf, b"abc\x00zz\xff09");
        case_map_copy(&mut buf, &src, false);
        assert_eq!(&buf, b"ABC\x00ZZ\xff09");
        assert_eq!(first_case_change(b"abc\xff09", true), None);
        assert_eq!(first_case_change(b"abcZ09", true), Some(3));
        assert_eq!(first_case_change(b"ABC\xff09", false), None);
        assert_eq!(first_case_change(b"ABCz09", false), Some(3));
        assert_eq!(first_case_change(b"", true), None);
        assert!(only_ascii_alphanumeric(b"AbC09z"));
        assert!(only_ascii_alphanumeric(b""));
        assert!(!only_ascii_alphanumeric(b"ab_c"));
        assert!(!only_ascii_alphanumeric(b"ab\xff"));
        let mut b = *b"a9z";
        assert_eq!(increment_string_bytes(&mut b), None);
        assert_eq!(&b, b"b0a");
        let mut b = *b"Zz9";
        assert_eq!(increment_string_bytes(&mut b), Some(b'A'));
        assert_eq!(&b, b"Aa0");
        let mut b = *b"zz";
        assert_eq!(increment_string_bytes(&mut b), Some(b'a'));
        assert_eq!(&b, b"aa");
        let mut b = *b"a-9";
        assert_eq!(increment_string_bytes(&mut b), None);
        assert_eq!(&b, b"a-0");
        let mut b = *b"9-";
        assert_eq!(increment_string_bytes(&mut b), None);
        assert_eq!(&b, b"9-");
    }
}
