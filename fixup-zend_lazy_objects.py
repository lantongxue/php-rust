#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_lazy_objects.c (round 5, module 9).

1. Standard preamble drop.
2. 8 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_fiber, _zend_fiber_context, _zend_encoding,
   _zend_ini_parser_param. All are pointer-only uses here; the real
   definitions live in untranslated TUs (zend_ini.c, zend_var.c,
   zend_multibyte.c) or in zend_fibers.rs (_zend_fiber /
   _zend_fiber_context, real there). Identical opaque placeholders
   already exist in earlier modules.
3. No VaList / asm / intrinsics / f128 / alloca sites (verified: 0).

860-line TU; it unblocks `init_executor()`
(`zend_lazy_objects_init(&EG(lazy_objects_store))`).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_lazy_objects"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "_zend_encoding",
    "_zend_ini_parser_param",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "VaListImpl" not in text and "as_va_list" not in text
assert "alloca_allocations" not in text
print("no VaList/asm/intrinsics/f128/alloca sites (as expected)")

save(MODULE, text)
