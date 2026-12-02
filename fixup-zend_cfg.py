#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/zend_cfg.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_cfg/src/zend_cfg.rs; this fixup loads that
path and writes src/zend_cfg.rs.

1. Standard preamble drop + extern-type replacement (8 types).
2. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) replaced wholesale with the
   checked-arithmetic version from round 3's fixup-zend_API.py
   (identical semantics; same replacement as round 8's
   fixup-ext_standard_math.py), and the `c2rust_asm_casts` /
   `core::arch::asm` imports dropped with it.
3. alloca: the C do_alloca()/ALLOCA_FLAG() sites are emulated by
   c2rust with the standard `alloca_allocations: Vec<Vec<u8>>`
   pattern (same as in zend_compile.rs etc.). 4 sites
   (`zend_build_cfg`, `zend_cfg_compute_dominators_tree`,
   `zend_cfg_identify_loops` x2): same E0308 as rounds 1/3/4 and
   fixup-nop_removal.py — the stack branch of the do_alloca if/else
   returns *mut u8 while the heap branches return *mut c_void, and
   the trailing `}) as *mut c_int` cast does not unify them; cast
   each stack branch to `as *mut ::core::ffi::c_void`.

Clean transpile otherwise: 0 failed functions, 0 bitfield/f128/
intrinsics/VaList sites, no `zend_ce_closure` importer-quirk
functions.

906-line TU; the CFG entry points: `zend_build_cfg`,
`zend_cfg_build_predecessors`, `zend_cfg_compute_dominators_tree`,
`zend_cfg_identify_loops`, `zend_cfg_remark_reachable_blocks`
(all already pub).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_cfg"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_cfg/src/zend_cfg.rs"

EXTERN_TYPES = [
    "_zend_function_entry",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "_zend_vm_stack",
]

SAFE_ADDRESS_REPLACEMENT = """#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h: res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    // (Same replacement as round 3's fixup-zend_API.py.)
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}
"""

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "fn alloca(" not in text
assert "alloca_allocations" in text  # do_alloca sites, emulated via Vec
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no f128/intrinsics/VaList/alloca-call/closure-quirk/bitfield sites (as expected)")

# 2a. Drop the c2rust asm-casts + asm imports.
old = "use ::c2rust_asm_casts::AsmCastTrait;\n"
assert text.count(old) == 1, f"asm-casts import count: {text.count(old)}"
text = text.replace(old, "")
old = "use ::core::arch::asm;\n"
assert text.count(old) == 1, f"asm import count: {text.count(old)}"
text = text.replace(old, "")
print("dropped c2rust_asm_casts + core::arch::asm imports")

# 2b. Replace zend_safe_address (inline asm) with checked arithmetic.
assert text.count("asm!") == 3, f"expected 3 asm blocks, found {text.count('asm!')}"
m = re.search(
    r"#\[inline\(always\)\]\nunsafe extern \"C\" fn zend_safe_address\(\n.*?^}\n",
    text,
    re.MULTILINE | re.DOTALL,
)
assert m, "zend_safe_address not found"
text = text[: m.start()] + SAFE_ADDRESS_REPLACEMENT + text[m.end():]
assert "asm!" not in text and "c2rust_asm_casts" not in text
print("replaced zend_safe_address asm with checked arithmetic")

# 3. alloca: same E0308 as fixup-nop_removal.py — cast each stack
# branch to *mut c_void (the trailing `as *mut c_int` does not
# unify the branches).
n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 4, f"expected 4 alloca sites, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 4 alloca branches to *mut c_void")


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
