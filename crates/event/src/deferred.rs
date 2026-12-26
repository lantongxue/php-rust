//! Deferred symbols: defined in event TUs not yet translated as of
//! round 617 chunk 1, referenced as externs by the landed modules.
//! Loud-abort stubs only -- never fake success. Remove each stub
//! when its real TU lands (duplicate symbol otherwise).
//!
//! - php_event_get_exception, php_event_buffer_ce: php_event.c
//!   (module entry / class registration TU, not yet translated).
//! - _php_event_ssl_ctx_set_local_cert,
//!   _php_event_ssl_ctx_set_private_key: classes/ssl_context.c
//!   (not yet translated); referenced by src/pe.c property handlers.
//!
//! Signatures match the C ABI (all pointer args); opaque local
//! types stand in for zend_class_entry / SSL_CTX, whose real
//! layouts live in the per-TU c2rust modules.

#[repr(C)]
pub struct zend_class_entry {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_ctx_st {
    _private: [u8; 0],
}

/// Defined in php_event.c (not yet translated); set by MINIT class
/// registration. Null until then -- pe.c dereferences it only when
/// materializing EventBufferEvent input/output properties, which
/// cannot happen before the module is registered.
#[no_mangle]
pub static mut php_event_buffer_ce: *mut zend_class_entry =
    ::core::ptr::null_mut();

#[no_mangle]
pub unsafe extern "C" fn php_event_get_exception() -> *mut zend_class_entry {
    eprintln!(
        "php-rust event: php_event_get_exception called but php_event.c \
         is not yet translated (round 617 chunk 1 deferred stub)"
    );
    ::std::process::abort();
}

#[no_mangle]
pub unsafe extern "C" fn _php_event_ssl_ctx_set_local_cert(
    _ctx: *mut ssl_ctx_st,
    _certfile: *const ::core::ffi::c_char,
    _private_key: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    eprintln!(
        "php-rust event: _php_event_ssl_ctx_set_local_cert called but \
         classes/ssl_context.c is not yet translated \
         (round 617 chunk 1 deferred stub)"
    );
    ::std::process::abort();
}

#[no_mangle]
pub unsafe extern "C" fn _php_event_ssl_ctx_set_private_key(
    _ctx: *mut ssl_ctx_st,
    _private_key: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    eprintln!(
        "php-rust event: _php_event_ssl_ctx_set_private_key called but \
         classes/ssl_context.c is not yet translated \
         (round 617 chunk 1 deferred stub)"
    );
    ::std::process::abort();
}
