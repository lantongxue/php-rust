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

#[derive(Debug, PartialEq, Eq)]
pub enum HkdfLength {
    Negative,
    Default,
    TooLarge,
    Explicit,
}

/// Upstream hash_hkdf length classification: negative is
/// an error, zero selects the digest size, above
/// digest_size * 255 is an error, anything else is the
/// explicit output length.
pub fn hkdf_length(length: i64, digest_size: usize) -> HkdfLength {
    if length < 0 {
        HkdfLength::Negative
    } else if length == 0 {
        HkdfLength::Default
    } else if length > digest_size.wrapping_mul(255) as i64 {
        HkdfLength::TooLarge
    } else {
        HkdfLength::Explicit
    }
}

/// Upstream hash_pbkdf2 salt length bound: at most
/// INT_MAX - 4 bytes.
pub fn pbkdf2_salt_valid(salt_len: usize) -> bool {
    salt_len <= (2147483647 - 4) as usize
}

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
        assert_eq!(hkdf_length(-1, 32), HkdfLength::Negative);
        assert_eq!(hkdf_length(0, 32), HkdfLength::Default);
        assert_eq!(hkdf_length(1, 32), HkdfLength::Explicit);
        assert_eq!(hkdf_length(32 * 255, 32), HkdfLength::Explicit);
        assert_eq!(hkdf_length(32 * 255 + 1, 32), HkdfLength::TooLarge);
        assert!(pbkdf2_salt_valid(0));
        assert!(pbkdf2_salt_valid(2147483643));
        assert!(!pbkdf2_salt_valid(2147483644));
    }
}
