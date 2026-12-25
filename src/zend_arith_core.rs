#![forbid(unsafe_code)]

//! Safe kernels for Zend/zend_operators.c long arithmetic:
//! pow_function_base long arm, div_function_base long arm,
//! mod_function tail. The unsafe adapter owns zval reads and
//! writes; safe_pow (with its deprecation error) is passed
//! in as a closure.

#[derive(Debug, PartialEq)]
pub enum ArithResult {
    Long(i64),
    Double(f64),
}

/// Long ** long. Negative exponent goes through safe_pow as
/// doubles; non-negative uses the C exponentiation loop with
/// overflow falling back to safe_pow on the remaining
/// exponent, exactly as upstream.
pub fn pow_long(base: i64, exponent: i64, safe_pow: &dyn Fn(f64, f64) -> f64) -> ArithResult {
    if crate::zend_type_core::value_is_negative(exponent) {
        return ArithResult::Double(safe_pow(base as f64, exponent as f64));
    }
    let mut l1: i64 = 1;
    let mut l2: i64 = base;
    let mut i: i64 = exponent;
    if crate::zend_type_core::value_is_zero(i) {
        return ArithResult::Long(1);
    } else if crate::zend_type_core::value_is_zero(l2) {
        return ArithResult::Long(0);
    }
    while i >= 1 {
        if i % 2 != 0 {
            i -= 1;
            match l1.checked_mul(l2) {
                Some(v) => l1 = v,
                None => {
                    let dval = l1 as f64 * l2 as f64;
                    return ArithResult::Double(dval * safe_pow(l2 as f64, i as f64));
                }
            }
        } else {
            i /= 2;
            match l2.checked_mul(l2) {
                Some(v) => l2 = v,
                None => {
                    let dval = l2 as f64 * l2 as f64;
                    return ArithResult::Double(l1 as f64 * safe_pow(dval, i as f64));
                }
            }
        }
    }
    ArithResult::Long(l1)
}

/// Long / long: None is division by zero. Exact division
/// stays long; LONG_MIN / -1 becomes double; anything else
/// is double division.
pub fn div_long(op1: i64, op2: i64) -> Option<ArithResult> {
    if crate::zend_type_core::value_is_zero(op2) {
        return None;
    }
    if op2 == -1 && op1 == i64::MIN {
        return Some(ArithResult::Double(i64::MIN as f64 / -1.0));
    }
    if op1 % op2 == 0 {
        Some(ArithResult::Long(op1 / op2))
    } else {
        Some(ArithResult::Double(op1 as f64 / op2 as f64))
    }
}

/// Long % long: None is modulo by zero; x % -1 is 0
/// (avoids the LONG_MIN % -1 trap).
/// div_function_base double arms: a zero divisor (either sign
/// of zero; NaN divisor is not zero) is DIV_BY_ZERO, modelled
/// as None; otherwise the IEEE quotient.
pub fn div_double(op1: f64, op2: f64) -> Option<f64> {
    if op2 == 0.0 {
        None
    } else {
        Some(op1 / op2)
    }
}

pub fn mod_long(op1: i64, op2: i64) -> Option<i64> {
    if crate::zend_type_core::value_is_zero(op2) {
        None
    } else if op2 == -1 {
        Some(0)
    } else {
        Some(op1 % op2)
    }
}


/// Long + long with overflow to double (fast_long_add_function).
pub fn add_long(op1: i64, op2: i64) -> ArithResult {
    match op1.checked_add(op2) {
        Some(v) => ArithResult::Long(v),
        None => ArithResult::Double(op1 as f64 + op2 as f64),
    }
}

/// Long - long with overflow to double (fast_long_sub_function).
pub fn sub_long(op1: i64, op2: i64) -> ArithResult {
    match op1.checked_sub(op2) {
        Some(v) => ArithResult::Long(v),
        None => ArithResult::Double(op1 as f64 - op2 as f64),
    }
}

/// Long * long with overflow to double (mul_function_fast).
pub fn mul_long(op1: i64, op2: i64) -> ArithResult {
    match op1.checked_mul(op2) {
        Some(v) => ArithResult::Long(v),
        None => ArithResult::Double(op1 as f64 * op2 as f64),
    }
}

/// Long + 1 with overflow to double (fast_long_increment_function;
/// upstream overflow arm writes (double)ZEND_LONG_MAX + 1.0, which
/// rounds to 2^63, same value as the double arm here).
pub fn inc_long(op1: i64) -> ArithResult {
    match op1.checked_add(1) {
        Some(v) => ArithResult::Long(v),
        None => ArithResult::Double(op1 as f64 + 1.0),
    }
}

/// Long - 1 with overflow to double (fast_long_decrement_function;
/// upstream overflow arm writes (double)ZEND_LONG_MIN - 1.0, which
/// rounds to -2^63, same value as the double arm here).
pub fn dec_long(op1: i64) -> ArithResult {
    match op1.checked_sub(1) {
        Some(v) => ArithResult::Long(v),
        None => ArithResult::Double(op1 as f64 - 1.0),
    }
}

/// Long << long: None is a negative shift (adapter throws
/// ArithmeticError). Shift >= 64 yields 0; the shift itself
/// is the unsigned reinterpretation, as upstream.
pub fn shift_left_long(op1: i64, op2: i64) -> Option<i64> {
    if crate::zend_type_core::value_is_negative(op2) {
        None
    } else if op2 >= 64 {
        Some(0)
    } else {
        Some(((op1 as u64) << (op2 as u32)) as i64)
    }
}

/// Long >> long: None is a negative shift. Shift >= 64
/// yields the sign extension (-1 / 0); otherwise arithmetic.
pub fn shift_right_long(op1: i64, op2: i64) -> Option<i64> {
    if crate::zend_type_core::value_is_negative(op2) {
        None
    } else if op2 >= 64 {
        Some(if crate::zend_type_core::value_is_negative(op1) { -1 } else { 0 })
    } else {
        Some(op1 >> (op2 as u32))
    }
}

/// bitwise_not_function dispatch on the zval type; the
/// adapter owns the double-to-long conversion (exception
/// check), string allocation / one-char interned table,
/// reference deref, object do_operation (opcode 13) and
/// the type error.
#[derive(Debug, PartialEq)]
pub enum BitwiseNotDecision {
    Long,
    Double,
    Str,
    DerefReference,
    DoOperationOrTypeError,
}

pub fn bitwise_not_decision(zval_type: i32) -> BitwiseNotDecision {
    use BitwiseNotDecision::*;
    match zval_type {
        4 => Long,   // IS_LONG
        5 => Double, // IS_DOUBLE
        6 => Str,    // IS_STRING
        10 => DerefReference, // IS_REFERENCE
        _ => DoOperationOrTypeError,
    }
}

/// ~long.
pub fn not_long(op1: i64) -> i64 {
    !op1
}

/// ~string bytes, in place over the destination buffer
/// (same length as the source, checked by the adapter).
pub fn not_bytes(dst: &mut [u8], src: &[u8]) {
    for (d, s) in dst.iter_mut().zip(src.iter()) {
        *d = !*s;
    }
}

/// Bitwise or/and/xor on longs and on string bytes
/// (bitwise_or/and/xor_function). String form: dst has the
/// longer operand's length; bytes past the shorter operand
/// copy through from the longer, as upstream (its memcpy
/// also writes the NUL terminator, kept in the adapter).
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum BitwiseOp {
    Or,
    And,
    Xor,
}

pub fn bitwise_op_long(op: BitwiseOp, a: i64, b: i64) -> i64 {
    match op {
        BitwiseOp::Or => a | b,
        BitwiseOp::And => a & b,
        BitwiseOp::Xor => a ^ b,
    }
}

pub fn bitwise_op_byte(op: BitwiseOp, a: u8, b: u8) -> u8 {
    match op {
        BitwiseOp::Or => a | b,
        BitwiseOp::And => a & b,
        BitwiseOp::Xor => a ^ b,
    }
}

pub fn bitwise_bytes(op: BitwiseOp, dst: &mut [u8], longer: &[u8], shorter: &[u8]) {
    for i in 0..dst.len() {
        dst[i] = if i < shorter.len() {
            bitwise_op_byte(op, longer[i], shorter[i])
        } else {
            longer[i]
        };
    }
}

/// add/sub/mul/pow/div *_function_fast type-pair dispatch.
/// Only long/double pairs (and array+array, add only) take
/// the fast path; everything else is Slow (deref,
/// do_operation, scalar conversion in the adapter). The
/// decision is the same for every operator; operators
/// without an array arm simply never see ArrayArray
/// succeed because their slow path handles it -- add is
/// the only caller whose fast body has that arm, and the
/// others' chains fall through to Slow for (7,7) by
/// construction of their match (they map ArrayArray to
/// the slow return).
#[derive(Debug, PartialEq)]
pub enum ArithFastDecision {
    LongLong,
    DoubleDouble,
    LongDouble,
    DoubleLong,
    ArrayArray,
    Slow,
}

pub fn arith_fast_decision(type1: i32, type2: i32) -> ArithFastDecision {
    use ArithFastDecision::*;
    match (type1, type2) {
        (4, 4) => LongLong,
        (5, 5) => DoubleDouble,
        (4, 5) => LongDouble,
        (5, 4) => DoubleLong,
        (7, 7) => ArrayArray,
        _ => Slow,
    }
}

/// bitwise or/and/xor string-string path selection and
/// operand shape. Both-string takes the byte path (or
/// keeps the longer length, and/xor the shorter, in the
/// adapter); equal length 1 uses the one-char interned
/// string fast path. Equal lengths otherwise pick op1
/// as longer.
pub fn bitwise_string_path(type1: i32, type2: i32) -> bool {
    type1 == 6 && type2 == 6 // IS_STRING
}

#[derive(Debug, PartialEq)]
pub enum BitwiseStringShape {
    OneChar,
    Op1Longer,
    Op2Longer,
}

pub fn bitwise_string_shape(len1: u64, len2: u64) -> BitwiseStringShape {
    if len1 >= len2 {
        if len1 == len2 && crate::zend_type_core::value_is_one(len1) {
            BitwiseStringShape::OneChar
        } else {
            BitwiseStringShape::Op1Longer
        }
    } else {
        BitwiseStringShape::Op2Longer
    }
}

#[cfg(test)]
mod tests {
    use super::{div_double, bitwise_string_path, bitwise_string_shape, BitwiseStringShape,arith_fast_decision, ArithFastDecision,
        add_long, dec_long, div_long, inc_long, mod_long, mul_long, pow_long, shift_left_long,
        bitwise_bytes, bitwise_not_decision, bitwise_op_byte, bitwise_op_long, not_bytes, not_long, shift_right_long, sub_long,
        BitwiseNotDecision, BitwiseOp,
        ArithResult,
    };

    fn pow(base: i64, exp: i64) -> ArithResult {
        pow_long(base, exp, &|b, e| b.powf(e))
    }

    #[test]
    fn pow_vectors() {
        assert_eq!(pow(2, 10), ArithResult::Long(1024));
        assert_eq!(pow(0, 0), ArithResult::Long(1));
        assert_eq!(pow(0, 5), ArithResult::Long(0));
        assert_eq!(pow(5, 0), ArithResult::Long(1));
        assert_eq!(pow(-2, 3), ArithResult::Long(-8));
        assert_eq!(pow(-2, 63), ArithResult::Long(i64::MIN));
        assert_eq!(pow(2, 62), ArithResult::Long(1 << 62));
        // overflow arms fall back to double
        assert_eq!(pow(2, 63), ArithResult::Double(9223372036854775808.0));
        assert_eq!(pow(10, 19), ArithResult::Double(1e19));
        assert_eq!(pow(2, -2), ArithResult::Double(0.25));
        assert_eq!(pow(1, i64::MAX), ArithResult::Long(1));
        assert_eq!(pow(-1, i64::MAX), ArithResult::Long(-1));
    }

    #[test]
    fn div_mod_vectors() {
        assert_eq!(div_long(6, 3), Some(ArithResult::Long(2)));
        assert_eq!(div_long(7, 2), Some(ArithResult::Double(3.5)));
        assert_eq!(div_long(1, 0), None);
        assert_eq!(
            div_long(i64::MIN, -1),
            Some(ArithResult::Double(9223372036854775808.0))
        );
        assert_eq!(div_long(-6, 3), Some(ArithResult::Long(-2)));
        assert_eq!(mod_long(7, 3), Some(1));
        assert_eq!(mod_long(-7, 3), Some(-1));
        assert_eq!(mod_long(7, -3), Some(1));
        assert_eq!(mod_long(i64::MIN, -1), Some(0));
        assert_eq!(mod_long(1, 0), None);
    }

    #[test]
    fn add_sub_mul_vectors() {
        assert_eq!(add_long(2, 3), ArithResult::Long(5));
        assert_eq!(add_long(i64::MAX, 1), ArithResult::Double(9223372036854775808.0));
        assert_eq!(sub_long(2, 3), ArithResult::Long(-1));
        assert_eq!(sub_long(i64::MIN, 1), ArithResult::Double(-9223372036854775808.0));
        assert_eq!(mul_long(6, 7), ArithResult::Long(42));
        assert_eq!(mul_long(i64::MAX, 2), ArithResult::Double(1.8446744073709552e19));
        assert_eq!(mul_long(i64::MIN, -1), ArithResult::Double(9223372036854775808.0));
    }

    #[test]
    fn inc_dec_vectors() {
        assert_eq!(inc_long(0), ArithResult::Long(1));
        assert_eq!(inc_long(-1), ArithResult::Long(0));
        assert_eq!(inc_long(i64::MAX - 1), ArithResult::Long(i64::MAX));
        assert_eq!(inc_long(i64::MAX), ArithResult::Double(9223372036854775808.0));
        assert_eq!(dec_long(0), ArithResult::Long(-1));
        assert_eq!(dec_long(1), ArithResult::Long(0));
        assert_eq!(dec_long(i64::MIN + 1), ArithResult::Long(i64::MIN));
        assert_eq!(dec_long(i64::MIN), ArithResult::Double(-9223372036854775808.0));
    }

    #[test]
    fn shift_vectors() {
        assert_eq!(shift_left_long(1, 0), Some(1));
        assert_eq!(shift_left_long(1, 63), Some(i64::MIN));
        assert_eq!(shift_left_long(-1, 1), Some(-2));
        assert_eq!(shift_left_long(5, 64), Some(0));
        assert_eq!(shift_left_long(5, i64::MAX), Some(0));
        assert_eq!(shift_left_long(5, -1), None);
        assert_eq!(shift_right_long(-8, 2), Some(-2));
        assert_eq!(shift_right_long(8, 2), Some(2));
        assert_eq!(shift_right_long(-1, 64), Some(-1));
        assert_eq!(shift_right_long(1, 64), Some(0));
        assert_eq!(shift_right_long(1, -1), None);
    }

    #[test]
    fn bitwise_not_vectors() {
        use BitwiseNotDecision::*;
        assert_eq!(bitwise_not_decision(4), Long);
        assert_eq!(bitwise_not_decision(5), Double);
        assert_eq!(bitwise_not_decision(6), Str);
        assert_eq!(bitwise_not_decision(10), DerefReference);
        for t in [0, 1, 2, 3, 7, 8, 9] {
            assert_eq!(bitwise_not_decision(t), DoOperationOrTypeError);
        }
        assert_eq!(not_long(0), -1);
        assert_eq!(not_long(-1), 0);
        let mut dst = [0u8; 4];
        not_bytes(&mut dst, &[0, 0xff, 0x0f, b'a']);
        assert_eq!(dst, [0xff, 0, 0xf0, !b'a']);
    }

    #[test]
    fn bitwise_op_vectors() {
        assert_eq!(bitwise_op_long(BitwiseOp::Or, 0b1010, 0b0101), 0b1111);
        assert_eq!(bitwise_op_long(BitwiseOp::And, 0b1010, 0b0101), 0);
        assert_eq!(bitwise_op_long(BitwiseOp::Xor, -1, 0), -1);
        assert_eq!(bitwise_op_byte(BitwiseOp::Xor, 0xff, 0x0f), 0xf0);
        let mut dst = [0u8; 4];
        bitwise_bytes(BitwiseOp::Or, &mut dst, b"abcd", b"xy");
        assert_eq!(&dst, b"y{cd");
        bitwise_bytes(BitwiseOp::And, &mut dst[..2], b"abcd", b"xy");
        assert_eq!(&dst[..2], b"``");
    }
    #[test]
    fn arith_fast_vectors() {
        use ArithFastDecision::*;
        assert_eq!(arith_fast_decision(4, 4), LongLong);
        assert_eq!(arith_fast_decision(5, 5), DoubleDouble);
        assert_eq!(arith_fast_decision(4, 5), LongDouble);
        assert_eq!(arith_fast_decision(5, 4), DoubleLong);
        assert_eq!(arith_fast_decision(7, 7), ArrayArray);
        for (a, b) in [(1, 1), (6, 4), (4, 6), (8, 4), (10, 4), (7, 4), (2, 3)] {
            assert_eq!(arith_fast_decision(a, b), Slow);
        }
    }
    #[test]
    fn bitwise_string_vectors() {
        assert!(bitwise_string_path(6, 6));
        for (a, b) in [(6, 4), (4, 6), (4, 4), (10, 6)] {
            assert!(!bitwise_string_path(a, b));
        }
        assert_eq!(bitwise_string_shape(1, 1), BitwiseStringShape::OneChar);
        assert_eq!(bitwise_string_shape(0, 0), BitwiseStringShape::Op1Longer);
        assert_eq!(bitwise_string_shape(2, 2), BitwiseStringShape::Op1Longer);
        assert_eq!(bitwise_string_shape(3, 1), BitwiseStringShape::Op1Longer);
        assert_eq!(bitwise_string_shape(1, 3), BitwiseStringShape::Op2Longer);
        assert_eq!(bitwise_string_shape(0, 1), BitwiseStringShape::Op2Longer);
    }

    #[test]
    fn div_double_vectors() {
        assert_eq!(div_double(6.0, 3.0), Some(2.0));
        assert_eq!(div_double(1.0, 0.0), None);
        assert_eq!(div_double(1.0, -0.0), None);
        assert_eq!(div_double(0.0, 0.0), None);
        assert!(div_double(1.0, f64::NAN).unwrap().is_nan());
        assert_eq!(div_double(f64::INFINITY, 2.0), Some(f64::INFINITY));
        assert_eq!(div_double(-7.0, 2.0), Some(-3.5));
    }
}
