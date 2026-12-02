#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/var.c (round 8, module 1).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_var/src/var.rs (not
ext_standard_var.rs); this fixup loads that path and writes
src/ext_standard_var.rs.

1. Standard preamble drop.
2. 6 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint,
   _zend_fiber, _zend_fiber_context (Zend ones),
   php_unserialize_data (main/php_var.h). (Same set as string.c
   minus the _IO libc FILE internals and php_serialize_data, which
   this TU does not declare.)
3. Hand-write private `zend_call_stack_position`: c2rust failed it
   with "Unimplemented builtin __builtin_frame_address"
   (Zend/zend_call_stack.h:54). Same private-fn form as
   zend_compile.rs / zend_execute.rs / ext_standard_array.rs: the
   header's own fallback branch (address of a stack local). It must
   stay private (no #[no_mangle], no pub) — zend_hash.rs already
   defines the exported version, and a second exported one would be
   a duplicate symbol. Only caller is `zend_call_stack_overflowed`
   (the unserialize recursion guard), which compares it against the
   stack limit.

Clean transpile otherwise: 0 asm/f128/intrinsics/VaList sites, no
`zend_ce_closure` importer-quirk functions, no `_php_stream`
bitfield accessors called in this TU, no alloca sites.

1,666-line TU; defines 8 `zif_*` functions (`zif_var_dump`,
`zif_debug_zval_dump`, `zif_var_export`, `zif_serialize`,
`zif_unserialize`, `zif_memory_get_usage`,
`zif_memory_get_peak_usage`, `zif_memory_reset_peak_usage`) plus
the `php_var_dump` / `php_var_export` / `php_var_serialize` /
`php_unserialize_with_options` helpers and `zm_startup_var` (the
var submodule MINIT). Landing it makes `var_dump()` callable from
PHP scripts end-to-end: the `zif_var_dump` entry is already in the
`ext_functions` table (basic_functions_arginfo.h, registered by the
e2e harness), currently backed by a gen-shim abort stub.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_var"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_var/src/var.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "php_unserialize_data",
]

CALL_STACK_POSITION = """// `zend_call_stack_position` failed to translate (Unimplemented builtin
// `__builtin_frame_address`). Private stub, same as round 3's
// `zend_object_handlers.rs` / round 6's `ext_standard_array.rs`: the
// address of a stack slot is a faithful stand-in (round 1 already
// defines the `#[no_mangle] pub` version in zend_hash.rs; a second
// exported one would be a duplicate symbol). The only caller,
// `zend_call_stack_overflowed`, compares it against the stack limit.
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}

"""

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/VaList/closure-quirk/bitfield sites (as expected)")

# 3. Hand-write zend_call_stack_position before its only caller.
marker = "#[inline(always)]\nunsafe extern \"C\" fn zend_call_stack_overflowed("
assert text.count(marker) == 1, f"overflowed marker count: {text.count(marker)}"
assert "zend_call_stack_position" in text  # the caller references it
assert text.count("fn zend_call_stack_position(") == 0
text = text.replace(marker, CALL_STACK_POSITION + marker, 1)
print("hand-wrote private zend_call_stack_position (stack-local fallback)")

save(MODULE, text)
