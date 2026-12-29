#![forbid(unsafe_code)]
//! Pure image-signature sniffing for ext/gd, extracted on
//! the pure-Rust line. The adapter owns the AVIF stream
//! check; this kernel only matches the magic bytes in the
//! upstream order. Returns the PHP_GDIMG_TYPE_* value, -1
//! for data shorter than 12 bytes, or -2 when no signature
//! matched and the adapter must run its AVIF/WBM fallback.

pub const TYPE_GIF: i32 = 1;
pub const TYPE_PNG: i32 = 2;
pub const TYPE_JPG: i32 = 3;
pub const TYPE_BMP: i32 = 12;
pub const TYPE_GD2: i32 = 9;
pub const TYPE_WEBP: i32 = 11;

pub fn signature_image_type(data: &[u8]) -> i32 {
    if data.len() < 12 {
        return -1;
    }
    if &data[..3] == b"gd2" {
        TYPE_GD2
    } else if &data[..3] == [0xff, 0xd8, 0xff] {
        TYPE_JPG
    } else if &data[..8] == [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a] {
        TYPE_PNG
    } else if &data[..3] == b"GIF" {
        TYPE_GIF
    } else if &data[..2] == b"BM" {
        TYPE_BMP
    } else if &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        TYPE_WEBP
    } else {
        -2
    }
}

/// imagetypes() supported-format bitmask: GIF|JPG|PNG|
/// WBMP|XPM|WEBP|BMP|TGA (PHP_IMG_* 1/2/4/8/16/32/64/128),
/// the full set this build registers.
pub fn supported_image_types() -> i32 {
    1 | 2 | 4 | 8 | 16 | 32 | 64 | 128
}

/// RGB color component range 0..=gdRedMax/gdGreenMax/
/// gdBlueMax (255).
pub fn rgb_component_valid(value: i64) -> bool {
    (0..=255).contains(&value)
}

/// Alpha component range 0..=gdAlphaMax (127).
pub fn alpha_component_valid(value: i64) -> bool {
    (0..=127).contains(&value)
}


/// Image dimension for imagecreate/imagecreatetruecolor:
/// greater than 0 and below INT_MAX (upper bound exclusive,
/// upstream quirk).
pub fn image_size_valid(value: i64) -> bool {
    value > 0 && value < 2_147_483_647
}

/// imagetruecolortopalette ncolors range 1..=INT_MAX.
pub fn ncolors_valid(value: i64) -> bool {
    (1..=2_147_483_647).contains(&value)
}

/// imagefilledellipse width range 0..=INT_MAX.
pub fn ellipse_width_valid(value: i64) -> bool {
    (0..=2_147_483_647).contains(&value)
}

/// imagerotate degrees range INT_MIN/100..=INT_MAX/100
/// (integer division bounds, NaN passes both comparisons
/// upstream and is rejected later by libgd).
pub fn rotate_degrees_valid(degrees: f64) -> bool {
    !(degrees < -21_474_836.0 || degrees > 21_474_836.0)
}

/// Output quality range -1..=max (png 9, jpeg 100).
pub fn quality_valid(value: i64, max: i64) -> bool {
    (-1..=max).contains(&value)
}

/// imagewebp quality: only the -1 lower bound is checked.
pub fn webp_quality_valid(value: i64) -> bool {
    value >= -1
}

/// imagescale width/height must be at least 1 (no upper
/// bound checked at this site).
pub fn dimension_positive(value: i64) -> bool {
    value >= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(signature_image_type(b"GIF89a123456"), TYPE_GIF);
        assert_eq!(signature_image_type(b"GIF"), -1);
        assert_eq!(
            signature_image_type(&[0xff, 0xd8, 0xff, 0xe0, 0, 0, 0, 0, 0, 0, 0, 0]),
            TYPE_JPG
        );
        assert_eq!(
            signature_image_type(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0]),
            TYPE_PNG
        );
        assert_eq!(signature_image_type(b"BM1234567890"), TYPE_BMP);
        assert_eq!(signature_image_type(b"gd2123456789"), TYPE_GD2);
        assert_eq!(signature_image_type(b"RIFF\x24\0\0\0WEBP"), TYPE_WEBP);
        assert_eq!(signature_image_type(b"RIFF\x24\0\0\0WAVE"), -2);
        assert_eq!(signature_image_type(b"\0wbmpdata123"), -2);
        assert_eq!(signature_image_type(b""), -1);
        assert_eq!(supported_image_types(), 255);
        assert!(!rgb_component_valid(-1));
        assert!(rgb_component_valid(0));
        assert!(rgb_component_valid(255));
        assert!(!rgb_component_valid(256));
        assert!(!alpha_component_valid(-1));
        assert!(alpha_component_valid(0));
        assert!(alpha_component_valid(127));
        assert!(!alpha_component_valid(128));

        assert!(!image_size_valid(0));
        assert!(image_size_valid(1));
        assert!(image_size_valid(2_147_483_646));
        assert!(!image_size_valid(2_147_483_647));
        assert!(!ncolors_valid(0));
        assert!(ncolors_valid(2_147_483_647));
        assert!(!ncolors_valid(2_147_483_648));
        assert!(ellipse_width_valid(0));
        assert!(!ellipse_width_valid(-1));
        assert!(rotate_degrees_valid(0.0));
        assert!(rotate_degrees_valid(21_474_836.0));
        assert!(!rotate_degrees_valid(21_474_837.0));
        assert!(!rotate_degrees_valid(-21_474_837.0));
        assert!(rotate_degrees_valid(f64::NAN));
        assert!(quality_valid(-1, 9));
        assert!(quality_valid(9, 9));
        assert!(!quality_valid(10, 9));
        assert!(!quality_valid(-2, 100));
        assert!(webp_quality_valid(-1));
        assert!(webp_quality_valid(1000));
        assert!(!webp_quality_valid(-2));
        assert!(dimension_positive(1));
        assert!(!dimension_positive(0));

    }
}
