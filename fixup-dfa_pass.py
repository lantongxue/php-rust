#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/dfa_pass.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/dfa_pass/src/dfa_pass.rs; this fixup loads
that path and writes src/dfa_pass.rs.

1. Standard preamble drop + extern-type replacement (3 types).
2. `c2rust-bitfields` fix, two SSA structs (`_zend_ssa_var`,
   `_zend_ssa_var_info`): drop the derive + the attributes and
   hand-write the accessors this TU calls — the same treatment as
   `_php_output_buffer` in fixup-main_output.py (round 9):
   `_zend_ssa_var::alias()` (getter, bits 2..=3),
   `_zend_ssa_var_info::use_as_double()` (getter, bit 3).
   No other SSA accessor is called here.
3. alloca: 1 do_alloca site, same E0308 cast as nop_removal.
4. No asm/f128/intrinsics/alloca-call/VaList/closure-quirk sites.

1,681-line TU (9,008 lines fixed-up); the DFA pass:
`zend_dfa_analyze_op_array`, `zend_dfa_optimize_op_array`,
`zend_dfa_optimize_calls`, `zend_optimize_dfa` (already pub).
NOTE: `ssa_integrity.c` is textually `#include`d into this TU
under `#if ZEND_DEBUG_DFA` (off in the release build), so its
`ssa_verify_integrity` is correctly absent here, matching the
C release binary.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "dfa_pass"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/dfa_pass/src/dfa_pass.rs"

EXTERN_TYPES = [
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
# the 2 accessors this TU calls.
assert text.count(".alias()") == 1, f"alias() getters: {text.count('.alias()')}"
assert text.count(".use_as_double()") == 1, f"use_as_double() getters: {text.count('.use_as_double()')}"
for acc in (".no_val(", ".scc_entry(", ".escape_state(", ".has_range(",
            ".is_instanceof(", ".recursive(", ".delayed_fetch_this(",
            ".avoid_refcounting(", ".guarded_reference(", ".indirect_reference(",
            ".set_alias(", ".set_use_as_double("):
    assert text.count(acc) == 0, f"unexpected accessor call: {acc}"
print("verified 2 SSA bitfield accessor call sites (1 alias + 1 use_as_double)")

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
// Hand-written bitfield accessor (round 10): alias is bits 2..=3
// of the storage byte; see zend_ssa.h.
impl _zend_ssa_var {
    pub fn alias(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 2) & 0b11) as u32
    }
}
"""
marker = "pub type zend_ssa_var = _zend_ssa_var;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var + marker, 1)

impl_var_info = """
// Hand-written bitfield accessor (round 10): use_as_double is bit 3
// of the storage byte; see zend_ssa.h.
impl _zend_ssa_var_info {
    pub fn use_as_double(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 3) & 1 != 0
    }
}
"""
marker = "pub type zend_ssa_var_info = _zend_ssa_var_info;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var_info + marker, 1)
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("hand-wrote _zend_ssa_var alias() + _zend_ssa_var_info use_as_double()")

# 3. alloca: same E0308 as nop_removal / zend_compile — the stack
# branch of the do_alloca if/else returns *mut u8 while the heap
# branches return *mut c_void; cast it.
n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 1, f"expected 1 alloca site, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
    1,
)
print("cast 1 alloca branch to *mut c_void")

save(MODULE, text)
