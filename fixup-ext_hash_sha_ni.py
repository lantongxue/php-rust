#!/usr/bin/env python3
"""Fix up c2rust output for ext/hash/hash_sha_ni.c (round 14).

The SHANI/SSSE3 SHA256 transform. c2rust translated only the
`be32dec_128` helper and dropped `SHA256_Transform_shani`
(`Unimplemented builtin __builtin_ia32_psrldqi128_byteshift`,
i.e. the `_mm_srli_si128` in the RND4 macro).

1. Standard preamble drop (also drops `#![feature(stdsimd)]` —
   every intrinsic used here, including the _mm_sha256* family,
   is stable in Rust 1.99; verified with a rustc probe).
2. `__m128i_u` alias: c2rust skips the typedef (unsupported vector
   type) and Rust 1.99 does not export `__m128i_u` from
   core::arch::x86_64. It is only used as the cast target of
   _mm_loadu_si128 in be32dec_128, and Rust's loadu intrinsic
   takes *const __m128i and performs an unaligned access —
   exactly the C semantics — so
   `pub type __m128i_u = __m128i;` is faithful.
3. `#[target_feature(enable = "ssse3")]` on `be32dec_128`: it
   uses `_mm_shuffle_epi8` (SSSE3); without the attribute rustc
   rejects the intrinsic use. Mirrors the C file, whose whole
   body is guarded by the SHANI/SSSE3 config.
4. Hand-write `SHA256_Transform_shani`: faithful port of the C
   function (ext/hash/hash_sha_ni.c:116-176) with the RND4/MSG4
   macros expanded via small #[inline(always)] helpers, using
   the same SHANI/SSSE3 intrinsics. `#[target_feature(enable =
   "ssse3,sha")]` mirrors the C
   `__attribute__((target("ssse3,sha")))`. The only caller is
   SHA256Transform in ext_hash_sha.rs, which calls it only after
   the CPUID SSSE3+SHA check (the same guard as the C resolver
   path); a direct call from a plain fn compiles on Rust 1.99
   (verified with a rustc probe — no caller-feature error in
   edition 2021).

Clean transpile otherwise: 0 f128/intrinsics/VaList/alloca
sites, no `zend_ce_closure` importer-quirk functions, no
`zend_call_stack_position`.

176-line TU; defines be32dec_128 + SHA256_Transform_shani.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "ext_hash_sha_ni"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_hash_sha_ni/src/hash_sha_ni.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "fn SHA256_Transform_shani" not in text, "c2rust unexpectedly translated it"
print("no f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

# 2. __m128i_u alias for the loadu cast in be32dec_128.
assert "__m128i_u" in text
anchor = 'pub use ::core::arch::x86_64::{'
assert text.count(anchor) == 1
text = text.replace(
    anchor,
    "pub type __m128i_u = __m128i;\n" + anchor,
    1,
)
print("aliased __m128i_u = __m128i for the loadu cast")

# 2b. The hand-written SHA256_Transform_shani (step 4) uses
# _mm_srli_si128 and _mm_alignr_epi8, which c2rust did not import
# (it dropped the only user). Add them to the x86_64 import list.
old_imports = "    _mm_shuffle_epi8, _mm_storeu_si128, _mm_unpackhi_epi64, _mm_unpacklo_epi64,\n};"
assert text.count(old_imports) == 2, "expected the import tail in both x86 and x86_64 blocks"
text = text.replace(
    old_imports,
    "    _mm_shuffle_epi8, _mm_srli_si128, _mm_alignr_epi8, _mm_storeu_si128, _mm_unpackhi_epi64, _mm_unpacklo_epi64,\n};",
)
print("added _mm_srli_si128/_mm_alignr_epi8 to the x86/x86_64 imports")

# 3. be32dec_128 uses _mm_shuffle_epi8 (SSSE3) — needs the
#    target feature, mirroring the C file's SSSE3 guard.
old_be = "unsafe extern \"C\" fn be32dec_128(mut src: *const uint8_t) -> __m128i {"
assert text.count(old_be) == 1
text = text.replace(
    old_be,
    "#[target_feature(enable = \"ssse3\")]\n" + old_be,
    1,
)
print("marked be32dec_128 #[target_feature(enable = \"ssse3\")]")

# 4. Hand-write SHA256_Transform_shani (dropped by c2rust).
assert "_mm_sha256msg1_epu32" in text and "_mm_sha256rnds2_epu32" in text
shani = '''
// Hand-written (round 14): c2rust dropped SHA256_Transform_shani
// (Unimplemented builtin __builtin_ia32_psrldqi128_byteshift).
// Faithful port of ext/hash/hash_sha_ni.c:116-176 with the RND4/MSG4
// macros expanded; same SHANI/SSSE3 intrinsics, same round constants.
// NOTE: #[inline(always)] cannot combine with #[target_feature]
// (rustc hard error), so the helpers are plain #[target_feature]
// fns — the call sites are already inside the target-feature fn.
#[target_feature(enable = "ssse3,sha")]
unsafe fn shani_rnd4(s: &mut [__m128i; 2], w: __m128i, k: [u32; 4]) {
    let mut m: __m128i = _mm_add_epi32(
        w,
        _mm_set_epi32(k[3] as i32, k[2] as i32, k[1] as i32, k[0] as i32),
    );
    s[1] = _mm_sha256rnds2_epu32(s[1], s[0], m);
    m = _mm_srli_si128(m, 8);
    s[0] = _mm_sha256rnds2_epu32(s[0], s[1], m);
}

#[target_feature(enable = "ssse3,sha")]
unsafe fn shani_msg4(w: &mut [__m128i; 4], i: usize) {
    let j: usize = i % 4;
    w[j] = _mm_sha256msg1_epu32(w[j], w[(i + 1) % 4]);
    w[j] = _mm_add_epi32(
        w[j],
        _mm_alignr_epi8(w[(i + 3) % 4], w[(i + 2) % 4], 4),
    );
    w[j] = _mm_sha256msg2_epu32(w[j], w[(i + 3) % 4]);
}

#[no_mangle]
#[target_feature(enable = "ssse3,sha")]
pub unsafe extern "C" fn SHA256_Transform_shani(
    mut state: *mut uint32_t,
    mut block: *const uint8_t,
) {
    let mut s3210: __m128i = _mm_loadu_si128(state.offset(0) as *const __m128i);
    let mut s7654: __m128i = _mm_loadu_si128(state.offset(4) as *const __m128i);
    let s0123: __m128i = _mm_shuffle_epi32(s3210, 0x1B);
    let s4567: __m128i = _mm_shuffle_epi32(s7654, 0x1B);
    let mut s0145: __m128i = _mm_unpackhi_epi64(s4567, s0123);
    let mut s2367: __m128i = _mm_unpacklo_epi64(s4567, s0123);
    let mut w: [__m128i; 4] = [
        be32dec_128(block.offset(0)),
        be32dec_128(block.offset(16)),
        be32dec_128(block.offset(32)),
        be32dec_128(block.offset(48)),
    ];
    let mut s: [__m128i; 2] = [s0145, s2367];
    // SHA256 round constants, 4 per RNDMSG call (hash_sha_ni.c:145-160).
    const K: [[u32; 4]; 16] = [
        [0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5],
        [0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5],
        [0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3],
        [0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174],
        [0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc],
        [0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da],
        [0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7],
        [0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967],
        [0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13],
        [0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85],
        [0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3],
        [0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070],
        [0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5],
        [0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3],
        [0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208],
        [0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2],
    ];
    let mut i: usize = 0;
    while i < 16 {
        shani_rnd4(&mut s, w[i % 4], K[i]);
        if i < 12 {
            shani_msg4(&mut w, i + 4);
        }
        i += 1;
    }
    s0145 = _mm_add_epi32(s0145, s[0]);
    s2367 = _mm_add_epi32(s2367, s[1]);
    let s0123b: __m128i = _mm_unpackhi_epi64(s2367, s0145);
    let s4567b: __m128i = _mm_unpacklo_epi64(s2367, s0145);
    s3210 = _mm_shuffle_epi32(s0123b, 0x1B);
    s7654 = _mm_shuffle_epi32(s4567b, 0x1B);
    _mm_storeu_si128(state.offset(0) as *mut __m128i, s3210);
    _mm_storeu_si128(state.offset(4) as *mut __m128i, s7654);
}
'''
text = text.rstrip() + "\n" + shani
print("hand-wrote SHA256_Transform_shani with RND4/MSG4 helpers")

save(MODULE, text)
