#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/block_pass.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/block_pass/src/block_pass.rs; this fixup loads
that path and writes src/block_pass.rs.

1. Standard preamble drop + extern-type replacement (11 types,
   including the stdio-internals `_IO_wide_data` / `_IO_codecvt` /
   `_IO_marker` that c2rust emits for FILE-using headers).
2. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) replaced wholesale with the
   checked-arithmetic version from fixup-zend_alloc.py (identical
   semantics: res = nmemb * size + offset, overflow iff the product
   or the sum wraps); the `use ::c2rust_asm_casts::AsmCastTrait;`
   and `use ::core::arch::asm;` imports dropped with it.
3. alloca: 1 do_alloca site, same E0308 cast as nop_removal.
4. ZEND_BITSET_ELM_SIZE: same c_ulong cast as ext_standard_array.rs.
5. No bitfield structs, no f128/intrinsics/alloca-call/VaList/
   closure-quirk sites.

1,859-line TU (6,173 lines fixed-up); the CFG pass:
`zend_optimize_cfg`, `zend_optimizer_get_persistent_constant`
(already pub).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "block_pass"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/block_pass/src/block_pass.rs"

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
    // (Same replacement as round 3's fixup-zend_alloc.py.)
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
assert "zend_ce_closure" not in text
assert "VaList" not in text
assert "fn alloca(" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no f128/intrinsics/alloca-call/closure-quirk/VaList/bitfield sites (as expected)")

# 2. Drop the asm imports, then replace zend_safe_address wholesale.
old = "use ::c2rust_asm_casts::AsmCastTrait;\n"
assert text.count(old) == 1, f"asm-casts import count: {text.count(old)}"
text = text.replace(old, "")
old = "use ::core::arch::asm;\n"
assert text.count(old) == 1, f"asm import count: {text.count(old)}"
text = text.replace(old, "")
print("dropped c2rust_asm_casts / core::arch::asm imports")

assert text.count("asm!") == 3, f"expected 3 asm blocks, found {text.count('asm!')}"
m = re.search(
    r"#\[inline\(always\)\]\nunsafe extern \"C\" fn zend_safe_address\(\n.*?^}\n",
    text,
    re.MULTILINE | re.DOTALL,
)
assert m, "zend_safe_address not found"
text = text[: m.start()] + SAFE_ADDRESS_REPLACEMENT + text[m.end():]
assert "asm!" not in text and "c2rust_asm_casts" not in text
print("replaced zend_safe_address (3 asm blocks) with checked arithmetic")

# 3. alloca: same E0308 as nop_removal / zend_compile.
n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 1, f"expected 1 alloca site, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
    1,
)
print("cast 1 alloca branch to *mut c_void")

# 4. ZEND_BITSET_ELM_SIZE: same c_ulong cast as ext_standard_array.rs.
old = "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>();"
assert text.count(old) == 1, f"ZEND_BITSET_ELM_SIZE const count: {text.count(old)}"
text = text.replace(
    old,
    "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;",
    1,
)
print("cast ZEND_BITSET_ELM_SIZE to c_ulong")

save(MODULE, text)
