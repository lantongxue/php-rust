#![forbid(unsafe_code)]

//! Safe kernels for Zend/zend_operators.c zend_memnstr_ex /
//! zend_memnrstr_ex (Boyer-Moore-Horspool search with the
//! zend_memnstr_ex_pre shift table). The unsafe adapters in
//! zend_operators.rs own the pointer arithmetic; the shift
//! read one byte past the candidate window reads the string
//! terminator in C and is modelled as 0 here.

fn shift_table(needle: &[u8], reverse: bool) -> [usize; 256] {
    let mut td = [needle.len() + 1; 256];
    if reverse {
        let mut i = needle.len() as i64 - 1;
        while crate::zend_type_core::value_is_nonnegative(i) {
            td[needle[i as usize] as usize] = (i + 1) as usize;
            i -= 1;
        }
    } else {
        for (i, &c) in needle.iter().enumerate() {
            td[c as usize] = needle.len() - i;
        }
    }
    td
}

/// zend_memnstr_ex: first occurrence of needle in haystack.
pub fn memnstr(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let td = shift_table(needle, false);
    let end = haystack.len() - needle.len();
    let mut p = 0usize;
    while p <= end {
        if &haystack[p..p + needle.len()] == needle {
            return Some(p);
        }
        if p == end {
            return None;
        }
        let next = if p + needle.len() < haystack.len() {
            haystack[p + needle.len()]
        } else {
            0
        };
        p += td[next as usize];
    }
    None
}

/// zend_memnrstr_ex: last occurrence of needle in haystack.
pub fn memnrstr(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let td = shift_table(needle, true);
    let mut p = haystack.len() - needle.len();
    loop {
        if &haystack[p..p + needle.len()] == needle {
            return Some(p);
        }
        if crate::zend_type_core::value_is_zero(p) {
            return None;
        }
        let shift = td[haystack[p - 1] as usize];
        if shift > p {
            // C pointer moves before haystack and the loop ends.
            return None;
        }
        p -= shift;
    }
}

#[cfg(test)]
mod tests {
    use super::{memnrstr, memnstr};

    #[test]
    fn oracle_vectors() {
        assert_eq!(memnstr(b"hello world hello", b"hello"), Some(0));
        assert_eq!(memnrstr(b"hello world hello", b"hello"), Some(12));
        assert_eq!(memnstr(b"aaaaaa", b"aa"), Some(0));
        assert_eq!(memnrstr(b"aaaaaa", b"aa"), Some(4));
        assert_eq!(memnstr(b"mississippi", b"issi"), Some(1));
        assert_eq!(memnrstr(b"mississippi", b"issi"), Some(4));
        assert_eq!(memnstr(b"abc", b""), None);
        assert_eq!(memnstr(b"ab", b"abc"), None);
        assert_eq!(memnrstr(b"ab", b"abc"), None);
        assert_eq!(memnstr(b"\x00a\x00a\x00", b"\x00a"), Some(0));
        assert_eq!(memnrstr(b"\x00a\x00a\x00", b"\x00a"), Some(2));
        assert_eq!(memnstr(b"xyz", b"xyz"), Some(0));
        assert_eq!(memnrstr(b"xyz", b"wxyz"), None);
        // Cross-check against a naive search on all short inputs.
        let alpha = [b'a', b'b'];
        for hlen in 0..7usize {
            for hmask in 0..(1usize << hlen) {
                let hay: Vec<u8> = (0..hlen).map(|i| alpha[(hmask >> i) & 1]).collect();
                for nlen in 0..4usize {
                    for nmask in 0..(1usize << nlen) {
                        let needle: Vec<u8> =
                            (0..nlen).map(|i| alpha[(nmask >> i) & 1]).collect();
                        let naive_first = if needle.is_empty() || hay.len() < needle.len() {
                            None
                        } else {
                            (0..=hay.len() - needle.len())
                                .find(|&i| &hay[i..i + needle.len()] == needle.as_slice())
                        };
                        let naive_last = if needle.is_empty() || hay.len() < needle.len() {
                            None
                        } else {
                            (0..=hay.len() - needle.len())
                                .rev()
                                .find(|&i| &hay[i..i + needle.len()] == needle.as_slice())
                        };
                        assert_eq!(memnstr(&hay, &needle), naive_first);
                        assert_eq!(memnrstr(&hay, &needle), naive_last);
                    }
                }
            }
        }
    }
}
