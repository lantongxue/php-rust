#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/pass1.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/pass1/src/pass1.rs; this fixup loads that path
and writes src/pass1.rs.

1. Standard preamble drop + extern-type replacement (6 types).
2. No bitfield structs, no asm/f128/intrinsics/alloca/VaList sites,
   no `zend_ce_closure` importer-quirk functions.

362-line TU; the pass-1 entry point: `zend_optimizer_pass1`
(already pub).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "pass1"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/pass1/src/pass1.rs"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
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

save(MODULE, text)
