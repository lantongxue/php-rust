#!/usr/bin/env python3
"""Fix up c2rust output for transpile-src/parse_date_scan_a.c (round 9, ext/date).

transpile-src/parse_date_scan_a.c is 13515 C lines (parse_date.c split part 1: DFA states yy2..yy521 + trampoline timelib_scan).

Clean transpile: standard preamble drop only (no extern types, no asm,
no VaList, no alloca, no bitfields). c2rust names its output after the
C file, so this fixup loads transpile/ext_date_lib_parse_date_scan_a/src/parse_date_scan_a.rs and writes
src/ext_date_lib_parse_date_scan_a.rs.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "ext_date_lib_parse_date_scan_a"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_date_lib_parse_date_scan_a/src/parse_date_scan_a.rs"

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
