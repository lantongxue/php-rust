#![forbid(unsafe_code)]
//! Pure hash hex-encoding predicates.

/// Lowercase hex digit for a nibble; values above 15 wrap by mask,
/// matching the upstream table indexing after shift/mask.
pub fn hex_digit(nibble: u8) -> u8 {
    b"0123456789abcdef"[(nibble & 0xf) as usize]
}

/// High nibble digit of a byte.
pub fn hex_hi(byte: u8) -> u8 { hex_digit(byte >> 4) }
/// Low nibble digit of a byte.
pub fn hex_lo(byte: u8) -> u8 { hex_digit(byte) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_core_vectors() {
        assert_eq!(hex_hi(0xab), b'a');
        assert_eq!(hex_lo(0xab), b'b');
        assert_eq!(hex_hi(0x00), b'0');
        assert_eq!(hex_lo(0xff), b'f');
        assert_eq!(hex_digit(0x1a), b'a');
    }
}
