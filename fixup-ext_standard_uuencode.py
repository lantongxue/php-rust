#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/uuencode.c (round 13).

convert_uuencode()/convert_uudecode() (+ the shared php_uuencode / php_uudecode helpers). No MINIT.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_uuencode/src/uuencode.rs (not ext_standard_uuencode.rs); this
fixup loads that path and writes src/ext_standard_uuencode.rs.

1. Standard preamble drop.
2. 2 extern types -> opaque structs (fixup_common.opaque_types):
   "_zend_unserialize_data",
    "_zend_serialize_data",.
   (No _IO_* / _zend_strtod_bigint / _zend_fiber here.)

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca/bitfield sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

233-line TU; defines php_uuencode, php_uudecode, zif_convert_uuencode, zif_convert_uudecode.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_uuencode"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_uuencode/src/uuencode.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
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
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk/bitfield sites (as expected)")

save(MODULE, text)
