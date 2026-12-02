#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/zend_call_graph.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_call_graph/src/zend_call_graph.rs; this fixup
loads that path and writes src/zend_call_graph.rs.

1. Standard preamble drop + extern-type replacement (4 types).
2. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) replaced wholesale with the
   checked-arithmetic version from fixup-zend_alloc.py (identical
   semantics: res = nmemb * size + offset, overflow iff the product
   or the sum wraps); the `use ::c2rust_asm_casts::AsmCastTrait;`
   and `use ::core::arch::asm;` imports dropped with it.
3. Bitfield structs `_zend_ssa_var` (5 attributes incl. padding)
   and `_zend_ssa_var_info` (9 attributes incl. padding), from
   Zend/Optimizer/zend_ssa.h: drop the derive + the attributes.
   This TU calls NONE of their accessors (no `.no_val(` /
   `.scc_entry(` / `.alias(` / `.escape_state(` / `.has_range(` /
   `.is_instanceof(` / `.recursive(` / `.use_as_double(` /
   `.delayed_fetch_this(` / `.avoid_refcounting(` /
   `.guarded_reference(` / `.indirect_reference(` call sites), so
   no hand-written accessors are needed — the same treatment as
   fixup-zend_optimizer.py.
4. alloca: the two do_alloca/ALLOCA_FLAG sites are emulated by
   c2rust with the standard `alloca_allocations: Vec<Vec<u8>>`
   pattern (same as in zend_compile.rs etc.); the stack branch of
   each if/else returns *mut u8 while the heap branches return
   *mut c_void, so both get the E0308 cast to *mut c_void.

293-line TU; the call-graph builders: `zend_build_call_graph`
and `zend_analyze_call_graph` (already pub), plus
`zend_analyze_calls` / `zend_build_call_map` (pub).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_call_graph"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_call_graph/src/zend_call_graph.rs"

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
# No raw alloca() call: the C do_alloca()/ALLOCA_FLAG() sites are
# emulated by c2rust with the standard `alloca_allocations:
# Vec<Vec<u8>>` pattern (same as in zend_compile.rs etc.).
assert "fn alloca(" not in text
assert text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()") == 2
print("no f128/intrinsics/alloca-call/closure-quirk/VaList sites (as expected); 2 alloca sites")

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

# 3. SSA bitfield structs: drop the derives + the attributes.
# Zero accessor call sites in this TU, so no impl blocks.
for struct_name, expected in (("_zend_ssa_var", 5), ("_zend_ssa_var_info", 9)):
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

# 4. alloca: same E0308 as rounds 1/3/4 (zend_compile) — the stack
# branch of each do_alloca if/else returns *mut u8 while the heap
# branches return *mut c_void; cast both.
n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 2, f"expected 2 alloca sites, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 2 alloca branches to *mut c_void")

save(MODULE, text)
