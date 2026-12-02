#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/password.c (round 12).

password_hash / password_verify / password_needs_rehash /
password_get_info / password_algos. crypt + random_bytes (the two
things it is built on) both landed in round 11, so this connects
directly. Argon2 is compiled out in this C build (no
--with-password-argon2): the argon2 branches only go through
php_password_algo_find("argon2i"/"argon2id"), which returns NULL
when unregistered — no argon2 library symbols are referenced.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_password/src/password.rs (not
ext_standard_password.rs); this fixup loads that path and writes
src/ext_standard_password.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_fiber, _zend_fiber_context.
   (No _IO_* types this time; no _zend_encoding.)

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

683-line TU; defines php_password_algo_register/unregister,
zm_startup_password / zm_shutdown_password,
php_password_algo_default/find/extract_ident/identify_ex and the
zif_password_* family.
3. Make `register_password_symbols` `pub`: the harness calls it
   directly on every request_startup (same pattern as the date
   module's `register_php_date_symbols` and the standard
   extension's `register_basic_functions_symbols`).
4. Remove the `register_password_symbols(module_number);` call
   from `zm_startup_password` (replaced by a comment). The
   harness's constants table is rebuilt on every request
   (`zend_startup_constants` per request), but the harness calls
   `zm_startup_password` only Once (re-registering "2y" would
   fail the duplicate hash add) — so the PASSWORD_* constants
   it registered vanished after the first request and
   `PASSWORD_BCRYPT` was undefined from the second request on:
   the password e2e passed alone but failed with empty output
   in the full suite. In C the constants table is persistent
   across requests, so the MINIT's registration is correct
   there; the split is harness-caused. The harness now owns
   the constants (per-request call, step 3) and the MINIT
   keeps only the algo-table work (init + register "2y").
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_password"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_password/src/password.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
]

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

# 3. Publish register_password_symbols for the harness's
#    per-request constants registration (see docstring).
old_syms = 'unsafe extern "C" fn register_password_symbols(mut module_number: ::core::ffi::c_int) {'
assert text.count(old_syms) == 1
text = text.replace(
    old_syms,
    'pub unsafe extern "C" fn register_password_symbols(mut module_number: ::core::ffi::c_int) {',
    1,
)
print("made register_password_symbols pub")

# 4. Drop the register_password_symbols call from
#    zm_startup_password: the harness owns the PASSWORD_*
#    constants now (per-request, step 3); the MINIT keeps only
#    the algo-table work. See the docstring for why.
old_call = "    register_password_symbols(module_number);\n"
assert text.count(old_call) == 1
text = text.replace(
    old_call,
    "    // NOTE (round 12): register_password_symbols() is NOT called\n"
    "    // here — the harness registers the PASSWORD_* constants on\n"
    "    // every request_startup (its constants table is rebuilt per\n"
    "    // request), while this MINIT runs Once. See the fixup docstring.\n",
    1,
)
print("removed register_password_symbols call from zm_startup_password")

save(MODULE, text)
