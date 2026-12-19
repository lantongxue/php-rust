//! Byte-mask prefix scanning shared by strspn, strcspn and strpbrk.
#![forbid(unsafe_code)]

pub(super) fn prefix_len(haystack: &[u8], mask: &[u8], must_match: bool) -> usize {
    match mask {
        [] => {
            if must_match { 0 } else { haystack.len() }
        }
        [byte] => haystack
            .iter()
            .take_while(|&&c| (c == *byte) == must_match)
            .count(),
        _ => {
            let mut contains = [false; 256];
            for &byte in mask {
                contains[usize::from(byte)] = true;
            }
            haystack
                .iter()
                .take_while(|&&c| contains[usize::from(c)] == must_match)
                .count()
        }
    }
}
