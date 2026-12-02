#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/escape_analysis.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/escape_analysis/src/escape_analysis.rs; this
fixup loads that path and writes src/escape_analysis.rs.

1. Standard preamble drop + extern-type replacement (4 types).
2. `c2rust-bitfields` fix, two SSA structs (`_zend_ssa_var`,
   `_zend_ssa_var_info`): drop the derive + the attributes and
   hand-write the accessors this TU actually calls — the same
   treatment as `_php_output_buffer` in fixup-main_output.py
   (round 9). Called accessors (verified by count below):
   `_zend_ssa_var::alias()` (getter, bits 2..=3),
   `_zend_ssa_var::escape_state()` (getter, bits 4..=5),
   `_zend_ssa_var::set_escape_state()` (setter, bits 4..=5),
   `_zend_ssa_var_info::is_instanceof()` (getter, bit 1).
   The other accessors (no_val, scc_entry, has_range, recursive,
   use_as_double, delayed_fetch_this, avoid_refcounting,
   guarded_reference, indirect_reference) are never called here,
   so they get no impl.
3. alloca: 2 do_alloca sites, same E0308 cast as nop_removal.

566-line TU; the escape-analysis pass used by the DFA pass.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "escape_analysis"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/escape_analysis/src/escape_analysis.rs"

EXTERN_TYPES = [
    "_zend_function_entry",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
]


def strip_bitfield_attrs(text, struct_name, expected):
    """Remove the #[bitfield(...)] attribute lines inside one struct's
    definition only (from its `pub struct <name> {` line to the
    closing `}`), and return the new text."""
    start = text.index(f"pub struct {struct_name} {{")
    end = text.index("\n}\n", start) + 3
    span = text[start:end]
    new_span, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", span)
    assert n == expected, f"{struct_name}: expected {expected} bitfield attributes, removed {n}"
    return text[:start] + new_span + text[end:]


with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "fn alloca(" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca-call/closure-quirk/VaList sites (as expected)")

# 2. Bitfield structs: drop the derives + the attributes, hand-write
# the 4 accessors this TU calls. Storage is a single little-endian
# byte; layout mirrors Zend/Optimizer/zend_ssa.h:
#   _zend_ssa_var:      bit 0 no_val, bit 1 scc_entry,
#                       bits 2..=3 alias, bits 4..=5 escape_state
#   _zend_ssa_var_info: bit 0 has_range, bit 1 is_instanceof, ...
assert text.count(".alias()") == 3, f"alias() getters: {text.count('.alias()')}"
assert text.count(".escape_state()") == 13, f"escape_state() getters: {text.count('.escape_state()')}"
assert text.count(".set_escape_state(") == 7, f"set_escape_state() setters: {text.count('.set_escape_state(')}"
assert text.count(".is_instanceof()") == 1, f"is_instanceof() getters: {text.count('.is_instanceof()')}"
assert text.count(".no_val(") == 0
assert text.count(".scc_entry(") == 0
assert text.count(".set_alias(") == 0
assert text.count(".set_is_instanceof(") == 0
print("verified 24 SSA bitfield accessor call sites (3 alias + 13 escape_state + 7 set_escape_state + 1 is_instanceof)")

for struct_name, expected in (("_zend_ssa_var_info", 9), ("_zend_ssa_var", 5)):
    old_derive = (
        "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\n"
        f"pub struct {struct_name} {{"
    )
    assert text.count(old_derive) == 1, struct_name
    text = text.replace(
        old_derive,
        "#[derive(Copy, Clone)]\n#[repr(C)]\n" f"pub struct {struct_name} {{",
        1,
    )
    text = strip_bitfield_attrs(text, struct_name, expected)
    print(f"dropped {struct_name} bitfield derive + attributes")

impl_var = """
// Hand-written bitfield accessors (round 10): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors Zend/Optimizer/zend_ssa.h; the storage byte holds
// no_val (bit 0), scc_entry (bit 1), alias (bits 2..=3),
// escape_state (bits 4..=5).
impl _zend_ssa_var {
    pub fn alias(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 2) & 0b11) as u32
    }
    pub fn escape_state(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 4) & 0b11) as u32
    }
    pub fn set_escape_state(&mut self, value: u32) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !(0b11 << 4)) | (((value as u8) & 0b11) << 4);
    }
}
"""
marker = "pub type zend_ssa_var = _zend_ssa_var;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var + marker, 1)

impl_var_info = """
// Hand-written bitfield accessor (round 10): is_instanceof is bit 1
// of the storage byte (bit 0 is has_range); see zend_ssa.h.
impl _zend_ssa_var_info {
    pub fn is_instanceof(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 1) & 1 != 0
    }
}
"""
marker = "pub type zend_ssa_var_info = _zend_ssa_var_info;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var_info + marker, 1)
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("hand-wrote _zend_ssa_var alias()/escape_state()/set_escape_state() + _zend_ssa_var_info is_instanceof()")

# 3. alloca: same E0308 as nop_removal / zend_compile — the stack
# branch of each do_alloca if/else returns *mut u8 while the heap
# branches return *mut c_void; cast them.
n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 2, f"expected 2 alloca sites, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 2 alloca branches to *mut c_void")

save(MODULE, text)
