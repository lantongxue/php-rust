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
