#![forbid(unsafe_code)]

//! Safe kernels for Zend/zend_smart_str.c escaped-string
//! appending. The unsafe adapter in zend_smart_str.rs owns the
//! smart_str allocation/growth; kernels compute the escaped
//! length and write into the caller-sized buffer.

fn escape_kind(c: u8) -> Option<u8> {
    // Returns the letter after the backslash for two-byte
    // escapes, None for \xHH, and Some(0) for literal bytes.
    match c {
        b'\n' => Some(b'n'),
        b'\r' => Some(b'r'),
        b'\t' => Some(b't'),
        0x0c => Some(b'f'),
        0x0b => Some(b'v'),
        b'\\' => Some(b'\\'),
        0x1b => Some(b'e'),
        _ if c < 32 || c > 126 => None,
        _ => Some(0),
    }
}

/// zend_compute_escaped_string_len: base length plus one extra
/// byte per two-byte escape, three per \xHH escape.
pub fn escaped_string_len(bytes: &[u8]) -> usize {
    let mut len = bytes.len();
    for &c in bytes {
        match escape_kind(c) {
            Some(0) => {}
            Some(_) => len += 1,
            None => len += 3,
        }
    }
    len
}

/// Write the escaped form into `out` (sized by
/// escaped_string_len) and return the bytes written.
pub fn write_escaped(bytes: &[u8], out: &mut [u8]) -> usize {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut y = 0;
    for &c in bytes {
        match escape_kind(c) {
            Some(0) => {
                out[y] = c;
                y += 1;
            }
            Some(letter) => {
                out[y] = b'\\';
                out[y + 1] = letter;
                y += 2;
            }
            None => {
                out[y] = b'\\';
                out[y + 1] = b'x';
                out[y + 2] = HEX[(c >> 4) as usize];
                out[y + 3] = HEX[(c & 0xf) as usize];
                y += 4;
            }
        }
    }
    y
}

#[cfg(test)]
mod tests {
    use super::{escaped_string_len, write_escaped};

    #[test]
    fn all_bytes() {
        let all: Vec<u8> = (0..=255u8).collect();
        let len = escaped_string_len(&all);
        let mut buf = vec![0u8; len];
        assert_eq!(write_escaped(&all, &mut buf), len);
        // spot checks
        let cases: &[(&[u8], &[u8])] = &[
            (b"abc", b"abc"),
            (b"a\nb", b"a\\nb"),
            (b"\\", b"\\\\"),
            (&[0x1b], b"\\e"),
            (&[0x00], b"\\x00"),
            (&[0x7f], b"\\x7F"),
            (&[0xff], b"\\xFF"),
            (&[0x0b, 0x0c], b"\\v\\f"),
            (b"~ ", b"~ "),
        ];
        for (input, expect) in cases {
            let mut buf = vec![0u8; escaped_string_len(input)];
            let n = write_escaped(input, &mut buf);
            assert_eq!(&buf[..n], *expect);
        }
    }
}
