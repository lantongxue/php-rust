//! Tests for the translated `Zend/zend_exceptions.c` (module
//! `zend_exceptions`).
//!
//! Without `zend_startup` the exception class entries are still NULL
//! (they are registered by `zend_startup_exceptions`, which has not
//! run) — that is the C behavior, asserted here so the gap is visible
//! rather than assumed. The throw path itself (`zend_throw_exception`)
//! needs `object_init_ex` from the untranslated `zend_API.c`, so it is
//! not exercised yet; `zend_clear_exception` with no pending exception
//! is a safe no-op.

use php_c2rust::zend_exceptions::*;

#[test]
fn clear_exception_without_pending_exception_is_noop() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        zend_clear_exception();
        zend_clear_exception();
    }
}

#[test]
fn exception_class_entries_null_before_startup() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // Registered by zend_startup_exceptions() during zend_startup;
        // until then the C globals are NULL.
        assert!(zend_ce_exception.is_null());
        assert!(zend_ce_error.is_null());
        assert!(zend_ce_type_error.is_null());
        assert!(zend_ce_value_error.is_null());
        assert!(zend_ce_arithmetic_error.is_null());
        assert!(zend_ce_division_by_zero_error.is_null());
    }
}
