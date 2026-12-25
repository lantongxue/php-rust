//! Loud abort stubs for symbols whose TU has not landed yet.
//! Each is replaced by the real translation in a later chunk;
//! none is reachable until the module entry is registered.
//! Round 608: xdebug_fopen/xdebug_log_ex stubs removed (real
//! bodies landed in usefulstuff/log); var.c, lib.c, profiler
//! and tracing symbols below are the new deferred set.

/// Zeroed globals storage until xdebug.c (real definition +
/// MINIT init) lands; unreachable before registration.
#[no_mangle]
pub static mut xdebug_globals: crate::ext_xdebug_lib_file::zend_xdebug_globals =
    unsafe { ::core::mem::zeroed() };

/// Mode bitmask storage until lib/lib.c lands.
#[no_mangle]
pub static mut xdebug_global_mode: ::core::ffi::c_int = 0;

#[no_mangle]
pub unsafe extern "C" fn xdebug_xmlize(_s: *mut ::core::ffi::c_char, _len: usize, _newlen: *mut usize) -> *mut ::core::ffi::c_char {
    eprintln!("php-rust xdebug: xdebug_xmlize not yet translated (lib/var.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_add_variable_attributes(_s: *mut ::core::ffi::c_void, _z: *mut ::core::ffi::c_void, _f: u8) {
    eprintln!("php-rust xdebug: xdebug_add_variable_attributes not yet translated (lib/var.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_get_property_info(_m: *mut ::core::ffi::c_char, _l: ::core::ffi::c_int, _mod: *mut *const ::core::ffi::c_char, _cls: *mut *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_void {
    eprintln!("php-rust xdebug: xdebug_get_property_info not yet translated (lib/var.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_get_property_type(_o: *mut ::core::ffi::c_void, _v: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    eprintln!("php-rust xdebug: xdebug_get_property_type not yet translated (lib/var.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_objdebug_pp(_z: *mut *mut ::core::ffi::c_void, _f: ::core::ffi::c_int) -> *mut ::core::ffi::c_void {
    eprintln!("php-rust xdebug: xdebug_objdebug_pp not yet translated (lib/var.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_var_export_options_from_ini() -> *mut ::core::ffi::c_void {
    eprintln!("php-rust xdebug: xdebug_var_export_options_from_ini not yet translated (lib/var.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_get_profiler_filename() -> *mut ::core::ffi::c_char {
    eprintln!("php-rust xdebug: xdebug_get_profiler_filename not yet translated (profiler/profiler.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_get_trace_filename() -> *mut ::core::ffi::c_char {
    eprintln!("php-rust xdebug: xdebug_get_trace_filename not yet translated (tracing/tracing.c, later chunk)");
    ::std::process::abort()
}
