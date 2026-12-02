#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/flock_compat.c (round 13).

php_flock() — the flock() helper used by file.c (flock() aborted on the gen-shim stub until now). No MINIT, no extern types.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_flock_compat/src/flock_compat.rs (not ext_standard_flock_compat.rs); this
fixup loads that path and writes src/ext_standard_flock_compat.rs.

1. Standard preamble drop.
2. 0 extern types -> opaque structs (fixup_common.opaque_types):
   .

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

150-line TU; defines php_flock.
"""
import sys
import os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_flock_compat"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_flock_compat/src/flock_compat.rs"

EXTERN_TYPES = []

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

save(MODULE, text)
