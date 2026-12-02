#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/css.c (round 12).

Dependency of info.c: phpinfo() calls php_info_print_css() for
the <style> block. 56 C lines, one function, only PUTS calls.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_css/src/css.rs (not
ext_standard_css.rs); this fixup loads that path and writes
src/ext_standard_css.rs.

1. Standard preamble drop. Nothing else: 0 failed functions,
0 asm/f128/intrinsics/VaList/alloca sites, no extern types,
no bitfields.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "ext_standard_css"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_css/src/css.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "pub type _" not in text
print("preamble-only fixup (as expected for a 56-line PUTS TU)")

save(MODULE, text)
