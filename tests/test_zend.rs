//! Tests for the translated `Zend/zend.c` (module `zend`).
//!
//! Covers the string-printf family (`zend_strpprintf` / `zend_spprintf`).
//! Round 3 used the raw format string as the message (stable Rust could
//! not forward variadic arguments); round 8 lifted that compromise for
//! the printf family — the variadic arguments now forward for real via
//! the hand-written `VaListImpl` into `zend_vstrpprintf` /
//! `zend_vspprintf`, which call the `zend_printf_to_smart_str(ing)`
//! function pointers. These tests wire those pointers to spprintf.c's
//! implementations (mirroring main/main.c:2282-2283), exactly as the
//! scanner e2e harness does; without the wiring the `.expect()` in
//! `zend_vstrpprintf` / `zend_vspprintf` panics — and a panic inside an
//! `extern "C"` function aborts the process ("failed to initiate
//! panic") instead of failing the test.
//! Also covers the non-fatal `zend_error` path, which exercises the
//! default error callback wired in by the fixup (no SAPI is linked, so
//! `zend_error_cb` would otherwise be NULL and the translated
//! `zend_error_zstr_at` would panic on `.expect()`).

use php_c2rust::zend::*;
use php_c2rust::main_spprintf as sp;
use std::ffi::{c_char, CStr, CString};
use std::sync::Once;

static WIRE_PRINTF: Once = Once::new();

/// Wire `zend_printf_to_smart_str(ing)` to spprintf.c's implementations
/// (round 8). Idempotent; the statics are process-wide.
fn wire_printf_fns() {
    WIRE_PRINTF.call_once(|| unsafe {
        let printf_to_smart_str_fn: unsafe extern "C" fn(
            *mut sp::smart_str,
            *const c_char,
            ::core::ffi::VaList,
        ) = sp::php_printf_to_smart_str;
        zend_printf_to_smart_str = Some(std::mem::transmute(printf_to_smart_str_fn));
        let printf_to_smart_string_fn: unsafe extern "C" fn(
            *mut sp::smart_string,
            *const c_char,
            ::core::ffi::VaList,
        ) = sp::php_printf_to_smart_string;
        zend_printf_to_smart_string = Some(std::mem::transmute(printf_to_smart_string_fn));
    });
}

unsafe fn read_zstr(s: *mut zend_string) -> String {
    assert!(!s.is_null());
    let len = (*s).len;
    let bytes = std::slice::from_raw_parts((*s).val.as_ptr() as *const u8, len);
    String::from_utf8_lossy(bytes).into_owned()
}

unsafe fn release(s: *mut zend_string) {
    php_c2rust::zend_string::zend_string_release(
        s as *mut php_c2rust::zend_string::zend_string,
    );
}

#[test]
fn strpprintf_plain() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        wire_printf_fns();
        let c = CString::new("hello").unwrap();
        let s = zend_strpprintf(0, c.as_ptr());
        assert_eq!(read_zstr(s), "hello");
        release(s);
    }
}

#[test]
fn strpprintf_truncates_to_max_len() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        wire_printf_fns();
        let c = CString::new("hello").unwrap();
        let s = zend_strpprintf(3, c.as_ptr());
        assert_eq!(read_zstr(s), "hel");
        release(s);
    }
}

#[test]
fn strpprintf_substitutes_format_args() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        wire_printf_fns();
        // Round 8: the variadic arguments forward for real (the round-3
        // compromise — raw format string as the message — is lifted for
        // the printf family). Calling a variadic function with explicit
        // arguments IS stable Rust.
        let c = CString::new("a %s b %d").unwrap();
        let arg = CString::new("X").unwrap();
        let s = zend_strpprintf(0, c.as_ptr(), arg.as_ptr(), 42 as ::core::ffi::c_int);
        assert_eq!(read_zstr(s), "a X b 42");
        release(s);
    }
}

#[test]
fn spprintf_plain() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        wire_printf_fns();
        let c = CString::new("hello").unwrap();
        let mut msg: *mut std::ffi::c_char = std::ptr::null_mut();
        let len = zend_spprintf(&mut msg, 0, c.as_ptr());
        assert_eq!(len, 5);
        assert!(!msg.is_null());
        assert_eq!(CStr::from_ptr(msg).to_str().unwrap(), "hello");
        php_c2rust::zend_alloc::_efree(msg as *mut std::ffi::c_void);
    }
}

#[test]
fn spprintf_truncates_to_max_len() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        wire_printf_fns();
        let c = CString::new("hello").unwrap();
        let mut msg: *mut std::ffi::c_char = std::ptr::null_mut();
        let len = zend_spprintf(&mut msg, 3, c.as_ptr());
        assert_eq!(len, 3);
        assert_eq!(CStr::from_ptr(msg).to_str().unwrap(), "hel");
        php_c2rust::zend_alloc::_efree(msg as *mut std::ffi::c_void);
    }
}

#[test]
fn spprintf_substitutes_format_args() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        wire_printf_fns();
        // Same round-8 lift as strpprintf above, via zend_vspprintf.
        let c = CString::new("n=%d").unwrap();
        let mut msg: *mut std::ffi::c_char = std::ptr::null_mut();
        let len = zend_spprintf(&mut msg, 0, c.as_ptr(), 42 as ::core::ffi::c_int);
        assert_eq!(len, 4);
        assert_eq!(CStr::from_ptr(msg).to_str().unwrap(), "n=42");
        php_c2rust::zend_alloc::_efree(msg as *mut std::ffi::c_void);
    }
}

#[test]
fn error_non_fatal_returns() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        // Each of these goes through the translated zend_error_zstr_at
        // and the default zend_error_cb (stderr print); none may abort
        // or panic. The E_DEPRECATED case is the one the operators test
        // hits via increment_string().
        for (ty, text) in [
            (E_WARNING, "test warning"),
            (E_NOTICE, "test notice"),
            (E_DEPRECATED, "test deprecation"),
        ] {
            let c = CString::new(text).unwrap();
            zend_error(ty, c.as_ptr());
        }
    }
}
