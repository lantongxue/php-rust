#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_language_scanner.c (round 5, module 1).

1. Standard preamble drop + extern-type replacement (11 types).
2. No VaList / inline-asm / intrinsics / f128 sites in this TU
   (verified: 0 matches) — nothing to rewrite there.
3. No failed functions in the transpile log: `lex_scan`,
   `compile_string`, `compile_file`, `zend_compile_string_to_ast`,
   `startup_scanner` / `shutdown_scanner` all translated. This TU is
   the last piece before `zend_compile_string` can run end-to-end:
   `zendlex` (in zend_compile.rs) calls `lex_scan` here, which was a
   gen-shim abort stub until this module landed.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_language_scanner"
EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_ini_parser_param",
    "_zend_fiber",
    "_zend_fiber_context",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "VaListImpl" not in text
assert "as_va_list" not in text
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
print("no VaList/asm/intrinsics/f128 sites (as expected)")

save(MODULE, text)
