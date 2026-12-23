#![forbid(unsafe_code)]

//! Safe kernels for ext/standard pack.c byte-order helpers. The
//! unsafe adapters in ext_standard_pack.rs keep the original
//! php_pack_* signatures and hand plain values/slices in here.
//! `is_little_endian` keeps the C meaning at the call sites: the
//! value is byte-reversed when it is false (big-endian format on
//! this little-endian host path).

pub fn reverse_int16(arg: u16) -> u16 {
    arg.swap_bytes()
}

pub fn reverse_int32(arg: u32) -> u32 {
    arg.swap_bytes()
}

pub fn reverse_int64(arg: u64) -> u64 {
    arg.swap_bytes()
}

/// php_pack_copy_float write core.
pub fn copy_float(is_little_endian: bool, dst: &mut [u8], f: f32) {
    let mut bits = f.to_bits();
    if !is_little_endian {
        bits = reverse_int32(bits);
    }
    dst[..4].copy_from_slice(&bits.to_ne_bytes());
}

/// php_pack_copy_double write core.
pub fn copy_double(is_little_endian: bool, dst: &mut [u8], d: f64) {
    let mut bits = d.to_bits();
    if !is_little_endian {
        bits = reverse_int64(bits);
    }
    dst[..8].copy_from_slice(&bits.to_ne_bytes());
}

/// php_pack_parse_float read core.
pub fn parse_float(is_little_endian: bool, src: &[u8]) -> f32 {
    let mut bits = u32::from_ne_bytes(src[..4].try_into().unwrap());
    if !is_little_endian {
        bits = reverse_int32(bits);
    }
    f32::from_bits(bits)
}

/// php_pack_parse_double read core.
pub fn parse_double(is_little_endian: bool, src: &[u8]) -> f64 {
    let mut bits = u64::from_ne_bytes(src[..8].try_into().unwrap());
    if !is_little_endian {
        bits = reverse_int64(bits);
    }
    f64::from_bits(bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_and_float_roundtrip() {
        assert_eq!(reverse_int16(0x1234), 0x3412);
        assert_eq!(reverse_int32(0x12345678), 0x78563412);
        assert_eq!(reverse_int64(0x0123456789abcdef), 0xefcdab8967452301);
        for le in [true, false] {
            let mut buf = [0u8; 8];
            copy_float(le, &mut buf, 1.5);
            assert_eq!(parse_float(le, &buf), 1.5);
            copy_double(le, &mut buf, -2.25);
            assert_eq!(parse_double(le, &buf), -2.25);
        }
        // big-endian format bytes for 1.0f32 / 1.0f64
        let mut buf = [0u8; 8];
        copy_float(false, &mut buf, 1.0);
        assert_eq!(&buf[..4], &[0x3f, 0x80, 0, 0]);
        copy_double(false, &mut buf, 1.0);
        assert_eq!(&buf, &[0x3f, 0xf0, 0, 0, 0, 0, 0, 0]);
        copy_float(true, &mut buf, 1.0);
        assert_eq!(&buf[..4], &[0, 0, 0x80, 0x3f]);
    }
}
