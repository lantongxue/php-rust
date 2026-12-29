#![forbid(unsafe_code)]
//! Pure imagick thumbnail-dimension and channel-map logic.

/// Round half away from zero (upstream im_round_helper).
pub fn round_helper(value: f64) -> f64 {
    if value >= 0.0 {
        (value + 0.5).floor()
    } else {
        (value - 0.5).ceil()
    }
}

fn scale(value: f64, legacy: bool) -> i64 {
    if legacy {
        value as i64
    } else {
        round_helper(value) as i64
    }
}

/// php_imagick_thumbnail_dimensions arithmetic: returns
/// Some((new_width, new_height)) or None for the upstream false
/// cases (bestfit with a non-positive desired side, or both
/// desired sides non-positive without bestfit). Exact-size and
/// ratio-equality shortcuts and the bestfit minimum-1 clamp are
/// kept; the non-bestfit path has no clamp upstream.
pub fn thumbnail_dimensions(
    orig_width: i64,
    orig_height: i64,
    bestfit: bool,
    desired_width: i64,
    desired_height: i64,
    legacy: bool,
) -> Option<(i64, i64)> {
    if orig_width == desired_width && orig_height == desired_height {
        return Some((desired_width, desired_height));
    }
    if bestfit {
        if desired_width <= 0 || desired_height <= 0 {
            return None;
        }
        let ratio_x = desired_width as f64 / orig_width as f64;
        let ratio_y = desired_height as f64 / orig_height as f64;
        let (mut new_width, mut new_height);
        if ratio_x == ratio_y {
            new_width = desired_width;
            new_height = desired_height;
        } else if ratio_x < ratio_y {
            new_width = desired_width;
            new_height = scale(ratio_x * orig_height as f64, legacy);
        } else {
            new_height = desired_height;
            new_width = scale(ratio_y * orig_width as f64, legacy);
        }
        if new_width < 1 {
            new_width = 1;
        }
        if new_height < 1 {
            new_height = 1;
        }
        Some((new_width, new_height))
    } else {
        if desired_width <= 0 && desired_height <= 0 {
            return None;
        }
        if desired_width <= 0 || desired_height <= 0 {
            if desired_width <= 0 {
                let ratio = orig_height as f64 / desired_height as f64;
                Some((scale(orig_width as f64 / ratio, legacy), desired_height))
            } else {
                let ratio = orig_width as f64 / desired_width as f64;
                Some((desired_width, scale(orig_height as f64 / ratio, legacy)))
            }
        } else {
            Some((desired_width, desired_height))
        }
    }
}

/// php_imagick_validate_map: every byte must be in RGBAOCYMKIP;
/// the empty map is valid upstream.
pub fn validate_map(map: &[u8]) -> bool {
    map.iter().all(|b| b"RGBAOCYMKIP".contains(b))
}


/// import/exportImagePixels region validation: 0 = ok,
/// 1 = negative coordinates, 2 = non-positive width/height.
/// Coordinates are checked first upstream.
pub fn pixel_region_error(x: i64, y: i64, width: i64, height: i64) -> u8 {
    if x < 0 || y < 0 {
        1
    } else if width <= 0 || height <= 0 {
        2
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imagick_core_vectors() {
        assert_eq!(round_helper(2.5), 3.0);
        assert_eq!(round_helper(-2.5), -3.0);
        assert_eq!(round_helper(2.4), 2.0);
        assert_eq!(thumbnail_dimensions(100, 50, true, 100, 50, false), Some((100, 50)));
        assert_eq!(thumbnail_dimensions(100, 50, true, 50, 50, false), Some((50, 25)));
        assert_eq!(thumbnail_dimensions(100, 50, true, 200, 50, false), Some((100, 50)));
        assert_eq!(thumbnail_dimensions(100, 50, true, 0, 50, false), None);
        assert_eq!(thumbnail_dimensions(100, 50, false, 0, 0, false), None);
        assert_eq!(thumbnail_dimensions(100, 50, false, 0, 25, false), Some((50, 25)));
        assert_eq!(thumbnail_dimensions(100, 50, false, 25, 0, false), Some((25, 13)));
        assert_eq!(thumbnail_dimensions(100, 50, false, 25, 0, true), Some((25, 12)));
        assert_eq!(thumbnail_dimensions(100, 50, false, 30, 30, false), Some((30, 30)));
        assert_eq!(thumbnail_dimensions(1000, 1, true, 10, 10, false), Some((10, 1)));
        assert!(validate_map(b"RGB"));
        assert!(validate_map(b"RGBAOCYMKIP"));
        assert!(validate_map(b""));
        assert!(!validate_map(b"RGBX"));
        assert!(!validate_map(b"rgb"));
        assert_eq!(pixel_region_error(0, 0, 1, 1), 0);
        assert_eq!(pixel_region_error(-1, 0, 1, 1), 1);
        assert_eq!(pixel_region_error(0, -1, 0, 0), 1);
        assert_eq!(pixel_region_error(0, 0, 0, 1), 2);
        assert_eq!(pixel_region_error(0, 0, 1, -5), 2);
    }
}
