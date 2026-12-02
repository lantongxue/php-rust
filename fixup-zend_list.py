#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_list.c (round 5, module 3).

1. Standard preamble drop + extern-type replacement (6 types).
2. No VaList / asm / intrinsics / f128 sites in this TU (verified:
   0 matches).

This TU kills the last two hand-written shims (`zend_list_free` /
`zend_ast_ref_destroy` were print+abort stubs) and unblocks
`init_compiler()` (`zend_init_rsrc_list`).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_list"
EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "VaListImpl" not in text and "as_va_list" not in text
print("no VaList/asm/intrinsics/f128 sites (as expected)")

save(MODULE, text)
