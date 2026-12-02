#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_ini.c (round 6, module 8).

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data (zend_var.c),
   _zend_strtod_bigint (zend_strtod.c), _zend_fiber,
   _zend_fiber_context (real definitions in zend_fibers.rs).
   Pointer-only uses.

Clean transpile: 0 failed functions, no asm/f128/intrinsics/alloca/
VaList sites, no E0054 bool casts.

1,040-line TU; defines the INI system (`zend_ini_startup`,
`zend_register_ini_entries`, `zend_alter_ini_entry`,
`zend_ini_string`/`zend_ini_long`/`zend_ini_bool`, the ini-scanner
callbacks) — the last piece `zend_startup` calls that was missing.
With this module, every TU `zend_startup` (Zend/zend.c) calls is
translated except Zend/zend_default_classes.c (its registrars all
landed individually) and the `zend_register_internal_functions`
scaffolding in zend_API.c (already translated).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_ini"

EXTERN_TYPES = [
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
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "alloca" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/VaList sites (as expected)")

save(MODULE, text)
