#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_fibers.c (round 5, module 10).

1. Standard preamble drop.
2. 3 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint.
   Pointer-only uses; real definitions live in untranslated zend_var.c.
   Note: `_zend_fiber` / `_zend_fiber_context` are REAL structs in this
   TU (defined in Zend/zend_fibers.h) and are left untouched.
3. No VaList / asm / intrinsics / f128 / alloca sites (verified: 0).

1,189-line TU; it unblocks `init_executor()` (`zend_fiber_init()`).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_fibers"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "VaListImpl" not in text and "as_va_list" not in text
assert "alloca_allocations" not in text
assert "pub struct _zend_fiber {" in text
assert "pub struct _zend_fiber_context {" in text
print("no VaList/asm/intrinsics/f128/alloca sites (as expected)")
print("_zend_fiber / _zend_fiber_context are real structs (kept)")

save(MODULE, text)
