#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_float.c (round 5, module 5).

1. Standard preamble drop + extern-type replacement (8 types,
   including `_zend_vm_stack`, new in this TU).
2. No VaList / asm / intrinsics / f128 sites in this TU (verified:
   0 matches).

56-line TU (zend_init_fpu / zend_shutdown_fpu /
zend_ensure_fpu_mode); it unblocks `init_executor()`, which calls
`zend_init_fpu()` first thing — until it landed, any request startup
aborted in a gen-shim stub.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_float"
EXTERN_TYPES = [
    "_zend_function_entry",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "_zend_vm_stack",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "VaListImpl" not in text and "as_va_list" not in text
print("no VaList/asm/intrinsics/f128 sites (as expected)")

save(MODULE, text)
