#!/usr/bin/env python3
"""Fix up c2rust output for Zend/Optimizer/compact_literals.c (round 10).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/compact_literals/src/compact_literals.rs; this
fixup loads that path and writes src/compact_literals.rs.

1. Standard preamble drop + extern-type replacement (3 types).
2. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) replaced wholesale with the
   checked-arithmetic version from round 3's fixup-zend_API.py
   (identical semantics; same replacement as round 8's
   fixup-ext_standard_math.py), and the `c2rust_asm_casts` /
   `core::arch::asm` imports dropped with it.

Clean transpile otherwise: 0 failed functions, 0 bitfield/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure` importer-quirk
functions.

782-line TU; the pass entry point: `zend_optimizer_compact_literals`
(already pub).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "compact_literals"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/compact_literals/src/compact_literals.rs"

EXTERN_TYPES = [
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

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no f128/intrinsics/VaList/alloca/closure-quirk/bitfield sites (as expected)")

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

save(MODULE, text)
