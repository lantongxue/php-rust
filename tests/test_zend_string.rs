//! Tests for the translated `Zend/zend_string.c` (module `zend_string`).
//!
//! These exercise the real translated functions against behavior taken from
//! the C originals (Zend/zend_string.c, Zend/zend_string.h). Allocation now
//! goes through the real translated Zend MM (`zend_alloc`), so each test
//! starts it via `php_c2rust::init_mm_for_tests()` first.

use php_c2rust::zend_operators::{zend_long_to_str, zend_str_tolower_copy, zend_string_tolower_ex};
use php_c2rust::zend_string::*;
use std::ffi::{c_char, CString};

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}

unsafe fn str_bytes(s: *const zend_string) -> Vec<u8> {
    let len = (*s).len;
    let ptr = (*s).val.as_ptr() as *const u8;
    std::slice::from_raw_parts(ptr, len).to_vec()
}

unsafe fn str_text(s: *const zend_string) -> String {
    String::from_utf8(str_bytes(s)).unwrap()
}

#[test]
fn init_alloc_len_and_content() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let s = zend_string_init(cstr("hello").as_ptr(), 5, false);
        assert!(!s.is_null());
        assert_eq!((*s).len, 5);
        assert_eq!(str_text(s), "hello");
        assert_eq!((*s).gc.refcount, 1);
        zend_string_release(s);

        let s = zend_string_alloc(3, false);
        assert!(!s.is_null());
        assert_eq!((*s).len, 3);
        zend_string_release(s);
    }
}

#[test]
fn copy_shares_and_refcounts() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let s = zend_string_init(cstr("abc").as_ptr(), 3, false);
        let c = zend_string_copy(s);
        assert_eq!(c, s, "copy returns the same pointer");
        assert_eq!((*s).gc.refcount, 2);
        zend_string_release(c);
        assert_eq!((*s).gc.refcount, 1);
        zend_string_release(s);
    }
}

#[test]
fn dup_makes_independent_copy() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let s = zend_string_init(cstr("abc").as_ptr(), 3, false);
        let d = zend_string_dup(s, false);
        assert_ne!(d, s, "dup allocates a new string");
        assert_eq!(str_text(d), "abc");
        assert_eq!((*d).gc.refcount, 1);
        assert_eq!((*s).gc.refcount, 1);
        zend_string_release(d);
        zend_string_release(s);
    }
}

#[test]
fn equality() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let a = zend_string_init(cstr("hello").as_ptr(), 5, false);
        let b = zend_string_init(cstr("hello").as_ptr(), 5, false);
        let c = zend_string_init(cstr("world").as_ptr(), 5, false);
        let d = zend_string_init(cstr("hell").as_ptr(), 4, false);

        assert!(zend_string_equal_content(a, b));
        assert!(zend_string_equal_val(a, b));
        assert!(!zend_string_equal_content(a, c));
        assert!(!zend_string_equal_val(a, c));
        assert!(!zend_string_equal_content(a, d));
        assert!(zend_string_equals_cstr(a, cstr("hello").as_ptr(), 5));
        assert!(!zend_string_equals_cstr(a, cstr("hell").as_ptr(), 4));

        for s in [a, b, c, d] {
            zend_string_release(s);
        }
    }
}

#[test]
fn concat() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let cat = zend_string_concat2(cstr("foo").as_ptr(), 3, cstr("bar").as_ptr(), 3);
        assert_eq!(str_text(cat), "foobar");
        zend_string_release(cat);

        let cat = zend_string_concat3(
            cstr("a").as_ptr(),
            1,
            cstr("b").as_ptr(),
            1,
            cstr("c").as_ptr(),
            1,
        );
        assert_eq!(str_text(cat), "abc");
        zend_string_release(cat);
    }
}

#[test]
fn hash_is_deterministic() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let a = zend_string_init(cstr("hello").as_ptr(), 5, false);
        let b = zend_string_init(cstr("hello").as_ptr(), 5, false);
        let c = zend_string_init(cstr("world").as_ptr(), 5, false);

        let ha = zend_string_hash_func(a);
        let hb = zend_string_hash_func(b);
        let hc = zend_string_hash_func(c);
        assert_eq!(ha, hb, "same content hashes the same");
        assert_ne!(ha, hc, "different content hashes differently");
        assert_eq!((*a).h, ha, "hash is cached in the string");

        // zend_hash_func on raw bytes agrees with the string hash.
        let raw = zend_hash_func(cstr("hello").as_ptr(), 5);
        assert_eq!(raw, ha);

        for s in [a, b, c] {
            zend_string_release(s);
        }
    }
}

#[test]
fn tolower_and_long_to_str() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // The tolower/long-to-str helpers live in zend_operators now, whose
        // _zend_string is a separate (layout-identical) type from this
        // module's; cast at the boundary, as the hash tests do.
        let s = zend_string_init(cstr("HeLLo WoRLd").as_ptr(), 11, false);
        let lower = zend_string_tolower_ex(s as *mut _, false);
        assert_eq!(str_text(lower as *const _), "hello world");
        zend_string_release(lower as *mut _);
        zend_string_release(s);

        // Already lowercase: tolower returns a copy of the same string.
        let s = zend_string_init(cstr("abc").as_ptr(), 3, false);
        let lower = zend_string_tolower_ex(s as *mut _, false);
        assert_eq!(lower as *const _, s as *const _);
        assert_eq!((*s).gc.refcount, 2);
        zend_string_release(lower as *mut _);
        zend_string_release(s);

        for (num, want) in [(0i64, "0"), (42, "42"), (-7, "-7"), (123456789, "123456789")] {
            let s = zend_long_to_str(num);
            assert_eq!(str_text(s as *const _), want);
            zend_string_release(s as *mut _);
        }

        // tolower via the raw copy helper.
        let mut buf = [0 as c_char; 8];
        zend_str_tolower_copy(buf.as_mut_ptr(), cstr("AbC").as_ptr(), 3);
        assert_eq!(buf[0] as u8, b'a');
        assert_eq!(buf[1] as u8, b'b');
        assert_eq!(buf[2] as u8, b'c');
        assert_eq!(buf[3], 0);
    }
}
