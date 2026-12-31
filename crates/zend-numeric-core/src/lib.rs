//! Safe kernels for Zend numeric helpers that upstream
//! provides as static-inline copies in many translation
//! units. The unsafe adapters in each TU own the pointer
//! writes; the digit logic lives here once.
#![forbid(unsafe_code)]

/// zend_print_ulong_to_buf: digits written backwards ending
/// with a NUL at buf[20]; returns the start index. The
/// adapter copies buf[start..=20] to the caller's end pointer.
pub fn print_ulong_to_buf(num: u64) -> ([u8; 21], usize) {
    let mut buf = [0u8; 21];
    let mut pos = 20usize;
    let mut n = num;
    loop {
        pos -= 1;
        buf[pos] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    (buf, pos)
}

/// zend_print_long_to_buf: sign handled via two's-complement
/// negation, so i64::MIN prints correctly.
pub fn print_long_to_buf(num: i64) -> ([u8; 21], usize) {
    if num < 0 {
        let (mut buf, start) = print_ulong_to_buf((!(num as u64)).wrapping_add(1));
        buf[start - 1] = b'-';
        (buf, start - 1)
    } else {
        print_ulong_to_buf(num as u64)
    }
}


/// Classification for zend_dval_to_lval: the adapter emits
/// the out-of-bounds error for NonFinite / OutOfRange and
/// returns 0 / dval_to_lval_slow respectively.
#[derive(Debug, PartialEq)]
pub enum DvalClass {
    InRange(i64),
    NonFinite,
    OutOfRange,
}

pub fn dval_to_lval_classify(d: f64) -> DvalClass {
    if !d.is_finite() {
        DvalClass::NonFinite
    } else if d >= i64::MAX as f64 || d < i64::MIN as f64 {
        DvalClass::OutOfRange
    } else {
        DvalClass::InRange(d as i64)
    }
}

/// zend_dval_to_lval_slow: wrap modulo 2^64. Rust f64
/// remainder is the truncating (fmod) remainder.
pub fn dval_to_lval_slow(d: f64) -> i64 {
    let two_pow_64: f64 = 18446744073709551616.0;
    let mut dmod = d % two_pow_64;
    if dmod < 0.0 {
        dmod += two_pow_64;
    }
    dmod as u64 as i64
}

/// zend_dval_to_lval_silent: no error reporting.
pub fn dval_to_lval_silent(d: f64) -> i64 {
    match dval_to_lval_classify(d) {
        DvalClass::InRange(v) => v,
        DvalClass::NonFinite => 0,
        DvalClass::OutOfRange => dval_to_lval_slow(d),
    }
}

/// zend_dval_to_lval_cap: saturate instead of wrapping.
pub fn dval_to_lval_cap(d: f64) -> i64 {
    if !d.is_finite() {
        0
    } else if d >= i64::MAX as f64 || d < i64::MIN as f64 {
        if d > 0.0 {
            i64::MAX
        } else {
            i64::MIN
        }
    } else {
        d as i64
    }
}

/// zend_is_long_compatible.
pub fn is_long_compatible(d: f64, l: i64) -> bool {
    l as f64 == d
}

/// zend_dval_to_lval_safe warning condition, formula kept
/// verbatim (NaN satisfies it, as in C).
pub fn dval_incompatible(d: f64, l: i64) -> bool {
    !is_long_compatible(d, l) && !(d >= i64::MAX as f64 || d < i64::MIN as f64)
}

/// zend_long_to_str / zend_ulong_to_str / zend_u64_to_str /
/// zend_i64_to_str one-char shortcut: values 0..=9 map to the
/// interned one-char string '0'+num. Signed variants test the
/// value cast to unsigned, so negatives never shortcut.
pub fn single_digit_char(num: u64) -> Option<u8> {
    if num <= 9 {
        Some(b'0' + num as u8)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{
        dval_incompatible, dval_to_lval_cap, single_digit_char, dval_to_lval_classify, dval_to_lval_silent,
        dval_to_lval_slow, is_long_compatible, print_long_to_buf, print_ulong_to_buf, DvalClass,
    };



    #[test]
    fn print_to_buf_vectors() {
        let check_u = |n: u64, want: &[u8]| {
            let (buf, start) = print_ulong_to_buf(n);
            assert_eq!(&buf[start..20], want);
            assert_eq!(buf[20], 0);
        };
        let check_i = |n: i64, want: &[u8]| {
            let (buf, start) = print_long_to_buf(n);
            assert_eq!(&buf[start..20], want);
            assert_eq!(buf[20], 0);
        };
        check_u(0, b"0");
        check_u(9, b"9");
        check_u(10, b"10");
        check_u(u64::MAX, b"18446744073709551615");
        check_i(0, b"0");
        check_i(-1, b"-1");
        check_i(i64::MAX, b"9223372036854775807");
        check_i(i64::MIN, b"-9223372036854775808");
    }

    #[test]
    fn dval_to_lval_vectors() {
        assert_eq!(dval_to_lval_classify(1.9), DvalClass::InRange(1));
        assert_eq!(dval_to_lval_classify(-1.9), DvalClass::InRange(-1));
        assert_eq!(dval_to_lval_classify(f64::NAN), DvalClass::NonFinite);
        assert_eq!(dval_to_lval_classify(f64::INFINITY), DvalClass::NonFinite);
        assert_eq!(dval_to_lval_classify(9223372036854775808.0), DvalClass::OutOfRange);
        assert_eq!(dval_to_lval_classify(-9223372036854775808.0), DvalClass::InRange(i64::MIN));
        assert_eq!(dval_to_lval_slow(9223372036854775808.0), i64::MIN);
        assert_eq!(dval_to_lval_slow(-1.0), -1);
        assert_eq!(dval_to_lval_silent(f64::NAN), 0);
        assert_eq!(dval_to_lval_silent(1e30), dval_to_lval_slow(1e30));
        assert_eq!(dval_to_lval_cap(1e30), i64::MAX);
        assert_eq!(dval_to_lval_cap(-1e30), i64::MIN);
        assert_eq!(dval_to_lval_cap(f64::NAN), 0);
        assert!(is_long_compatible(2.0, 2));
        assert!(!is_long_compatible(2.5, 2));
        assert!(dval_incompatible(2.5, 2));
        assert!(!dval_incompatible(2.0, 2));
        assert!(dval_incompatible(f64::NAN, 0));
        assert!(!dval_incompatible(1e30, dval_to_lval_slow(1e30)));
    }

    #[test]
    fn single_digit_char_vectors() {
        assert_eq!(single_digit_char(0), Some(b'0'));
        assert_eq!(single_digit_char(9), Some(b'9'));
        assert_eq!(single_digit_char(10), None);
        assert_eq!(single_digit_char(u64::MAX), None);
        assert_eq!(single_digit_char(-1i64 as u64), None);
        assert_eq!(single_digit_char(i64::MIN as u64), None);
    }
}
