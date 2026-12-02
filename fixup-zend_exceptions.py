#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_exceptions.c (round 3, module 4).

1. Standard preamble drop + extern-type replacement.
2. VaList: the variadic-forwarding type does not exist on stable Rust
   1.99 (verified: E0425), so the three variadic functions that forward
   their arguments to `zend_vstrpprintf` cannot do so. Each is rewritten
   to build its message from the raw format string instead
   (`zend_string_init(format, strlen(format), 0)`); the surrounding
   control flow is unchanged. This is the same compromise class as round
   2's zend_mm_delayed_error rewrite and round 3's zend_throw_or_error.
   Affected:
   - `zend_throw_exception_ex`: callers in the translated slices pass
     literal messages with no format args ("Modulo by zero", "Bit shift
     by negative number" in zend_operators.rs), so the rewrite is fully
     faithful for them. The one "%S" caller (zend_throw_error in zend.c)
     is rewritten to call the non-variadic `zend_throw_exception`
     instead — see fixup-zend.py.
   - `zend_error_va` (private): formats the message for
     `zend_observer_error_notify` / `zend_error_cb`.
   - `zend_exception_uncaught_error`: the `prefix` of the fatal
     "Uncaught ..." message.

NOT deleted here (handled at integration time):
- `zend_throw_exception_ex`, `zend_exception_error`,
  `zend_exception_save`, `zend_exception_restore`,
  `zend_exception_uncaught_error`, `zend_throw_exception_internal`
  are now real definitions here; the shim's abort-stubs for them must
  be deleted when this module is wired in.
- `zend_ce_arithmetic_error`, `zend_ce_division_by_zero_error`,
  `zend_ce_error`, `zend_ce_type_error`, `zend_ce_value_error`,
  `zend_ce_argument_count_error`, `zend_ce_parse_error`,
  `zend_standard_class_def` are defined here (verify at integration);
  the shim's null statics for them must be deleted.
- `zend_ce_stringable` (zend_API.c / zend_interfaces.c — check),
  `zend_observer_errors_observed` (zend_observer.c),
  `zend_string_init_interned` (zend_string.c — verify the translated
  module defines it) are extern statics here; the shim gains
  definitions for the ones no translated module provides.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_exceptions"
EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber_stack",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "f128" not in text

# 2a. zend_throw_exception_ex
old = '''    let mut arg: ::core::ffi::VaListImpl;
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    arg = args.clone();
    let mut msg_str: *mut zend_string = zend_vstrpprintf(0 as size_t, format, arg.as_va_list());'''
new = '''    // NOTE (round 3): stable Rust cannot forward variadic arguments;
    // the raw format string is used as the message (see header).
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut msg_str: *mut zend_string =
        zend_string_init(format, strlen(format), 0 as ::core::ffi::c_int != 0);'''
assert text.count(old) == 1, "zend_throw_exception_ex body not found"
text = text.replace(old, new)
print("rewrote zend_throw_exception_ex")

# 2b. zend_error_va
old = '''    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    let mut message: *mut zend_string = zend_vstrpprintf(0 as size_t, format, args_0.as_va_list());'''
new = '''    // NOTE (round 3): stable Rust cannot forward variadic arguments;
    // the raw format string is used as the message (see header).
    let mut message: *mut zend_string =
        zend_string_init(format, strlen(format), 0 as ::core::ffi::c_int != 0);'''
assert text.count(old) == 1, "zend_error_va body not found"
text = text.replace(old, new)
print("rewrote zend_error_va")

# 2c. zend_exception_uncaught_error
old = '''    let mut va: ::core::ffi::VaListImpl;
    va = args.clone();
    let mut prefix: *mut zend_string = zend_vstrpprintf(0 as size_t, format, va.as_va_list());'''
new = '''    // NOTE (round 3): stable Rust cannot forward variadic arguments;
    // the raw format string is used as the prefix (see header).
    let mut prefix: *mut zend_string =
        zend_string_init(format, strlen(format), 0 as ::core::ffi::c_int != 0);'''
assert text.count(old) == 1, "zend_exception_uncaught_error body not found"
text = text.replace(old, new)
print("rewrote zend_exception_uncaught_error")

assert "VaListImpl" not in text and "as_va_list" not in text
save(MODULE, text)
