#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/basic_functions.c (round 7,
module 1 — the standard module entry + `ext_functions[]` table).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_basic_functions/src/basic_functions.rs
(not ext_standard_basic_functions.rs); this fixup loads that path and
writes src/ext_standard_basic_functions.rs.

1. Standard preamble drop.
2. 11 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals,
   pointer-only uses in this TU), _zend_unserialize_data,
   _zend_serialize_data, _zend_strtod_bigint, _zend_encoding,
   _zend_fiber, _zend_fiber_context (familiar Zend ones),
   php_unserialize_data, php_serialize_data (main/php_var.h).
3. `c2rust-bitfields` fix: `_php_stream` (main/php_streams.h) uses
   `#[derive(BitfieldStruct)]` + 8 `#[bitfield]` attributes for the
   10 one/two-bit flag fields packed into a u16, but the
   `c2rust-bitfields` crate is not a dependency (same as round 6's
   `_realpath_cache_bucket` in zend_virtual_cwd.c). The accessors
   are never called in this TU — the combined storage field is only
   declared, never read or written — so the fix is to drop the
   derive + the `#[bitfield]` attributes and keep the `[u8; 2]`
   storage field as-is (identical layout).
4. Make the generated `ext_functions` table `pub`: the e2e harness
   registers it directly with `zend_register_functions(NULL,
   ext_functions, NULL, MODULE_PERSISTENT)` — calling the full
   `zm_startup_basic` MINIT is not possible yet because it calls
   the submodule MINITs (`zm_startup_var`, `zm_startup_file`,
   `zm_startup_browscap`, ...) that live in still-untranslated
   TUs (gen-shim abort stubs). Registration is what makes
   `count()` (array.c, translated round 6) callable from PHP.
5. (Round 12) Make `register_basic_functions_symbols` `pub`:
   the e2e harness calls it directly on every request_startup
   (same pattern as the date module's `register_php_date_symbols`)
   to register the standard extension's 269 constants (DNS_*,
   CRYPT_*, ...). Per-request is correct here: the harness
   rebuilds the constants table every request
   (`zend_startup_constants` per request), so there is no
   duplicate-name failure. This is what makes `DNS_A` (and the
   CRYPT_* constants, the round-11 MINIT gap) visible to scripts
   — dns_get_record's `DNS_A` argument otherwise throws an
   undefined-constant Error and the request bails out with empty
   output (round 12, diagnosed via a debug test:
   `var_dump(dns_get_record(...))` printed nothing).

Clean transpile otherwise: 0 asm/f128/intrinsics/VaList sites, no
`zend_ce_closure` importer-quirk functions, no
`zend_call_stack_position`.

2,623-line TU; defines the 48 `zif_*` functions implemented in this
TU, `zm_startup_basic` / `zm_shutdown_basic` /
`zm_activate_basic` / `zm_deactivate_basic`,
`basic_functions_module`, and the 543-entry `ext_functions` table
whose handlers mostly point at other ext/standard TUs (still
untranslated -> gen-shim stubs until those land).
5. Rename the `zend_module` argument in the three `zm_info_*`
   extern decls (`zm_info_assert`, `zm_info_mail`, `zm_info_dl`,
   from the still-untranslated assert.c/mail.c/dl.c): gen-shim.py's
   type resolver treats any `zend_*` identifier in an extern
   signature as a type name, so the *argument* name `zend_module`
   (type `*mut zend_module_entry`) makes it abort with
   "unresolvable type identifiers". Argument names are meaningless
   in extern decls; renaming to `module` fixes it. (The real
   `zm_info_basic` definition keeps its own `zend_module` arg —
   gen-shim only scans extern blocks.)
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_basic_functions"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_basic_functions/src/basic_functions.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_fiber",
    "_zend_fiber_context",
    "php_unserialize_data",
    "php_serialize_data",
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
print("no asm/f128/intrinsics/VaList/closure-quirk sites (as expected)")

# 3. _php_stream bitfields: drop the BitfieldStruct derive and the
#    #[bitfield(...)] attributes (multi-line form included). The
#    storage field itself ([u8; 2]) stays untouched.
old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_stream {"
assert text.count(old_derive) == 1
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {",
    1,
)
# Remove every #[bitfield(...)] attribute, including multi-line ones.
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 8, f"expected 8 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes")

# 4. Publish the ext_functions table for direct registration.
old_table = "static mut ext_functions: [zend_function_entry; 543]"
assert text.count(old_table) == 1
text = text.replace(
    old_table,
    "pub static mut ext_functions: [zend_function_entry; 543]",
    1,
)
print("made ext_functions pub")

# 5. Rename the `zend_module` argument in the three zm_info_* extern
#    decls (see docstring). The `mut ` variant belongs to the real
#    zm_info_basic definition and must be left alone.
old_arg = "(zend_module: *mut zend_module_entry)"
assert text.count(old_arg) == 3, f"expected 3, found {text.count(old_arg)}"
text = text.replace(old_arg, "(module: *mut zend_module_entry)")
print("renamed zend_module arg -> module in 3 zm_info_* extern decls")

# 5. (Round 12) Publish register_basic_functions_symbols for the
#    harness's per-request constants registration (see docstring).
old_syms = 'unsafe extern "C" fn register_basic_functions_symbols(mut module_number: ::core::ffi::c_int) {'
assert text.count(old_syms) == 1
text = text.replace(
    old_syms,
    'pub unsafe extern "C" fn register_basic_functions_symbols(mut module_number: ::core::ffi::c_int) {',
    1,
)
print("made register_basic_functions_symbols pub")

# 6. (Round 13) Publish register_class_AssertionError for the
#    harness: zm_startup_basic (which calls it) cannot run — it
#    also re-registers the basic constants (the harness already
#    calls register_basic_functions_symbols per request, so a
#    second call would duplicate every constant) — so the
#    harness registers the AssertionError class directly in
#    request_startup (needs zend_ce_error, registered by the
#    default-classes sequence). Kept in sync by hand (same as
#    round 12's zend_version_info pub change in fixup-zend.py
#    step 9).
old_ae = 'unsafe extern "C" fn register_class_AssertionError('
assert text.count(old_ae) == 1
text = text.replace(
    old_ae,
    'pub unsafe extern "C" fn register_class_AssertionError(',
    1,
)
print("made register_class_AssertionError pub")

# 7. (Round 13) Publish register_class___PHP_Incomplete_Class
#    for the harness: same zm_startup_basic reason as step 6 —
#    the harness registers __PHP_Incomplete_Class directly in
#    request_startup and stores the result in the gen-shim
#    php_ce_incomplete_class static (the definition lives in
#    zend_alloc_shim_generated.rs until a module defines it).
#    Kept in sync by hand.
old_ic = 'unsafe extern "C" fn register_class___PHP_Incomplete_Class()'
assert text.count(old_ic) == 1
text = text.replace(
    old_ic,
    'pub unsafe extern "C" fn register_class___PHP_Incomplete_Class()',
    1,
)
print("made register_class___PHP_Incomplete_Class pub")

save(MODULE, text)
