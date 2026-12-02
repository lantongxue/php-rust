#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/zend_dump.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_dump/src/zend_dump.rs; this fixup loads
that path and writes src/zend_dump.rs.

1. Standard preamble drop + extern-type replacement (7 types:
   the usual 4 plus the `_IO_*` libc FILE internals, same as
   fixup-ext_standard_basic_functions.py).
2. `c2rust-bitfields` fix, two SSA structs: drop the derive +
   the attributes and hand-write the 5 accessors this TU calls
   (parent decision, round 10 — same precedent as
   `_php_output_buffer` in fixup-main_output.py):
   `_zend_ssa_var::no_val()` 1x, `.scc_entry()` 1x,
   `.escape_state()` 1x; `_zend_ssa_var_info::has_range()` 1x,
   `.is_instanceof()` 2x. All call sites are getters; no setters.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure` importer-quirk
functions.

1,288-line TU; the dump entry points: `zend_dump_op_array`,
`zend_dump_op`, `zend_dump_ssa_var`, `zend_dump_ssa_variables`,
`zend_dump_dominators`, `zend_dump_ht`, `zend_dump_const`,
`zend_dump_var`, `zend_dump_op_line`, `zend_dump_op_array_name`
(all already pub).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_dump"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_dump/src/zend_dump.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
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
assert "alloca" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/closure-quirk/VaList sites (as expected)")

# 2. Bitfield structs: drop the derives + the attributes, hand-write
# the 5 accessors this TU calls — the same treatment as
# `_php_output_buffer` in fixup-main_output.py (round 9).
assert text.count(".no_val()") == 1, f"no_val() getters: {text.count('.no_val()')}"
assert text.count(".scc_entry()") == 1, f"scc_entry() getters: {text.count('.scc_entry()')}"
assert text.count(".escape_state()") == 1, f"escape_state() getters: {text.count('.escape_state()')}"
assert text.count(".has_range()") == 1, f"has_range() getters: {text.count('.has_range()')}"
assert text.count(".is_instanceof()") == 2, f"is_instanceof() getters: {text.count('.is_instanceof()')}"
for acc in (".alias(", ".set_no_val(", ".set_scc_entry(", ".set_alias(",
            ".set_escape_state(", ".set_has_range(", ".set_is_instanceof(",
            ".recursive(", ".use_as_double(", ".delayed_fetch_this(",
            ".avoid_refcounting(", ".guarded_reference(", ".indirect_reference("):
    assert text.count(acc) == 0, f"unexpected accessor call: {acc}"
print("verified 6 SSA bitfield accessor call sites (1 no_val + 1 scc_entry + 1 escape_state + 1 has_range + 2 is_instanceof)")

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
// Hand-written bitfield accessors (round 10): no_val is bit 0,
// scc_entry is bit 1, escape_state is bits 4..=5 of the storage
// byte; see zend_ssa.h.
impl _zend_ssa_var {
    pub fn no_val(&self) -> bool {
        self.no_val_scc_entry_alias_escape_state[0] & 1 != 0
    }
    pub fn scc_entry(&self) -> bool {
        (self.no_val_scc_entry_alias_escape_state[0] >> 1) & 1 != 0
    }
    pub fn escape_state(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 4) & 0b11) as u32
    }
}
"""
marker = "pub type zend_ssa_var = _zend_ssa_var;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var + marker, 1)

impl_var_info = """
// Hand-written bitfield accessors (round 10): has_range is bit 0,
// is_instanceof is bit 1 of the storage byte; see zend_ssa.h.
impl _zend_ssa_var_info {
    pub fn has_range(&self) -> bool {
        self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] & 1 != 0
    }
    pub fn is_instanceof(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 1) & 1 != 0
    }
}
"""
marker = "pub type zend_ssa_var_info = _zend_ssa_var_info;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var_info + marker, 1)
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("hand-wrote _zend_ssa_var no_val()/scc_entry()/escape_state() + _zend_ssa_var_info has_range()/is_instanceof()")

save(MODULE, text)
