#![forbid(unsafe_code)]

use core::mem::MaybeUninit;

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
