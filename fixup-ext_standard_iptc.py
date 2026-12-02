#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/iptc.c (round 13).

iptcembed()/iptcparse() — IPTC metadata in JPEG files. No MINIT.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_iptc/src/iptc.rs (not ext_standard_iptc.rs); this
fixup loads that path and writes src/ext_standard_iptc.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

398-line TU; defines zif_iptcembed, zif_iptcparse.
"""
import sys
import os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_iptc"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_iptc/src/iptc.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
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
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

save(MODULE, text)
