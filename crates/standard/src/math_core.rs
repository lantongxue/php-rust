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
/// decimal point); `php_zend_type_core::value_is_zero(decimals)` writes no fraction at all.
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
            if php_zend_type_core::value_is_positive(i) && (integral.len() - i) % 3 == 0 {
                put(out, sep, &mut pos);
            }
        }
        put(out, &[digit], &mut pos);
    }
    if php_zend_type_core::value_is_nonzero(decimals) {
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
    if php_zend_type_core::value_is_positive(places) {
        ((integral + 0.5f64.copysign(integral)) / exponent).abs()
    } else {
        ((integral + 0.5f64.copysign(integral)) * exponent).abs()
    }
}

fn round_zero_edge_case(integral: f64, exponent: f64, places: i32) -> f64 {
    if php_zend_type_core::value_is_positive(places) {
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
    if php_zend_type_core::value_is_zero(places) && value == value.trunc() {
        return value;
    }
    places = places.max(i32::MIN + 1);
    let exponent = intpow10(places.abs());
    let (mut tmp_value, tmp_value2) = if value >= 0.0 {
        let t = if php_zend_type_core::value_is_positive(places) {
            (value * exponent).floor()
        } else {
            (value / exponent).floor()
        };
        (t, t + 1.0)
    } else {
        let t = if php_zend_type_core::value_is_positive(places) {
            (value * exponent).ceil()
        } else {
            (value / exponent).ceil()
        };
        (t, t - 1.0)
    };
    if (if php_zend_type_core::value_is_positive(places) {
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
        if php_zend_type_core::value_is_positive(places) {
            tmp_value / exponent
        } else {
            tmp_value * exponent
        }
    } else {
        rescale_large(tmp_value, places)
    }
}

const BASE_DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

fn base_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'Z' => Some(byte - b'A' + 10),
        b'a'..=b'z' => Some(byte - b'a' + 10),
        _ => None,
    }
}

/// _php_math_basetolong core: digits at/above `base` (and
/// non-digits) are skipped; on overflow returns Err(index) where
/// index is just past the digit that overflowed, for the
/// adapter's "Number %s is too big" warning suffix. Arithmetic
/// wraps exactly as the C original's signed overflow did in
/// practice, with the same num > onum check.
pub fn base_to_long(bytes: &[u8], base: i32) -> Result<i64, usize> {
    let mut num: i64 = 0;
    for (i, &byte) in bytes.iter().enumerate() {
        let digit = i64::from(base_digit(byte).unwrap_or(base as u8));
        if digit < i64::from(base) {
            let onum = num;
            num = num.wrapping_mul(i64::from(base)).wrapping_add(digit);
            if num <= onum {
                return Err(i + 1);
            }
        }
    }
    Ok(num)
}

pub enum BaseValue {
    Long(i64),
    Double(f64),
}

/// _php_math_basetozval core: trims locale-space (predicate from
/// the adapter's __ctype_b_loc table) at both ends, strips
/// 0x/0o/0b prefixes for bases 16/8/2, accumulates in i64 until
/// the cutoff then switches to f64. Returns the value and the
/// invalid-character count for the adapter's deprecation.
pub fn base_to_value(
    bytes: &[u8],
    base: i32,
    is_space: impl Fn(u8) -> bool,
) -> (BaseValue, i32) {
    let mut start = 0;
    let mut end = bytes.len();
    while start < end && is_space(bytes[start]) {
        start += 1;
    }
    while start < end && is_space(bytes[end - 1]) {
        end -= 1;
    }
    let mut s = &bytes[start..end];
    if s.len() >= 2 && s[0] == b'0' {
        let prefix = match base {
            16 => s[1] == b'x' || s[1] == b'X',
            8 => s[1] == b'o' || s[1] == b'O',
            2 => s[1] == b'b' || s[1] == b'B',
            _ => false,
        };
        if prefix {
            s = &s[2..];
        }
    }
    let cutoff = i64::MAX / i64::from(base);
    let cutlim = (i64::MAX % i64::from(base)) as i32;
    let mut num: i64 = 0;
    let mut fnum: f64 = 0.0;
    let mut float_mode = false;
    let mut invalidchars: i32 = 0;
    for &byte in s {
        let Some(digit) = base_digit(byte) else {
            invalidchars += 1;
            continue;
        };
        if i32::from(digit) >= base {
            invalidchars += 1;
            continue;
        }
        if !float_mode {
            if num < cutoff || (num == cutoff && i32::from(digit) <= cutlim) {
                num = num * i64::from(base) + i64::from(digit);
                continue;
            }
            fnum = num as f64;
            float_mode = true;
        }
        fnum = fnum * f64::from(base) + f64::from(digit);
    }
    if float_mode {
        (BaseValue::Double(fnum), invalidchars)
    } else {
        (BaseValue::Long(num), invalidchars)
    }
}

/// _php_math_longtobase core: writes the base-`base` digits of
/// `value` (unsigned view, as the C original) at the start of
/// `out` (at least 64 bytes) and returns their length.
pub fn long_to_base(mut value: u64, base: u64, out: &mut [u8]) -> usize {
    let mut rev = [0u8; 64];
    let mut n = 0;
    loop {
        rev[n] = BASE_DIGITS[(value % base) as usize];
        n += 1;
        value /= base;
        if php_zend_type_core::value_is_zero(value) {
            break;
        }
    }
    for i in 0..n {
        out[i] = rev[n - 1 - i];
    }
    n
}

/// _php_math_longtobase_pwr2 core: digit count for `value` in
/// base 2^base_log2, matching the C nlz computation.
pub fn long_to_base_pwr2_len(value: u64, base_log2: usize) -> usize {
    if php_zend_type_core::value_is_zero(value) {
        1
    } else {
        (64 - value.leading_zeros() as usize + base_log2 - 1) / base_log2
    }
}

/// Writes exactly `out.len()` base-2^base_log2 digits of `value`
/// into `out` (adapter sized it with long_to_base_pwr2_len).
pub fn write_long_to_base_pwr2(mut value: u64, base_log2: u32, out: &mut [u8]) {
    let mask = (1u64 << base_log2) - 1;
    for slot in out.iter_mut().rev() {
        *slot = BASE_DIGITS[(value & mask) as usize];
        value >>= base_log2;
    }
}

/// _php_math_zvaltobase double-path core: writes base-`base`
/// digits of floor(fvalue) (non-negative by construction of the
/// caller) into `out` (1076 bytes in the adapter) and returns
/// their length, with the C loop's buffer-full stop.
pub fn double_to_base(mut fvalue: f64, base: i32, out: &mut [u8]) -> usize {
    let mut rev = [0u8; 1076];
    let mut n = 0;
    loop {
        rev[n] = BASE_DIGITS[(fvalue % f64::from(base)) as i32 as usize];
        n += 1;
        fvalue /= f64::from(base);
        if !(n < out.len() && fvalue.abs() >= 1.0) {
            break;
        }
    }
    out[..n].copy_from_slice(&rev[..n]);
    out[..n].reverse();
    n
}


/// sleep/usleep seconds/microseconds must be non-negative.
pub fn sleep_arg_valid(num: i64) -> bool {
    num >= 0
}

/// time_nanosleep classification: 1 seconds negative,
/// 2 nanoseconds negative, else 0. Nanoseconds at or
/// above 1e9 pass through to nanosleep upstream.
pub fn nanosleep_error(sec: i64, nsec: i64) -> i32 {
    if sec < 0 {
        1
    } else if nsec < 0 {
        2
    } else {
        0
    }
}

/// time_sleep_until target must lie in 0..=top_target_sec;
/// NaN fails both comparisons and is rejected.
pub fn sleep_until_target_valid(target_secs: f64, top_target_sec: f64) -> bool {
    target_secs >= 0.0 && target_secs <= top_target_sec
}

/// time_sleep_until remaining nanoseconds, None when the
/// target is already past.
pub fn sleep_until_diff_ns(target_ns: u64, current_ns: u64) -> Option<u64> {
    target_ns.checked_sub(current_ns)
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

    #[test]
    fn base_conversion_cases() {
        // Oracle-measured base_convert/bindec/hexdec/dechex shapes.
        assert_eq!(base_to_long(b"7b", 16), Ok(123));
        assert_eq!(base_to_long(b"zz", 36), Ok(1295));
        assert_eq!(base_to_long(b"12z3", 10), Ok(123));
        assert!(base_to_long(b"fffffffffffffffff", 16).is_err());
        let space = |b: u8| b == b' ' || b == b'\t';
        match base_to_value(b"  0x1f  ", 16, space) {
            (BaseValue::Long(n), 0) => assert_eq!(n, 31),
            _ => panic!("expected long 31"),
        }
        match base_to_value(b"0b101", 2, space) {
            (BaseValue::Long(n), 0) => assert_eq!(n, 5),
            _ => panic!("expected long 5"),
        }
        match base_to_value(b"-123", 10, space) {
            (BaseValue::Long(n), 1) => assert_eq!(n, 123),
            _ => panic!("expected long 123 with 1 invalid"),
        }
        match base_to_value(b"fffffffffffffffff", 16, space) {
            (BaseValue::Double(f), 0) => assert_eq!(f, 2.9514790517935283e20),
            _ => panic!("expected double"),
        }
        let mut buf = [0u8; 64];
        let n = long_to_base(123, 16, &mut buf);
        assert_eq!(&buf[..n], b"7b");
        let n = long_to_base(u64::MAX, 16, &mut buf);
        assert_eq!(&buf[..n], b"ffffffffffffffff");
        let n = long_to_base(0, 2, &mut buf);
        assert_eq!(&buf[..n], b"0");
        assert_eq!(long_to_base_pwr2_len(0, 4), 1);
        assert_eq!(long_to_base_pwr2_len(255, 4), 2);
        assert_eq!(long_to_base_pwr2_len(u64::MAX, 1), 64);
        let mut out = [0u8; 16];
        write_long_to_base_pwr2(u64::MAX, 4, &mut out);
        assert_eq!(&out, b"ffffffffffffffff");
        let mut big = vec![0u8; 1076];
        let n = double_to_base(123.0, 16, &mut big);
        assert_eq!(&big[..n], b"7b");
        let n = double_to_base(0.0, 10, &mut big);
        assert_eq!(&big[..n], b"0");
    }
}

/// strtoll(s, NULL, base) semantics: locale-space skip (predicate
/// from the adapter), optional sign, 0x prefix for base 0/16,
/// leading 0 octal for base 0, saturating overflow, 0 when no
/// valid digits or the base is invalid (glibc EINVAL returns 0).
/// Input stops at the first NUL, like the C string.
pub fn strtoll_base(s: &[u8], base: i32, isspace: impl Fn(u8) -> bool) -> i64 {
    let s = match s.iter().position(|&c| c == 0) {
        Some(n) => &s[..n],
        None => s,
    };
    if php_zend_type_core::value_is_nonzero(base) && !(2..=36).contains(&base) {
        return 0;
    }
    let mut i = 0usize;
    while i < s.len() && isspace(s[i]) {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'-' || s[i] == b'+') {
        neg = s[i] == b'-';
        i += 1;
    }
    let mut base = base as u64;
    if php_zend_type_core::value_is_zero(base) {
        if i + 1 < s.len() && s[i] == b'0' && (s[i + 1] == b'x' || s[i + 1] == b'X') {
            // only a prefix if a hex digit follows, else "0" parses
            if i + 2 < s.len() && (s[i + 2] as char).is_ascii_hexdigit() {
                base = 16;
                i += 2;
            } else {
                base = 8;
            }
        } else if i < s.len() && s[i] == b'0' {
            base = 8;
        } else {
            base = 10;
        }
    } else if base == 16
        && i + 2 < s.len()
        && s[i] == b'0'
        && (s[i + 1] == b'x' || s[i + 1] == b'X')
        && (s[i + 2] as char).is_ascii_hexdigit()
    {
        i += 2;
    }
    let limit: u64 = if neg {
        (i64::MAX as u64) + 1
    } else {
        i64::MAX as u64
    };
    let mut value: u64 = 0;
    let mut any = false;
    let mut overflow = false;
    while i < s.len() {
        let d = match s[i] {
            b'0'..=b'9' => (s[i] - b'0') as u64,
            b'a'..=b'z' => (s[i] - b'a') as u64 + 10,
            b'A'..=b'Z' => (s[i] - b'A') as u64 + 10,
            _ => break,
        };
        if d >= base {
            break;
        }
        any = true;
        if !overflow {
            match value
                .checked_mul(base)
                .and_then(|v| v.checked_add(d))
            {
                Some(v) if v <= limit => value = v,
                _ => overflow = true,
            }
        }
        i += 1;
    }
    if !any {
        return 0;
    }
    if overflow {
        return if neg { i64::MIN } else { i64::MAX };
    }
    if neg {
        (value as i64).wrapping_neg()
    } else {
        value as i64
    }
}

/// intval(string, base) with base != 10: the 0b prefix is stripped
/// for base 0/2 (after leading locale space and an optional sign,
/// only when more than 2 bytes remain), then strtoll_base runs.
pub fn intval_str_base(s: &[u8], base: i64, isspace: impl Fn(u8) -> bool) -> i64 {
    if php_zend_type_core::value_is_zero(base) || base == 2 {
        let mut start = 0usize;
        while start < s.len() && isspace(s[start]) {
            start += 1;
        }
        let rest = &s[start..];
        if rest.len() > 2 {
            let offset = if rest[0] == b'-' || rest[0] == b'+' {
                1
            } else {
                0
            };
            if rest[offset] == b'0' && (rest[offset + 1] == b'b' || rest[offset + 1] == b'B') {
                // sign (if any) followed by the digits after 0b;
                // strtoll_base re-skips space/sign itself
                let mut buf = Vec::with_capacity(rest.len() - 2);
                buf.extend_from_slice(&rest[..offset]);
                buf.extend_from_slice(&rest[offset + 2..]);
                return strtoll_base(&buf, 2, isspace);
            }
        }
    }
    strtoll_base(s, base as i32, isspace)
}

/// Upstream base-conversion range shared by base_convert
/// and the _php_math_*tobase/basetolong helpers: 2..=36.
pub fn base_valid(base: i64) -> bool {
    (2..=36).contains(&base)
}

#[cfg(test)]
mod intval_tests {
    use super::*;

    fn isspace(c: u8) -> bool {
        matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
    }

    #[test]
    fn intval_base() {
        assert_eq!(intval_str_base(b"0b101", 0, isspace), 5);
        assert_eq!(intval_str_base(b"-0b101", 2, isspace), -5);
        assert_eq!(intval_str_base(b"  +0B11x", 0, isspace), 3);
        assert_eq!(intval_str_base(b"0b", 0, isspace), 0);
        assert_eq!(intval_str_base(b"0x1f", 0, isspace), 31);
        assert_eq!(intval_str_base(b"0x", 0, isspace), 0);
        assert_eq!(intval_str_base(b"010", 0, isspace), 8);
        assert_eq!(intval_str_base(b"08", 0, isspace), 0);
        assert_eq!(intval_str_base(b"  -42abc", 10, isspace), -42);
        assert_eq!(intval_str_base(b"zz", 36, isspace), 1295);
        assert_eq!(intval_str_base(b"10", 1, isspace), 0);
        assert_eq!(intval_str_base(b"10", 37, isspace), 0);
        assert_eq!(
            intval_str_base(b"99999999999999999999", 10, isspace),
            i64::MAX
        );
        assert_eq!(
            intval_str_base(b"-99999999999999999999", 10, isspace),
            i64::MIN
        );
        assert_eq!(intval_str_base(b"", 10, isspace), 0);
        assert_eq!(intval_str_base(b"12\0 34", 10, isspace), 12);
        assert!(base_valid(2));
        assert!(base_valid(36));
        assert!(!base_valid(1));
        assert!(!base_valid(37));
        assert!(!base_valid(0));
        assert!(!base_valid(-2));
        assert!(sleep_arg_valid(0) && !sleep_arg_valid(-1));
        assert_eq!(nanosleep_error(0, 0), 0);
        assert_eq!(nanosleep_error(-1, -1), 1);
        assert_eq!(nanosleep_error(0, -1), 2);
        assert_eq!(nanosleep_error(0, 1000000000), 0);
        assert!(sleep_until_target_valid(0.0, 10.0));
        assert!(sleep_until_target_valid(10.0, 10.0));
        assert!(!sleep_until_target_valid(-0.1, 10.0));
        assert!(!sleep_until_target_valid(10.1, 10.0));
        assert!(!sleep_until_target_valid(f64::NAN, 10.0));
        assert_eq!(sleep_until_diff_ns(10, 3), Some(7));
        assert_eq!(sleep_until_diff_ns(3, 3), Some(0));
        assert_eq!(sleep_until_diff_ns(3, 10), None);
    }
}
