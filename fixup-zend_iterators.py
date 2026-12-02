#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_iterators.c (round 6, module 3).

1. Standard preamble drop.
2. 3 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data.
   Pointer-only uses; real definitions live in untranslated
   zend_var.c.

Clean transpile: 0 failed functions, no asm/f128/intrinsics/alloca/
VaList sites, no E0054 bool casts.

106-line TU; defines `zend_register_iterator_wrapper()` (the
`__iterator_wrapper` class entry used by `zend_iterator_init` /
`zend_iterator_dtor` / `zend_iterator_unwrap`). Note
`zend_ce_iterator` itself is NOT defined here — it lives in
Zend/zend_interfaces.c (registered by `zend_register_interfaces()`).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_iterators"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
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
