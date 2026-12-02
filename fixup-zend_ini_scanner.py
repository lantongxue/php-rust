#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_ini_scanner.c (round 18,
module 2 — the re2c-generated ini scanner).

The transpile was clean: 0 failed functions, 0 VaList / inline-asm /
intrinsics / f128 sites. Only the standard preamble drop and the
opaque-type replacements are needed (same list as the language
parser, plus _zend_ini_entry and _zend_ini_parser_param).

Exported: ini_lex, zend_ini_open_file_for_scanning,
zend_ini_prepare_string_for_scanning, shutdown_ini_scanner,
zend_ini_scanner_get_lineno/filename, and the `ini_scanner_globals`
static — the last one is also a zeroed placeholder in
zend_alloc_shim_generated.rs, which gen-shim must drop on re-run
(duplicate symbol otherwise).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_ini_scanner"
EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_encoding",
    "_zend_ini_parser_param",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "VaListImpl" not in text
assert "as_va_list" not in text
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert 'pub unsafe extern "C" fn ini_lex(' in text
assert 'pub unsafe extern "C" fn zend_ini_open_file_for_scanning(' in text
assert 'pub unsafe extern "C" fn zend_ini_prepare_string_for_scanning(' in text
assert 'pub unsafe extern "C" fn shutdown_ini_scanner(' in text
assert "pub static mut ini_scanner_globals:" in text
print("no VaList/asm/intrinsics/f128 sites; ini_lex + scanner entry points present")

save(MODULE, text)
