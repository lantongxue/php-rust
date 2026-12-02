#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/strnatcmp.c (round 13).

strnatcmp_ex() — the natural-order comparison engine. No zif_
functions live here: zif_strnatcmp/zif_strnatcasecmp are in
ext/standard/string.c (round 7) and call strnatcmp_ex, which
until now was a gen-shim abort stub. No MINIT, no extern types.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_strnatcmp/src/strnatcmp.rs (not
ext_standard_strnatcmp.rs); this fixup loads that path and writes
src/ext_standard_strnatcmp.rs.

1. Standard preamble drop only.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca/bitfield sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

172-line TU; defines strnatcmp_ex.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "ext_standard_strnatcmp"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_strnatcmp/src/strnatcmp.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk/bitfield sites (as expected)")

save(MODULE, text)
