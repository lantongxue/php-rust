//! Slice-based, incremental algorithms. The Zend ABI stays in the caller.
#![forbid(unsafe_code)]

pub mod crc;
pub mod md2;
pub mod md4;
pub mod md5;
pub mod sha1;
pub mod sha256;
pub mod sha512;
pub mod xxh3;
pub mod xxh32;
pub mod xxh64;

pub const ADLER32_INIT: u32 = 1;
pub const FNV32_INIT: u32 = 0x811c_9dc5;
pub const FNV64_INIT: u64 = 0xcbf2_9ce4_8422_2325;

#[derive(Clone, Copy)]
pub enum FnvVariant {
    One,
    OneA,
}

pub fn adler32_update(state: u32, input: &[u8]) -> u32 {
    const MODULUS: u32 = 65_521;
    let mut low = state & 0xffff;
    let mut high = state >> 16;
    // At most 5,552 bytes per reduction keeps both sums inside u32
    // for reduced accumulators. The first chunk is also safe for u32
    // states whose two input halves have not been reduced.
    for chunk in input.chunks(5_551) {
        for &byte in chunk {
            low += u32::from(byte);
            high += low;
        }
        low %= MODULUS;
        high %= MODULUS;
    }
    ((high % MODULUS) << 16) | (low % MODULUS)
}

pub fn fnv32_update(state: u32, input: &[u8], variant: FnvVariant) -> u32 {
    const PRIME: u32 = 0x0100_0193;
    match variant {
        FnvVariant::One => input.iter().fold(state, |s, &b| s.wrapping_mul(PRIME) ^ u32::from(b)),
        FnvVariant::OneA => input.iter().fold(state, |s, &b| (s ^ u32::from(b)).wrapping_mul(PRIME)),
    }
}

pub fn fnv64_update(state: u64, input: &[u8], variant: FnvVariant) -> u64 {
    const PRIME: u64 = 0x0100_0000_01b3;
    match variant {
        FnvVariant::One => input.iter().fold(state, |s, &b| s.wrapping_mul(PRIME) ^ u64::from(b)),
        FnvVariant::OneA => input.iter().fold(state, |s, &b| (s ^ u64::from(b)).wrapping_mul(PRIME)),
    }
}

pub fn joaat_update(state: u32, input: &[u8]) -> u32 {
    input.iter().fold(state, |state, &byte| {
        let state = state.wrapping_add(u32::from(byte));
        let state = state.wrapping_add(state << 10);
        state ^ (state >> 6)
    })
}

pub fn joaat_finalize(state: u32) -> u32 {
    let state = state.wrapping_add(state << 3);
    let state = state ^ (state >> 11);
    state.wrapping_add(state << 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn php_digest_vectors() {
        let input = b"hello";
        assert_eq!(adler32_update(ADLER32_INIT, input), 0x062c_0215);
        assert_eq!(fnv32_update(FNV32_INIT, input, FnvVariant::One), 0xb6fa_7167);
        assert_eq!(fnv32_update(FNV32_INIT, input, FnvVariant::OneA), 0x4f9f_2cab);
        assert_eq!(fnv64_update(FNV64_INIT, input, FnvVariant::One), 0x7b49_5389_bdbd_d4c7);
        assert_eq!(fnv64_update(FNV64_INIT, input, FnvVariant::OneA), 0xa430_d846_80aa_bd0b);
        assert_eq!(joaat_finalize(joaat_update(0, input)), 0xc8fd_181b);
    }

    #[test]
    fn updates_are_incremental_for_binary_input() {
        let input: Vec<u8> = (0..20_000).map(|index| index as u8).collect();
        let adler = input.chunks(17).fold(ADLER32_INIT, adler32_update);
        assert_eq!(adler, adler32_update(ADLER32_INIT, &input));
        let joaat = input.chunks(17).fold(0, joaat_update);
        assert_eq!(joaat_finalize(joaat), joaat_finalize(joaat_update(0, &input)));
        for variant in [FnvVariant::One, FnvVariant::OneA] {
            let fnv32 = input.chunks(17).fold(FNV32_INIT, |s, chunk| fnv32_update(s, chunk, variant));
            let fnv64 = input.chunks(17).fold(FNV64_INIT, |s, chunk| fnv64_update(s, chunk, variant));
            assert_eq!(fnv32, fnv32_update(FNV32_INIT, &input, variant));
            assert_eq!(fnv64, fnv64_update(FNV64_INIT, &input, variant));
        }
    }

    #[test]
    fn adler_does_not_overflow_on_unreduced_state() {
        let input = [255; 5_551];
        let expected = input.iter().fold(u32::MAX, |state, byte| {
            let low = ((state & 0xffff) + u32::from(*byte)) % 65_521;
            let high = ((state >> 16) + low) % 65_521;
            (high << 16) | low
        });
        assert_eq!(adler32_update(u32::MAX, &input), expected);
    }
}

pub mod murmur128;
pub mod murmur3a;

pub mod keccak;

pub mod ripemd;
pub mod whirlpool;
pub mod tiger;
pub mod snefru;
pub mod haval;
pub mod gost;
pub mod sha3;
