#![forbid(unsafe_code)]

//! Safe byte-codec kernels for ext/standard string functions.
//! The unsafe adapters in src/ext_standard_string.rs own the
//! zend_string allocation and hand plain slices in here.

const HEX: &[u8; 16] = b"0123456789abcdef";

/// bin2hex core: `out` must be exactly `2 * input.len()` bytes.
pub fn hex_encode(input: &[u8], out: &mut [u8]) {
    debug_assert_eq!(out.len(), input.len() * 2);
    for (i, &byte) in input.iter().enumerate() {
        out[2 * i] = HEX[(byte >> 4) as usize];
        out[2 * i + 1] = HEX[(byte & 0x0f) as usize];
    }
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// hex2bin core: `input` must be even length, `out` exactly
/// `input.len() / 2` bytes. Returns false on the first
/// non-hexadecimal byte, matching php_hex2bin's NULL return.
pub fn hex_decode(input: &[u8], out: &mut [u8]) -> bool {
    debug_assert_eq!(input.len() % 2, 0);
    debug_assert_eq!(out.len(), input.len() / 2);
    for (i, pair) in input.chunks_exact(2).enumerate() {
        let hi = match hex_value(pair[0]) {
            Some(v) => v,
            None => return false,
        };
        let lo = match hex_value(pair[1]) {
            Some(v) => v,
            None => return false,
        };
        out[i] = (hi << 4) | lo;
    }
    true
}

/// str_rot13 core.
pub fn rot13(input: &[u8], out: &mut [u8]) {
    debug_assert_eq!(out.len(), input.len());
    for (dst, &byte) in out.iter_mut().zip(input.iter()) {
        *dst = match byte {
            b'a'..=b'm' | b'A'..=b'M' => byte + 13,
            b'n'..=b'z' | b'N'..=b'Z' => byte - 13,
            _ => byte,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let input = [0x00u8, 0x01, 0xab, 0xcd, 0xef, 0xff, b'a', b'\n'];
        let mut encoded = [0u8; 16];
        hex_encode(&input, &mut encoded);
        assert_eq!(&encoded, b"0001abcdefff610a");
        let mut decoded = [0u8; 8];
        assert!(hex_decode(&encoded, &mut decoded));
        assert_eq!(decoded, input);
        // uppercase accepted
        assert!(hex_decode(b"ABCD", &mut decoded[..2]));
        assert_eq!(&decoded[..2], &[0xab, 0xcd]);
    }

    #[test]
    fn hex_decode_rejects_non_hex() {
        let mut out = [0u8; 2];
        assert!(!hex_decode(b"zz11", &mut out));
        assert!(!hex_decode(b"11zz", &mut out));
        assert!(!hex_decode(b"1g11", &mut out));
    }

    #[test]
    fn rot13_cases() {
        let mut out = [0u8; 13];
        rot13(b"Hello, World!", &mut out);
        assert_eq!(&out, b"Uryyb, Jbeyq!");
        let mut back = [0u8; 13];
        rot13(&out, &mut back);
        assert_eq!(&back, b"Hello, World!");
    }
}
