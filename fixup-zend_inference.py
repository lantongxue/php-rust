#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/zend_inference.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_inference/src/zend_inference.rs; this
fixup loads that path and writes src/zend_inference.rs.

Transpiled with the memory-saving flags (round 9 parse_date
precedent: --disable-rustfmt --disable-refactoring
--no-simplify-structures --ignore-c-loop-info
--ignore-c-multiple-info); default flags were not tried — this is
the largest TU of the round at 5,369 C lines / 46,107 Rust lines.

1. Standard preamble drop + extern-type replacement (8 types).
2. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) replaced wholesale with the
   checked-arithmetic version from fixup-zend_alloc.py (identical
   semantics: res = nmemb * size + offset, overflow iff the product
   or the sum wraps); the `use ::c2rust_asm_casts::AsmCastTrait;`
   and `use ::core::arch::asm;` imports dropped with it.
3. `c2rust-bitfields` fix, two SSA structs (`_zend_ssa_var`,
   `_zend_ssa_var_info`): drop the derive + the attributes and
   hand-write the accessors this TU calls — the same treatment as
   `_php_output_buffer` in fixup-main_output.py (round 9).
   `_zend_ssa_var`: no_val/set_no_val (bit 0), scc_entry/
   set_scc_entry (bit 1), alias (bits 2..=3).
   `_zend_ssa_var_info`: has_range/set_has_range (bit 0),
   is_instanceof/set_is_instanceof (bit 1), recursive (bit 2),
   use_as_double/set_use_as_double (bit 3).
   All receivers verified to be SSA vars/var_info (alias is only
   ever called on `__ssa_var*`, is_instanceof only on var_info).
   escape_state / delayed_fetch_this / avoid_refcounting /
   guarded_reference / indirect_reference are never called here.
4. alloca: 9 do_alloca sites, same E0308 cast as nop_removal.
5. No f128/intrinsics/alloca-call/VaList sites. `zend_ce_closure`
   appears only as an extern-static decl + 2 use sites (not the
   zend_closures importer-quirk drop: all 12 C global symbols
   verified present as #[no_mangle], and the static is defined in
   src/zend_closures.rs).

5,369-line TU (46,107 lines fixed-up); the type-inference engine:
`zend_ssa_inference`, `zend_update_type_info`,
`zend_init_func_return_info` (replacing the gen-shim abort stub),
`zend_array_type_info`, `zend_may_throw`... (all already pub).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_inference"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_inference/src/zend_inference.rs"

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
assert "VaList" not in text
assert "fn alloca(" not in text
print("no f128/intrinsics/alloca-call/VaList sites (as expected)")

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
# the 11 accessors this TU calls.
assert text.count(".no_val()") == 15, f"no_val() getters: {text.count('.no_val()')}"
assert text.count(".set_no_val(") == 4, f"set_no_val() setters: {text.count('.set_no_val(')}"
assert text.count(".scc_entry()") == 3, f"scc_entry() getters: {text.count('.scc_entry()')}"
assert text.count(".set_scc_entry(") == 12, f"set_scc_entry() setters: {text.count('.set_scc_entry(')}"
assert text.count(".alias()") == 203, f"alias() getters: {text.count('.alias()')}"
assert text.count(".has_range()") == 28, f"has_range() getters: {text.count('.has_range()')}"
assert text.count(".set_has_range(") == 9, f"set_has_range() setters: {text.count('.set_has_range(')}"
assert text.count(".is_instanceof()") == 100, f"is_instanceof() getters: {text.count('.is_instanceof()')}"
assert text.count(".set_is_instanceof(") == 74, f"set_is_instanceof() setters: {text.count('.set_is_instanceof(')}"
assert text.count(".recursive()") == 1, f"recursive() getters: {text.count('.recursive()')}"
assert text.count(".use_as_double()") == 1, f"use_as_double() getters: {text.count('.use_as_double()')}"
assert text.count(".set_use_as_double(") == 1, f"set_use_as_double() setters: {text.count('.set_use_as_double(')}"
for acc in (".escape_state(", ".delayed_fetch_this(", ".avoid_refcounting(",
            ".guarded_reference(", ".indirect_reference(", ".set_alias(",
            ".set_escape_state(", ".set_recursive(", ".set_delayed_fetch_this(",
            ".set_avoid_refcounting(", ".set_guarded_reference(",
            ".set_indirect_reference("):
    assert text.count(acc) == 0, f"unexpected accessor call: {acc}"
print("verified 431 SSA bitfield accessor call sites")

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
// scc_entry is bit 1, alias is bits 2..=3 of the storage byte;
// see zend_ssa.h.
impl _zend_ssa_var {
    pub fn no_val(&self) -> bool {
        self.no_val_scc_entry_alias_escape_state[0] & 1 != 0
    }
    pub fn set_no_val(&mut self, value: bool) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !1) | (value as u8);
    }
    pub fn scc_entry(&self) -> bool {
        (self.no_val_scc_entry_alias_escape_state[0] >> 1) & 1 != 0
    }
    pub fn set_scc_entry(&mut self, value: bool) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !(1 << 1)) | ((value as u8) << 1);
    }
    pub fn alias(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 2) & 0b11) as u32
    }
}
"""
marker = "pub type zend_ssa_var = _zend_ssa_var;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var + marker, 1)

impl_var_info = """
// Hand-written bitfield accessors (round 10): has_range is bit 0,
// is_instanceof is bit 1, recursive is bit 2, use_as_double is
// bit 3 of the storage byte; see zend_ssa.h.
impl _zend_ssa_var_info {
    pub fn has_range(&self) -> bool {
        self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] & 1 != 0
    }
    pub fn set_has_range(&mut self, value: bool) {
        let b = &mut self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0];
        *b = (*b & !1) | (value as u8);
    }
    pub fn is_instanceof(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 1) & 1 != 0
    }
    pub fn set_is_instanceof(&mut self, value: bool) {
        let b = &mut self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0];
        *b = (*b & !(1 << 1)) | ((value as u8) << 1);
    }
    pub fn recursive(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 2) & 1 != 0
    }
    pub fn use_as_double(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 3) & 1 != 0
    }
    pub fn set_use_as_double(&mut self, value: bool) {
        let b = &mut self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0];
        *b = (*b & !(1 << 3)) | ((value as u8) << 3);
    }
}
"""
marker = "pub type zend_ssa_var_info = _zend_ssa_var_info;"
assert text.count(marker) == 1
text = text.replace(marker, impl_var_info + marker, 1)
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("hand-wrote _zend_ssa_var no_val()/set_no_val()/scc_entry()/set_scc_entry()/alias() + _zend_ssa_var_info has_range()/set_has_range()/is_instanceof()/set_is_instanceof()/recursive()/use_as_double()/set_use_as_double()")

# 4. alloca: same E0308 as nop_removal / zend_compile.
n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 9, f"expected 9 alloca sites, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 9 alloca branches to *mut c_void")

# 5. ZEND_BITSET_ELM_SIZE: same c_ulong cast as ext_standard_array.rs
# (here c2rust splits the turbofish over lines, so match the
# multi-line form).
old = (
    "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<\n"
    "    zend_ulong,\n"
    ">();"
)
assert text.count(old) == 1, f"ZEND_BITSET_ELM_SIZE const count: {text.count(old)}"
text = text.replace(
    old,
    "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;",
    1,
)
print("cast ZEND_BITSET_ELM_SIZE to c_ulong")

# 6. `as bool` on an i32: c2rust emits `(a as c_int | b as c_int)
# as bool` for the C range underflow/overflow OR-assign (E0054 —
# i32 cannot cast to bool). `(i32 | i32) != 0` is the faithful
# translation (`|` binds tighter than `!=`).
for field in ("underflow", "overflow"):
    old = (
        f"(*tmp).{field} = ((*tmp).{field} as ::core::ffi::c_int\n"
        "                                    | (*(*ssa)\n"
        "                                        .var_info\n"
        "                                        .offset(*(*p).sources.offset(i as isize) as isize))\n"
        "                                        .range\n"
        f"                                        .{field} as ::core::ffi::c_int) as bool;"
    )
    assert text.count(old) == 1, f"{field} as-bool site count: {text.count(old)}"
    text = text.replace(old, old[: -len(" as bool;")] + " != 0;", 1)
    print(f"rewrote {field} OR-assign as != 0")

save(MODULE, text)
