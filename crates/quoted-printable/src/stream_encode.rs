use super::{MaybeUninit, HEX};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EncodeProgress {
    pub read: usize,
    pub written: usize,
    pub output_full: bool,
}

#[derive(Clone, Copy)]
pub struct StreamEncoder {
    line_width: u32,
    remaining: u32,
    binary: bool,
    force_first: bool,
    signed_separator: bool,
    prefix: usize,
    replayed: usize,
}

impl StreamEncoder {
    pub fn new(line_width: u32, binary: bool, force_first: bool, signed_separator: bool) -> Self {
        Self {
            line_width,
            remaining: line_width,
            binary,
            force_first,
            signed_separator,
            prefix: 0,
            replayed: 0,
        }
    }

    /// Advances PHP stream encoding, retaining column and partial line breaks.
    /// Supply the same separator throughout the stream. A null-input Zend
    /// flush is a no-op and is handled outside this byte-oriented method.
    pub fn encode(
        &mut self,
        input: &[u8],
        output: &mut [MaybeUninit<u8>],
        separator: Option<&[u8]>,
    ) -> EncodeProgress {
        let capacity = output.len();
        self.encode_with(input, capacity, separator, |offset, bytes| {
            for (slot, byte) in output[offset..offset + bytes.len()].iter_mut().zip(bytes) {
                slot.write(*byte);
            }
        })
    }

    fn matches_separator(&self, input: u8, separator: u8) -> bool {
        // Preserve the native char comparison of PHP's stream filter.
        input == separator && (!self.signed_separator || separator.is_ascii())
    }

    fn trailing_space(&self, input: &[u8], separator: &[u8]) -> usize {
        let mut matched = 0;
        let mut spaces = 1;
        // PHP's look-ahead does not examine the last input byte of a bucket.
        for &byte in &input[..input.len().saturating_sub(1)] {
            if separator.get(matched).is_some_and(|&sep| self.matches_separator(byte, sep)) {
                matched += 1;
                if matched == separator.len() {
                    break;
                }
            } else if matched != 0 || !matches!(byte, b' ' | b'\t') {
                return 0;
            } else {
                spaces += 1;
            }
        }
        spaces
    }

    fn encode_with(
        &mut self,
        input: &[u8],
        capacity: usize,
        separator: Option<&[u8]>,
        mut emit: impl FnMut(usize, &[u8]),
    ) -> EncodeProgress {
        let mut read = 0;
        let mut written = 0;
        let mut trailing = 0;
        let line_break = separator.unwrap_or_default();
        let output_full = loop {
            if !self.binary
                && input.get(read).zip(line_break.get(self.prefix))
                    .is_some_and(|(&byte, &sep)| self.matches_separator(byte, sep))
            {
                if self.prefix + 1 == line_break.len() {
                    if capacity - written < line_break.len() {
                        break true;
                    }
                    emit(written, line_break);
                    written += line_break.len();
                    self.remaining = self.line_width;
                    self.replayed = 0;
                    self.prefix = 0;
                } else {
                    self.prefix += 1;
                }
                read += 1;
                continue;
            }

            let replay = self.replayed < self.prefix;
            let Some(byte) = (if replay {
                line_break.get(self.replayed).copied()
            } else {
                input.get(read).copied()
            }) else { break false };
            let space = !self.binary && trailing == 0 && matches!(byte, b' ' | b'\t');
            let visible = (!self.force_first || self.remaining < self.line_width)
                && matches!(byte, b'!'..=b'<' | b'>'..=b'~');
            let width = if space || visible { 1 } else { 3 };

            if separator.is_some() && self.remaining <= width {
                if capacity - written <= line_break.len() {
                    break true;
                }
                emit(written, b"=");
                written += 1;
                emit(written, line_break);
                written += line_break.len();
                self.remaining = self.line_width;
                if space {
                    // Reclassify whitespace after the line break, as PHP does.
                    continue;
                }
            }

            if capacity - written < width as usize {
                break true;
            }
            if space && separator.is_some() {
                trailing = self.trailing_space(&input[read..], line_break);
                if trailing != 0 {
                    // Retry this byte as an escape; it may need a wider fold.
                    continue;
                }
            }

            if width == 1 {
                emit(written, &[byte]);
            } else {
                emit(written, &[b'=', HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]]);
                trailing = trailing.saturating_sub(1);
            }
            written += width as usize;
            self.remaining = self.remaining.wrapping_sub(width);
            if replay {
                self.replayed += 1;
            } else {
                self.replayed = 0;
                self.prefix = 0;
                read += 1;
            }
        };
        EncodeProgress {
            read,
            written,
            output_full,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(chunks: &[&[u8]], width: u32, separator: Option<&[u8]>, binary: bool, force: bool, capacity: usize) -> Vec<u8> {
        let mut encoder = StreamEncoder::new(width, binary, force, true);
        let mut all = Vec::new();
        for &chunk in chunks {
            let mut rest = chunk;
            loop {
                let p = encoder.encode_with(rest, capacity, separator, |_, bytes| all.extend(bytes));
                rest = &rest[p.read..];
                if !p.output_full {
                    assert!(rest.is_empty());
                    break;
                }
                assert!(p.read != 0 || p.written != 0);
            }
        }
        all
    }

    #[test]
    fn line_break_and_output_retries() {
        assert_eq!(run(&[b"abc", b"\r\n12345=6"], 4, Some(b"\r\n"), false, false, 64), b"abc\r\n123=\r\n45=\r\n=3D=\r\n6");
    }

    #[test]
    fn binary_and_force_first_are_separate() {
        assert_eq!(run(&[b"A =\0"], 76, Some(b"\r\n"), true, true, 12), b"=41=20=3D=00");
        assert_eq!(run(&[b"A B"], 76, Some(b"\r\n"), false, false, 12), b"A=20B");
        assert_eq!(run(&[b"=A="], 0, None, false, false, 3), b"=3DA=3D");
    }
}
