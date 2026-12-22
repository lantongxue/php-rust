//! Fixed-width, scalar XXH3 mixing primitives.

#[inline]
pub fn fold_product(lhs: u64, rhs: u64) -> u64 {
    let product = u128::from(lhs) * u128::from(rhs);
    product as u64 ^ (product >> 64) as u64
}

#[inline]
pub fn avalanche(value: u64) -> u64 {
    let mixed = (value ^ (value >> 37)).wrapping_mul(0x1656_6791_9e37_79f9);
    mixed ^ (mixed >> 32)
}

#[inline]
pub fn rrmxmx(value: u64, len: u64) -> u64 {
    const PRIME: u64 = 0x9fb2_1c65_1e98_df25;
    let mixed = (value ^ value.rotate_left(49) ^ value.rotate_left(24)).wrapping_mul(PRIME);
    let mixed = (mixed ^ (mixed >> 35).wrapping_add(len)).wrapping_mul(PRIME);
    mixed ^ (mixed >> 28)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_above_c_long_width_are_preserved() {
        assert_eq!(avalanche(0xfedc_ba98_7654_3210), 0x9baa_8927_49d1_0883);
        assert_eq!(rrmxmx(0xfedc_ba98_7654_3210, 7), 0x2034_976a_3644_ad41);
        assert_eq!(
            fold_product(0xfedc_ba98_7654_3210, 0x9e37_79b1_85eb_ca87),
            0xd3e2_4b9c_257c_e7f5,
        );
        assert_eq!(fold_product(u64::MAX, u64::MAX), u64::MAX);
    }
}

/// XXH3_accumulate_512 scalar kernel (replaces the SSE2 path,
/// whose aligned __m128i dereferences segfaulted on the
/// 8-aligned accumulator): for each 64-bit lane, xor with the
/// secret, add the low*high 32-bit product to the lane and
/// the raw data to the neighbouring lane.
pub fn accumulate_512(acc: &mut [u64; 8], input: &[u8; 64], secret: &[u8; 64]) {
    for i in 0..8 {
        let data = u64::from_le_bytes(input[i * 8..i * 8 + 8].try_into().unwrap());
        let key = u64::from_le_bytes(secret[i * 8..i * 8 + 8].try_into().unwrap());
        let data_key = data ^ key;
        acc[i ^ 1] = acc[i ^ 1].wrapping_add(data);
        acc[i] = acc[i].wrapping_add(
            (data_key & 0xffff_ffff).wrapping_mul(data_key >> 32),
        );
    }
}

/// XXH3_scrambleAcc scalar kernel.
pub fn scramble_acc(acc: &mut [u64; 8], secret: &[u8; 64]) {
    for i in 0..8 {
        let key = u64::from_le_bytes(secret[i * 8..i * 8 + 8].try_into().unwrap());
        let data_key = (acc[i] ^ (acc[i] >> 47)) ^ key;
        acc[i] = data_key.wrapping_mul(0x9E37_79B1);
    }
}
