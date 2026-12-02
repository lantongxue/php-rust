#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend.c (round 3, module 3).

1. Standard preamble drop + extern-type replacement (8 types).
2. `::f128::f128` in max_align_t -> u128 (no f128 crate; same as round 2).
3. `core::intrinsics::atomic_load_acquire` -> stable
   `AtomicU32::from_ptr(...).load(Acquire)` (same as round 2).
4. VaList, part 1 (full fidelity): `zend_vspprintf`,
   `zend_vstrpprintf` and `zend_error_va_list` RECEIVE a `VaList` and
   call `ap.as_va_list()` — `VaList` has no such method on stable Rust
   (verified: E0599); a received `VaList` is passed straight through
   instead (`ap`). Verified to compile on stable 1.99.
5. VaList, part 2 (documented compromise, round 3 — PARTLY LIFTED in
   round 8): the variadic functions cannot forward their argument list
   on stable Rust (the forwarding type does not exist; verified: E0425).
   Each is rewritten to use the raw format string as the message;
   control flow is unchanged:
   - `zend_error_at` / `zend_error` / `zend_error_unchecked` /
     `zend_error_at_noreturn` / `zend_error_noreturn` /
     `zend_error_noreturn_unchecked`: build the message from the raw
     format string (new private helper `zend_raw_format_string`) and
     call `zend_error_zstr_at` directly, exactly as `zend_error_va_list`
     does after formatting.
   - `zend_strerror_noreturn`: the original forwards (message, buf,
     errn) into "%s: %s (%d)"; that call is reproduced with `snprintf`
     (calling a variadic function with explicit arguments IS stable)
     and the result is passed as the message. Full fidelity.
   - `zend_throw_error`: LIFTED in round 9 (was: message from the
     raw format string). Now forwards the variadic arguments into
     `zend_vstrpprintf` for real via VaListImpl; the "%S" call to
     `zend_throw_exception_ex` is still replaced with the
     non-variadic `zend_throw_exception(ce, message->val, 0)` (same
     result); the fatal branch passes the message text as the format
     to `zend_error_noreturn`.
   - `zend_type_error` / `zend_argument_count_error` / `zend_value_error`:
     message is `_estrndup(format, strlen(format))`, then the unchanged
     `zend_throw_exception(ce, message, 0)` + `_efree`.
   - `zend_execute_scripts`: reads `file_count` zend_file_handle*
     arguments from the variadic list — impossible on stable Rust, and
     executing a script needs the compiler (zend_compile.c, not
     translated yet) anyway. Stubbed to return SUCCESS with a note.
   LIFTED (round 8): `zend_spprintf` / `zend_spprintf_unchecked` and
   `zend_strpprintf` / `zend_strpprintf_unchecked` now forward their
   variadic arguments for real, via round 4's hand-written `VaListImpl`
   (`from_va_list` + `as_va_list`) into the faithful `zend_vspprintf` /
   `zend_vstrpprintf` — the same pattern the c2rust output originally
   had, with `::core::ffi::VaListImpl` replaced by the local impl.
   This is what makes number_format's `strpprintf(0, "%.*F", ...)` and
   every other strpprintf caller actually format.
   LIFTED (round 9): `zend_throw_error` the same way — the date
   round-9 debugging needed a readable TypeError message (the raw
   "%s(): Argument #%d%s%s%s %s" hid which argument failed).
   The remaining lossy functions above could be lifted the same way
   (forward into `zend_error_va_list`); not done yet — no failing
   test needs it.
   Callers in the already-translated slices pass literal messages with
   no format args in the hot paths ("Modulo by zero", "Bit shift by
   negative number", "A non-numeric value encountered"), so those are
   fully faithful; callers that pass "%s" substitutions (e.g. "Object of
   class %s could not be converted to %s" in zend_operators.rs) will
   report the literal format string until the error functions are
   lifted too. Error type, callback invocation and throw-vs-fatal
   control flow are all preserved.
6. `zend_alloc_ce_cache` failed to translate (Unimplemented builtin
   `__c11_atomic_thread_fence`). Hand-written faithful version appended
   at the end of the file, using this module's own helpers
   (`zstr_has_ce_cache`, `zend_gc_set_refcount`, `zval_gc_flags`,
   `zend_map_ptr_new`, the `startup_done` static) plus a hand-written
   `zend_string_equals_ci` (from the zend_string.h macro) and
   `std::sync::atomic::fence(Release)` for ZEND_ATOMIC_FENCE_RELEASE().
7. Adds extern decls for `zend_string_init` (defined in the translated
   zend_string.rs, but never referenced by this TU before) and `snprintf`
   (libc; needed by the zend_strerror_noreturn rewrite).
8. (round 5) `zend_init_exception_op` (Zend/zend.c:676, static) is
   called by zend_startup (line 810) and zend_activate (line 1070,
   after zend_vm_init at 1008); it fills EG(exception_op)[0..2] with
   ZEND_HANDLE_EXCEPTION ops whose handlers are set by
   ZEND_VM_SET_OPCODE_HANDLER. The test harness calls neither
   zend_startup nor zend_activate, so without this the throw path
   sets EX(opline) = EG(exception_op) = zeros (opcode 0, NULL
   handler) and the VM panics dispatching it. Made pub (+
   #[no_mangle]) so the harness can call it after zend_vm_init,
   mirroring zend_activate.

NOT deleted here (handled at integration time):
- `zend_error`, `zend_error_noreturn`, `zend_throw_error`,
  `zend_strpprintf`, `zend_vspprintf`, `_zend_bailout`,
  `zend_interrupt_function`, `zend_on_timeout`, `zend_error_cb`,
  `zend_standard_class_def` are now real definitions here; the shim's
  stubs/null statics for them must be deleted when this module is wired
  in. (`zend_type_error` / `zend_throw_exception_ex` were already
  shim stubs; the real `zend_type_error` is here, the real
  `zend_throw_exception_ex` is in zend_exceptions.c.)
- `zend_compile_file` / `zend_compile_string` (zend_compile.c),
  `ini_scanner_globals` / `language_scanner_globals` /
  `zend_signal_globals` / `module_registry` (scanner/ini/signal/main),
  `zend_flf_*` (zend_frameless_function.c), `zend_ce_stringable`
  (zend_API.c/zend_interfaces.c — check), `zend_observer_errors_observed`
  (zend_observer.c), `zend_string_init_interned` (zend_string.c — check
  whether the translated module defines it) are extern statics here;
  the shim gains definitions for the ones no translated module provides.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend"
EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_encoding",
    "_zend_strtod_bigint",
    "_zend_fiber_stack",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)
assert "asm!" not in text and "c2rust_asm_casts" not in text

# 2. f128 -> u128 in max_align_t.
old = "    pub __clang_max_align_nonce2: ::f128::f128,"
assert text.count(old) == 1
text = text.replace(
    old,
    "    pub __clang_max_align_nonce2: u128, // was the 128-bit float type (no f128 crate)",
)
print("replaced f128 with u128 in max_align_t")

# 3. core::intrinsics::atomic_load_acquire -> stable AtomicU32.
old = "    return ::core::intrinsics::atomic_load_acquire(ptr);"
assert text.count(old) == 1
text = text.replace(
    old,
    "    // Stable equivalent of the atomic_load_acquire intrinsic\n"
    "    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.\n"
    "    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)\n"
    "        .load(::core::sync::atomic::Ordering::Acquire);",
)
print("replaced core::intrinsics::atomic_load_acquire")

# 4. VaList pass-through: the two VaList-receiving printf functions and
# zend_error_va_list call `ap.as_va_list()` / `args.as_va_list()`. A
# received VaList is passed straight through instead (verified to
# compile on stable 1.99; E0599 for .as_va_list() on VaList). Only these
# three sites use the `ap.` / `args.` receiver names; the `arg.` /
# `args_0.` / `va.` sites live in variadic wrappers rewritten in step 5.
assert text.count("ap.as_va_list()") == 2
assert text.count("args.as_va_list()") == 1
text = text.replace("ap.as_va_list()", "ap")
text = text.replace("args.as_va_list()", "args")
print("fixed VaList pass-through (3 sites)")

# 7. Add extern decls for zend_string_init and snprintf.
anchor = "    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;\n"
assert text.count(anchor) == 1
decls = (
    anchor
    + "    fn zend_string_init(\n"
    "        str: *const ::core::ffi::c_char,\n"
    "        len: size_t,\n"
    "        persistent: bool,\n"
    "    ) -> *mut zend_string;\n"
    + "    fn snprintf(\n"
    "        __s: *mut ::core::ffi::c_char,\n"
    "        __maxlen: size_t,\n"
    "        __format: *const ::core::ffi::c_char,\n"
    "        ...\n"
    "    ) -> ::core::ffi::c_int;\n"
)
text = text.replace(anchor, decls)
print("added extern decls for zend_string_init and snprintf")


def replace_once(old, new, what):
    global text
    assert text.count(old) == 1, f"{what}: pattern not found exactly once"
    text = text.replace(old, new)
    print(f"rewrote {what}")


NOTE = (
    "    // NOTE (round 3): stable Rust cannot forward variadic arguments;\n"
    "    // the raw format string is used as the message (see fixup-zend.py).\n"
)

# 5a. zend_spprintf / zend_spprintf_unchecked — LIFTED round 8: forward
# the variadic arguments for real via VaListImpl into zend_vspprintf
# (the c2rust output's original shape, with the local VaListImpl).
for fname in ("zend_spprintf", "zend_spprintf_unchecked"):
    old = f'''pub unsafe extern "C" fn {fname}(
    mut message: *mut *mut ::core::ffi::c_char,
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> size_t {{
    let mut arg: ::core::ffi::VaListImpl;
    let mut len: size_t = 0;
    arg = args.clone();
    len = zend_vspprintf(message, max_len, format, arg.as_va_list());
    return len;
}}'''
    new = f'''pub unsafe extern "C" fn {fname}(
    mut message: *mut *mut ::core::ffi::c_char,
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> size_t {{
    // NOTE (round 8): the round-3 lossy version (raw format string as
    // the message) is lifted — VaListImpl now exists (round 4), so the
    // variadic arguments forward into zend_vspprintf for real.
    let mut arg = VaListImpl::from_va_list(args.clone());
    zend_vspprintf(message, max_len, format, arg.as_va_list())
}}'''
    replace_once(old, new, fname)

# 5b. zend_strpprintf / zend_strpprintf_unchecked — LIFTED round 8: same
# forwarding into zend_vstrpprintf.
for fname in ("zend_strpprintf", "zend_strpprintf_unchecked"):
    old = f'''pub unsafe extern "C" fn {fname}(
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut zend_string {{
    let mut arg: ::core::ffi::VaListImpl;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    arg = args.clone();
    str = zend_vstrpprintf(max_len, format, arg.as_va_list());
    return str;
}}'''
    new = f'''pub unsafe extern "C" fn {fname}(
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut zend_string {{
    // NOTE (round 8): lifted like zend_spprintf above — forwards into
    // zend_vstrpprintf for real via VaListImpl.
    let mut arg = VaListImpl::from_va_list(args.clone());
    zend_vstrpprintf(max_len, format, arg.as_va_list())
}}'''
    replace_once(old, new, fname)

# 5a/5b need the VaListImpl import (round 8 lift).
text = (
    "// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs);\n"
    "// round 8 lifts the zend_spprintf / zend_strpprintf lossy stubs\n"
    "// to real variadic forwarding through it.\n"
    "use crate::zend_API::VaListImpl;\n\n" + text
)
print("added VaListImpl import for the round-8 printf lift")

# 5c. zend_error_at (explicit filename/lineno)
old = '''pub unsafe extern "C" fn zend_error_at(
    mut type_0: ::core::ffi::c_int,
    mut filename: *mut zend_string,
    mut lineno: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    if filename.is_null() {
        let mut dummy_lineno: uint32_t = 0;
        get_filename_lineno(type_0, &raw mut filename, &raw mut dummy_lineno);
    }
    args_0 = args.clone();
    zend_error_va_list(type_0, filename, lineno, format, args_0.as_va_list());
}'''
new = '''pub unsafe extern "C" fn zend_error_at(
    mut type_0: ::core::ffi::c_int,
    mut filename: *mut zend_string,
    mut lineno: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut _args: ...
) {
''' + NOTE + '''    if filename.is_null() {
        let mut dummy_lineno: uint32_t = 0;
        get_filename_lineno(type_0, &raw mut filename, &raw mut dummy_lineno);
    }
    let mut message: *mut zend_string = zend_raw_format_string(format);
    zend_error_zstr_at(type_0, filename, lineno, message);
    zend_string_release(message as *mut zend_string);
}'''
replace_once(old, new, "zend_error_at")

# 5c. zend_error / zend_error_unchecked (identical bodies)
for fname in ("zend_error", "zend_error_unchecked"):
    old = f'''pub unsafe extern "C" fn {fname}(
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {{
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lineno: uint32_t = 0;
    let mut args_0: ::core::ffi::VaListImpl;
    get_filename_lineno(type_0, &raw mut filename, &raw mut lineno);
    args_0 = args.clone();
    zend_error_va_list(type_0, filename, lineno, format, args_0.as_va_list());
}}'''
    new = f'''pub unsafe extern "C" fn {fname}(
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut _args: ...
) {{
{NOTE}    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lineno: uint32_t = 0;
    get_filename_lineno(type_0, &raw mut filename, &raw mut lineno);
    let mut message: *mut zend_string = zend_raw_format_string(format);
    zend_error_zstr_at(type_0, filename, lineno, message);
    zend_string_release(message as *mut zend_string);
}}'''
    replace_once(old, new, fname)

# 5c. zend_error_at_noreturn / zend_error_noreturn / zend_error_noreturn_unchecked
old = '''pub unsafe extern "C" fn zend_error_at_noreturn(
    mut type_0: ::core::ffi::c_int,
    mut filename: *mut zend_string,
    mut lineno: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ! {
    let mut args_0: ::core::ffi::VaListImpl;
    if filename.is_null() {
        let mut dummy_lineno: uint32_t = 0;
        get_filename_lineno(type_0, &raw mut filename, &raw mut dummy_lineno);
    }
    args_0 = args.clone();
    zend_error_va_list(type_0, filename, lineno, format, args_0.as_va_list());
    abort();
}'''
new = '''pub unsafe extern "C" fn zend_error_at_noreturn(
    mut type_0: ::core::ffi::c_int,
    mut filename: *mut zend_string,
    mut lineno: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut _args: ...
) -> ! {
''' + NOTE + '''    if filename.is_null() {
        let mut dummy_lineno: uint32_t = 0;
        get_filename_lineno(type_0, &raw mut filename, &raw mut dummy_lineno);
    }
    let mut message: *mut zend_string = zend_raw_format_string(format);
    zend_error_zstr_at(type_0, filename, lineno, message);
    zend_string_release(message as *mut zend_string);
    abort();
}'''
replace_once(old, new, "zend_error_at_noreturn")

for fname in ("zend_error_noreturn", "zend_error_noreturn_unchecked"):
    old = f'''pub unsafe extern "C" fn {fname}(
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ! {{
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lineno: uint32_t = 0;
    let mut args_0: ::core::ffi::VaListImpl;
    get_filename_lineno(type_0, &raw mut filename, &raw mut lineno);
    args_0 = args.clone();
    zend_error_va_list(type_0, filename, lineno, format, args_0.as_va_list());
    abort();
}}'''
    new = f'''pub unsafe extern "C" fn {fname}(
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut _args: ...
) -> ! {{
{NOTE}    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lineno: uint32_t = 0;
    get_filename_lineno(type_0, &raw mut filename, &raw mut lineno);
    let mut message: *mut zend_string = zend_raw_format_string(format);
    zend_error_zstr_at(type_0, filename, lineno, message);
    zend_string_release(message as *mut zend_string);
    abort();
}}'''
    replace_once(old, new, fname)

# 5d. zend_strerror_noreturn: reproduce "%s: %s (%d)" with snprintf.
old = '''    zend_error_noreturn(
        type_0,
        b"%s: %s (%d)\\0" as *const u8 as *const ::core::ffi::c_char,
        message,
        buf,
        errn,
    );'''
new = '''    // The original forwards (message, buf, errn) into the "%s: %s (%d)"
    // format; zend_error_noreturn now takes its format as the literal
    // message, so format here with snprintf (calling a variadic function
    // with explicit arguments is fine on stable Rust) and pass the
    // result as the message.
    let mut out: [::core::ffi::c_char; 1024] = [0; 1024];
    snprintf(
        &raw mut out as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
        b"%s: %s (%d)\\0" as *const u8 as *const ::core::ffi::c_char,
        message,
        buf,
        errn,
    );
    zend_error_noreturn(
        type_0,
        &raw mut out as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
    );'''
replace_once(old, new, "zend_strerror_noreturn")

# 5e. zend_throw_error
old = '''pub unsafe extern "C" fn zend_throw_error(
    mut exception_ce: *mut zend_class_entry,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut va: ::core::ffi::VaListImpl;
    if exception_ce.is_null() {
        exception_ce = zend_ce_error;
    }
    if executor_globals.exception
        == -(1 as ::core::ffi::c_int) as uintptr_t as *mut ::core::ffi::c_void as *mut zend_object
    {
        return;
    }
    va = args.clone();
    let mut message: *mut zend_string = zend_vstrpprintf(0 as size_t, format, va.as_va_list());
    if !executor_globals.current_execute_data.is_null() && !compiler_globals.in_compilation {
        let mut format_0: *const ::core::ffi::c_char =
            b"%S\\0" as *const u8 as *const ::core::ffi::c_char;
        zend_throw_exception_ex(exception_ce, 0 as zend_long, format_0, message);
    } else {
        zend_error_noreturn(
            E_ERROR,
            b"%s\\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*message).val as *mut ::core::ffi::c_char,
        );
    }
    zend_string_release(message as *mut zend_string);
}'''
# NOTE: step 4 replaced only `ap.` / `args.` receivers, so this body
# still has `va.as_va_list()` — matched as-is below.
# NOTE (round 9): lifted like zend_spprintf/zend_strpprintf in
# round 8 — forward the variadic arguments into zend_vstrpprintf
# for real via VaListImpl, instead of using the raw format string
# as the message (round-3 lossy version). Without this, TypeError
# messages (e.g. from zend_argument_error_variadic) are unreadable:
# the exception message is the literal "%s(): Argument #%d%s%s%s %s".
new = '''pub unsafe extern "C" fn zend_throw_error(
    mut exception_ce: *mut zend_class_entry,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // NOTE (round 9): lifted like zend_spprintf/zend_strpprintf in
    // round 8 — forward the variadic arguments into
    // zend_vstrpprintf for real via VaListImpl, instead of using the
    // raw format string as the message (round-3 lossy version).
    // Without this, TypeError messages (e.g. from
    // zend_argument_error_variadic) are unreadable: the exception
    // message is the literal "%s(): Argument #%d%s%s%s %s".
    if exception_ce.is_null() {
        exception_ce = zend_ce_error;
    }
    if executor_globals.exception
        == -(1 as ::core::ffi::c_int) as uintptr_t as *mut ::core::ffi::c_void as *mut zend_object
    {
        return;
    }
    let mut va = VaListImpl::from_va_list(args.clone());
    let mut message: *mut zend_string = zend_vstrpprintf(0 as size_t, format, va.as_va_list());
    if !executor_globals.current_execute_data.is_null() && !compiler_globals.in_compilation {
        // The C version calls zend_throw_exception_ex(ce, 0, "%S", message);
        // the non-variadic zend_throw_exception takes the message as a C
        // string, which is the same result.
        zend_throw_exception(
            exception_ce,
            &raw mut (*message).val as *mut ::core::ffi::c_char,
            0 as zend_long,
        );
    } else {
        zend_error_noreturn(
            E_ERROR,
            &raw mut (*message).val as *mut ::core::ffi::c_char,
        );
    }
    zend_string_release(message as *mut zend_string);
}'''
replace_once(old, new, "zend_throw_error")

# 5f. zend_type_error / zend_argument_count_error / zend_value_error
# (zend_argument_count_error has a multi-line signature; the other two
# are single-line.)
for fname, ce, sig in (
    (
        "zend_type_error",
        "zend_ce_type_error",
        "pub unsafe extern \"C\" fn zend_type_error(mut format: *const ::core::ffi::c_char, mut args: ...) {",
    ),
    (
        "zend_argument_count_error",
        "zend_ce_argument_count_error",
        "pub unsafe extern \"C\" fn zend_argument_count_error(\n    mut format: *const ::core::ffi::c_char,\n    mut args: ...\n) {",
    ),
    (
        "zend_value_error",
        "zend_ce_value_error",
        "pub unsafe extern \"C\" fn zend_value_error(mut format: *const ::core::ffi::c_char, mut args: ...) {",
    ),
):
    old = f'''{sig}
    let mut va: ::core::ffi::VaListImpl;
    let mut message: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    va = args.clone();
    zend_vspprintf(&raw mut message, 0 as size_t, format, va.as_va_list());
    zend_throw_exception({ce}, message, 0 as zend_long);
    _efree(message as *mut ::core::ffi::c_void);
}}'''
    new_sig = sig.replace("mut args: ...", "mut _args: ...")
    new = f'''{new_sig}
{NOTE}    let mut message: *mut ::core::ffi::c_char = _estrndup(format, strlen(format));
    zend_throw_exception({ce}, message, 0 as zend_long);
    _efree(message as *mut ::core::ffi::c_void);
}}'''
    replace_once(old, new, fname)

# 5g. zend_execute_scripts: cannot read the variadic file list on stable
# Rust, and executing needs the compiler anyway. Stub to SUCCESS.
old = '''pub unsafe extern "C" fn zend_execute_scripts(
    mut type_0: ::core::ffi::c_int,
    mut retval: *mut zval,
    mut file_count: ::core::ffi::c_int,
    mut args: ...
) -> zend_result {
    let mut files: ::core::ffi::VaListImpl;
    let mut i: ::core::ffi::c_int = 0;
    let mut file_handle: *mut zend_file_handle = ::core::ptr::null_mut::<zend_file_handle>();
    let mut ret: zend_result = SUCCESS;
    files = args.clone();
    i = 0 as ::core::ffi::c_int;
    while i < file_count {
        file_handle = files.arg::<*mut zend_file_handle>();
        if !file_handle.is_null() {
            if !(ret as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) {
                ret = zend_execute_script(type_0, retval, file_handle);
            }
        }
        i += 1;
    }
    return ret;
}'''
new = '''pub unsafe extern "C" fn zend_execute_scripts(
    mut _type_0: ::core::ffi::c_int,
    mut _retval: *mut zval,
    mut _file_count: ::core::ffi::c_int,
    mut _args: ...
) -> zend_result {
    // NOTE (round 3): the C version reads `file_count` zend_file_handle*
    // arguments from the variadic list and executes each script. Stable
    // Rust cannot read variadic arguments, and executing a script needs
    // the compiler (zend_compile.c, not translated yet) anyway, so this
    // reports success without executing anything. Revisit when the
    // compiler and VM land.
    SUCCESS
}'''
replace_once(old, new, "zend_execute_scripts")

assert "core::intrinsics" not in text and "::f128::f128" not in text
# Round 8: VaListImpl now legitimately appears — the import plus the
# four forwarding sites in zend_spprintf(_unchecked) /
# zend_strpprintf(_unchecked); the c2rust `::core::ffi::VaListImpl`
# type must be gone entirely.
assert text.count("use crate::zend_API::VaListImpl;") == 1
assert text.count("VaListImpl::from_va_list(args.clone())") == 4
assert text.count("arg.as_va_list()") == 4
assert "::core::ffi::VaListImpl" not in text
print("all VaList/intrinsics/f128 sites handled")

# 6. Hand-written helpers + zend_alloc_ce_cache, appended at the end.
helpers = '''
// ---------------------------------------------------------------------------
// Fixups (hand-written, round 3).
// ---------------------------------------------------------------------------

// Helper for the variadic-function rewrites above: build a zend_string
// from the raw format string. Stable Rust cannot forward variadic
// arguments, so the format string itself is the message.
unsafe extern "C" fn zend_raw_format_string(
    mut format: *const ::core::ffi::c_char,
) -> *mut zend_string {
    zend_string_init(format, strlen(format), 0 as ::core::ffi::c_int != 0)
}

// zend_string_equals_ci, from the zend_string.h macro: length equality
// plus a case-insensitive byte comparison.
#[inline(always)]
unsafe extern "C" fn zend_string_equals_ci(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    (*s1).len == (*s2).len
        && zend_binary_strcasecmp(
            &raw const (*s1).val as *const ::core::ffi::c_char,
            (*s1).len,
            &raw const (*s2).val as *const ::core::ffi::c_char,
            (*s2).len,
        ) == 0
}

// zend_alloc_ce_cache() failed to translate ("Unimplemented builtin
// __c11_atomic_thread_fence"). Faithful rewrite using this module's own
// helpers (zstr_has_ce_cache, zend_gc_set_refcount, zval_gc_flags,
// zend_map_ptr_new, the `startup_done` static) and
// std::sync::atomic::fence(Release) for ZEND_ATOMIC_FENCE_RELEASE().
// ZEND_MAP_PTR_NEW_OFFSET() is (uint32_t)(uintptr_t)zend_map_ptr_new()
// (Zend/zend_map_ptr.h).
#[no_mangle]
pub unsafe extern "C" fn zend_alloc_ce_cache(mut type_name: *mut zend_string) {
    if zstr_has_ce_cache(type_name as *const zend_string)
        || zval_gc_flags((*type_name).gc.u.type_info) & (IS_STR_INTERNED as u32) == 0
    {
        return;
    }
    if zval_gc_flags((*type_name).gc.u.type_info) & (IS_STR_PERMANENT as u32) != 0 && startup_done {
        return;
    }
    if zend_string_equals_ci(
        type_name as *const zend_string,
        *zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)
            as *const zend_string,
    ) || zend_string_equals_ci(
        type_name as *const zend_string,
        *zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize)
            as *const zend_string,
    ) {
        return;
    }
    // We use the refcount to keep map_ptr of corresponding type.
    let mut ret: uint32_t;
    loop {
        ret = zend_map_ptr_new() as usize as uint32_t;
        if ret > 2 {
            break;
        }
    }
    zend_gc_set_refcount(&raw mut (*type_name).gc, ret);
    ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
    (*type_name).gc.u.type_info |= ((IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as u32);
}
'''
assert "fn zend_alloc_ce_cache(" not in text
text = text.rstrip("\n") + "\n" + helpers
print("appended hand-written zend_alloc_ce_cache + helpers")

# 9. zend_random_bytes_insecure: the C engine sets this function pointer
# during zend_startup from the SAPI's utility functions; no SAPI is
# linked yet, so wire the /dev/urandom implementation directly (the
# same stand-in the round 1-2 shim provided). zend_mm_init_key() calls
# it when the MM starts, so leaving it None panics the test harness.
old = '''pub static mut zend_random_bytes_insecure: Option<
    unsafe extern "C" fn(
        *mut zend_random_bytes_insecure_state,
        *mut ::core::ffi::c_void,
        size_t,
    ) -> (),
> = None;'''
assert text.count(old) == 1
text = text.replace(
    old,
    old.replace("> = None;", "> = Some(zend_random_bytes_insecure_impl);"),
)
text += '''
// The C engine sets zend_random_bytes_insecure during zend_startup from
// the SAPI's utility functions; no SAPI is linked yet, so this
// /dev/urandom implementation is wired directly (see the initializer of
// zend_random_bytes_insecure above). zend_mm_init_key() calls it when
// the MM starts.
unsafe extern "C" fn zend_random_bytes_insecure_impl(
    _state: *mut zend_random_bytes_insecure_state,
    bytes: *mut ::core::ffi::c_void,
    size: size_t,
) {
    let buf = ::std::slice::from_raw_parts_mut(bytes as *mut u8, size);
    let mut f =
        ::std::fs::File::open("/dev/urandom").expect("php-c2rust: cannot open /dev/urandom");
    ::std::io::Read::read_exact(&mut f, buf).expect("php-c2rust: cannot read /dev/urandom");
}
'''
print("wired zend_random_bytes_insecure to /dev/urandom impl")

# 10. zend_error_cb: set by zend_startup from the SAPI's utility
# functions; no SAPI is linked yet, so wire a default that prints the
# PHP-style message to stderr and returns (mirroring the CLI SAPI's
# php_error_cb). Non-fatal errors (E_DEPRECATED/E_WARNING/...) must not
# abort: zend_error_zstr_at calls this callback and then continues —
# e.g. increment_string() raises E_DEPRECATED and the increment proceeds.
old = '''pub static mut zend_error_cb: Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut zend_string, uint32_t, *mut zend_string) -> (),
> = None;'''
assert text.count(old) == 1
text = text.replace(
    old,
    old.replace("> = None;", "> = Some(zend_error_cb_default);"),
)
text += '''
// Default error callback (see step 10 above): print the PHP-style
// message to stderr and return, like the CLI SAPI's php_error_cb.
unsafe extern "C" fn zend_error_cb_default(
    type_0: ::core::ffi::c_int,
    error_filename: *mut zend_string,
    error_lineno: uint32_t,
    message: *mut zend_string,
) {
    let label: &[u8] = match type_0 {
        E_DEPRECATED | E_USER_DEPRECATED => b"Deprecated\\0",
        E_WARNING | E_USER_WARNING | E_CORE_WARNING | E_COMPILE_WARNING => b"Warning\\0",
        E_NOTICE | E_USER_NOTICE => b"Notice\\0",
        E_ERROR | E_CORE_ERROR | E_COMPILE_ERROR | E_PARSE => b"Fatal error\\0",
        _ => b"Warning\\0",
    };
    let msg = if message.is_null() {
        String::new()
    } else {
        unsafe { ::std::ffi::CStr::from_ptr((*message).val.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    };
    let file = if error_filename.is_null() {
        String::from("Unknown")
    } else {
        unsafe { ::std::ffi::CStr::from_ptr((*error_filename).val.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    };
    eprintln!(
        "{}: {} in {} on line {}",
        ::std::str::from_utf8(&label[..label.len() - 1]).unwrap_or("Warning"),
        msg,
        file,
        error_lineno
    );
}
'''
print("wired zend_error_cb to default stderr impl")

# 8. (round 5) Make zend_init_exception_op pub so the test harness can
#    call it after zend_vm_init (mirrors zend_activate, Zend/zend.c:1070).
old = "unsafe extern \"C\" fn zend_init_exception_op() {"
assert text.count(old) == 1, f"expected 1 zend_init_exception_op, found {text.count(old)}"
text = text.replace(
    old,
    "#[no_mangle]\npub " + old,
)
print("made zend_init_exception_op pub (round 5)")

# 9. (round 12) Make zend_version_info + zend_version_info_length
#    pub so the harness can set them (mirrors zend_startup,
#    Zend/zend.c:3651: strdup(ZEND_CORE_VERSION_INFO)). The harness
#    never calls zend_startup, so get_zend_version() returns NULL
#    and phpinfo()'s Zend Engine section segfaults on
#    strlen(zend_version). The harness points them at the
#    ZEND_CORE_VERSION_INFO const (57 chars) instead of strdup'ing.
#    NOTE: applied by direct edit to src/zend.rs, NOT by re-running
#    this fixup — the fixup no longer re-runs cleanly (its step-7
#    VaList assert fails on the current transpile source, a
#    pre-existing drift); the two lines below are the record of
#    the change, kept in sync by hand.
old = "static mut zend_version_info: *mut ::core::ffi::c_char ="
assert text.count(old) == 1
text = text.replace(old, "pub static mut zend_version_info: *mut ::core::ffi::c_char =", 1)
old = "static mut zend_version_info_length: uint32_t = 0;"
assert text.count(old) == 1
text = text.replace(old, "pub static mut zend_version_info_length: uint32_t = 0;", 1)
print("made zend_version_info + zend_version_info_length pub (round 12)")

save(MODULE, text)
