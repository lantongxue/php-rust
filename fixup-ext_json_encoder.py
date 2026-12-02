#!/usr/bin/env python3
"""Fix up c2rust output for ext/json/json_encoder.c (round 8 stretch, module 23).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_json_encoder/src/json_encoder.rs; this fixup
loads that path and writes src/ext_json_encoder.rs.

1. Standard preamble drop + extern-type replacement (5 types).
2. Hand-write private `zend_call_stack_position`: c2rust failed it
   (1 transpile error: Unimplemented builtin
   `__builtin_frame_address`) but still emitted the call in
   `zend_call_stack_overflowed`. Same as round 8's
   fixup-zend_call_stack.py: the address of a stack slot is a
   faithful stand-in (round 1 already defines the `pub` version in
   zend_hash.rs; a second exported one would be a duplicate symbol).

713-line TU; defines the JSON encoder (`php_json_encode_zval`,
`php_json_escape_string`, `php_json_encode_double/array/...`) — the
engine behind `json_encode()`. Landed via the round-8 stretch (see
fixup-ext_json.py).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_json_encoder"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_json_encoder/src/json_encoder.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 1. Opaque extern types.
text = opaque_types(text, [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
])

# 2. Hand-write zend_call_stack_position before its caller.
CALL_STACK_POSITION = """// `zend_call_stack_position` failed to translate (Unimplemented builtin
// `__builtin_frame_address`). Private stub, same as round 3's
// `zend_object_handlers.rs` / round 6's `ext_standard_array.rs` / round
// 8's `zend_call_stack.rs`: the address of a stack slot is a faithful
// stand-in (round 1 already defines the `pub` version in zend_hash.rs;
// a second exported one would be a duplicate symbol). The caller is
// `zend_call_stack_overflowed` (the encoder's recursion guard).
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}

"""
marker = "#[inline(always)]\nunsafe extern \"C\" fn zend_call_stack_overflowed("
assert text.count(marker) == 1
assert "zend_call_stack_position" in text  # the caller references it
assert text.count("fn zend_call_stack_position(") == 0
text = text.replace(marker, CALL_STACK_POSITION + marker, 1)
print("hand-wrote private zend_call_stack_position (stack-local fallback)")

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("clean transpile: preamble + opaque types + call-stack position (as expected)")

save(MODULE, text)
