//! Hand-written `php_printf` / `php_printf_unchecked` (main/main.c:1020-1054,
//! round 8).
//!
//! The C versions format with `vspprintf` and write with `PHPWRITE`
//! (main/output.c's `php_output_write`), which routes through the SAPI
//! output layer — `php_output_stdout` writes to the process's real stdout,
//! NOT to the harness's capturing `zend_write`. The test harness captures
//! `echo` output via `zend_write`, so for the translated slices to be
//! testable (var_dump, debug_zval_dump, ...), these two functions format
//! with the translated `zend_vspprintf` (Zend/zend.c, wired to
//! spprintf.c's engine since round 8) and write through `zend_write`
//! instead of the output layer. Same observable behavior for the tests:
//! formatted text lands in the captured output.
//!
//! DELETE this module when main/main.c is translated AND the output layer
//! (main/output.c) is wired so PHPWRITE reaches `zend_write`; the c2rust
//! `php_printf` / `php_printf_unchecked` from main.c will then take over
//! (their fixup must drop the output-layer write or route it here).
//! Until then, gen-shim.py must NOT generate stubs for these two symbols
//! (they are defined here — gen-shim only stubs symbols no translated
//! module defines, and this module counts).
//!
//! Round 9: the output layer IS now translated (src/main_output.rs) and
//! wired in the harness, so the hand-written `php_output_write` /
//! `php_output_write_unbuffered` that used to live here were deleted —
//! the real implementations take over. `php_printf` /
//! `php_printf_unchecked` stay: main_main.rs only declares them extern.

use ::core::ffi::{c_char, c_void};
use crate::zend_API::VaListImpl;

pub type size_t = usize;

pub type zend_write_func_t =
    Option<unsafe extern "C" fn(*const c_char, size_t) -> size_t>;

extern "C" {
    fn zend_vspprintf(
        pbuf: *mut *mut c_char,
        max_len: size_t,
        format: *const c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    fn _efree(ptr: *mut c_void);
    static mut zend_write: zend_write_func_t;
}

#[no_mangle]
pub unsafe extern "C" fn php_printf(
    format: *const c_char,
    mut args: ...
) -> size_t {
    // Mirror main/main.c:1020: vspprintf, then write, then efree —
    // except the write goes through zend_write (see module docs).
    let mut va = VaListImpl::from_va_list(args.clone());
    let mut buffer: *mut c_char = ::core::ptr::null_mut();
    let size = zend_vspprintf(&mut buffer, 0, format, va.as_va_list());
    let ret = zend_write.expect("non-null function pointer")(buffer, size);
    _efree(buffer as *mut c_void);
    ret
}

#[no_mangle]
pub unsafe extern "C" fn php_printf_unchecked(
    format: *const c_char,
    mut args: ...
) -> size_t {
    // Mirror main/main.c:1038 — identical body to php_printf; the
    // unchecked variant skips the output-layer checks in the C code,
    // which do not apply to the zend_write path.
    let mut va = VaListImpl::from_va_list(args.clone());
    let mut buffer: *mut c_char = ::core::ptr::null_mut();
    let size = zend_vspprintf(&mut buffer, 0, format, va.as_va_list());
    let ret = zend_write.expect("non-null function pointer")(buffer, size);
    _efree(buffer as *mut c_void);
    ret
}


// (Round 9) The hand-written `php_output_write` /
// `php_output_write_unbuffered` that used to live here were deleted:
// main/output.c is now translated (src/main_output.rs) and the
// harness wires its direct-write path to the capture (sapi_module.
// ub_write = capture; see the test harness), so the real
// implementations take over. `php_printf` / `php_printf_unchecked`
// above stay hand-written: main/main.c's c2rust versions are not
// in main_main.rs (only extern declarations), and their output-layer
// write would still need routing.
