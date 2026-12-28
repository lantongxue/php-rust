#![forbid(unsafe_code)]
//! Pure cdb byte packing and hash for ext/dba, extracted on
//! the pure-Rust line. Adapters own the raw pointers; this
//! kernel only converts between u32 values and their
//! little-endian cdb byte form and runs the djb-style hash.

/// Little-endian 4-byte form written by `uint32_pack`.
pub fn pack_le(value: u32) -> [u8; 4] {
    value.to_le_bytes()
}

/// Inverse of [`pack_le`], as read by `uint32_unpack`.
pub fn unpack_le(bytes: [u8; 4]) -> u32 {
    u32::from_le_bytes(bytes)
}

/// cdb hash: start 5381, `h = h + (h << 5) ^ byte` with
/// wrapping u32 arithmetic, exactly as upstream.
pub fn cdb_hash(bytes: &[u8]) -> u32 {
    let mut h: u32 = 5381;
    for &b in bytes {
        h = h.wrapping_add(h << 5) ^ b as u32;
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(pack_le(0), [0, 0, 0, 0]);
        assert_eq!(pack_le(0x04030201), [1, 2, 3, 4]);
        assert_eq!(pack_le(u32::MAX), [0xff; 4]);
        assert_eq!(unpack_le([1, 2, 3, 4]), 0x04030201);
        assert_eq!(unpack_le(pack_le(0xdeadbeef)), 0xdeadbeef);
        assert_eq!(cdb_hash(b""), 5381);
        assert_eq!(cdb_hash(b"a"), 5381u32.wrapping_add(5381 << 5) ^ 97);
        // djb2 xor variant known value for "abc"
        let mut h = 5381u32;
        for b in b"abc" {
            h = h.wrapping_add(h << 5) ^ *b as u32;
        }
        assert_eq!(cdb_hash(b"abc"), h);
        assert_ne!(cdb_hash(b"abc"), cdb_hash(b"abd"));
    }
}
