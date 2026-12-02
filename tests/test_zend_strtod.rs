//! Tests for the translated `Zend/zend_strtod.c` (module `zend_strtod`).
//!
//! `zend_strtod` is PHP's correctly-rounded decimal→double (David Gay's
//! dtoa, Zend/zend_strtod.c), `zend_gcvt` formats a double with a given
//! precision, and `zend_dtoa` produces the digit string plus decimal-point
//! position. Expected values were probed against the translated code and
//! cross-checked against Rust's correctly-rounded float parsing where
//! applicable. Two PHP quirks are asserted explicitly: `zend_strtod` does
//! NOT parse "inf"/"NaN" (it returns 0.0 and leaves the end pointer at
//! the start), and it does NOT parse hex floats (there is a separate
//! `zend_hex_strtod` for those).
//!
//! The MM lock from `init_mm_for_tests()` also serializes these tests:
//! the strtod bigint freelist lives in the shared executor_globals.

use php_c2rust::zend_strtod::{zend_dtoa, zend_freedtoa, zend_gcvt, zend_strtod};
use std::ffi::{c_char, CString};

fn strtod(s: &str) -> (f64, usize) {
    unsafe {
        let c = CString::new(s).unwrap();
        let mut end: *const c_char = std::ptr::null();
        let v = zend_strtod(c.as_ptr(), &mut end);
        let off = end as usize - c.as_ptr() as usize;
        (v, off)
    }
}

fn gcvt(v: f64, ndigit: i32) -> String {
    unsafe {
        let mut buf = [0i8; 64];
        let r = zend_gcvt(v, ndigit, b'.' as i8, b'E' as i8, buf.as_mut_ptr());
        std::ffi::CStr::from_ptr(r).to_str().unwrap().to_string()
    }
}

#[test]
fn strtod_decimals_are_correctly_rounded() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // Bit-for-bit agreement with Rust's correctly-rounded parser.
        for s in ["3.14", "0.1", "1e-10", "1.7976931348623157e308", "5e-324", "2.5", "-0.001"] {
            let (v, off) = strtod(s);
            assert_eq!(v.to_bits(), s.parse::<f64>().unwrap().to_bits(), "{s}");
            assert_eq!(off, s.len(), "{s} must be fully consumed");
        }
    }
}

#[test]
fn strtod_endptr_and_whitespace() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let (v, off) = strtod("  -2.5e3");
        assert_eq!(v, -2500.0);
        assert_eq!(off, 8, "leading whitespace is skipped");

        let (v, off) = strtod("42abc");
        assert_eq!(v, 42.0);
        assert_eq!(off, 2, "stops at the first non-numeric char");

        let (v, off) = strtod("");
        assert_eq!(v, 0.0);
        assert_eq!(off, 0);
    }
}

#[test]
fn strtod_rejects_inf_nan_and_hex() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // Unlike C's strtod and Rust's f64::from_str, PHP's zend_strtod
        // has no inf/nan handling: it returns 0.0 and consumes nothing.
        for s in ["inf", "INF", "NaN", "nan"] {
            let (v, off) = strtod(s);
            assert_eq!(v, 0.0, "{s}");
            assert_eq!(off, 0, "{s}");
        }
        // Hex floats are a separate function (zend_hex_strtod).
        let (v, off) = strtod("0x10");
        assert_eq!(v, 0.0);
        assert_eq!(off, 1, "only the leading 0 is consumed");
    }
}

#[test]
fn gcvt_formats() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        assert_eq!(gcvt(3.14159, 14), "3.14159");
        assert_eq!(gcvt(1.0, 14), "1");
        assert_eq!(gcvt(1e20, 14), "1.0E+20");
        assert_eq!(gcvt(0.00001, 14), "1.0E-5");
        assert_eq!(gcvt(123456.0, 6), "123456");
        assert_eq!(gcvt(-2.5, 14), "-2.5");
    }
}

#[test]
fn dtoa_modes() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // mode 0: shortest digits that round-trip; mode 2: ndigits
        // significant digits. decpt is the decimal-point position, sign
        // the sign flag; the digit buffer is freed with zend_freedtoa.
        let mut decpt = 0i32;
        let mut sign = false;
        let mut rve: *mut c_char = std::ptr::null_mut();
        let digits = zend_dtoa(3.14, 0, 0, &mut decpt, &mut sign, &mut rve);
        assert_eq!(std::ffi::CStr::from_ptr(digits).to_str().unwrap(), "314");
        assert_eq!(decpt, 1);
        assert!(!sign);
        zend_freedtoa(digits);

        let digits = zend_dtoa(3.14159, 2, 4, &mut decpt, &mut sign, &mut rve);
        assert_eq!(std::ffi::CStr::from_ptr(digits).to_str().unwrap(), "3142");
        assert_eq!(decpt, 1);
        zend_freedtoa(digits);

        let digits = zend_dtoa(-0.5, 0, 0, &mut decpt, &mut sign, &mut rve);
        assert_eq!(std::ffi::CStr::from_ptr(digits).to_str().unwrap(), "5");
        assert_eq!(decpt, 0);
        assert!(sign);
        zend_freedtoa(digits);
    }
}
