#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_highlight.c (round 8, module 8).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_highlight/src/zend_highlight.rs; this
fixup loads that path and writes src/zend_highlight.rs.

1. Standard preamble drop.
2. 8 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_function_entry, _zend_ini_entry, _zend_unserialize_data,
   _zend_serialize_data, _zend_encoding.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no bitfields, no
`zend_call_stack_position`.

223-line TU; defines `zend_highlight` (the `highlight_string` /
`highlight_file` engine) and `zend_strip` (the `php_strip_whitespace`
engine), plus the `zend_html_putc` / `zend_html_puts` helpers.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_highlight"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_highlight/src/zend_highlight.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_function_entry",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_encoding",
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
assert "alloca" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("clean transpile: preamble + opaque types only (as expected)")

save(MODULE, text)
