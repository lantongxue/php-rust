#![forbid(unsafe_code)]
//! Pure BCD conversion kernels for ext/bcmath libbcmath,
//! extracted on the pure-Rust line. Adapters own the raw
//! pointers and SIMD bulk copy; these kernels define the
//! byte-level semantics exactly as upstream.

/// One byte of `bc_copy_and_toggle_bcd`: ASCII digit <->
/// raw BCD digit is an xor with `'0'`.
pub fn toggle_bcd_byte(byte: u8) -> u8 {
    byte ^ b'0'
}

/// `bc_parse_chunk_chars`: eight raw BCD digit bytes
/// (little-endian order) folded into their numeric value
/// with the upstream SWAR reduction, wrapping included.
pub fn parse_chunk_chars(bytes: [u8; 8]) -> u64 {
    let mut tmp = u64::from_le_bytes(bytes);
    let mut lower = (tmp & 0xf000f000f000f00) >> 8;
    let mut upper = (tmp & 0xf000f000f000f).wrapping_mul(10);
    tmp = lower.wrapping_add(upper);
    lower = (tmp & 0xff000000ff0000) >> 16;
    upper = (tmp & 0xff000000ff).wrapping_mul(100);
    tmp = lower.wrapping_add(upper);
    lower = (tmp & 0xffff00000000) >> 32;
    upper = (tmp & 0xffff).wrapping_mul(10000);
    lower.wrapping_add(upper)
}

/// `bc_write_bcd_representation`: a value below 10000 as
/// four raw BCD digit bytes, most significant first. The
/// upstream LUT/expand construction is reproduced through
/// its result; callers guarantee the range as upstream does.
pub fn write_bcd_representation(value: u32) -> [u8; 4] {
    let upper = value / 100;
    let lower = value % 100;
    [
        (upper / 10) as u8,
        (upper % 10) as u8,
        (lower / 10) as u8,
        (lower % 10) as u8,
    ]
}

/// Upstream bcmath_check_scale range: 0..=INT_MAX.
pub fn scale_valid(scale: i64) -> bool {
    (0..=2147483647).contains(&scale)
}

/// Upstream bcmath_check_precision range: only the upper
/// bound is checked (ZEND_LONG_MIN..=INT_MAX), negative
/// precision is accepted upstream.
pub fn precision_valid(precision: i64) -> bool {
    precision <= 2147483647
}

#[derive(Debug, PartialEq, Eq)]
pub enum PowError {
    DivideByZero,
    Overflow,
}

/// Upstream bc_pow_err status classification:
/// BC_RAISE_STATUS_DIVIDE_BY_ZERO (4) is the negative power
/// of zero, the three overflow statuses (1 len, 2 scale,
/// 3 fulllen) share the exponent-too-large error; OK (0)
/// and any other status reach the adapter's unreachable.
pub fn pow_error(status: u32) -> Option<PowError> {
    match status {
        4 => Some(PowError::DivideByZero),
        1 | 2 | 3 => Some(PowError::Overflow),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(toggle_bcd_byte(b'0'), 0);
        assert_eq!(toggle_bcd_byte(b'9'), 9);
        assert_eq!(toggle_bcd_byte(5), b'5');
        assert_eq!(parse_chunk_chars([0; 8]), 0);
        assert_eq!(parse_chunk_chars([1, 2, 3, 4, 5, 6, 7, 8]), 12345678);
        assert_eq!(parse_chunk_chars([9; 8]), 99999999);
        assert_eq!(parse_chunk_chars([0, 0, 0, 0, 0, 0, 0, 1]), 1);
        assert_eq!(write_bcd_representation(0), [0, 0, 0, 0]);
        assert_eq!(write_bcd_representation(1234), [1, 2, 3, 4]);
        assert_eq!(write_bcd_representation(9999), [9, 9, 9, 9]);
        assert_eq!(write_bcd_representation(5), [0, 0, 0, 5]);
        // round trip through the chunk parser's low half
        let b = write_bcd_representation(4071);
        assert_eq!(
            parse_chunk_chars([0, 0, 0, 0, b[0], b[1], b[2], b[3]]),
            4071
        );
        assert!(scale_valid(0));
        assert!(scale_valid(2147483647));
        assert!(!scale_valid(-1));
        assert!(!scale_valid(2147483648));
        assert!(precision_valid(0));
        assert!(precision_valid(-2147483648));
        assert!(precision_valid(i64::MIN));
        assert!(precision_valid(2147483647));
        assert!(!precision_valid(2147483648));
        assert_eq!(pow_error(4), Some(PowError::DivideByZero));
        assert_eq!(pow_error(1), Some(PowError::Overflow));
        assert_eq!(pow_error(2), Some(PowError::Overflow));
        assert_eq!(pow_error(3), Some(PowError::Overflow));
        assert_eq!(pow_error(0), None);
        assert_eq!(pow_error(5), None);
    }
}
