#!/usr/bin/env python3
"""Fix up c2rust output for ext/date/lib/parse_iso_intervals.c (round 9, ext/date).

ext/date/lib/parse_iso_intervals.c is 1095 C lines (ISO 8601 interval parsing).

Clean transpile: standard preamble drop only (no extern types, no asm,
no VaList, no alloca, no bitfields). c2rust names its output after the
C file, so this fixup loads transpile/ext_date_lib_parse_iso_intervals/src/parse_iso_intervals.rs and writes
src/ext_date_lib_parse_iso_intervals.rs.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "ext_date_lib_parse_iso_intervals"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_date_lib_parse_iso_intervals/src/parse_iso_intervals.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text

print("clean transpile: preamble only (as expected)")

save(MODULE, text)
