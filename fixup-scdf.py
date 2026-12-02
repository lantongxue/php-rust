#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/scdf.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/scdf/src/scdf.rs; this fixup loads that path
and writes src/scdf.rs.

1. Standard preamble drop + extern-type replacement (4 types).
2. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) replaced wholesale with the
   checked-arithmetic version from round 3's fixup-zend_API.py
   (identical semantics; same replacement as round 10's
   fixup-compact_literals.py), and the `c2rust_asm_casts` /
   `core::arch::asm` imports dropped with it.
3. `c2rust-bitfields` fix, two SSA structs (`_zend_ssa_var_info`,
   `_zend_ssa_var`, Zend/Optimizer/zend_ssa.h): drop the derive +
   the attributes. This TU calls NONE of their accessors (the
   structs are only passed around as pointers), so no hand-written
   accessors are needed — the same treatment as `_php_stream` in
   fixup-main_output.py and as in fixup-zend_optimizer.py.

Clean transpile otherwise: 0 failed functions, 0 f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure` importer-quirk
functions.

275-line TU; the SCDF entry points: `scdf_init`, `scdf_solve`,
`scdf_remove_unreachable_blocks` (already pub).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "scdf"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/scdf/src/scdf.rs"

EXTERN_TYPES = [
    "_zend_function_entry",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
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


def strip_bitfield_attrs(text, struct_name, expected):
    """Remove the #[bitfield(...)] attribute lines inside one struct's
    definition only (from its `pub struct <name> {` line to the
    closing `}`), and return the new text."""
    start = text.index(f"pub struct {struct_name} {{")
    end = text.index("\n}\n", start) + 3
    span = text[start:end]
    new_span, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", span)
    assert n == expected, f"{struct_name}: expected {expected} bitfield attributes, removed {n}"
    return text[:start] + new_span + text[end:]


with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
print("no f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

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

# 3. SSA bitfield structs: drop the derives + the attributes.
# Zero accessor call sites in this TU, so no impl blocks.
for struct_name, expected in (("_zend_ssa_var_info", 9), ("_zend_ssa_var", 5)):
    old_derive = (
        "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\n"
        f"pub struct {struct_name} {{"
    )
    assert text.count(old_derive) == 1, struct_name
    text = text.replace(
        old_derive,
        "#[derive(Copy, Clone)]\n#[repr(C)]\n" f"pub struct {struct_name} {{",
        1,
    )
    text = strip_bitfield_attrs(text, struct_name, expected)
    print(f"dropped {struct_name} bitfield derive + attributes (0 accessor call sites)")
assert "BitfieldStruct" not in text and "#[bitfield" not in text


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
