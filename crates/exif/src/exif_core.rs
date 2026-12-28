#![forbid(unsafe_code)]
//! Pure endian byte-order logic for ext/exif, extracted on the
//! pure-Rust line. Adapters own the raw-pointer dereference;
//! this kernel only converts bytes, preserving upstream
//! motorola (big-endian) vs intel (little-endian) semantics.

pub fn jpg_get16(b: &[u8; 2]) -> i32 {
    ((b[0] as i32) << 8) | b[1] as i32
}

pub fn ifd_get16u(b: &[u8; 2], motorola: bool) -> i32 {
    if motorola {
        jpg_get16(b)
    } else {
        ((b[1] as i32) << 8) | b[0] as i32
    }
}

pub fn ifd_get32u(b: &[u8; 4], motorola: bool) -> u32 {
    if motorola {
        u32::from_be_bytes(*b)
    } else {
        u32::from_le_bytes(*b)
    }
}

pub fn ifd_get64u(b: &[u8; 8], motorola: bool) -> u64 {
    if motorola {
        u64::from_be_bytes(*b)
    } else {
        u64::from_le_bytes(*b)
    }
}

pub fn ifd_set16u(value: u32, motorola: bool) -> [u8; 2] {
    let v = value as u16;
    if motorola {
        v.to_be_bytes()
    } else {
        v.to_le_bytes()
    }
}

pub fn ifd_set32u(value: usize, motorola: bool) -> [u8; 4] {
    let v = value as u32;
    if motorola {
        v.to_be_bytes()
    } else {
        v.to_le_bytes()
    }
}

/// Upstream php_ifd_get_float/double always read little-endian.
pub fn ifd_get_float(b: &[u8; 4]) -> f32 {
    f32::from_bits(ifd_get32u(b, false))
}

pub fn ifd_get_double(b: &[u8; 8]) -> f64 {
    f64::from_bits(ifd_get64u(b, false))
}

/// php_tiff_bytes_per_format: TIFF field type 0..=13 byte
/// width (0 unused, 13 IFD); callers bounds-check format
/// against NUM_FORMATS first, out-of-range yields 0.
pub fn tiff_bytes_per_format(format: i32) -> i32 {
    const TABLE: [i32; 14] = [0, 1, 1, 2, 4, 8, 1, 1, 2, 4, 8, 4, 8, 1];
    if (0..14).contains(&format) {
        TABLE[format as usize]
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(jpg_get16(&[0x12, 0x34]), 0x1234);
        assert_eq!(ifd_get16u(&[0x12, 0x34], true), 0x1234);
        assert_eq!(ifd_get16u(&[0x12, 0x34], false), 0x3412);
        assert_eq!(ifd_get32u(&[1, 2, 3, 4], true), 0x01020304);
        assert_eq!(ifd_get32u(&[1, 2, 3, 4], false), 0x04030201);
        assert_eq!(ifd_get64u(&[1, 2, 3, 4, 5, 6, 7, 8], true), 0x0102030405060708);
        assert_eq!(ifd_get64u(&[1, 2, 3, 4, 5, 6, 7, 8], false), 0x0807060504030201);
        assert_eq!(ifd_set16u(0x1234, true), [0x12, 0x34]);
        assert_eq!(ifd_set16u(0x1234, false), [0x34, 0x12]);
        assert_eq!(ifd_set32u(0x01020304, true), [1, 2, 3, 4]);
        assert_eq!(ifd_set32u(0x01020304, false), [4, 3, 2, 1]);
        assert_eq!(ifd_get_float(&1.5f32.to_le_bytes()), 1.5);
        assert_eq!(ifd_get_double(&1.5f64.to_le_bytes()), 1.5);
        assert_eq!(tiff_bytes_per_format(0), 0);
        assert_eq!(tiff_bytes_per_format(1), 1);
        assert_eq!(tiff_bytes_per_format(3), 2);
        assert_eq!(tiff_bytes_per_format(5), 8);
        assert_eq!(tiff_bytes_per_format(11), 4);
        assert_eq!(tiff_bytes_per_format(13), 1);
        assert_eq!(tiff_bytes_per_format(14), 0);
        assert_eq!(tiff_bytes_per_format(-1), 0);
    }
}
