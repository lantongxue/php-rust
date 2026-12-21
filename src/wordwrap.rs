//! Byte-oriented wrapping, independent of Zend's string allocator.
#![forbid(unsafe_code)]

use core::mem::MaybeUninit;

pub(crate) fn replace_spaces(text: &mut [u8], width: usize, separator: u8) {
    let mut start = 0;
    let mut space = 0;
    for i in 0..text.len() {
        if text[i] == separator {
            start = i + 1;
            space = start;
        } else if text[i] == b' ' {
            if i - start >= width {
                text[i] = separator;
                start = i + 1;
            }
            space = i;
        } else if i - start >= width && start != space {
            text[space] = separator;
            start = space + 1;
        }
    }
}

// PHP bounds the full separator window, then compares like strncmp.
// Include the first NUL in the compared prefix, but consume the full window.
pub(crate) fn comparison_prefix(separator: &[u8]) -> &[u8] {
    let end = separator.iter().position(|&byte| byte == 0).map_or(separator.len(), |i| i + 1);
    &separator[..end]
}

#[derive(Default)]
pub(crate) struct Scanner {
    pub(crate) pos: usize,
    start: usize,
    space: usize,
}

pub(crate) struct Chunk<'a> {
    pub(crate) text: &'a [u8],
    pub(crate) add_break: bool,
}

impl Scanner {
    pub(crate) fn next_chunk<'a>(
        &mut self,
        text: &'a [u8],
        separator_len: usize,
        prefix: &[u8],
        width: usize,
        cut: bool,
    ) -> Option<Chunk<'a>> {
        let first = prefix[0];
        for (i, &byte) in text.iter().enumerate().skip(self.pos) {
            if byte == first && separator_len <= text.len() - i
                && text[i..].starts_with(prefix)
            {
                self.pos = i + separator_len;
                let source = &text[self.start..self.pos];
                self.space = self.pos;
                self.start = self.pos;
                return Some(Chunk { text: source, add_break: false });
            }
            let at_width = i - self.start >= width;
            let (end, next_start) = if byte == b' ' {
                self.space = i;
                if !at_width {
                    continue;
                }
                (i, i + 1)
            } else if at_width && cut && self.start >= self.space {
                self.space = i;
                (i, i)
            } else if at_width && self.start < self.space {
                let end = self.space;
                self.space = end + 1;
                (end, end + 1)
            } else {
                continue;
            };
            let source = &text[self.start..end];
            self.start = next_start;
            self.pos = i + 1;
            return Some(Chunk { text: source, add_break: true });
        }
        self.pos = text.len();
        None
    }

    pub(crate) fn remaining<'a>(&self, text: &'a [u8]) -> &'a [u8] {
        &text[self.start..]
    }
}

pub(crate) fn append(
    output: &mut [MaybeUninit<u8>],
    written: &mut usize,
    source: &[u8],
) -> bool {
    let Some(end) = written.checked_add(source.len()) else { return false };
    let Some(dst) = output.get_mut(*written..end) else { return false };
    dst.write_copy_of_slice(source);
    *written = end;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered(text: &[u8], sep: &[u8], width: usize, cut: bool) -> Vec<u8> {
        if sep.len() == 1 && !cut {
            let mut out = text.to_vec();
            replace_spaces(&mut out, width, sep[0]);
            return out;
        }
        let mut scanner = Scanner::default();
        let mut out = Vec::new();
        while scanner.pos < text.len() {
            if let Some(chunk) = scanner.next_chunk(text, sep.len(), comparison_prefix(sep), width, cut) {
                out.extend_from_slice(chunk.text);
                if chunk.add_break {
                    out.extend_from_slice(sep);
                }
            }
        }
        out.extend_from_slice(scanner.remaining(text));
        out
    }

    #[test]
    fn existing_separator_preserves_original_window() {
        assert_eq!(rendered(b"A\0X", b"A\0Y", 1, true), b"A\0X");
        assert_eq!(rendered(b"A\0X", b"B\0Y", 1, true), b"AB\0Y\0B\0YX");
        assert_eq!(rendered(b"A\0", b"A\0Y", 1, true), b"AA\0Y\0");
    }

    #[test]
    fn single_byte_and_existing_newline() {
        assert_eq!(rendered(b"abcd ef gh", b"\n", 5, false), b"abcd\nef gh");
        assert_eq!(rendered(b"abcd\nefg hi", b"\n", 4, false), b"abcd\nefg\nhi");
        assert_eq!(rendered(b"ab cd", b" ", 1, false), b"ab cd");
    }

    #[test]
    fn hard_and_soft_cuts() {
        assert_eq!(rendered(b"abcdefghi", b"--", 4, true), b"abcd--efgh--i");
        assert_eq!(rendered(b"abcdefghi", b"--", 4, false), b"abcdefghi");
        assert_eq!(rendered(b"abcd ef gh", b"--", 5, false), b"abcd--ef gh");
    }

    #[test]
    fn writing_rejects_insufficient_storage() {
        let mut output = [MaybeUninit::uninit(); 3];
        let mut written = 0;
        assert!(append(&mut output, &mut written, b"xy"));
        assert!(!append(&mut output, &mut written, b"ab"));
        assert_eq!(written, 2);
        assert!(append(&mut output, &mut written, b"\0"));
    }
}
