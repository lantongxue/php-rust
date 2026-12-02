#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/dce.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/dce/src/dce.rs; this fixup loads that path and
writes src/dce.rs.

1. Standard preamble drop + extern-type replacement (4 types).
2. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) replaced wholesale with the
   checked-arithmetic version from round 3's fixup-zend_API.py
   (identical semantics; same replacement as round 8's
   fixup-ext_standard_math.py), and the `c2rust_asm_casts` /
   `core::arch::asm` imports dropped with it.
3. `c2rust-bitfields` fix, partial: `_zend_ssa_var_info`
   (Zend/Optimizer/zend_ssa.h) has ZERO accessor call sites in this
   TU, so its derive + attributes are dropped, same treatment as
   `_zend_ssa_var_info` / `_zend_ssa_var` in fixup-zend_optimizer.py.
   The other two bitfield structs have live call sites, so their
   accessors are hand-written (parent decision, round 10 — same
   precedent as `_php_output_buffer` in fixup-main_output.py):
   `_zend_ssa_var::escape_state()` (getter, 5x) and
   `context::reorder_dtor_effects()` (getter 1x) +
   `context::set_reorder_dtor_effects()` (setter 1x).

Clean transpile otherwise: 0 failed functions, 0 f128/intrinsics/
VaList/alloca sites, no `zend_ce_closure` importer-quirk functions.

669-line TU; the DCE entry point: `dce_optimize_op_array`
(already pub).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "dce"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/dce/src/dce.rs"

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

# 3. _zend_ssa_var_info bitfield: drop the derive + the attributes.
# Zero accessor call sites in this TU, so no impl blocks.
old_derive = (
    "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\n"
    "pub struct _zend_ssa_var_info {"
)
assert text.count(old_derive) == 1, "_zend_ssa_var_info derive"
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\n" "pub struct _zend_ssa_var_info {",
    1,
)
text = strip_bitfield_attrs(text, "_zend_ssa_var_info", 9)
print("dropped _zend_ssa_var_info bitfield derive + attributes (0 accessor call sites)")

# 3b. `_zend_ssa_var` bitfield: drop the derive + the attributes,
# hand-write the one accessor this TU calls (`escape_state()`,
# getter, bits 4..=5) — same treatment as `_php_output_buffer`
# in fixup-main_output.py (round 9).
assert text.count(".escape_state()") == 5, f"escape_state() getters: {text.count('.escape_state()')}"
assert text.count(".set_escape_state(") == 0
for acc in (".no_val(", ".scc_entry(", ".alias("):
    assert text.count(acc) == 0, f"unexpected accessor call: {acc}"
old_derive = (
    "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\n"
    "pub struct _zend_ssa_var {"
)
assert text.count(old_derive) == 1, "_zend_ssa_var derive"
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\n" "pub struct _zend_ssa_var {",
    1,
)
text = strip_bitfield_attrs(text, "_zend_ssa_var", 5)
print("dropped _zend_ssa_var bitfield derive + attributes")

# 3c. `context` bitfield: the attribute is multi-line in the c2rust
# output, so strip it (and the padding line) with explicit
# replacements; hand-write the getter + setter this TU calls.
old_derive = (
    "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\n"
    "pub struct context {"
)
assert text.count(old_derive) == 1, "context derive"
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct context {",
    1,
)
old_attr = (
    "    #[bitfield(\n"
    "        name = \"reorder_dtor_effects\",\n"
    "        ty = \"::core::ffi::c_uint\",\n"
    "        bits = \"0..=0\"\n"
    "    )]\n"
)
assert text.count(old_attr) == 1, "context bitfield attr"
text = text.replace(old_attr, "", 1)
old_pad = "    #[bitfield(padding)]\n"
assert text.count(old_pad) == 1, "context padding attr"
text = text.replace(old_pad, "", 1)
assert text.count(".reorder_dtor_effects()") == 1
assert text.count(".set_reorder_dtor_effects(") == 1
print("dropped context bitfield derive + attributes")

impl_var = """
// Hand-written bitfield accessor (round 10): escape_state is bits
// 4..=5 of the storage byte; see zend_ssa.h.
impl _zend_ssa_var {
    pub fn escape_state(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 4) & 0b11) as u32
    }
}
"""
marker = "pub type zend_ssa_var = _zend_ssa_var;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var + marker, 1)

impl_ctx = """
// Hand-written bitfield accessors (round 10): reorder_dtor_effects
// is bit 0 of the storage byte (dce.c: `unsigned : 1`).
impl context {
    pub fn reorder_dtor_effects(&self) -> u32 {
        (self.reorder_dtor_effects[0] & 1) as u32
    }
    pub fn set_reorder_dtor_effects(&mut self, value: u32) {
        let b = &mut self.reorder_dtor_effects[0];
        *b = (*b & !1) | ((value as u8) & 1);
    }
}
"""
marker = "pub type zend_bitset = *mut zend_ulong;"
assert text.count(marker) == 1
text = text.replace(marker, impl_ctx + marker, 1)
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("hand-wrote _zend_ssa_var escape_state() + context reorder_dtor_effects()/set_reorder_dtor_effects()")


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
