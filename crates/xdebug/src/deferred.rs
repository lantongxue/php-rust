//! Loud abort stubs for symbols whose TU has not landed yet.
//! Each is replaced by the real translation in a later chunk;
//! none is reachable until the module entry is registered.
//! Round 608: xdebug_fopen/xdebug_log_ex stubs removed (real
//! bodies landed in usefulstuff/log); var.c, lib.c, profiler
//! and tracing symbols below are the new deferred set.
//! Round 609: lib.c/var.c/var_export_xml.c landed, the six
//! var.c stubs removed; xdebug_globals/xdebug_global_mode
//! zeroed storage stays until xdebug.c defines them (lib.c
//! only references); tracing context save/restore stubs added.

/// Zeroed globals storage until xdebug.c (real definition +
/// MINIT init) lands; unreachable before registration.
#[no_mangle]
pub static mut xdebug_globals: crate::ext_xdebug_lib_file::zend_xdebug_globals =
    unsafe { ::core::mem::zeroed() };

/// Mode bitmask storage until xdebug.c lands (lib.c only references it).
#[no_mangle]
pub static mut xdebug_global_mode: ::core::ffi::c_int = 0;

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

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_save_trace_context(_old: *mut *mut ::core::ffi::c_void) {
    eprintln!("php-rust xdebug: xdebug_tracing_save_trace_context not yet translated (tracing/tracing.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_restore_trace_context(_old: *mut ::core::ffi::c_void) {
    eprintln!("php-rust xdebug: xdebug_tracing_restore_trace_context not yet translated (tracing/tracing.c, later chunk)");
    ::std::process::abort()
}
