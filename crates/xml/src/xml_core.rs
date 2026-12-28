#![forbid(unsafe_code)]
//! Pure ext/xml single-byte encoding conversion predicates.

/// ISO-8859-1 encode: byte widens to the same code point.
pub fn encode_iso_8859_1(c: u8) -> u16 { c as u16 }
/// ISO-8859-1 decode: code points above 0xff become '?'.
pub fn decode_iso_8859_1(c: u16) -> u8 { if c > 0xff { b'?' } else { c as u8 } }
/// US-ASCII encode: byte widens to the same code point.
pub fn encode_us_ascii(c: u8) -> u16 { c as u16 }
/// US-ASCII decode: code points above 0x7f become '?'.
pub fn decode_us_ascii(c: u16) -> u8 { if c > 0x7f { b'?' } else { c as u8 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xml_core_vectors() {
        assert_eq!(encode_iso_8859_1(0xe9), 0xe9);
        assert_eq!(decode_iso_8859_1(0xe9), 0xe9);
        assert_eq!(decode_iso_8859_1(0xff), 0xff);
        assert_eq!(decode_iso_8859_1(0x100), b'?');
        assert_eq!(encode_us_ascii(b'A'), 0x41);
        assert_eq!(decode_us_ascii(0x7f), 0x7f);
        assert_eq!(decode_us_ascii(0x80), b'?');
        assert_eq!(decode_us_ascii(0xe9), b'?');
    }
}
