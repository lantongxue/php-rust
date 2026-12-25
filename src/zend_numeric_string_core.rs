#![forbid(unsafe_code)]

//! Safe kernel for Zend/zend_operators.c _is_numeric_string_ex.
//! The unsafe adapter in zend_operators.rs owns the pointer
//! reads/writes; zend_strtod is passed in as a closure (start
//! index -> (value, end index)) so double parsing stays with
//! the existing implementation.
//!
//! Faithful points: leading-zero skipping before digit counting,
//! the MAX_LENGTH_OF_LONG (20) digit state machine with its
//! dp_or_e markers, overflow-to-double via the long_min_digits
//! strcmp at exactly 19 digits, trailing-whitespace accounting,
//! and oflow_info/trailing_data being zeroed only after the
//! length==0 early return (modelled as None here).

pub const IS_LONG: u8 = 4;
pub const IS_DOUBLE: u8 = 5;
const MAX_LENGTH_OF_LONG: i32 = 20;
const LONG_MIN_DIGITS: &[u8] = b"9223372036854775808";

pub struct NumericResult {
    pub type_: u8,
    pub lval: i64,
    pub dval: f64,
    /// None only for the length==0 early return, where the C
    /// code does not touch *oflow_info / *trailing_data.
    pub oflow_info: Option<i32>,
    pub trailing_data: Option<bool>,
}

fn is_whitespace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

#[derive(PartialEq)]
enum State {
    CheckDigits,
    Double,
    Consume,
}

/// _is_numeric_string_ex over `value`. `want_dval` mirrors
/// dval != NULL, which changes the state machine paths.
pub fn is_numeric_string_ex(
    value: &[u8],
    want_dval: bool,
    allow_errors: bool,
    strtod: &dyn Fn(usize) -> (f64, usize),
) -> NumericResult {
    let byte_at = |i: usize| -> u8 {
        if i < value.len() {
            value[i]
        } else {
            0
        }
    };
    let mut result = NumericResult {
        type_: 0,
        lval: 0,
        dval: 0.0,
        oflow_info: None,
        trailing_data: None,
    };
    if value.is_empty() {
        return result;
    }
    result.oflow_info = Some(0);
    result.trailing_data = Some(false);
    let mut length = value.len();
    let mut s = 0usize;
    while is_whitespace(byte_at(s)) {
        s += 1;
        length -= 1;
    }
    let mut p = s;
    let mut neg = false;
    if byte_at(p) == b'-' {
        neg = true;
        p += 1;
    } else if byte_at(p) == b'+' {
        p += 1;
    }
    let mut digits: i32 = 0;
    let mut dp_or_e: i32 = 0;
    let mut local_dval = 0.0f64;
    let mut type_: u8 = 0;
    let mut tmp_lval: u64 = 0;
    let mut state;
    if byte_at(p).is_ascii_digit() {
        while byte_at(p) == b'0' {
            p += 1;
        }
        type_ = IS_LONG;
        state = State::CheckDigits;
    } else if byte_at(p) == b'.' && byte_at(p + 1).is_ascii_digit() {
        state = State::Double;
    } else {
        return result;
    }
    loop {
        match state {
            State::CheckDigits => {
                if digits >= MAX_LENGTH_OF_LONG && (want_dval || allow_errors) {
                    // Overflow: fall through to the digits>=20 block.
                    if let Some(oflow) = &mut result.oflow_info {
                        *oflow = if byte_at(s) == b'-' { -1 } else { 1 };
                    }
                    dp_or_e = -1;
                    state = State::Double;
                    continue;
                }
                state = State::Consume;
            }
            State::Double => {
                type_ = IS_DOUBLE;
                if want_dval {
                    let (v, end) = strtod(s);
                    local_dval = v;
                    p = end;
                    break;
                }
                if !(!allow_errors && dp_or_e != -1) {
                    break;
                }
                let c = byte_at(p);
                p += 1;
                dp_or_e = if c == b'.' { 1 } else { 2 };
                state = State::Consume;
            }
            State::Consume => {}
        }
        if state == State::Consume {
            if byte_at(p).is_ascii_digit() {
                tmp_lval = tmp_lval
                    .wrapping_mul(10)
                    .wrapping_add(byte_at(p) as u64)
                    .wrapping_sub(b'0' as u64);
                digits += 1;
                p += 1;
                state = State::CheckDigits;
                continue;
            }
            if byte_at(p) == b'.' && dp_or_e < 1 {
                state = State::Double;
                continue;
            }
            if (byte_at(p) == b'e' || byte_at(p) == b'E') && dp_or_e < 2 {
                let mut e = p + 1;
                if byte_at(e) == b'-' || byte_at(e) == b'+' {
                    let sign_pos = e;
                    e += 1;
                    p = sign_pos;
                }
                if byte_at(e).is_ascii_digit() {
                    state = State::Double;
                    continue;
                }
            }
        }
        if digits < MAX_LENGTH_OF_LONG {
            break;
        }
        if let Some(oflow) = &mut result.oflow_info {
            *oflow = if byte_at(s) == b'-' { -1 } else { 1 };
        }
        dp_or_e = -1;
        state = State::Double;
    }
    if p != s + length {
        let mut endptr = p;
        while is_whitespace(byte_at(endptr)) {
            endptr += 1;
            length -= 1;
        }
        if p != s + length {
            if !allow_errors {
                result.type_ = 0;
                return result;
            }
            result.trailing_data = Some(true);
        }
    }
    if type_ == IS_LONG {
        if digits == MAX_LENGTH_OF_LONG - 1 {
            // strcmp(ptr - digits, long_min_digits): byte_at
            // reads the terminator past the end as NUL.
            let start = p - digits as usize;
            let mut cmp: i32 = 0;
            let mut i = 0usize;
            loop {
                let a = byte_at(start + i);
                let b = if i < LONG_MIN_DIGITS.len() {
                    LONG_MIN_DIGITS[i]
                } else {
                    0
                };
                if a != b {
                    cmp = a as i32 - b as i32;
                    break;
                }
                if crate::zend_type_core::value_is_zero(a) {
                    break;
                }
                i += 1;
            }
            if !(crate::zend_type_core::value_is_negative(cmp) || (crate::zend_type_core::value_is_zero(cmp) && byte_at(s) == b'-')) {
                if want_dval {
                    result.dval = strtod(s).0;
                }
                if let Some(oflow) = &mut result.oflow_info {
                    *oflow = if byte_at(s) == b'-' { -1 } else { 1 };
                }
                result.type_ = IS_DOUBLE;
                return result;
            }
        }
        if neg {
            tmp_lval = tmp_lval.wrapping_neg();
        }
        result.lval = tmp_lval as i64;
        result.type_ = IS_LONG;
        result
    } else {
        if want_dval {
            result.dval = local_dval;
        }
        result.type_ = IS_DOUBLE;
        result
    }
}


/// One side of zendi_smart_streq / zendi_smart_strcmp after
/// is_numeric_string_ex: type (0 = not numeric, IS_LONG,
/// IS_DOUBLE), values and overflow info.
pub struct SmartSide {
    pub type_: u8,
    pub lval: i64,
    pub dval: f64,
    pub oflow: i32,
}

/// Shared decision core. Returns None when the C code falls
/// through to content comparison (either side non-numeric, or
/// same-sign overflow with equal doubles, or both doubles
/// equal but non-finite). Otherwise Some(ordering) where the
/// streq variant only distinguishes zero from non-zero.
fn smart_decision(a: &SmartSide, b: &SmartSide) -> Option<i32> {
    if crate::zend_type_core::value_is_zero(a.type_) || crate::zend_type_core::value_is_zero(b.type_) {
        return None;
    }
    if crate::zend_type_core::value_is_nonzero(a.oflow) && a.oflow == b.oflow && a.dval - b.dval == 0.0 {
        return None;
    }
    if a.type_ == IS_DOUBLE || b.type_ == IS_DOUBLE {
        let (mut d1, mut d2) = (a.dval, b.dval);
        if a.type_ != IS_DOUBLE {
            if crate::zend_type_core::value_is_nonzero(b.oflow) {
                // streq: false; strcmp: -oflow2. Encoded as
                // the strcmp value; streq reads it as non-zero.
                return Some(-b.oflow);
            }
            d1 = a.lval as f64;
        } else if b.type_ != IS_DOUBLE {
            if crate::zend_type_core::value_is_nonzero(a.oflow) {
                return Some(a.oflow);
            }
            d2 = b.lval as f64;
        } else if d1 == d2 && !d1.is_finite() {
            return None;
        }
        let diff = d1 - d2;
        Some(if diff != 0.0 {
            if diff < 0.0 { -1 } else { 1 }
        } else {
            0
        })
    } else {
        Some(match a.lval.cmp(&b.lval) {
            core::cmp::Ordering::Less => -1,
            core::cmp::Ordering::Equal => 0,
            core::cmp::Ordering::Greater => 1,
        })
    }
}

/// zendi_smart_streq decision: Some(equal) or None to fall
/// back to zend_string_equal_content.
pub fn smart_streq_decision(a: &SmartSide, b: &SmartSide) -> Option<bool> {
    smart_decision(a, b).map(|ord| ord == 0)
}

/// zendi_smart_strcmp decision: Some(-1/0/1, or the raw
/// oflow value on the overflow arms) or None to fall back
/// to zend_binary_strcmp sign.
pub fn smart_strcmp_decision(a: &SmartSide, b: &SmartSide) -> Option<i32> {
    smart_decision(a, b)
}


/// zend_print_ulong_to_buf / zend_print_long_to_buf live in
/// the shared forbid php-zend-numeric-core crate (round 25);
/// re-exported here for the existing adapter.
pub use php_zend_numeric_core::{print_long_to_buf, print_ulong_to_buf, single_digit_char};


/// compare_long_to_string decision after is_numeric_string:
/// type_ is IS_LONG / IS_DOUBLE / 0 (not numeric). Returns
/// None for the non-numeric arm, where the adapter converts
/// the long to a string and binary-compares (sign only).
pub fn compare_long_to_numeric_string(
    lval: i64,
    type_: u8,
    str_lval: i64,
    str_dval: f64,
) -> Option<i32> {
    if type_ == IS_LONG {
        Some(match lval.cmp(&str_lval) {
            core::cmp::Ordering::Less => -1,
            core::cmp::Ordering::Equal => 0,
            core::cmp::Ordering::Greater => 1,
        })
    } else if type_ == IS_DOUBLE {
        let d = lval as f64;
        Some(if d == str_dval {
            0
        } else if d < str_dval {
            -1
        } else {
            1
        })
    } else {
        None
    }
}

/// compare_double_to_string decision, same contract. NaN
/// dval compares greater, matching the C == / < chain.
pub fn compare_double_to_numeric_string(
    dval: f64,
    type_: u8,
    str_lval: i64,
    str_dval: f64,
) -> Option<i32> {
    let other = if type_ == IS_LONG {
        str_lval as f64
    } else if type_ == IS_DOUBLE {
        str_dval
    } else {
        return None;
    };
    Some(if dval == other {
        0
    } else if dval < other {
        -1
    } else {
        1
    })
}

/// numeric_compare_function decision on two doubles.
pub fn numeric_compare(d1: f64, d2: f64) -> i32 {
    if d1 == d2 {
        0
    } else if d1 < d2 {
        -1
    } else {
        1
    }
}

/// Sign of a binary strcmp result, as compare_*_to_string
/// normalizes it on the non-numeric arm.
pub fn cmp_sign(cmp_result: i32) -> i32 {
    if crate::zend_type_core::value_is_nonzero(cmp_result) {
        if crate::zend_type_core::value_is_negative(cmp_result) {
            -1
        } else {
            1
        }
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::{
        cmp_sign, compare_double_to_numeric_string, compare_long_to_numeric_string,
        is_numeric_string_ex, numeric_compare, print_long_to_buf, print_ulong_to_buf, smart_streq_decision,
        smart_strcmp_decision, SmartSide, IS_DOUBLE, IS_LONG,
    };

    // Test strtod: Rust's parser over the longest valid prefix
    // is close enough for these vectors; the real zend_strtod
    // is exercised by the oracle smoke.
    fn strtod(value: &[u8]) -> impl Fn(usize) -> (f64, usize) + '_ {
        move |start: usize| {
            let s = std::str::from_utf8(&value[start..]).unwrap_or("");
            let mut end = 0;
            let bytes = s.as_bytes();
            if end < bytes.len() && (bytes[end] == b'-' || bytes[end] == b'+') {
                end += 1;
            }
            while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b'.') {
                end += 1;
            }
            if end < bytes.len() && (bytes[end] == b'e' || bytes[end] == b'E') {
                let mut e = end + 1;
                if e < bytes.len() && (bytes[e] == b'-' || bytes[e] == b'+') {
                    e += 1;
                }
                if e < bytes.len() && bytes[e].is_ascii_digit() {
                    while e < bytes.len() && bytes[e].is_ascii_digit() {
                        e += 1;
                    }
                    end = e;
                }
            }
            (s[..end].parse::<f64>().unwrap_or(0.0), start + end)
        }
    }

    fn check(value: &[u8], want_dval: bool, allow_errors: bool) -> (u8, i64, f64) {
        let r = is_numeric_string_ex(value, want_dval, allow_errors, &strtod(value));
        (r.type_, r.lval, r.dval)
    }

    #[test]
    fn oracle_vectors() {
        assert_eq!(check(b"", true, false).0, 0);
        assert_eq!(check(b" ", true, false).0, 0);
        assert_eq!(check(b"007", true, false), (IS_LONG, 7, 0.0));
        assert_eq!(check(b"  -42\n", true, false), (IS_LONG, -42, 0.0));
        assert_eq!(check(b".5", true, false), (IS_DOUBLE, 0, 0.5));
        assert_eq!(check(b"5.", true, false).0, IS_DOUBLE);
        assert_eq!(check(b"1e3", true, false), (IS_DOUBLE, 0, 1000.0));
        assert_eq!(check(b"1e", true, false).0, 0);
        assert_eq!(check(b"1e", true, true).0, IS_LONG);
        assert_eq!(check(b"0x10", true, false).0, 0);
        assert_eq!(check(b"12a", true, false).0, 0);
        assert_eq!(check(b"12a", true, true), (IS_LONG, 12, 0.0));
        assert_eq!(
            check(b"9223372036854775807", true, false),
            (IS_LONG, i64::MAX, 0.0)
        );
        assert_eq!(
            check(b"-9223372036854775808", true, false),
            (IS_LONG, i64::MIN, 0.0)
        );
        let (t, _, d) = check(b"9223372036854775808", true, false);
        assert_eq!(t, IS_DOUBLE);
        assert_eq!(d, 9223372036854775808.0);
        let (t, _, _) = check(b"99999999999999999999999999", true, false);
        assert_eq!(t, IS_DOUBLE);
        let r = is_numeric_string_ex(b"9223372036854775808", true, false, &strtod(b"9223372036854775808"));
        assert_eq!(r.oflow_info, Some(1));
        let r = is_numeric_string_ex(b"", true, false, &strtod(b""));
        assert_eq!(r.oflow_info, None);
        assert_eq!(r.trailing_data, None);
        let r = is_numeric_string_ex(b"12a", true, true, &strtod(b"12a"));
        assert_eq!(r.trailing_data, Some(true));
    }

    #[test]
    fn smart_decision_vectors() {
        let side = |type_, lval, dval, oflow| SmartSide { type_, lval, dval, oflow };
        // both long
        assert_eq!(smart_strcmp_decision(&side(IS_LONG, 2, 0.0, 0), &side(IS_LONG, 10, 0.0, 0)), Some(-1));
        assert_eq!(smart_streq_decision(&side(IS_LONG, 2, 0.0, 0), &side(IS_LONG, 2, 0.0, 0)), Some(true));
        // non-numeric falls back
        assert_eq!(smart_strcmp_decision(&side(0, 0, 0.0, 0), &side(IS_LONG, 2, 0.0, 0)), None);
        // mixed long/double
        assert_eq!(smart_strcmp_decision(&side(IS_LONG, 2, 0.0, 0), &side(IS_DOUBLE, 0, 1.5, 0)), Some(1));
        assert_eq!(smart_streq_decision(&side(IS_DOUBLE, 0, 2.0, 0), &side(IS_LONG, 2, 0.0, 0)), Some(true));
        // overflow arm: raw oflow for strcmp, non-equal for streq
        assert_eq!(smart_strcmp_decision(&side(IS_LONG, 0, 0.0, 0), &side(IS_DOUBLE, 0, 1e30, 1)), Some(-1));
        assert_eq!(smart_streq_decision(&side(IS_LONG, 0, 0.0, 0), &side(IS_DOUBLE, 0, 1e30, 1)), Some(false));
        assert_eq!(smart_strcmp_decision(&side(IS_DOUBLE, 0, -1e30, -1), &side(IS_LONG, 0, 0.0, 0)), Some(-1));
        // same-sign overflow, equal doubles: fall back
        assert_eq!(smart_strcmp_decision(&side(IS_DOUBLE, 0, 1e30, 1), &side(IS_DOUBLE, 0, 1e30, 1)), None);
        // equal non-finite doubles: fall back
        assert_eq!(smart_streq_decision(&side(IS_DOUBLE, 0, f64::INFINITY, 0), &side(IS_DOUBLE, 0, f64::INFINITY, 0)), None);
        // NaN diff is crate::zend_type_core::value_is_nonzero(not) in the C code path taken here:
        // d1-d2 is NaN, NaN != 0.0 is true, crate::zend_type_core::value_is_negative(NaN) is false.
        assert_eq!(smart_strcmp_decision(&side(IS_DOUBLE, 0, f64::NAN, 0), &side(IS_DOUBLE, 0, 1.0, 0)), Some(1));
    }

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
    fn compare_decision_vectors() {
        assert_eq!(compare_long_to_numeric_string(2, IS_LONG, 10, 0.0), Some(-1));
        assert_eq!(compare_long_to_numeric_string(2, IS_LONG, 2, 0.0), Some(0));
        assert_eq!(compare_long_to_numeric_string(2, IS_DOUBLE, 0, 1.5), Some(1));
        assert_eq!(compare_long_to_numeric_string(2, 0, 0, 0.0), None);
        // long that loses precision as double compares equal
        assert_eq!(
            compare_long_to_numeric_string(9007199254740993, IS_DOUBLE, 0, 9007199254740992.0),
            Some(0)
        );
        assert_eq!(compare_double_to_numeric_string(1.5, IS_LONG, 2, 0.0), Some(-1));
        assert_eq!(compare_double_to_numeric_string(2.0, IS_DOUBLE, 0, 2.0), Some(0));
        assert_eq!(compare_double_to_numeric_string(f64::NAN, IS_LONG, 0, 0.0), Some(1));
        assert_eq!(compare_double_to_numeric_string(1.0, 0, 0, 0.0), None);
        assert_eq!(numeric_compare(1.0, 2.0), -1);
        assert_eq!(numeric_compare(f64::NAN, 1.0), 1);
        assert_eq!(numeric_compare(2.0, 2.0), 0);
        assert_eq!(cmp_sign(-37), -1);
        assert_eq!(cmp_sign(0), 0);
        assert_eq!(cmp_sign(12), 1);
    }
}
