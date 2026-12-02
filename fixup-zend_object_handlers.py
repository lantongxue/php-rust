#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_object_handlers.c (round 3, module 6).

1. Standard preamble drop + extern-type replacement.
2. `zend_call_stack_position` failed to translate (Unimplemented builtin
   `__builtin_frame_address`, same as round 1's zend_hash.c). Hand-written
   PRIVATE stub (no #[no_mangle], no pub): round 1 already defines the
   #[no_mangle] pub version in zend_hash.rs, so a second exported one
   would be a duplicate symbol. It is only used inside this module by
   `zend_call_stack_overflowed`; returning the address of a stack slot
   is a faithful stand-in (same rationale as the round-1 stub).
   The stub is inserted right after the `zend_call_stack_overflowed`
   definition so it sits next to its only caller.

NOT deleted here (handled at integration time):
- `zend_std_get_properties`, `zend_std_cast_object_tostring`,
  `zend_std_build_object_properties_array`, `zend_get_properties_for`
  are now real definitions here; the shim's abort-stubs must be deleted
  when this module is wired in.
- `zend_execute_ex` resolves to zend_execute_API.c (round 3);
  `zend_empty_string` / `zend_known_strings` resolve to zend_string.c
  (round 1 — verify the translated module defines them; if not, the
  shim gains definitions).
- `zend_observer_fcall_op_array_extension` (zend_observer.c) is an
  extern static here — the shim gains `pub static mut ...: c_int = -1`
  (its C initial value).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_object_handlers"
EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber_stack",
    "_zend_encoding",
    "_zend_ini_parser_param",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "VaListImpl" not in text and "as_va_list" not in text
assert "core::intrinsics" not in text and "f128" not in text

# 2. Private zend_call_stack_position stub (see header). The module's own
# zend_call_stack_overflowed calls it; the exported one lives in zend_hash.rs.
assert "zend_call_stack_position" in text
assert text.count("fn zend_call_stack_position(") == 0
# It is referenced by zend_call_stack_overflowed; find that fn and append
# the stub right after its closing brace.
anchor = "unsafe extern \"C\" fn zend_call_stack_overflowed"
assert anchor in text
start = text.index(anchor)
# find the end of that function: the next "\n}\n" after start
end = text.index("\n}\n", start) + len("\n}\n")
stub = """
// ---------------------------------------------------------------------------
// Fixup (hand-written stub): zend_call_stack_position() lives in
// Zend/zend_call_stack.c and uses __builtin_frame_address, which c2rust
// cannot translate (same failure as round 1's zend_hash.c). PRIVATE here:
// round 1 already defines the #[no_mangle] pub version in zend_hash.rs,
// and a second exported one would be a duplicate symbol. It is only used
// inside this module by zend_call_stack_overflowed; returning the address
// of a stack slot is a faithful stand-in.
// ---------------------------------------------------------------------------
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}
"""
text = text[:end] + stub + text[end:]
print("added private zend_call_stack_position stub")

# alloca lowering: the `else` branch of the lc_method_name if/else
# yields *mut u8 (Vec<u8> backing) while the `if` branch yields
# *mut c_void (alloca); cast the else branch so both arms agree.
old = "            alloca_allocations.last_mut().unwrap().as_mut_ptr()\n"
assert text.count(old) == 1
text = text.replace(
    old,
    "            alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void\n",
)
print("fixed alloca if/else pointer-type mismatch (lc_method_name)")

save(MODULE, text)
