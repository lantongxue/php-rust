#!/usr/bin/env python3
"""Fix up c2rust output for ext/json/json_parser.tab.c (round 8 stretch, module 24).

NOTE: c2rust names its output after the C file (with `.tab` -> `_tab`),
so the transpile lives at
transpile/ext_json_parser/src/json_parser_tab.rs; this fixup
loads that path and writes src/ext_json_parser.rs.

1. Standard preamble drop + extern-type replacement (5 types).

1726-line TU (bison-generated); defines the JSON parser
(`php_json_parser_init(_ex)`, `php_json_parse`, the parser methods
table) — the engine behind `json_decode()`. Landed via the round-8
stretch (see fixup-ext_json.py).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_json_parser"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_json_parser/src/json_parser_tab.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 1. Opaque extern types.
text = opaque_types(text, [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
])

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("clean transpile: preamble + opaque types (as expected)")

save(MODULE, text)
