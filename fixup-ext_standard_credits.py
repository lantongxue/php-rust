#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/credits.c (round 12).

Dependency of info.c: phpinfo() calls php_print_credits() for
the INFO_CREDITS section. 128 C lines, one function.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_credits/src/credits.rs (not
ext_standard_credits.rs); this fixup loads that path and writes
src/ext_standard_credits.rs.

1. Standard preamble drop.
2. 2 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data.
Nothing else: 0 failed functions, 0 asm/f128/intrinsics/VaList/
alloca sites, no bitfields.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_credits"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_credits/src/credits.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, ["_zend_unserialize_data", "_zend_serialize_data"])

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("preamble + 2 opaque types (as expected for a 128-line credits TU)")

save(MODULE, text)
