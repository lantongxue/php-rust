#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, _mm_add_epi32, _mm_loadu_si128, _mm_set_epi32, _mm_set_epi8, _mm_setzero_si128,
    _mm_sha256msg1_epu32, _mm_sha256msg2_epu32, _mm_sha256rnds2_epu32, _mm_shuffle_epi32,
    _mm_shuffle_epi8, _mm_srli_si128, _mm_alignr_epi8, _mm_storeu_si128, _mm_unpackhi_epi64, _mm_unpacklo_epi64,
};
#[cfg(target_arch = "x86_64")]
pub type __m128i_u = __m128i;
pub use ::core::arch::x86_64::{
    __m128i, _mm_add_epi32, _mm_loadu_si128, _mm_set_epi32, _mm_set_epi8, _mm_setzero_si128,
    _mm_sha256msg1_epu32, _mm_sha256msg2_epu32, _mm_sha256rnds2_epu32, _mm_shuffle_epi32,
    _mm_shuffle_epi8, _mm_srli_si128, _mm_alignr_epi8, _mm_storeu_si128, _mm_unpackhi_epi64, _mm_unpacklo_epi64,
};
pub type __uint8_t = u8;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type int32_t = __int32_t;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si128 {
    pub __v: __m128i_u,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __storeu_si128 {
    pub __v: __m128i_u,
}
#[target_feature(enable = "ssse3")]
unsafe extern "C" fn be32dec_128(mut src: *const uint8_t) -> __m128i {
    let SHUF: __m128i = _mm_set_epi8(
        12 as ::core::ffi::c_char,
        13 as ::core::ffi::c_char,
        14 as ::core::ffi::c_char,
        15 as ::core::ffi::c_char,
        8 as ::core::ffi::c_char,
        9 as ::core::ffi::c_char,
        10 as ::core::ffi::c_char,
        11 as ::core::ffi::c_char,
        4 as ::core::ffi::c_char,
        5 as ::core::ffi::c_char,
        6 as ::core::ffi::c_char,
        7 as ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        1 as ::core::ffi::c_char,
        2 as ::core::ffi::c_char,
        3 as ::core::ffi::c_char,
    ) as __m128i;
    let mut x: __m128i = _mm_setzero_si128();
    x = _mm_loadu_si128(src as *const __m128i_u);
    return _mm_shuffle_epi8(x, SHUF);
}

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
