#!/usr/bin/env python3
"""Round 16: extract the test harness from tests/test_zend_language_scanner.rs
into src/harness.rs, leaving the test file with only its tests.

Mechanical split, no logic changes to request_startup itself:
- lines 1..1179 (module docs, imports, statics, activate_interned_strings,
  request_startup, MAP_PTR_LAST_BASE, run_script) -> src/harness.rs
- run_script becomes a thin wrapper over run_script_inner; the CLI entry
  point run_script_named shares the same inner function with cli_mode=true
  (real filename, -d ini overrides, 255 on parse failure / uncaught
  exception instead of panicking).
- the test file keeps its tests, with imports reduced to what they use.
"""
import re

SRC = "tests/test_zend_language_scanner.rs"
lines = open(SRC).read().split("\n")
assert lines[1180].startswith("#[test]"), lines[1180]
harness_lines = lines[:1179]  # lines 1..1179 (0-indexed 0..1178)
test_lines = lines[1180:]

text = "\n".join(harness_lines)

# --- module docs: replace the test-file header with harness docs ---
header_end = text.index("use php_c2rust::zend::zend_write;")
old_header = text[:header_end]
new_header = """//! The request harness: a minimal faithful slice of C's `zend_activate`
//! (Zend/zend.c) plus the `zend_startup` / `php_module_startup` pieces it
//! needs, extracted from tests/test_zend_language_scanner.rs in round 16
//! so the Rust CLI (src/bin/php.rs) can run .php files through the same
//! path the e2e tests use.
//!
//! One call to [`run_script`] (tests) or [`run_script_named`] (CLI) is one
//! "request": the compiler/executor state is reset per call, the VM handler
//! table is built once per process. The startup sequence mirrors
//! `zend_activate` + module startup: `gc_reset`, `init_compiler`, the
//! global function/class/auto-globals tables, `zend_observer_startup`,
//! `zend_startup_constants` + `zend_register_standard_constants`,
//! the full `zend_register_default_classes` sequence in C order,
//! `zend_init_rsrc_list_dtors` + `php_init_stream_wrappers`,
//! `init_executor`, `startup_scanner`, `zend_vm_init`,
//! `zend_init_exception_op`, the `zend_startup` function-pointer wiring
//! (`zend_compile_string`, `zend_execute_ex`), a capturing `zend_write`,
//! the real ini system (`zend_ini_startup` + core/Zend/file/opcache
//! tables), the ext function tables (standard, Zend builtins, ctype,
//! json, opcache, date, hash, pcre, random, spl), the ext MINITs that
//! can run (json, uri, exec, password, assert, hash, pcre, string/crc32/
//! base64 intrin), the SPL/reflection class registrars, and the optimizer
//! startup. The optimizer runs per script in `run_script_inner` via
//! `zend_optimize_script(script, -1, 0)` (OPcache default), the way
//! OPcache calls it on a compiled script.
//!
//! Skipped pieces and why: the full `php_module_startup` is NOT called
//! (it runs php_init_config / zend_parse_ini_file, which lives in
//! untranslated Zend/zend_ini_parser.c; there is no php.ini here) —
//! `-d` overrides go through [`run_script_named`]'s `ini` argument
//! instead. `zm_startup_opcache` is NOT called (accel_startup would
//! call zend_jit_init, an abort stub while the JIT TUs are
//! untranslated, and hook zend_compile_file).

"""
text = new_header + text[header_end:]

# --- imports: php_c2rust:: -> crate:: ---
text = text.replace("use php_c2rust::", "use crate::")
text = text.replace("php_c2rust::", "crate::")

# --- publish the three entry points ---
text = text.replace(
    "fn activate_interned_strings() {",
    "pub fn activate_interned_strings() {",
)
text = text.replace(
    "unsafe fn request_startup() {",
    "pub unsafe fn request_startup() {",
)

# --- run_script -> run_script_inner + two wrappers ---
old_run_script_sig = '''/// Compile `code` and run it, returning everything it `echo`ed.
unsafe fn run_script(code: &str) -> Vec<u8> {
    let _mm = crate::init_mm_for_tests();
    activate_interned_strings();
    request_startup();
    OUTPUT.lock().unwrap().clear();
'''
assert old_run_script_sig in text
new_run_script_sig = '''/// Compile `code` and run it, returning everything it `echo`ed.
/// Test entry point: the filename is `test.php` and a parse failure
/// panics, exactly like the old `run_script` in the test file.
pub unsafe fn run_script(code: &str) -> Vec<u8> {
    let (out, _exit_code) = run_script_inner(code, "test.php", &[], false);
    out
}

/// Compile `code` from `filename` and run it, returning the captured
/// output and a process exit code: 0 on success, 255 when the script
/// fails to compile or ends with an uncaught exception. The error text
/// itself is printed to stderr by the engine's error callback, like the
/// CLI SAPI. `ini` applies `-d name=value` overrides after request
/// startup (via `zend_alter_ini_entry_chars_ex` at startup stage with
/// force, mirroring how the CLI applies -d in php_init_config); unknown
/// or unchangeable names are reported on stderr and ignored.
pub unsafe fn run_script_named(
    code: &str,
    filename: &str,
    ini: &[(&str, &str)],
) -> (Vec<u8>, i32) {
    run_script_inner(code, filename, ini, true)
}

unsafe fn run_script_inner(
    code: &str,
    filename: &str,
    ini: &[(&str, &str)],
    cli_mode: bool,
) -> (Vec<u8>, i32) {
    let _mm = crate::init_mm_for_tests();
    activate_interned_strings();
    request_startup();
    OUTPUT.lock().unwrap().clear();
    // CLI `-d` overrides (see `run_script_named`).
    for (name, value) in ini {
        let n = CString::new(*name).unwrap();
        let v = CString::new(*value).unwrap();
        let name_zstr = zend_string_init(n.as_ptr(), name.len(), false);
        let rc = zi::zend_alter_ini_entry_chars_ex(
            std::mem::transmute(name_zstr),
            v.as_ptr(),
            value.len(),
            zi::ZEND_INI_SYSTEM,
            zi::ZEND_INI_STAGE_STARTUP,
            1,
        );
        zend_string_release(name_zstr);
        if cli_mode && rc != zi::SUCCESS {
            eprintln!("php: cannot set ini '{name}' to '{value}'");
        }
    }
'''
text = text.replace(old_run_script_sig, new_run_script_sig)

# filename: test.php -> the caller's filename
old_compile = '''    let op_array = compile(
        src as *mut c::zend_string,
        b"test.php\\0".as_ptr() as *const c_char,
        s::ZEND_COMPILE_POSITION_AT_OPEN_TAG as c::zend_compile_position,
    );
    assert!(!op_array.is_null(), "compile_string returned NULL for {code:?}");'''
assert old_compile in text
new_compile = '''    let fname = CString::new(filename).unwrap();
    let op_array = compile(
        src as *mut c::zend_string,
        fname.as_ptr(),
        s::ZEND_COMPILE_POSITION_AT_OPEN_TAG as c::zend_compile_position,
    );
    if op_array.is_null() {
        if cli_mode {
            // The parse error text is already on stderr (the engine's
            // error callback). Still run the request tail so the next
            // request starts clean, and report failure like the CLI.
            request_tail();
            return (OUTPUT.lock().unwrap().clone(), 255);
        }
        assert!(!op_array.is_null(), "compile_string returned NULL for {code:?}");
    }'''
text = text.replace(old_compile, new_compile)

# request tail: extract the end-of-request block into request_tail()
old_tail = '''    zend_string_release(src);
    // Round 9: end output buffering for this request (mirrors
    // RSHUTDOWN's php_output_end_all, main/main.c:2018): flush any
    // buffers the script left open, so the next test starts at ob
    // level 0. (Not php_output_deactivate: it calls
    // php_output_header(), and php_header is still a gen-shim abort
    // stub — headers_sent is 1 here, but deactivate also frees the
    // handler stack, which php_output_activate rebuilds per request
    // anyway.)
    mo::php_output_end_all();
    // Round 14: mirror PHP_RSHUTDOWN_FUNCTION(pcre) — frees the
    // per-request gctx_zmm + the cached subpats tables.
    pc::zm_deactivate_pcre(0, 0);
    // Round 14 (rest): mirror RSHUTDOWN's php_deactivate_ticks —
    // clears the tick-function list so one test's registered tick
    // functions don't leak into the next request.
    mt::php_deactivate_ticks();
    OUTPUT.lock().unwrap().clone()
}'''
assert old_tail in text
new_tail = '''    zend_string_release(src);
    request_tail();
    let out = OUTPUT.lock().unwrap().clone();
    if cli_mode && !ea::executor_globals.exception.is_null() {
        // Uncaught exception: mirror php_execute_script, which calls
        // zend_exception_error and exits 255. The message itself is
        // printed to stderr by the error callback.
        let ex_obj = ea::executor_globals.exception;
        ex::zend_exception_error(ex_obj, z::E_ERROR);
        return (out, 255);
    }
    (out, 0)
}

/// The end-of-request tail (mirrors RSHUTDOWN pieces): flush output
/// buffers, run the pcre RSHUTDOWN, clear the tick-function list.
unsafe fn request_tail() {
    // Round 9: end output buffering for this request (mirrors
    // RSHUTDOWN's php_output_end_all, main/main.c:2018): flush any
    // buffers the script left open, so the next test starts at ob
    // level 0. (Not php_output_deactivate: it calls
    // php_output_header(), and php_header is still a gen-shim abort
    // stub — headers_sent is 1 here, but deactivate also frees the
    // handler stack, which php_output_activate rebuilds per request
    // anyway.)
    mo::php_output_end_all();
    // Round 14: mirror PHP_RSHUTDOWN_FUNCTION(pcre) — frees the
    // per-request gctx_zmm + the cached subpats tables.
    pc::zm_deactivate_pcre(0, 0);
    // Round 14 (rest): mirror RSHUTDOWN's php_deactivate_ticks —
    // clears the tick-function list so one test's registered tick
    // functions don't leak into the next request.
    mt::php_deactivate_ticks();
}'''
text = text.replace(old_tail, new_tail)

open("src/harness.rs", "w").write(text)

# --- rewrite the test file: short header + minimal imports + tests ---
test_header = """//! Tests for the translated `Zend/zend_language_scanner.c` (module
//! `zend_language_scanner`) — and the first real end-to-end run.
//!
//! The request harness (`request_startup` / `run_script`) lives in
//! `src/harness.rs` since round 16; this file keeps only the tests.

use php_c2rust::harness::{activate_interned_strings, request_startup, run_script};
use php_c2rust::init_mm_for_tests;
use php_c2rust::zend_language_scanner as s;
use php_c2rust::zend_string::{zend_string_init, zend_string_release};
use std::ffi::c_char;

"""
open(SRC, "w").write(test_header + "\n".join(test_lines))
print("harness.rs bytes:", len(text))
print("test file lines:", len((test_header + "\n".join(test_lines)).split("\n")))
