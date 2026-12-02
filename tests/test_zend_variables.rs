//! Tests for the translated `Zend/zend_variables.c` (module `zend_variables`).
//!
//! The dtor/copy helpers are the core of PHP's value ownership: a zval
//! holding a refcounted string or array must release it exactly when the
//! last reference goes away, and `zval_copy_ctor_func` must duplicate the
//! value (independent copies). Behavior is taken from
//! Zend/zend_variables.c.
//!
//! The MM is process-global single-threaded state (NTS build), so every
//! test takes the serializing guard from `php_c2rust::init_mm_for_tests()`.
//! Destruction is observed two ways: the refcount transition (the value
//! stays alive while refs remain) and `zend_memory_usage` dropping once
//! the last ref is gone (the MM decrements `heap->size` on free).

use php_c2rust::zend_alloc::zend_memory_usage;
use php_c2rust::zend_hash::{_zend_new_array, zend_hash_index_add_new, zend_hash_num_elements};
use php_c2rust::zend_string::{zend_string_init, zend_string_release};
use php_c2rust::zend_variables::*;
use std::ffi::CString;

const IS_NULL: u32 = 1;
const IS_STRING: u32 = 6;
const IS_ARRAY: u32 = 7;
// Extended types (zend_types.h): the refcounted/collectable flags live in
// the upper byte of type_info (Z_TYPE_FLAGS_SHIFT == 8). A plain IS_STRING
// zval looks non-refcounted to zval_add_ref/zval_ptr_dtor, so real string
// and array zvals use IS_*_EX — this is what ZVAL_STR/ZVAL_ARR set.
const IS_STRING_EX: u32 = IS_STRING | (1 << 8); // IS_TYPE_REFCOUNTED
const IS_ARRAY_EX: u32 = IS_ARRAY | (1 << 8) | (2 << 8); // + IS_TYPE_COLLECTABLE

fn make_string_zval(s: &str) -> (zval, *mut zend_string) {
    unsafe {
        let c = CString::new(s).unwrap();
        let str_ptr = zend_string_init(c.as_ptr(), s.len(), false);
        assert!(!str_ptr.is_null());
        assert_eq!((*str_ptr).gc.refcount, 1);
        let mut zv: zval = std::mem::zeroed();
        zv.value.str_0 = str_ptr as *mut _;
        zv.u1.type_info = IS_STRING_EX;
        // Same layout, different nominal type: cast to this module's string.
        (zv, str_ptr as *mut zend_string)
    }
}

fn make_array_zval() -> (zval, *mut zend_array) {
    unsafe {
        let ht = _zend_new_array(4);
        assert!(!ht.is_null());
        // One element so the array is non-empty. The element must be a
        // zend_hash::zval (zend_hash_index_add_new takes that module's type).
        let mut elem: php_c2rust::zend_hash::zval = std::mem::zeroed();
        elem.value.lval = 42;
        elem.u1.type_info = 4; // IS_LONG
        assert!(!zend_hash_index_add_new(ht, 0, &mut elem).is_null());
        assert_eq!((*ht).gc.refcount, 1);
        let mut zv: zval = std::mem::zeroed();
        zv.value.arr = ht as *mut _;
        zv.u1.type_info = IS_ARRAY_EX;
        (zv, ht as *mut _)
    }
}

#[test]
fn string_dtor_refcount_transitions() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let (mut zv, s) = make_string_zval("hello");
        let usage_before = zend_memory_usage(false);

        zval_add_ref(&mut zv);
        assert_eq!((*s).gc.refcount, 2);

        // One dtor drops the extra ref; the string stays alive.
        zval_ptr_dtor(&mut zv);
        assert_eq!((*s).gc.refcount, 1);
        assert_eq!(zend_memory_usage(false), usage_before);

        // The last dtor frees the string: usage drops.
        zval_ptr_dtor(&mut zv);
        assert!(zend_memory_usage(false) < usage_before);
    }
}

#[test]
fn array_dtor_refcount_transitions() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let (mut zv, arr) = make_array_zval();
        let usage_before = zend_memory_usage(false);

        zval_add_ref(&mut zv);
        assert_eq!((*arr).gc.refcount, 2);

        zval_ptr_dtor(&mut zv);
        assert_eq!((*arr).gc.refcount, 1);
        assert_eq!(zend_hash_num_elements(arr as *mut _), 1);

        zval_ptr_dtor(&mut zv);
        assert!(zend_memory_usage(false) < usage_before);
    }
}

#[test]
fn copy_ctor_dups_string_and_array() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();

        // String: the copy ctor duplicates in place — after it, `zv` owns
        // the copy and the original `s` is orphaned (still refcount 1).
        let (mut zv, s) = make_string_zval("dup me");
        zval_copy_ctor_func(&mut zv);
        let copy = zv.value.str_0;
        assert_ne!(copy as *const _, s as *const _);
        assert_eq!((*copy).gc.refcount, 1);
        assert_eq!((*copy).len, 6);
        assert_eq!(
            std::slice::from_raw_parts((*copy).val.as_ptr() as *const u8, 6),
            b"dup me"
        );
        // Free the orphaned original directly; the copy must stay intact.
        zend_string_release(s as *mut _);
        assert_eq!((*copy).gc.refcount, 1);
        assert_eq!(
            std::slice::from_raw_parts((*copy).val.as_ptr() as *const u8, 6),
            b"dup me"
        );
        let usage_before = zend_memory_usage(false);
        zval_ptr_dtor(&mut zv); // frees the copy
        assert!(zend_memory_usage(false) < usage_before);

        // Array: same shape — the copy is a new array with the same element.
        let (mut zv, arr) = make_array_zval();
        zval_copy_ctor_func(&mut zv);
        let copy = zv.value.arr;
        assert_ne!(copy as *const _, arr as *const _);
        assert_eq!(zend_hash_num_elements(copy as *const _), 1);
        // Free the orphaned original through a temporary zval.
        let mut zv2: zval = std::mem::zeroed();
        zv2.value.arr = arr;
        zv2.u1.type_info = IS_ARRAY_EX;
        zval_ptr_dtor(&mut zv2);
        assert_eq!(zend_hash_num_elements(copy as *const _), 1);
        let usage_before = zend_memory_usage(false);
        zval_ptr_dtor(&mut zv); // frees the copy
        assert!(zend_memory_usage(false) < usage_before);
    }
}

#[test]
fn safe_dtor_nulls_zval() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // Refcount 1: safe dtor destroys the value AND nulls the zval.
        let (mut zv, _s) = make_string_zval("safe");
        let usage_before = zend_memory_usage(false);
        zval_ptr_safe_dtor(&mut zv);
        assert_eq!(zv.u1.type_info & 0xff, IS_NULL);
        assert!(zend_memory_usage(false) < usage_before);

        // Refcount 2: safe dtor only decrements; the zval stays a string.
        let (mut zv, s) = make_string_zval("safe2");
        zval_add_ref(&mut zv);
        zval_ptr_safe_dtor(&mut zv);
        assert_eq!(zv.u1.type_info & 0xff, IS_STRING);
        assert_eq!((*s).gc.refcount, 1);
        assert_eq!(zv.value.str_0, s as *mut _);
        // Clean up the remaining ref the normal way.
        zval_ptr_dtor(&mut zv);
    }
}

#[test]
fn internal_ptr_dtor_persistent_string() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // Persistent strings are libc-malloc'd, not MM-allocated.
        let c = CString::new("persistent").unwrap();
        let s = zend_string_init(c.as_ptr(), 10, true);
        assert!(!s.is_null());
        assert_eq!((*s).gc.refcount, 1);

        let mut zv: zval = std::mem::zeroed();
        zv.value.str_0 = s as *mut _;
        zv.u1.type_info = IS_STRING_EX;
        zval_add_ref(&mut zv);
        zval_internal_ptr_dtor(&mut zv);
        assert_eq!((*s).gc.refcount, 1);
        // Last ref: frees with libc free() (smoke test — must not crash
        // or touch the MM heap).
        zval_internal_ptr_dtor(&mut zv);
    }
}

#[test]
fn rc_dtor_func_frees_string() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // rc_dtor_func is the dispatch-table entry run when a refcounted
        // value's refcount reaches 0. Drive it directly: force the count
        // to 0, call it, and confirm the allocation is returned to the MM.
        let (_zv, s) = make_string_zval("rc");
        let usage_before = zend_memory_usage(false);
        (*s).gc.refcount = 0;
        rc_dtor_func(s as *mut _);
        assert!(zend_memory_usage(false) < usage_before);
        // The string's owner zval is now dangling; nothing further is done
        // with it. (zend_string_release on a freed string would be a
        // use-after-free; the test deliberately ends here.)
    }
}
