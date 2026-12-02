#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/incomplete_class.c (round 13).

__PHP_Incomplete_Class support: php_register_incomplete_class_handlers / php_lookup_class_name / php_store_class_name. No MINIT of its own — the handlers are registered by zm_startup_basic, which the harness does not run, so the harness calls php_register_incomplete_class_handlers() directly (and registers the class via basic_functions.rs's register_class___PHP_Incomplete_Class, made pub in fixup-ext_standard_basic_functions.py step 7, storing the result in the gen-shim php_ce_incomplete_class static).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_incomplete_class/src/incomplete_class.rs (not ext_standard_incomplete_class.rs); this
fixup loads that path and writes src/ext_standard_incomplete_class.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

148-line TU; defines php_register_incomplete_class_handlers, php_lookup_class_name, php_store_class_name.
"""
import sys
import os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_incomplete_class"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_incomplete_class/src/incomplete_class.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
]

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

save(MODULE, text)
