#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_ini_parser.c (round 18,
module 1 — the bison-generated ini parser).

The transpile was clean: 0 failed functions, 0 VaList / inline-asm /
intrinsics / f128 sites. Only the standard preamble drop and the
opaque-type replacements are needed (same list as the language
parser, minus _zend_ini_entry/_zend_ini_parser_param which this TU
defines itself).

Exported: zend_parse_ini_file / zend_parse_ini_string (called by
zif_parse_ini_file/string, browscap, php_init_config — all already
translated; only these two abort stubs stood between them and a
working parser).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_ini_parser"
EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_encoding",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "VaListImpl" not in text
assert "as_va_list" not in text
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert 'pub unsafe extern "C" fn zend_parse_ini_file(' in text
assert 'pub unsafe extern "C" fn zend_parse_ini_string(' in text
print("no VaList/asm/intrinsics/f128 sites; zend_parse_ini_file/string present")

save(MODULE, text)
