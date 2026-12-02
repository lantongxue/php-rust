#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/zend_func_info.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_func_info/src/zend_func_info.rs; this fixup
loads that path and writes src/zend_func_info.rs.

1. Standard preamble drop + extern-type replacement (7 types,
   including the stdio-internals `_IO_wide_data` / `_IO_codecvt` /
   `_IO_marker` that c2rust emits for FILE-using headers).
2. `c2rust-bitfields` fix, two SSA structs (`_zend_ssa_var`,
   `_zend_ssa_var_info`): drop the derive + the attributes and
   hand-write the one accessor this TU calls —
   `_zend_ssa_var_info::is_instanceof()` (getter, bit 1) — the
   same treatment as `_php_output_buffer` in fixup-main_output.py
   (round 9). No other SSA accessor is called here.
3. No asm/f128/intrinsics/alloca/VaList sites.

238-line TU (7,761 lines fixed-up: the huge `func_infos` /
`old_func_infos` tables); the function-signature database for
SCCP/DFA: `zend_func_info_startup` / `zend_func_info_shutdown`
(replacing the gen-shim abort stubs), `zend_get_func_info`.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_func_info"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_func_info/src/zend_func_info.rs"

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
assert "fn alloca(" not in text
assert "alloca_allocations" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/closure-quirk/VaList sites (as expected)")

# 2. Bitfield structs: drop the derives + the attributes, hand-write
# the one accessor this TU calls.
assert text.count(".is_instanceof()") == 1, f"is_instanceof() getters: {text.count('.is_instanceof()')}"
assert text.count(".set_is_instanceof(") == 0
for acc in (".no_val(", ".scc_entry(", ".alias(", ".escape_state(", ".has_range(",
            ".recursive(", ".use_as_double(", ".delayed_fetch_this(",
            ".avoid_refcounting(", ".guarded_reference(", ".indirect_reference("):
    assert text.count(acc) == 0, f"unexpected accessor call: {acc}"
print("verified 1 SSA bitfield accessor call site (is_instanceof)")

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
print("hand-wrote _zend_ssa_var_info is_instanceof()")

save(MODULE, text)
