#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_stack.c (round 5, module 6).

1. Standard preamble drop; no extern types in this TU.
2. No VaList / asm / intrinsics / f128 sites in this TU (verified:
   0 matches).

160-line TU; it unblocks `init_compiler()`
(`zend_init_compiler_data_structures` calls `zend_stack_init`).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, save

MODULE = "zend_stack"

text = load(MODULE)
text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "VaListImpl" not in text and "as_va_list" not in text
assert "pub type " not in text or "pub type _" not in text
print("no extern types / VaList / asm / intrinsics / f128 (as expected)")

save(MODULE, text)
