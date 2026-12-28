#![forbid(unsafe_code)]
//! Pure long-encoding decision for ext/igbinary, extracted
//! on the pure-Rust line. The adapter owns the output buffer;
//! this kernel picks the type code and magnitude exactly as
//! upstream `igbinary_serialize_long`.

/// Encoding chosen for one signed long: igbinary type code,
/// unsigned magnitude, and payload width in bytes.
#[derive(Debug, PartialEq, Eq)]
pub struct LongEncoding {
    pub type_code: u8,
    pub magnitude: u64,
    pub width: u8,
}

/// Sign/magnitude split with the smallest of the 8/16/32/64
/// payload widths; type codes 6/7, 8/9, 10/11, 32/33 for
/// positive/negative at each width, as upstream.
pub fn encode_long(value: i64) -> LongEncoding {
    let positive = value >= 0;
    let magnitude = if positive {
        value as u64
    } else {
        (value as u64).wrapping_neg()
    };
    let (type_code, width) = if magnitude <= 0xff {
        (if positive { 6 } else { 7 }, 1)
    } else if magnitude <= 0xffff {
        (if positive { 8 } else { 9 }, 2)
    } else if magnitude <= 0xffffffff {
        (if positive { 10 } else { 11 }, 4)
    } else {
        (if positive { 32 } else { 33 }, 8)
    };
    LongEncoding {
        type_code,
        magnitude,
        width,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(
            encode_long(0),
            LongEncoding { type_code: 6, magnitude: 0, width: 1 }
        );
        assert_eq!(encode_long(255).type_code, 6);
        assert_eq!(encode_long(256).type_code, 8);
        assert_eq!(encode_long(-255).type_code, 7);
        assert_eq!(encode_long(-256).type_code, 9);
        assert_eq!(encode_long(65535).width, 2);
        assert_eq!(encode_long(65536).type_code, 10);
        assert_eq!(encode_long(-4294967295).type_code, 11);
        assert_eq!(encode_long(4294967296).type_code, 32);
        assert_eq!(encode_long(i64::MIN).type_code, 33);
        assert_eq!(encode_long(i64::MIN).magnitude, 1u64 << 63);
        assert_eq!(encode_long(-1).magnitude, 1);
    }
}
