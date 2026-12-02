#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_observer.c (round 5, module 15).

1. Standard preamble drop.
2. 7 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_encoding, _zend_ini_parser_param,
   _zend_fiber_stack. Pointer-only uses; real definitions live in
   untranslated TUs (zend_ini.c, zend_var.c, zend_multibyte.c) or in
   zend_fibers.rs (_zend_fiber_stack, real there). Identical opaque
   placeholders already exist in earlier modules.
3. No VaList / asm / intrinsics / f128 / alloca sites (verified: 0).

436-line TU; it unblocks `zend_execute` (the VM calls
`zend_observer_fcall_begin` / `zend_observer_fcall_end_prechecked`
around function calls, including the top-level script frame).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_observer"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_ini_parser_param",
    "_zend_fiber_stack",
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
