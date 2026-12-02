#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_hrtime.c (round 6, module 6).

1. Standard preamble drop. Nothing else: the TU is a single empty
   function — `zend_startup_hrtime()` is a no-op on Linux (the real
   `zend_hrtime()` lives in Zend/zend_hrtime.h as a static inline
   over `clock_gettime(CLOCK_MONOTONIC)`).

Clean transpile: 0 failed functions, no extern types, no asm/f128/
intrinsics/alloca/VaList sites.

70-line TU; defines only `zend_startup_hrtime()`.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, save

MODULE = "zend_hrtime"

text = load(MODULE)
text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "alloca" not in text
assert "VaList" not in text
assert "zend_startup_hrtime" in text
print("clean transpile, nothing else to fix")

save(MODULE, text)
