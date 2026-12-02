#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/sccp.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/sccp/src/sccp.rs; this fixup loads that path
and writes src/sccp.rs.

1. Standard preamble drop + extern-type replacement (9 types,
   including the stdio-internals `_IO_wide_data` / `_IO_codecvt` /
   `_IO_marker` that c2rust emits for FILE-using headers).
2. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) replaced wholesale with the
   checked-arithmetic version from fixup-zend_alloc.py (identical
   semantics: res = nmemb * size + offset, overflow iff the product
   or the sum wraps); the `use ::c2rust_asm_casts::AsmCastTrait;`
   and `use ::core::arch::asm;` imports dropped with it.
3. `c2rust-bitfields` fix, two SSA structs (`_zend_ssa_var`,
   `_zend_ssa_var_info`): drop the derive + the attributes and
   hand-write the accessors this TU calls — the same treatment as
   `_php_output_buffer` in fixup-main_output.py (round 9):
   `_zend_ssa_var::no_val()` (getter, bit 0),
   `_zend_ssa_var::alias()` (getter, bits 2..=3),
   `_zend_ssa_var::escape_state()` (getter, bits 4..=5),
   `_zend_ssa_var_info::has_range()` (getter, bit 0).
   No setters are called here.
4. No alloca/f128/intrinsics/alloca-call/VaList/closure-quirk sites.

2,549-line TU (6,849 lines fixed-up); the SCCP pass:
`sccp_optimize_op_array` (already pub).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "sccp"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/sccp/src/sccp.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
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
assert "zend_ce_closure" not in text
assert "VaList" not in text
assert "fn alloca(" not in text
assert "alloca_allocations" not in text
print("no f128/intrinsics/alloca/closure-quirk/VaList sites (as expected)")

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

# 3. Bitfield structs: drop the derives + the attributes, hand-write
# the 4 accessors this TU calls.
assert text.count(".no_val()") == 1, f"no_val() getters: {text.count('.no_val()')}"
assert text.count(".alias()") == 1, f"alias() getters: {text.count('.alias()')}"
assert text.count(".escape_state()") == 6, f"escape_state() getters: {text.count('.escape_state()')}"
assert text.count(".has_range()") == 1, f"has_range() getters: {text.count('.has_range()')}"
for acc in (".scc_entry(", ".is_instanceof(", ".recursive(", ".use_as_double(",
            ".delayed_fetch_this(", ".avoid_refcounting(", ".guarded_reference(",
            ".indirect_reference(", ".set_no_val(", ".set_alias(",
            ".set_escape_state(", ".set_has_range("):
    assert text.count(acc) == 0, f"unexpected accessor call: {acc}"
print("verified 9 SSA bitfield accessor call sites (1 no_val + 1 alias + 6 escape_state + 1 has_range)")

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
    print(f"dropped {struct_name} bitfield derive + attributes")

impl_var = """
// Hand-written bitfield accessors (round 10): no_val is bit 0,
// alias is bits 2..=3, escape_state is bits 4..=5 of the storage
// byte; see zend_ssa.h.
impl _zend_ssa_var {
    pub fn no_val(&self) -> bool {
        self.no_val_scc_entry_alias_escape_state[0] & 1 != 0
    }
    pub fn alias(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 2) & 0b11) as u32
    }
    pub fn escape_state(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 4) & 0b11) as u32
    }
}
"""
marker = "pub type zend_ssa_var = _zend_ssa_var;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var + marker, 1)

impl_var_info = """
// Hand-written bitfield accessor (round 10): has_range is bit 0
// of the storage byte; see zend_ssa.h.
impl _zend_ssa_var_info {
    pub fn has_range(&self) -> bool {
        self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] & 1 != 0
    }
}
"""
marker = "pub type zend_ssa_var_info = _zend_ssa_var_info;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var_info + marker, 1)
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("hand-wrote _zend_ssa_var no_val()/alias()/escape_state() + _zend_ssa_var_info has_range()")

save(MODULE, text)
