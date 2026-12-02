#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/zend_dfg.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_dfg/src/zend_dfg.rs; this fixup loads that
path and writes src/zend_dfg.rs.

1. Standard preamble drop + extern-type replacement (4 types).
2. No bitfield structs, no asm/f128/intrinsics/VaList sites,
   no `zend_ce_closure` importer-quirk functions.
3. alloca: the one do_alloca/ALLOCA_FLAG site is emulated by
   c2rust with the standard `alloca_allocations: Vec<Vec<u8>>`
   pattern (same as in zend_compile.rs etc.); the stack branch
   of the if/else returns *mut u8 while the heap branches return
   *mut c_void, so it gets the E0308 cast to *mut c_void.

332-line TU; the data-flow-graph builders: `zend_build_dfg`
and `zend_dfg_add_use_def_op` (already pub).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_dfg"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_dfg/src/zend_dfg.rs"

EXTERN_TYPES = [
    "_zend_function_entry",
    "_zend_ini_entry",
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
assert "zend_ce_closure" not in text
# No raw alloca() call: the C do_alloca()/ALLOCA_FLAG() site is emulated
# by c2rust with the standard `alloca_allocations: Vec<Vec<u8>>` pattern
# (same as in zend_compile.rs etc.).
assert "fn alloca(" not in text
assert "alloca_allocations" in text  # do_alloca site, emulated via Vec
assert "VaList" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/alloca-call/closure-quirk/VaList/bitfield sites (as expected)")

# 2. alloca: same E0308 as rounds 1/3/4 (zend_compile) — the stack
# branch of the do_alloca if/else returns *mut u8 while the heap
# branches return *mut c_void; cast it.
n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 1, f"expected 1 alloca site, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
    1,
)
print("cast 1 alloca branch to *mut c_void")


# ZEND_BITSET_ELM_SIZE: c2rust emits `size_of::<zend_ulong>()`
# (usize) for a c_ulong const — same E0308 as ext_standard_array.rs
# (round 8); cast it. (Round 10 batch-1 build fix.)
old = "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>();"
assert text.count(old) == 1, f"ZEND_BITSET_ELM_SIZE const count: {text.count(old)}"
text = text.replace(
    old,
    "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;",
    1,
)
print("cast ZEND_BITSET_ELM_SIZE to c_ulong")

save(MODULE, text)
