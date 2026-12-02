#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/math.c (round 8, module 3).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_math/src/math.rs (not
ext_standard_math.rs); this fixup loads that path and writes
src/ext_standard_math.rs.

1. Standard preamble drop.
2. 2 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data. (This TU pulls in
   far fewer headers than the string/file TUs — no _IO libc FILE
   internals, no fiber/encoding/serialize-data types.)
3. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) replaced wholesale with the
   checked-arithmetic version from round 3's fixup-zend_API.py
   (identical semantics: res = nmemb * size + offset, overflow iff
   the product or the sum wraps), and the
   `use ::c2rust_asm_casts::AsmCastTrait;` import dropped with it.

Clean transpile otherwise: 0 failed functions, 0 f128/intrinsics/
VaList/alloca sites, no `zend_ce_closure` importer-quirk
functions, no `_php_stream` bitfields, no
`zend_call_stack_position`.

1,467-line TU; defines 43 `zif_*` math functions (`zif_abs`,
`zif_ceil`, `zif_floor`, `zif_round`, the trig/hyperbolic set,
`zif_pi`, `zif_is_finite`/`is_infinite`/`is_nan`, `zif_pow`,
`zif_exp`, `zif_log`/`log10`/`log1p`, `zif_sqrt`, `zif_hypot`,
`zif_deg2rad`/`rad2deg`, `zif_bindec`/`hexdec`/`octdec`,
`zif_decbin`/`decoct`/`dechex`, `zif_base_convert`,
`zif_number_format`, `zif_fmod`, `zif_fdiv`, `zif_fpow`,
`zif_intdiv`) plus the `_php_math_round` / `_php_math_basetolong`
/ `_php_math_basetozval` / `_php_math_longtobase` /
`_php_math_zvaltobase` helpers and `zm_startup_math`. Landing it
makes the math builtins callable from PHP scripts end-to-end
(entries already in the `ext_functions` table, currently backed by
gen-shim abort stubs). (rand/mt_rand live in rand.c, not here.)
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_math"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_math/src/math.rs"

EXTERN_TYPES = [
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

# 3a. Drop the c2rust asm-casts import.
old = "use ::c2rust_asm_casts::AsmCastTrait;\n"
assert text.count(old) == 1, f"asm-casts import count: {text.count(old)}"
text = text.replace(old, "")
print("dropped c2rust_asm_casts import")

# 3b. Replace zend_safe_address (inline asm) with checked arithmetic.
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
