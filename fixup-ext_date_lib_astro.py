#!/usr/bin/env python3
"""Fix up c2rust output for ext/date/lib/astro.c (round 9, ext/date).

astro.c is 313 C lines (sunrise/sunset calculations).

1. Standard preamble drop + extern-type replacement (2 types:
   `_ttinfo`, `_tlinfo` — timelib's own tz structs, declared extern
   here; astro.c only uses them via the `ttinfo`/`tlinfo` type aliases,
   never by value, so opaque structs are safe).

c2rust names its output after the C file, so this fixup loads
transpile/ext_date_lib_astro/src/astro.rs and writes
src/ext_date_lib_astro.rs.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_date_lib_astro"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_date_lib_astro/src/astro.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 1. Opaque extern types.
text = opaque_types(text, [
    "_ttinfo",
    "_tlinfo",
])

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text

print("clean transpile: preamble + opaque types (as expected)")

save(MODULE, text)
