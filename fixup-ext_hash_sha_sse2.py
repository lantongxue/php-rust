#!/usr/bin/env python3
"""Fix up c2rust output for ext/hash/hash_sha_sse2.c (round 14).

The SSE2 SHA256 transform. All intrinsics here are SSE2, which is
baseline on x86_64, so no #[target_feature] is needed (unlike the
SHANI file).

1. Standard preamble drop (also drops `#![feature(stdsimd)]` —
   every intrinsic used here is stable in Rust 1.99).
2. `__m128i_u` alias: c2rust skips the typedef (unsupported vector
   type) and Rust 1.99 does not export `__m128i_u` from
   core::arch::x86_64. It is only used as the cast target of
   _mm_loadu_si128/_mm_storeu_si128 arguments, and Rust's loadu/
   storeu intrinsics take *const/*mut __m128i and perform unaligned
   accesses — exactly the C semantics — so
   `pub type __m128i_u = __m128i;` is faithful.
3. Hand-write `s1_128_low`: c2rust dropped it
   (`Unimplemented builtin __builtin_ia32_psrldqi128_byteshift`,
   i.e. `_mm_srli_si128`). Faithful port of the C function
   (ext/hash/hash_sha_sse2.c:124-141), same SSE2 intrinsics;
   inserted next to its twin `s1_128_high`, which c2rust did
   translate. Called by MSG4 (line 207 of the transpile).

Clean transpile otherwise: 0 failed functions besides s1_128_low,
0 f128/intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

257-line TU; defines SHA256_Transform_sse2 (+ static helpers).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "ext_hash_sha_sse2"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_hash_sha_sse2/src/hash_sha_sse2.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "asm!" not in text and "c2rust_asm_casts" not in text
print("no f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

# 2. __m128i_u alias for loadu/storeu casts.
assert "__m128i_u" in text
anchor = 'pub use ::core::arch::x86_64::{'
assert text.count(anchor) == 1
text = text.replace(
    anchor,
    "pub type __m128i_u = __m128i;\n" + anchor,
    1,
)
print("aliased __m128i_u = __m128i for loadu/storeu casts")

# 2b. The hand-written s1_128_low (step 3) uses _mm_srli_si128,
# which c2rust did not import (it dropped the only user). Add it
# to the x86_64 import list.
old_imports = "    _mm_srli_epi32, _mm_srli_epi64, _mm_storeu_si128, _mm_xor_si128,\n};"
assert text.count(old_imports) == 2, "expected the import tail in both x86 and x86_64 blocks"
text = text.replace(
    old_imports,
    "    _mm_srli_epi32, _mm_srli_epi64, _mm_srli_si128, _mm_storeu_si128, _mm_xor_si128,\n};",
)
print("added _mm_srli_si128 to the x86/x86_64 imports")

# 3. Hand-write s1_128_low (dropped by c2rust), mirroring the
#    translated s1_128_high directly above MSG4.
assert "fn s1_128_low" not in text
assert text.count("s1_128_low(X3)") == 1, "expected exactly one call site (MSG4)"
assert "fn s1_128_high" in text and "fn MSG4" in text
s1_low = """#[inline]
unsafe extern "C" fn s1_128_low(mut a: __m128i) -> __m128i {
    // Hand-written (round 14): c2rust dropped this function
    // (Unimplemented builtin __builtin_ia32_psrldqi128_byteshift).
    // Faithful port of ext/hash/hash_sha_sse2.c s1_128_low; the
    // _MM_SHUFFLE immediates are (3,3,2,2)=0xFA and (2,0,2,0)=0x88.
    let mut b: __m128i = _mm_setzero_si128();
    let mut c: __m128i = _mm_setzero_si128();
    b = _mm_shuffle_epi32(a, 0xFA);
    c = _mm_xor_si128(_mm_srli_epi64(b, 17), _mm_srli_epi64(b, 19));
    c = _mm_xor_si128(c, _mm_srli_epi32(b, 10));
    c = _mm_shuffle_epi32(c, 0x88);
    c = _mm_srli_si128(c, 8);
    return c;
}
#[inline]
unsafe extern "C" fn MSG4("""
old_msg4 = """#[inline]
unsafe extern "C" fn MSG4("""
assert text.count(old_msg4) == 1
text = text.replace(old_msg4, s1_low, 1)
print("hand-wrote s1_128_low next to s1_128_high")

assert "pub unsafe extern \"C\" fn SHA256_Transform_sse2" in text
save(MODULE, text)
