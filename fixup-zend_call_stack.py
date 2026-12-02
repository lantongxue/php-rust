#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_call_stack.c (round 8, module 5).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_call_stack/src/zend_call_stack.rs; this
fixup loads that path and writes src/zend_call_stack.rs.

1. Standard preamble drop.
2. 11 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_function_entry, _zend_ini_entry, _zend_unserialize_data,
   _zend_serialize_data, _zend_strtod_bigint, _zend_fiber,
   _zend_fiber_context, _zend_vm_stack.
3. Hand-write private `zend_call_stack_position`: c2rust failed it
   with "Unimplemented builtin __builtin_frame_address"
   (Zend/zend_call_stack.h:54). Same private-fn form as
   zend_compile.rs / ext_standard_array.rs / ext_standard_var.rs:
   the header's own fallback branch (address of a stack local). It
   must stay private (no #[no_mangle], no pub) — zend_hash.rs
   already defines the exported version, and a second exported one
   would be a duplicate symbol. Callers are in
   `zend_call_stack_init` (the stack-base fallback when
   `zend_call_stack_get` fails to detect the stack).

Note on linking: this TU calls the pthread stack-query
functions (`pthread_self`, `pthread_attr_destroy`,
`pthread_attr_getstack`, `pthread_getattr_np`) plus
`getrlimit`/`gettid` — all real libc symbols, added to
gen-shim.py's LIBC set in this round (verified with `nm -D`)
so gen-shim never stubs them.

Clean transpile otherwise: 0 asm/f128/intrinsics/VaList/alloca
sites, no `zend_ce_closure` importer-quirk functions, no
bitfields.

833-line TU; defines `zend_call_stack_init` (called from
`zend_startup` in zend.rs) and `zend_call_stack_get` (the
Linux/pthread stack detection). Landing it makes the executor's
stack-limit detection real: until now both were gen-shim abort
stubs, so `zend_startup` never actually initialized the call
stack (stack-overflow checks in the VM compared against a NULL
limit instead).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_call_stack"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_call_stack/src/zend_call_stack.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_function_entry",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "_zend_vm_stack",
]

CALL_STACK_POSITION = """// `zend_call_stack_position` failed to translate (Unimplemented builtin
// `__builtin_frame_address`). Private stub, same as round 3's
// `zend_object_handlers.rs` / round 6's `ext_standard_array.rs`: the
// address of a stack slot is a faithful stand-in (round 1 already
// defines the `#[no_mangle] pub` version in zend_hash.rs; a second
// exported one would be a duplicate symbol). The callers are in
// `zend_call_stack_init` (the stack-base fallback when
// `zend_call_stack_get` fails to detect the stack).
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
assert "alloca" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk/bitfield sites (as expected)")

# 3. Hand-write zend_call_stack_position before its caller.
marker = "#[no_mangle]\npub unsafe extern \"C\" fn zend_call_stack_init() {"
assert text.count(marker) == 1, f"init marker count: {text.count(marker)}"
assert "zend_call_stack_position" in text  # the caller references it
assert text.count("fn zend_call_stack_position(") == 0
text = text.replace(marker, CALL_STACK_POSITION + marker, 1)
print("hand-wrote private zend_call_stack_position (stack-local fallback)")

save(MODULE, text)
