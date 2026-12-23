#![forbid(unsafe_code)]

//! Safe kernels for ext/standard math.c. The unsafe adapters in
//! ext_standard_math.rs own zend_string allocation, locale/libc
//! formatting calls and overflow-checked sizing, and hand plain
//! slices/values in here.

/// number_format write core shared by _php_math_number_format_ex
/// (float path: `integral`/`fraction` split at the locale decimal
/// point of the %.*F rendering) and _php_math_number_format_long
/// (integer path: `fraction` empty). Writes
/// `[-]grouped-integral[dec_point fraction zero-padded to
/// `decimals`]` plus a NUL terminator into `out`, which the
/// adapter sized with the original zend_safe_addmult arithmetic,
/// and returns the length without the terminator. A `None`
/// separator/point mirrors the C NULL pointer (no grouping, no
/// decimal point); `decimals == 0` writes no fraction at all.
pub fn write_number_format(
    integral: &[u8],
    fraction: &[u8],
    decimals: usize,
    dec_point: Option<&[u8]>,
    thousand_sep: Option<&[u8]>,
    negative: bool,
    out: &mut [u8],
) -> usize {
    let mut pos = 0usize;
    let put = |out: &mut [u8], bytes: &[u8], pos: &mut usize| {
        out[*pos..*pos + bytes.len()].copy_from_slice(bytes);
        *pos += bytes.len();
    };
    if negative {
        put(out, b"-", &mut pos);
    }
    for (i, &digit) in integral.iter().enumerate() {
        if let Some(sep) = thousand_sep {
            if i > 0 && (integral.len() - i) % 3 == 0 {
                put(out, sep, &mut pos);
            }
        }
        put(out, &[digit], &mut pos);
    }
    if decimals != 0 {
        if let Some(point) = dec_point {
            put(out, point, &mut pos);
        }
        put(out, fraction, &mut pos);
        for _ in fraction.len()..decimals {
            put(out, b"0", &mut pos);
        }
    }
    out[pos] = 0;
    pos
}

/// php_intpow10 core: exact powers table to 1e22, libm pow beyond
/// (f64::powf is the same libm call the C original makes).
pub fn intpow10(power: i32) -> f64 {
    const POWERS: [f64; 23] = [
        1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15,
        1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
    ];
    if !(0..=22).contains(&power) {
        return 10f64.powf(f64::from(power));
    }
    POWERS[power as usize]
}

fn round_basic_edge_case(integral: f64, exponent: f64, places: i32) -> f64 {
    if places > 0 {
        ((integral + 0.5f64.copysign(integral)) / exponent).abs()
    } else {
        ((integral + 0.5f64.copysign(integral)) * exponent).abs()
    }
}

fn round_zero_edge_case(integral: f64, exponent: f64, places: i32) -> f64 {
    if places > 0 {
        (integral / exponent).abs()
    } else {
        (integral * exponent).abs()
    }
}

/// php_round_helper core. Mode values are the PHP_ROUND_* constants
/// (1 half-up, 2 half-down, 3 half-even, 4 half-odd, 5 ceiling,
/// 6 floor, 7 toward-zero, 8 away-from-zero); the adapter keeps
/// the C unreachable for anything else by construction of callers.
pub fn round_helper(integral: f64, value: f64, exponent: f64, places: i32, mode: i32) -> f64 {
    let value_abs = value.abs();
    match mode {
        1 => {
            if value_abs >= round_basic_edge_case(integral, exponent, places) {
                integral + 1.0f64.copysign(integral)
            } else {
                integral
            }
        }
        2 => {
            if value_abs > round_basic_edge_case(integral, exponent, places) {
                integral + 1.0f64.copysign(integral)
            } else {
                integral
            }
        }
        5 => {
            if value > 0.0 && value_abs > round_zero_edge_case(integral, exponent, places) {
                integral + 1.0
            } else {
                integral
            }
        }
        6 => {
            if value < 0.0 && value_abs > round_zero_edge_case(integral, exponent, places) {
                integral - 1.0
            } else {
                integral
            }
        }
        7 => integral,
        8 => {
            if value_abs > round_zero_edge_case(integral, exponent, places) {
                integral + 1.0f64.copysign(integral)
            } else {
                integral
            }
        }
        3 => {
            let edge = round_basic_edge_case(integral, exponent, places);
            if value_abs > edge
                || (value_abs == edge && integral % 2.0 != 0.0)
            {
                integral + 1.0f64.copysign(integral)
            } else {
                integral
            }
        }
        4 => {
            let edge = round_basic_edge_case(integral, exponent, places);
            if value_abs > edge
                || (value_abs == edge && integral % 2.0 == 0.0)
            {
                integral + 1.0f64.copysign(integral)
            } else {
                integral
            }
        }
        _ => integral,
    }
}

/// _php_math_round core. `rescale_large` is the adapter's
/// snprintf("%15fe%d") + zend_strtod path for |places| >= 23,
/// which stays in the adapter (locale/format machinery); it
/// receives (tmp_value, places) and returns the rescaled value
/// or the original value on non-finite results, exactly as the
/// C original falls back.
pub fn math_round(
    value: f64,
    mut places: i32,
    mode: i32,
    rescale_large: impl FnOnce(f64, i32) -> f64,
) -> f64 {
    if !value.is_finite() || value == 0.0 {
        return value;
    }
    if places == 0 && value == value.trunc() {
        return value;
    }
    places = places.max(i32::MIN + 1);
    let exponent = intpow10(places.abs());
    let (mut tmp_value, tmp_value2) = if value >= 0.0 {
        let t = if places > 0 {
            (value * exponent).floor()
        } else {
            (value / exponent).floor()
        };
        (t, t + 1.0)
    } else {
        let t = if places > 0 {
            (value * exponent).ceil()
        } else {
            (value / exponent).ceil()
        };
        (t, t - 1.0)
    };
    if (if places > 0 {
        tmp_value2 / exponent
    } else {
        tmp_value2 * exponent
    }) == value
    {
        tmp_value = tmp_value2;
    }
    if tmp_value.abs() >= 1e16 {
        return value;
    }
    tmp_value = round_helper(tmp_value, value, exponent, places, mode);
    if places.abs() < 23 {
        if places > 0 {
            tmp_value / exponent
        } else {
            tmp_value * exponent
        }
    } else {
        rescale_large(tmp_value, places)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(
        integral: &[u8],
        fraction: &[u8],
        decimals: usize,
        dec_point: Option<&[u8]>,
        thousand_sep: Option<&[u8]>,
        negative: bool,
    ) -> Vec<u8> {
        let mut buf = vec![0u8; 128];
        let len = write_number_format(
            integral,
            fraction,
            decimals,
            dec_point,
            thousand_sep,
            negative,
            &mut buf,
        );
        assert_eq!(buf[len], 0);
        buf[..len].to_vec()
    }

    #[test]
    fn number_format_grouping_and_padding() {
        // Oracle-measured shapes: number_format(1234567.891, 2),
        // number_format(-1234.5, 2, ',', ' '), integer path
        // number_format(1234567, 2), no-separator and
        // no-decimal-point variants.
        assert_eq!(
            render(b"1234567", b"89", 2, Some(b"."), Some(b","), false),
            b"1,234,567.89"
        );
        assert_eq!(
            render(b"1234", b"50", 2, Some(b","), Some(b" "), true),
            b"-1 234,50"
        );
        assert_eq!(
            render(b"1234567", b"", 2, Some(b"."), Some(b","), false),
            b"1,234,567.00"
        );
        assert_eq!(
            render(b"1234567", b"89", 2, Some(b"."), None, false),
            b"1234567.89"
        );
        assert_eq!(
            render(b"1234567", b"89", 2, None, Some(b","), false),
            b"1,234,56789"
        );
        assert_eq!(
            render(b"100", b"", 0, Some(b"."), Some(b","), false),
            b"100"
        );
        assert_eq!(
            render(b"0", b"5", 3, Some(b"."), Some(b","), false),
            b"0.500"
        );
        assert_eq!(
            render(b"12", b"", 0, Some(b"."), Some(b"--"), true),
            b"-12"
        );
        assert_eq!(
            render(b"1234", b"", 0, Some(b"."), Some(b"--"), false),
            b"1--234"
        );
    }

    #[test]
    fn round_cases() {
        // Oracle-measured round() values across modes/places.
        let r = |v: f64, p: i32, m: i32| math_round(v, p, m, |t, _| t);
        assert_eq!(r(2.5, 0, 1), 3.0);
        assert_eq!(r(-2.5, 0, 1), -3.0);
        assert_eq!(r(2.5, 0, 2), 2.0);
        assert_eq!(r(2.5, 0, 3), 2.0);
        assert_eq!(r(3.5, 0, 3), 4.0);
        assert_eq!(r(2.5, 0, 4), 3.0);
        assert_eq!(r(3.5, 0, 4), 3.0);
        assert_eq!(r(1.2345, 2, 1), 1.23);
        assert_eq!(r(1.2355, 2, 1), 1.24);
        assert_eq!(r(1234.567, -2, 1), 1200.0);
        assert_eq!(r(1250.0, -2, 1), 1300.0);
        assert_eq!(r(1.1, 0, 5), 2.0);
        assert_eq!(r(-1.1, 0, 5), -1.0);
        assert_eq!(r(1.9, 0, 6), 1.0);
        assert_eq!(r(-1.1, 0, 6), -2.0);
        assert_eq!(r(1.9, 0, 7), 1.0);
        assert_eq!(r(-1.9, 0, 7), -1.0);
        assert_eq!(r(1.1, 0, 8), 2.0);
        assert_eq!(r(0.0, 2, 1), 0.0);
        assert_eq!(r(f64::INFINITY, 2, 1), f64::INFINITY);
        assert_eq!(intpow10(0), 1.0);
        assert_eq!(intpow10(22), 1e22);
        assert_eq!(intpow10(23), 10f64.powf(23.0)); // libm pow, not the literal
    }
}
