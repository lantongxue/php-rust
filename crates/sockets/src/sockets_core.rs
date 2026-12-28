#![forbid(unsafe_code)]
//! Pure sockets conversion range predicates. Native type limits
//! and round-trip values are passed in by the adapter.

/// Native int bounds check.
pub fn int_out_of_bounds(lval: i64, min: i64, max: i64) -> bool {
    lval > max || lval < min
}

/// Unsigned 32-bit bounds, only checked when zend_long is wider
/// than uint32_t (upstream sizeof guard).
pub fn uint32_out_of_bounds(lval: i64, long_is_wider: bool) -> bool {
    long_is_wider && (lval < 0 || lval > 0xffff_ffff)
}

/// Network-order uint16 bounds.
pub fn net_uint16_out_of_bounds(lval: i64) -> bool {
    lval < 0 || lval > 0xffff
}

/// sa_family_t bounds against its maximum value.
pub fn sa_family_out_of_bounds(lval: i64, max: i64) -> bool {
    lval < 0 || lval > max
}

/// pid_t bounds: non-negative and survives the native round trip.
pub fn pid_out_of_bounds(lval: i64, roundtrip: i64) -> bool {
    lval < 0 || roundtrip != lval
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sockets_core_vectors() {
        assert!(!int_out_of_bounds(2147483647, -2147483648, 2147483647));
        assert!(int_out_of_bounds(2147483648, -2147483648, 2147483647));
        assert!(int_out_of_bounds(-2147483649, -2147483648, 2147483647));
        assert!(!uint32_out_of_bounds(4294967295, true));
        assert!(uint32_out_of_bounds(4294967296, true));
        assert!(uint32_out_of_bounds(-1, true));
        assert!(!uint32_out_of_bounds(-1, false));
        assert!(!net_uint16_out_of_bounds(65535));
        assert!(net_uint16_out_of_bounds(65536));
        assert!(net_uint16_out_of_bounds(-1));
        assert!(!sa_family_out_of_bounds(65535, 65535));
        assert!(sa_family_out_of_bounds(65536, 65535));
        assert!(sa_family_out_of_bounds(-1, 65535));
        assert!(!pid_out_of_bounds(1234, 1234));
        assert!(pid_out_of_bounds(-1, -1));
        assert!(pid_out_of_bounds(4294967296, 0));
    }
}
