#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_sort.c (round 8, module 4).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_sort/src/zend_sort.rs (not zend_sort.rs
under a different name — the module name and the C file name
coincide here); this fixup loads that path and writes
src/zend_sort.rs.

1. Standard preamble drop. Nothing else: 0 failed functions, 0
extern types, 0 asm/f128/intrinsics/VaList/alloca sites, no
`zend_ce_closure` importer-quirk functions, no bitfields, no
`zend_call_stack_position`.

307-line TU; defines `zend_sort` (the quicksort used by
`zend_hash_sort` / `zend_array_sort_ex`) and `zend_insert_sort`.
Landing it makes `sort()` / `rsort()` / `asort()` and friends
callable from PHP scripts end-to-end: until now `sort()` aborted
on the gen-shim `zend_sort` stub (found by the round-8 e2e
`end_to_end_opendir_readdir` test, which sorts readdir output).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "zend_sort"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_sort/src/zend_sort.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("clean transpile: preamble drop only (as expected)")

save(MODULE, text)
