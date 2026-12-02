#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/optimize_temp_vars_5.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/optimize_temp_vars_5/src/optimize_temp_vars_5.rs;
this fixup loads that path and writes src/optimize_temp_vars_5.rs.

1. Standard preamble drop + extern-type replacement (3 types).
2. No bitfield structs, no asm/f128/intrinsics/alloca/VaList sites,
   no `zend_ce_closure` importer-quirk functions.

178-line TU; the pass-10 (optimize temp vars, part 5) entry point:
`zend_optimize_temp_vars_5` (already pub).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "optimize_temp_vars_5"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/optimize_temp_vars_5/src/optimize_temp_vars_5.rs"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
]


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
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/alloca/closure-quirk/VaList/bitfield sites (as expected)")


# ZEND_BITSET_ELM_SIZE: c2rust emits `size_of::<zend_ulong>()`
# (usize) for a c_ulong const — same E0308 as ext_standard_array.rs
# (round 8); cast it. (Round 10 batch-1 build fix.)
old = "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>();"
assert text.count(old) == 1, f"ZEND_BITSET_ELM_SIZE const count: {text.count(old)}"
text = text.replace(
    old,
    "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;",
    1,
)
print("cast ZEND_BITSET_ELM_SIZE to c_ulong")

save(MODULE, text)
