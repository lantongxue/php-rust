//! Tests for the translated `Zend/zend_operators.c` (module `zend_operators`).
//!
//! These exercise the arithmetic, comparison, conversion and string
//! operators on zvals, against the behavior of the C originals
//! (Zend/zend_operators.c, Zend/zend_operators.h). The module's zval type
//! is used throughout; strings are created with the zend_string module and
//! cast across the module boundary (layout-identical types).
//!
//! Two setup notes:
//! - EG(precision) is set to 14 (PHP's default) in each test; the zeroed
//!   globals would otherwise format floats with 1 significant digit.
//! - Long division/modulo by zero is NOT tested: it throws
//!   DivisionByZeroError, and without an executor the throw path aborts
//!   (see the zend_throw_error stub). Double division by zero is fine
//!   (it yields +/-inf).
//!
//! The MM is process-global single-threaded state (NTS build), so every
//! test takes the serializing guard from `php_c2rust::init_mm_for_tests()`.

use php_c2rust::zend_hash::_zend_new_array;
use php_c2rust::zend_operators::*;
use php_c2rust::zend_string::{zend_string_init, zend_string_release};
use std::ffi::CString;

const IS_NULL: u32 = 1;
const IS_FALSE: u32 = 2;
const IS_TRUE: u32 = 3;
const IS_LONG: u32 = 4;
const IS_DOUBLE: u32 = 5;
// Extended type (zend_types.h): refcounted flag in the upper byte.
const IS_STRING_EX: u32 = 6 | (1 << 8);
const IS_ARRAY_EX: u32 = 7 | (1 << 8) | (2 << 8);
const SUCCESS: i32 = 0;

fn long_zv(n: i64) -> zval {
    let mut zv: zval = unsafe { std::mem::zeroed() };
    zv.value.lval = n;
    zv.u1.type_info = IS_LONG;
    zv
}

fn double_zv(d: f64) -> zval {
    let mut zv: zval = unsafe { std::mem::zeroed() };
    zv.value.dval = d;
    zv.u1.type_info = IS_DOUBLE;
    zv
}

fn str_zv(s: &str) -> zval {
    unsafe {
        let c = CString::new(s).unwrap();
        let p = zend_string_init(c.as_ptr(), s.len(), false);
        assert!(!p.is_null());
        let mut zv: zval = std::mem::zeroed();
        zv.value.str_0 = p as *mut _;
        zv.u1.type_info = IS_STRING_EX;
        zv
    }
}

fn bool_zv(b: bool) -> zval {
    let mut zv: zval = unsafe { std::mem::zeroed() };
    zv.u1.type_info = if b { IS_TRUE } else { IS_FALSE };
    zv
}

fn null_zv() -> zval {
    let mut zv: zval = unsafe { std::mem::zeroed() };
    zv.u1.type_info = IS_NULL;
    zv
}

fn res_long(zv: &zval) -> i64 {
    unsafe {
        assert_eq!(zv.u1.type_info & 0xff, IS_LONG, "expected IS_LONG");
        zv.value.lval
    }
}

fn res_double(zv: &zval) -> f64 {
    unsafe {
        assert_eq!(zv.u1.type_info & 0xff, IS_DOUBLE, "expected IS_DOUBLE");
        zv.value.dval
    }
}

fn res_bool(zv: &zval) -> bool {
    unsafe {
        match zv.u1.type_info & 0xff {
            IS_TRUE => true,
            IS_FALSE => false,
            t => panic!("expected bool, got type {t}"),
        }
    }
}

fn res_str(zv: &zval) -> String {
    unsafe {
        assert_eq!(zv.u1.type_info & 0xff, 6, "expected IS_STRING");
        let s = zv.value.str_0 as *const php_c2rust::zend_string::zend_string;
        let len = (*s).len;
        let bytes = std::slice::from_raw_parts((*s).val.as_ptr() as *const u8, len);
        String::from_utf8(bytes.to_vec()).unwrap()
    }
}

/// Release a zval that owns a string (result of concat/convert/etc.).
fn free_str_zv(zv: &mut zval) {
    unsafe {
        if zv.u1.type_info & 0xff == 6 {
            zend_string_release(zv.value.str_0 as *mut _);
            zv.u1.type_info = IS_NULL;
        }
    }
}

/// Binary-op helper: run `f(result, op1, op2)` and return the result zval.
fn binop(
    f: unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> i32,
    mut a: zval,
    mut b: zval,
) -> zval {
    unsafe {
        let mut r: zval = std::mem::zeroed();
        assert_eq!(f(&mut r, &mut a, &mut b), SUCCESS);
        free_str_zv(&mut a);
        free_str_zv(&mut b);
        r
    }
}

fn set_precision_14() {
    unsafe {
        executor_globals.precision = 14;
    }
}

#[test]
fn executor_globals_layout_matches() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // The shim's executor_globals/compiler_globals storage is sized
        // from the zend_hash / zend_string copies of these structs; the
        // operators module reads the same symbols through its own copy.
        // Sizes must agree or field offsets (e.g. precision) would be wrong.
        assert_eq!(
            std::mem::size_of::<zend_executor_globals>(),
            std::mem::size_of::<php_c2rust::zend_hash::zend_executor_globals>()
        );
        assert_eq!(
            std::mem::size_of::<_zend_compiler_globals>(),
            std::mem::size_of::<php_c2rust::zend_string::_zend_compiler_globals>()
        );
    }
}

#[test]
fn long_add_sub_mul() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert_eq!(res_long(&binop(add_function, long_zv(40), long_zv(2))), 42);
        assert_eq!(res_long(&binop(sub_function, long_zv(40), long_zv(2))), 38);
        assert_eq!(res_long(&binop(mul_function, long_zv(6), long_zv(7))), 42);
        assert_eq!(res_long(&binop(add_function, long_zv(-5), long_zv(5))), 0);

        // Overflow switches to double (fast_long_add_function fallback).
        let r = binop(add_function, long_zv(i64::MAX), long_zv(1));
        assert_eq!(res_double(&r), 9223372036854775808.0);
        let r = binop(sub_function, long_zv(i64::MIN), long_zv(1));
        assert_eq!(res_double(&r), -9223372036854775808.0);
        let r = binop(mul_function, long_zv(i64::MAX), long_zv(2));
        assert_eq!(res_double(&r), 18446744073709551616.0);
    }
}

#[test]
fn double_arithmetic_and_pow() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert_eq!(res_double(&binop(add_function, double_zv(1.5), double_zv(2.25))), 3.75);
        assert_eq!(res_double(&binop(sub_function, double_zv(5.5), double_zv(2.0))), 3.5);
        assert_eq!(res_double(&binop(mul_function, double_zv(2.0), double_zv(3.0))), 6.0);
        assert_eq!(res_double(&binop(div_function, double_zv(7.0), double_zv(2.0))), 3.5);
        // Division by zero throws DivisionByZeroError for longs AND
        // doubles alike (div_function_base returns DIV_BY_ZERO for both),
        // so it is not exercised here: without an executor the throw
        // path aborts the test process.
        // Mixed long/double promotes to double.
        assert_eq!(res_double(&binop(add_function, long_zv(1), double_zv(0.5))), 1.5);
        // pow(2, 10) == 1024.
        let r = binop(pow_function, long_zv(2), long_zv(10));
        assert_eq!(zval_get_double_func(&r), 1024.0);
    }
}

#[test]
fn mod_and_div_long() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert_eq!(res_long(&binop(mod_function, long_zv(10), long_zv(3))), 1);
        assert_eq!(res_long(&binop(mod_function, long_zv(-10), long_zv(3))), -1);
        // PHP's `/` returns int only when the quotient is exact, else float.
        assert_eq!(res_long(&binop(div_function, long_zv(6), long_zv(2))), 3);
        assert_eq!(res_double(&binop(div_function, long_zv(7), long_zv(2))), 3.5);
        assert_eq!(res_double(&binop(div_function, long_zv(-7), long_zv(2))), -3.5);
    }
}

#[test]
fn bitwise_and_shifts() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert_eq!(res_long(&binop(bitwise_or_function, long_zv(0b1100), long_zv(0b1010))), 0b1110);
        assert_eq!(res_long(&binop(bitwise_and_function, long_zv(0b1100), long_zv(0b1010))), 0b1000);
        assert_eq!(res_long(&binop(bitwise_xor_function, long_zv(0b1100), long_zv(0b1010))), 0b0110);
        assert_eq!(res_long(&binop(shift_left_function, long_zv(1), long_zv(10))), 1024);
        assert_eq!(res_long(&binop(shift_right_function, long_zv(1024), long_zv(10))), 1);
        assert_eq!(res_long(&binop(shift_right_function, long_zv(-8), long_zv(1))), -4);

        let mut v = long_zv(5);
        let mut r: zval = std::mem::zeroed();
        assert_eq!(bitwise_not_function(&mut r, &mut v), SUCCESS);
        assert_eq!(res_long(&r), -6);
    }
}

#[test]
fn boolean_ops() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut v = bool_zv(true);
        let mut r: zval = std::mem::zeroed();
        assert_eq!(boolean_not_function(&mut r, &mut v), SUCCESS);
        assert!(!res_bool(&r));

        assert!(res_bool(&binop(boolean_xor_function, bool_zv(true), bool_zv(false))));
        assert!(!res_bool(&binop(boolean_xor_function, bool_zv(true), bool_zv(true))));

        // boolean_not on long 0 is true.
        let mut v = long_zv(0);
        let mut r: zval = std::mem::zeroed();
        assert_eq!(boolean_not_function(&mut r, &mut v), SUCCESS);
        assert!(res_bool(&r));
    }
}

#[test]
fn concat_strings() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut r = binop(concat_function, str_zv("hello"), str_zv("world"));
        assert_eq!(res_str(&r), "helloworld");
        free_str_zv(&mut r);

        // Concatenation converts operands: 42 . "!" == "42!".
        let mut r = binop(concat_function, long_zv(42), str_zv("!"));
        assert_eq!(res_str(&r), "42!");
        free_str_zv(&mut r);
    }
}

#[test]
fn string_compare() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert_eq!(string_compare_function(&mut str_zv("abc"), &mut str_zv("abd")), -1);
        assert_eq!(string_compare_function(&mut str_zv("abc"), &mut str_zv("abc")), 0);
        assert_eq!(string_compare_function(&mut str_zv("abd"), &mut str_zv("abc")), 1);
        // Numeric comparison: "10" vs 2 -> 10 > 2.
        let mut r: zval = std::mem::zeroed();
        assert_eq!(compare_function(&mut r, &mut str_zv("10"), &mut long_zv(2)), SUCCESS);
        assert_eq!(res_long(&r), 1);
        let mut r: zval = std::mem::zeroed();
        assert_eq!(compare_function(&mut r, &mut long_zv(42), &mut str_zv("42")), SUCCESS);
        assert_eq!(res_long(&r), 0);
    }
}

#[test]
fn loose_vs_strict_equality() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut r: zval = std::mem::zeroed();
        assert_eq!(is_equal_function(&mut r, &mut long_zv(42), &mut str_zv("42")), SUCCESS);
        assert!(res_bool(&r));
        let mut r: zval = std::mem::zeroed();
        assert_eq!(is_identical_function(&mut r, &mut long_zv(42), &mut str_zv("42")), SUCCESS);
        assert!(!res_bool(&r));
        let mut r: zval = std::mem::zeroed();
        assert_eq!(is_identical_function(&mut r, &mut str_zv("42"), &mut str_zv("42")), SUCCESS);
        assert!(res_bool(&r));
        // 1 == true (loose) but 1 !== true (strict).
        let mut r: zval = std::mem::zeroed();
        assert_eq!(is_equal_function(&mut r, &mut long_zv(1), &mut bool_zv(true)), SUCCESS);
        assert!(res_bool(&r));
        let mut r: zval = std::mem::zeroed();
        assert_eq!(is_identical_function(&mut r, &mut long_zv(1), &mut bool_zv(true)), SUCCESS);
        assert!(!res_bool(&r));
    }
}

#[test]
fn ordering() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut r: zval = std::mem::zeroed();
        assert_eq!(is_smaller_function(&mut r, &mut long_zv(1), &mut long_zv(2)), SUCCESS);
        assert!(res_bool(&r));
        let mut r: zval = std::mem::zeroed();
        assert_eq!(is_smaller_or_equal_function(&mut r, &mut long_zv(2), &mut long_zv(2)), SUCCESS);
        assert!(res_bool(&r));
        let mut r: zval = std::mem::zeroed();
        assert_eq!(is_smaller_function(&mut r, &mut str_zv("abc"), &mut str_zv("abd")), SUCCESS);
        assert!(res_bool(&r));
    }
}

#[test]
fn convert_numbers() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut v = str_zv("42");
        convert_to_long(&mut v);
        assert_eq!(res_long(&v), 42);

        let mut v = str_zv("3.99");
        convert_to_long(&mut v);
        assert_eq!(res_long(&v), 3);

        let mut v = str_zv("3.14");
        convert_to_double(&mut v);
        assert_eq!(res_double(&v), 3.14);

        let mut v = long_zv(42);
        convert_to_double(&mut v);
        assert_eq!(res_double(&v), 42.0);

        let mut v = double_zv(3.99);
        convert_to_long(&mut v);
        assert_eq!(res_long(&v), 3);
    }
}

#[test]
fn convert_string_with_trailing_junk_warns_but_converts() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // "42abc" -> 42. The C code reports E_WARNING via zend_error;
        // the shim prints the message and conversion continues.
        let mut v = str_zv("42abc");
        convert_to_long(&mut v);
        assert_eq!(res_long(&v), 42);
    }
}

#[test]
fn convert_to_string() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        set_precision_14();
        let mut v = long_zv(42);
        _convert_to_string(&mut v);
        assert_eq!(res_str(&v), "42");
        free_str_zv(&mut v);

        let mut v = double_zv(3.14);
        _convert_to_string(&mut v);
        assert_eq!(res_str(&v), "3.14");
        free_str_zv(&mut v);

        let mut v = double_zv(1.0);
        _convert_to_string(&mut v);
        assert_eq!(res_str(&v), "1");
        free_str_zv(&mut v);

        let mut v = bool_zv(true);
        _convert_to_string(&mut v);
        assert_eq!(res_str(&v), "1");
        free_str_zv(&mut v);

        let mut v = bool_zv(false);
        _convert_to_string(&mut v);
        assert_eq!(res_str(&v), "");
        free_str_zv(&mut v);

        let mut v = null_zv();
        _convert_to_string(&mut v);
        assert_eq!(res_str(&v), "");
        free_str_zv(&mut v);
    }
}

#[test]
fn long_double_to_str() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        set_precision_14();
        // Single digits come from the interned one-char strings, which
        // init_mm_for_tests now initializes.
        for (num, want) in [(0i64, "0"), (9, "9"), (42, "42"), (-7, "-7"), (i64::MAX, "9223372036854775807"), (i64::MIN, "-9223372036854775808")] {
            let s = zend_long_to_str(num);
            let text = {
                let p = s as *const php_c2rust::zend_string::zend_string;
                let len = (*p).len;
                String::from_utf8(std::slice::from_raw_parts((*p).val.as_ptr() as *const u8, len).to_vec()).unwrap()
            };
            assert_eq!(text, want, "zend_long_to_str({num})");
            zend_string_release(s as *mut _);
        }
        for (d, want) in [(3.14, "3.14"), (1.0, "1"), (0.5, "0.5"), (100.0, "100"), (-2.5, "-2.5")] {
            let s = zend_double_to_str(d);
            let text = {
                let p = s as *const php_c2rust::zend_string::zend_string;
                let len = (*p).len;
                String::from_utf8(std::slice::from_raw_parts((*p).val.as_ptr() as *const u8, len).to_vec()).unwrap()
            };
            assert_eq!(text, want, "zend_double_to_str({d})");
            zend_string_release(s as *mut _);
        }
    }
}

#[test]
fn increment_decrement() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut v = long_zv(41);
        assert_eq!(increment_function(&mut v), SUCCESS);
        assert_eq!(res_long(&v), 42);

        let mut v = long_zv(42);
        assert_eq!(decrement_function(&mut v), SUCCESS);
        assert_eq!(res_long(&v), 41);

        // Overflow on increment switches to double.
        let mut v = long_zv(i64::MAX);
        assert_eq!(increment_function(&mut v), SUCCESS);
        assert_eq!(res_double(&v), 9223372036854775808.0);

        // PHP string increment: "a"++ == "b", "z"++ == "aa".
        let mut v = str_zv("a");
        assert_eq!(increment_function(&mut v), SUCCESS);
        assert_eq!(res_str(&v), "b");
        free_str_zv(&mut v);
        let mut v = str_zv("z");
        assert_eq!(increment_function(&mut v), SUCCESS);
        assert_eq!(res_str(&v), "aa");
        free_str_zv(&mut v);
    }
}

#[test]
fn is_true_values() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert!(!zend_is_true(&long_zv(0)));
        assert!(zend_is_true(&long_zv(1)));
        assert!(!zend_is_true(&double_zv(0.0)));
        assert!(zend_is_true(&double_zv(0.5)));
        assert!(!zend_is_true(&null_zv()));
        assert!(!zend_is_true(&bool_zv(false)));
        assert!(zend_is_true(&bool_zv(true)));
        assert!(!zend_is_true(&str_zv("")));
        assert!(!zend_is_true(&str_zv("0")));
        assert!(zend_is_true(&str_zv("00")));
        assert!(zend_is_true(&str_zv("foo")));

        // Empty array is falsy.
        let ht = _zend_new_array(4);
        let mut zv: zval = std::mem::zeroed();
        zv.value.arr = ht as *mut _;
        zv.u1.type_info = IS_ARRAY_EX;
        assert!(!zend_is_true(&zv));
        php_c2rust::zend_variables::zval_ptr_dtor(
            &mut zv as *mut zval as *mut php_c2rust::zend_variables::zval,
        );
    }
}

#[test]
fn zval_getters() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        set_precision_14();
        assert_eq!(zval_get_long_func(&str_zv("42"), false), 42);
        assert_eq!(zval_get_double_func(&str_zv("3.14")), 3.14);
        let s = zval_get_string_func(&mut long_zv(42));
        let text = {
            let p = s as *const php_c2rust::zend_string::zend_string;
            let len = (*p).len;
            String::from_utf8(std::slice::from_raw_parts((*p).val.as_ptr() as *const u8, len).to_vec()).unwrap()
        };
        assert_eq!(text, "42");
        zend_string_release(s as *mut _);
    }
}
