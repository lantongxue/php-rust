#![forbid(unsafe_code)]

use core::mem::MaybeUninit;

mod stream;
pub use stream::{DecodeProgress, DecodeStatus, StreamDecoder};
mod stream_encode;
pub use stream_encode::{EncodeProgress, StreamEncoder};

const MAX_LINE: usize = 75;
const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// Zend allocates three times this conservative capacity, plus a NUL.
pub fn allocation_units(len: usize) -> usize {
    // Retain PHP's conservative Zend allocation size, including when empty.
    len.wrapping_add(3usize.wrapping_mul(len) / (MAX_LINE - 9) + 1)
}

/// Writes a NUL-terminated encoding and returns the length without the NUL.
/// The output must have room for `3 * allocation_units(input.len()) + 1` bytes.
pub fn encode(mut input: &[u8], out: &mut [MaybeUninit<u8>]) -> usize {
    let mut written = 0;
    let mut column = 0;
    while let Some((&byte, tail)) = input.split_first() {
        input = tail;
        if byte == b'\r' && input.first() == Some(&b'\n') {
            out[written].write(b'\r');
            out[written + 1].write(b'\n');
            written += 2;
            input = &input[1..];
            column = 0;
            continue;
        }
        let escaped = byte.is_ascii_control()
            || !byte.is_ascii()
            || byte == b'='
            || (byte == b' ' && input.first() == Some(&b'\r'));
        let width = if escaped { 3 } else { 1 };
        let reserve = match byte {
            // Match PHP's byte-wise lookahead reservation for UTF-8 leading bytes,
            // including inputs which aren't valid UTF-8.
            0xc0..=0xdf => 3,
            0xe0..=0xef => 6,
            0xf0..=0xf4 => 9,
            _ => 0,
        };
        if column + width + reserve > MAX_LINE {
            out[written].write(b'=');
            out[written + 1].write(b'\r');
            out[written + 2].write(b'\n');
            written += 3;
            column = 0;
        }
        if escaped {
            out[written].write(b'=');
            out[written + 1].write(HEX[(byte >> 4) as usize]);
            out[written + 2].write(HEX[(byte & 15) as usize]);
        } else {
            out[written].write(byte);
        }
        written += width;
        column += width;
    }
    out[written].write(0);
    written
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

fn decode_public_with(mut input: &[u8], mut emit: impl FnMut(usize, u8)) -> usize {
    let mut written = 0;
    while let Some((&byte, rest)) = input.split_first() {
        input = rest;
        if byte == 0 {
            break;
        }
        if byte == b'=' {
            if let [a, b, tail @ ..] = input {
                if let (Some(hi), Some(lo)) = (hex_nibble(*a), hex_nibble(*b)) {
                    emit(written, (hi << 4) | lo);
                    written += 1;
                    input = tail;
                    continue;
                }
            }
            // Only bytes actually consumed by a soft break are skipped. A
            // malformed escape remains literal in the public PHP function.
            let mut line = input;
            while let [b' ' | b'\t', tail @ ..] = line {
                line = tail;
            }
            match line {
                [] | [0, ..] => break,
                [b'\r', b'\n', tail @ ..] | [b'\r' | b'\n', tail @ ..] => {
                    input = tail;
                    continue;
                }
                _ => {}
            }
        }
        emit(written, byte);
        written += 1;
    }
    emit(written, 0);
    written
}

/// Writes the NUL-terminated result of PHP's permissive public decoder.
/// The output must have room for `input.len() + 1` bytes.
pub fn decode_public(input: &[u8], output: &mut [MaybeUninit<u8>]) -> usize {
    decode_public_with(input, |i, byte| {
        output[i].write(byte);
    })
}

fn decode_strict_with(
    mut input: &[u8],
    underscores_are_spaces: bool,
    mut emit: impl FnMut(usize, u8),
) -> Option<usize> {
    let mut written = 0;
    while let Some((&byte, rest)) = input.split_first() {
        input = rest;
        let decoded = match byte {
            0 => break,
            b'_' if underscores_are_spaces => b' ',
            b'=' => match input {
                [] | [0, ..] => break,
                [b' ' | b'\t' | b'\r' | b'\n', ..] => {
                    while let [b' ' | b'\t', tail @ ..] = input {
                        input = tail;
                    }
                    // Retain PHP's compatibility handling after spacing.
                    input = match input {
                        [b'\r', b'\n', tail @ ..] | [b'\r' | b'\n', tail @ ..] => tail,
                        [digit, tail @ ..] if hex_nibble(*digit).is_some() => tail,
                        _ => return None,
                    };
                    continue;
                }
                [a, b, tail @ ..] => {
                    let byte = (hex_nibble(*a)? << 4) | hex_nibble(*b)?;
                    input = tail;
                    byte
                }
                _ => return None,
            },
            _ => byte,
        };
        emit(written, decoded);
        written += 1;
    }
    emit(written, 0);
    Some(written)
}

/// Decodes the strict quoted-printable form used by iconv's MIME Q words.
/// The output must have room for `input.len() + 1` bytes. On success the
/// return value excludes the terminating NUL. On rejection output is partial.
pub fn decode_strict(
    input: &[u8],
    output: &mut [MaybeUninit<u8>],
    underscores_are_spaces: bool,
) -> Option<usize> {
    decode_strict_with(input, underscores_are_spaces, |i, byte| {
        output[i].write(byte);
    })
}

#[cfg(test)]
mod tests {
    use super::{decode_public_with, decode_strict_with};

    #[test]
    fn php_public_decode_edges() {
        let cases: &[(&[u8], &[u8])] = &[
            (b"one=20two", b"one two"),
            (b"A=00=ff", b"A\0\xff"),
            (b"a= \t\r\nb=\nc=\rd", b"abcd"),
            (b"bad=XZ end= \t", b"bad=XZ end"),
            (b"raw\0=41", b"raw"),
            (b"a= \0ignored", b"a"),
            (b"_=5F", b"__"),
        ];
        for (input, expected) in cases {
            let mut out = vec![0xa5; input.len() + 1];
            let n = decode_public_with(input, |i, byte| out[i] = byte);
            assert_eq!(&out[..n], *expected);
            assert_eq!(out[n], 0);
        }
    }

    #[test]
    fn iconv_q_words_and_rejection() {
        type Case = (&'static [u8], bool, Option<&'static [u8]>);
        let cases: &[Case] = &[
            (b"", true, Some(b"")),
            (b"A_B=5FC", true, Some(b"A B_C")),
            (b"A_B=5FC", false, Some(b"A_B_C")),
            (b"a= \t\r\nb=\nc=\rd", true, Some(b"abcd")),
            (b"A=00B", true, Some(b"A\0B")),
            (b"A\0B", true, Some(b"A")),
            (b"end=", true, Some(b"end")),
            (b"bad=2", true, None),
            (b"bad=XZ", true, None),
        ];
        for (input, underscores_are_spaces, expected) in cases {
            let mut out = vec![0xa5; input.len() + 1];
            let len = decode_strict_with(input, *underscores_are_spaces, |i, byte| {
                out[i] = byte;
            });
            assert_eq!(len.map(|n| &out[..n]), *expected);
            if let Some(n) = len {
                assert_eq!(out[n], 0);
            }
        }
    }
}
