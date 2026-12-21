#![forbid(unsafe_code)]

use core::mem::MaybeUninit;

const LINE_BYTES: usize = 45;

fn symbol(value: u8) -> u8 {
    if value == 0 { b'`' } else { b' ' + value }
}

fn quartet(input: &[u8]) -> [u8; 4] {
    let a = input[0];
    let b = input.get(1).copied().unwrap_or(0);
    let c = input.get(2).copied().unwrap_or(0);
    [
        symbol(a >> 2),
        symbol(((a & 3) << 4) | (b >> 4)),
        symbol(((b & 15) << 2) | (c >> 6)),
        symbol(c & 63),
    ]
}

/// Writes the PHP UU encoding followed by NUL; returns the length before NUL.
/// For a source of length n, the caller can provide 3 * (n / 2) + 46 bytes.
pub fn encode(src: &[u8], out: &mut [MaybeUninit<u8>]) -> usize {
    encode_with(src, |start, bytes| {
        for (dst, &byte) in out[start..start + bytes.len()].iter_mut().zip(bytes) {
            dst.write(byte);
        }
    })
}

fn encode_with(src: &[u8], mut emit: impl FnMut(usize, &[u8])) -> usize {
    let mut at = 0;
    for line in src.chunks(LINE_BYTES) {
        emit(at, &[symbol(line.len() as u8)]);
        at += 1;
        let groups = line.chunks_exact(3);
        let remainder = groups.remainder();
        for group in groups {
            emit(at, &quartet(group));
            at += 4;
        }
        if !remainder.is_empty() {
            emit(at, &quartet(remainder));
            at += 4;
        }
        emit(at, b"\n");
        at += 1;
    }
    emit(at, b"`\n\0");
    at + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(input: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let len = encode_with(input, |_, bytes| out.extend_from_slice(bytes));
        assert_eq!(out[len], 0);
        out.truncate(len);
        out
    }

    #[test]
    fn empty_binary_and_padding() {
        assert_eq!(encoded(b""), b"`\n");
        assert_eq!(encoded(b"\0"), b"!````\n`\n");
        assert_eq!(encoded(b"AB"), b"\"04(`\n`\n");
        assert_eq!(encoded(b"ABC"), b"#04)#\n`\n");
    }

    #[test]
    fn full_lines_and_tail() {
        let payload = [0; 46];
        let out = encoded(&payload);
        let mut lines = out.split(|&c| c == b'\n');
        let first = lines.next().unwrap();
        assert_eq!(first.len(), 61);
        assert_eq!(first[0], b'M');
        assert_eq!(lines.next().unwrap(), b"!````");
        assert_eq!(lines.next().unwrap(), b"`");
    }
}
