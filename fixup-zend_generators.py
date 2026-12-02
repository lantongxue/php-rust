#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_generators.c (round 6, module 2).

1. Standard preamble drop.
2. 7 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_encoding, _zend_ini_parser_param,
   _zend_fiber_stack. Pointer-only uses; real definitions live in
   untranslated TUs (zend_ini.c, zend_var.c, zend_multibyte.c) or in
   zend_fibers.rs (_zend_fiber_stack, real there). Identical opaque
   placeholders already exist in earlier modules.

Clean transpile: 0 failed functions, no asm/f128/intrinsics/alloca/
VaList sites, no E0054 bool casts.

1,263-line TU; defines `zend_ce_generator` and
`zend_register_generator_ce()` (which takes the already-registered
`zend_ce_iterator` from zend_interfaces.rs as the parent interface
for `register_class_Generator`).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_generators"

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
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "alloca" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/VaList sites (as expected)")

save(MODULE, text)
