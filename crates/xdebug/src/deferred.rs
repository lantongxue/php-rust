//! Loud abort stubs for symbols whose TU has not landed yet.
//! Each is replaced by the real translation in a later chunk;
//! none is reachable until the module entry is registered.
#[no_mangle]
pub unsafe extern "C" fn xdebug_fopen(
    _fname: *mut ::core::ffi::c_char,
    _mode: *const ::core::ffi::c_char,
    _extension: *const ::core::ffi::c_char,
    _new_fname: *mut *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    eprintln!("php-rust xdebug: xdebug_fopen not yet translated (lib/usefulstuff.c, later chunk)");
    ::std::process::abort()
}

/// Zeroed globals storage until xdebug.c (real definition +
/// MINIT init) lands; unreachable before registration.
#[no_mangle]
pub static mut xdebug_globals: crate::ext_xdebug_lib_file::zend_xdebug_globals =
    unsafe { ::core::mem::zeroed() };

#[no_mangle]
pub unsafe extern "C" fn xdebug_log_ex(
    _channel: ::core::ffi::c_int,
    _log_level: ::core::ffi::c_int,
    _error_code: *const ::core::ffi::c_char,
    _fmt: *const ::core::ffi::c_char,
    _args: ...
) {
    eprintln!("php-rust xdebug: xdebug_log_ex not yet translated (lib/log.c, later chunk)");
    ::std::process::abort()
}
