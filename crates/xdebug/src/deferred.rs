//! Deferred submodule symbols (round 610): develop, coverage,
//! tracing, profiler, gcstats and debugger are not yet
//! translated. Policy, recorded honestly in NOTES:
//! - PHP functions (zif_xdebug_*): loud abort stubs. Calling
//!   one fails the test visibly; never faked.
//! - Lifecycle (minit/rinit/.../init_globals) and per-call
//!   hooks (monitor/error/throw/execute_ex/...): no-op stubs,
//!   because the default develop mode reaches them on every
//!   request/function call and aborting would break all of
//!   PHP, not just Xdebug. The features behind them are
//!   absent and their .phpt failures are classified as
//!   unimplemented-submodule debt, not claimed working.
//! - register_constants for coverage/tracing and the
//!   XDEBUG_STACK_NO_DESC constant in develop_minit are
//!   pull-forward faithful registrations (values from the
//!   upstream headers) so the 18 constants match the oracle.
//! Each stub is replaced by the real translation when its
//! submodule chunk lands.

use ::core::ffi::{c_char, c_int, c_long, c_void};

extern "C" {
    fn zend_register_long_constant(
        name: *const c_char,
        name_len: usize,
        value: c_long,
        flags: c_int,
        module_number: c_int,
    );
}
// CONST_CS | CONST_PERSISTENT (zend_constants.h)
const CONST_CS_PERSISTENT: c_int = 1 << 0; // CONST_CS=0

unsafe fn reg(name: &[u8], value: c_long, module_number: c_int) {
    zend_register_long_constant(
        name.as_ptr() as *const c_char,
        name.len() - 1,
        value,
        CONST_CS_PERSISTENT,
        module_number,
    );
}

/// coverage/code_coverage.c xdebug_coverage_register_constants,
/// pull-forward faithful (round 610).
#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_register_constants(
    _type_0: c_int,
    module_number: c_int,
) {
    reg(b"XDEBUG_CC_UNUSED\0", 1, module_number);
    reg(b"XDEBUG_CC_DEAD_CODE\0", 2, module_number);
    reg(b"XDEBUG_CC_BRANCH_CHECK\0", 4, module_number);
}

/// tracing/tracing.c xdebug_tracing_register_constants,
/// pull-forward faithful (round 610).
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_register_constants(
    _type_0: c_int,
    module_number: c_int,
) {
    reg(b"XDEBUG_TRACE_APPEND\0", 0x01, module_number);
    reg(b"XDEBUG_TRACE_COMPUTERIZED\0", 0x02, module_number);
    reg(b"XDEBUG_TRACE_FLAMEGRAPH_COST\0", 0x10, module_number);
    reg(b"XDEBUG_TRACE_FLAMEGRAPH_MEM\0", 0x20, module_number);
    reg(b"XDEBUG_TRACE_HTML\0", 0x04, module_number);
    reg(b"XDEBUG_TRACE_NAKED_FILENAME\0", 0x08, module_number);
}

/// develop/develop.c xdebug_develop_minit: only the constant
/// registration is pull-forward faithful (round 610); the rest
/// of develop minit is unimplemented debt.
#[no_mangle]
pub unsafe extern "C" fn xdebug_develop_minit(_type_0: c_int, module_number: c_int) {
    reg(b"XDEBUG_STACK_NO_DESC\0", 0x01, module_number);
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_get_profiler_filename() -> *mut c_char {
    eprintln!("php-rust xdebug: xdebug_get_profiler_filename not yet translated (profiler/profiler.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_get_trace_filename() -> *mut c_char {
    eprintln!("php-rust xdebug: xdebug_get_trace_filename not yet translated (tracing/tracing.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_save_trace_context(_old: *mut *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_tracing_save_trace_context not yet translated (tracing/tracing.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_restore_trace_context(_old: *mut *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_tracing_restore_trace_context not yet translated (tracing/tracing.c, later chunk)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_break(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_break not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_call_class(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_call_class not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_call_file(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_call_file not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_call_function(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_call_function not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_call_line(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_call_line not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_code_coverage_started(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_code_coverage_started not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_connect_to_client(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_connect_to_client not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_debug_zval(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_debug_zval not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_debug_zval_stdout(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_debug_zval_stdout not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_dump_superglobals(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_dump_superglobals not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_code_coverage(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_code_coverage not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_collected_errors(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_collected_errors not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_function_count(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_function_count not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_function_stack(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_function_stack not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_gc_run_count(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_gc_run_count not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_gc_total_collected_roots(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_gc_total_collected_roots not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_gcstats_filename(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_gcstats_filename not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_monitored_functions(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_monitored_functions not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_profiler_filename(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_profiler_filename not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_stack_depth(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_stack_depth not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_tracefile_name(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_get_tracefile_name not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_is_debugger_active(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_is_debugger_active not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_memory_usage(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_memory_usage not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_notify(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_notify not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_peak_memory_usage(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_peak_memory_usage not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_print_function_stack(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_print_function_stack not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_start_code_coverage(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_start_code_coverage not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_start_error_collection(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_start_error_collection not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_start_function_monitor(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_start_function_monitor not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_start_gcstats(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_start_gcstats not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_start_trace(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_start_trace not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_stop_code_coverage(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_stop_code_coverage not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_stop_error_collection(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_stop_error_collection not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_stop_function_monitor(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_stop_function_monitor not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_stop_gcstats(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_stop_gcstats not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_stop_trace(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_stop_trace not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_time_index(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_time_index not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_var_dump(_execute_data: *mut c_void, _return_value: *mut c_void) {
    eprintln!("php-rust xdebug: xdebug_var_dump not yet translated (unimplemented submodule, round 610)");
    ::std::process::abort()
}

#[no_mangle]
pub unsafe extern "C" fn xdebug_init_coverage_globals(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_init_debugger_globals(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_init_develop_globals(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_deinit_develop_globals(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_init_gc_stats_globals(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_init_profiler_globals(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_init_tracing_globals(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_minit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_rinit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_post_deactivate(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_count_line_if_active(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_init_oparray(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_compile_file(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_execute_ex_end(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_count_line_if_branch_check_active(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_minit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_minfo(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_rinit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_post_deactivate(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_statement_call(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_zend_startup(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_zend_shutdown(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debug_init_if_requested_at_startup(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_set_program_name(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_register_eval(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_restart_if_pid_changed(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_throw_exception_hook(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}


#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_handle_breakpoints(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_compile_file(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_develop_rinit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_develop_post_deactivate(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_develop_rshutdown(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_develop_throw_exception_hook(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}


#[no_mangle]
pub unsafe extern "C" fn xdebug_monitor_handler(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_superglobals_dump_tok(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_gcstats_minit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_gcstats_mshutdown(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_gcstats_rinit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_gcstats_rshutdown(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_gcstats_init_if_requested(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_minit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_mshutdown(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_rinit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_post_deactivate(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_pcntl_exec_handler(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_exit_function_handler(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_init_if_requested(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_execute_ex(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_execute_ex_end(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_execute_internal(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_execute_internal_end(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_minit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_rinit(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_post_deactivate(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_init_if_requested(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_execute_ex(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_execute_ex_end(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_execute_internal_end(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void, _e: *mut c_void, _f: *mut c_void) {}

#[no_mangle]
pub unsafe extern "C" fn xdebug_coverage_execute_ex(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void) -> c_int { 0 }

#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_execute_internal(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void) -> c_int { 0 }

#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_bailout_if_no_exec_requested(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void, _d: *mut c_void) -> c_int { 0 }

extern "C" {
    static mut xdebug_old_error_cb: Option<
        unsafe extern "C" fn(c_int, *mut c_void, u32, *mut c_void),
    >;
}

/// develop/stack.c xdebug_develop_error_cb is unimplemented;
/// until it lands, fall back to the original Zend error
/// callback so warnings/fatals print normally (without the
/// Xdebug call stack) instead of being swallowed (round 610).
#[no_mangle]
pub unsafe extern "C" fn xdebug_develop_error_cb(
    orig_type: c_int,
    error_filename: *mut c_void,
    error_lineno: u32,
    message: *mut c_void,
) {
    if let Some(cb) = xdebug_old_error_cb {
        cb(orig_type, error_filename, error_lineno, message);
    }
}

/// debugger/debugger.c xdebug_debugger_error_cb is
/// unimplemented; no-op is correct here because base.c's
/// xdebug_error_cb still calls develop/old cb afterwards
/// (round 610).
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_error_cb(
    _error_filename: *mut c_void,
    _error_lineno: c_int,
    _type_0: c_int,
    _error_type_str: *mut c_char,
    _buffer: *mut c_char,
) {
}
