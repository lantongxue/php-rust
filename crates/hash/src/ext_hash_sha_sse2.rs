#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128, __m128i, _mm_add_epi32, _mm_castps_si128, _mm_castsi128_ps, _mm_loadu_si128,
    _mm_move_ss, _mm_or_si128, _mm_setzero_si128, _mm_shuffle_epi32, _mm_shufflehi_epi16,
    _mm_shufflelo_epi16, _mm_slli_epi16, _mm_slli_epi32, _mm_slli_si128, _mm_srli_epi16,
    _mm_srli_epi32, _mm_srli_epi64, _mm_srli_si128, _mm_storeu_si128, _mm_xor_si128,
};
#[cfg(target_arch = "x86_64")]
pub type __m128i_u = __m128i;
pub use ::core::arch::x86_64::{
    __m128, __m128i, _mm_add_epi32, _mm_castps_si128, _mm_castsi128_ps, _mm_loadu_si128,
    _mm_move_ss, _mm_or_si128, _mm_setzero_si128, _mm_shuffle_epi32, _mm_shufflehi_epi16,
    _mm_shufflelo_epi16, _mm_slli_epi16, _mm_slli_epi32, _mm_slli_si128, _mm_srli_epi16,
    _mm_srli_epi32, _mm_srli_epi64, _mm_srli_si128, _mm_storeu_si128, _mm_xor_si128,
};
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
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
#[inline]
unsafe fn mm_bswap_epi32(mut a: __m128i) -> __m128i {
    a = _mm_or_si128(
        _mm_slli_epi16(a, 8 as ::core::ffi::c_int),
        _mm_srli_epi16(a, 8 as ::core::ffi::c_int),
    );
    a = _mm_shufflelo_epi16(
        a,
        (2 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (0 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            | 1 as ::core::ffi::c_int,
    );
    a = _mm_shufflehi_epi16(
        a,
        (2 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (0 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            | 1 as ::core::ffi::c_int,
    );
    return a;
}
static Krnd: php_zend_helpers::SyncStatic<[uint32_t; 64]> = php_zend_helpers::SyncStatic([
    0x428a2f98 as ::core::ffi::c_int as uint32_t,
    0x71374491 as ::core::ffi::c_int as uint32_t,
    0xb5c0fbcf as ::core::ffi::c_uint,
    0xe9b5dba5 as ::core::ffi::c_uint,
    0x3956c25b as ::core::ffi::c_int as uint32_t,
    0x59f111f1 as ::core::ffi::c_int as uint32_t,
    0x923f82a4 as ::core::ffi::c_uint,
    0xab1c5ed5 as ::core::ffi::c_uint,
    0xd807aa98 as ::core::ffi::c_uint,
    0x12835b01 as ::core::ffi::c_int as uint32_t,
    0x243185be as ::core::ffi::c_int as uint32_t,
    0x550c7dc3 as ::core::ffi::c_int as uint32_t,
    0x72be5d74 as ::core::ffi::c_int as uint32_t,
    0x80deb1fe as ::core::ffi::c_uint,
    0x9bdc06a7 as ::core::ffi::c_uint,
    0xc19bf174 as ::core::ffi::c_uint,
    0xe49b69c1 as ::core::ffi::c_uint,
    0xefbe4786 as ::core::ffi::c_uint,
    0xfc19dc6 as ::core::ffi::c_int as uint32_t,
    0x240ca1cc as ::core::ffi::c_int as uint32_t,
    0x2de92c6f as ::core::ffi::c_int as uint32_t,
    0x4a7484aa as ::core::ffi::c_int as uint32_t,
    0x5cb0a9dc as ::core::ffi::c_int as uint32_t,
    0x76f988da as ::core::ffi::c_int as uint32_t,
    0x983e5152 as ::core::ffi::c_uint,
    0xa831c66d as ::core::ffi::c_uint,
    0xb00327c8 as ::core::ffi::c_uint,
    0xbf597fc7 as ::core::ffi::c_uint,
    0xc6e00bf3 as ::core::ffi::c_uint,
    0xd5a79147 as ::core::ffi::c_uint,
    0x6ca6351 as ::core::ffi::c_int as uint32_t,
    0x14292967 as ::core::ffi::c_int as uint32_t,
    0x27b70a85 as ::core::ffi::c_int as uint32_t,
    0x2e1b2138 as ::core::ffi::c_int as uint32_t,
    0x4d2c6dfc as ::core::ffi::c_int as uint32_t,
    0x53380d13 as ::core::ffi::c_int as uint32_t,
    0x650a7354 as ::core::ffi::c_int as uint32_t,
    0x766a0abb as ::core::ffi::c_int as uint32_t,
    0x81c2c92e as ::core::ffi::c_uint,
    0x92722c85 as ::core::ffi::c_uint,
    0xa2bfe8a1 as ::core::ffi::c_uint,
    0xa81a664b as ::core::ffi::c_uint,
    0xc24b8b70 as ::core::ffi::c_uint,
    0xc76c51a3 as ::core::ffi::c_uint,
    0xd192e819 as ::core::ffi::c_uint,
    0xd6990624 as ::core::ffi::c_uint,
    0xf40e3585 as ::core::ffi::c_uint,
    0x106aa070 as ::core::ffi::c_int as uint32_t,
    0x19a4c116 as ::core::ffi::c_int as uint32_t,
    0x1e376c08 as ::core::ffi::c_int as uint32_t,
    0x2748774c as ::core::ffi::c_int as uint32_t,
    0x34b0bcb5 as ::core::ffi::c_int as uint32_t,
    0x391c0cb3 as ::core::ffi::c_int as uint32_t,
    0x4ed8aa4a as ::core::ffi::c_int as uint32_t,
    0x5b9cca4f as ::core::ffi::c_int as uint32_t,
    0x682e6ff3 as ::core::ffi::c_int as uint32_t,
    0x748f82ee as ::core::ffi::c_int as uint32_t,
    0x78a5636f as ::core::ffi::c_int as uint32_t,
    0x84c87814 as ::core::ffi::c_uint,
    0x8cc70208 as ::core::ffi::c_uint,
    0x90befffa as ::core::ffi::c_uint,
    0xa4506ceb as ::core::ffi::c_uint,
    0xbef9a3f7 as ::core::ffi::c_uint,
    0xc67178f2 as ::core::ffi::c_uint,
]);
#[inline]
unsafe fn s1_128_high(mut a: __m128i) -> __m128i {
    let mut b: __m128i = _mm_setzero_si128();
    let mut c: __m128i = _mm_setzero_si128();
    b = _mm_shuffle_epi32(
        a,
        (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (0 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            | 0 as ::core::ffi::c_int,
    );
    c = _mm_xor_si128(
        _mm_srli_epi64(b, 17 as ::core::ffi::c_int),
        _mm_srli_epi64(b, 19 as ::core::ffi::c_int),
    );
    c = _mm_xor_si128(c, _mm_srli_epi32(b, 10 as ::core::ffi::c_int));
    c = _mm_shuffle_epi32(
        c,
        (2 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (2 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            | 0 as ::core::ffi::c_int,
    );
    c = _mm_slli_si128(c, 8 as ::core::ffi::c_int);
    return c;
}
#[inline]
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
unsafe extern "C" fn MSG4(
    mut X0: __m128i,
    mut X1: __m128i,
    mut X2: __m128i,
    mut X3: __m128i,
) -> __m128i {
    let mut X4: __m128i = _mm_setzero_si128();
    let mut Xj_minus_seven: __m128i = _mm_setzero_si128();
    let mut Xj_minus_fifteen: __m128i = _mm_setzero_si128();
    Xj_minus_seven = _mm_shuffle_epi32(
        _mm_castps_si128(_mm_move_ss(_mm_castsi128_ps(X2), _mm_castsi128_ps(X3))),
        (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (2 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            | 1 as ::core::ffi::c_int,
    );
    Xj_minus_fifteen = _mm_shuffle_epi32(
        _mm_castps_si128(_mm_move_ss(_mm_castsi128_ps(X0), _mm_castsi128_ps(X1))),
        (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (2 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            | 1 as ::core::ffi::c_int,
    );
    X4 = _mm_add_epi32(X0, Xj_minus_seven);
    X4 = _mm_add_epi32(
        X4,
        _mm_xor_si128(
            _mm_xor_si128(
                _mm_or_si128(
                    _mm_srli_epi32(Xj_minus_fifteen, 7 as ::core::ffi::c_int),
                    _mm_slli_epi32(
                        Xj_minus_fifteen,
                        32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int,
                    ),
                ),
                _mm_or_si128(
                    _mm_srli_epi32(Xj_minus_fifteen, 18 as ::core::ffi::c_int),
                    _mm_slli_epi32(
                        Xj_minus_fifteen,
                        32 as ::core::ffi::c_int - 18 as ::core::ffi::c_int,
                    ),
                ),
            ),
            _mm_srli_epi32(Xj_minus_fifteen, 3 as ::core::ffi::c_int),
        ),
    );
    X4 = _mm_add_epi32(X4, s1_128_low(X3));
    X4 = _mm_add_epi32(X4, s1_128_high(X4));
    return X4;
}
#[no_mangle]
pub unsafe extern "C" fn SHA256_Transform_sse2(
    mut state: *mut uint32_t,
    mut block: *const uint8_t,
    mut W: *mut uint32_t,
    mut S: *mut uint32_t,
) {
    let mut Y: [__m128i; 4] = [_mm_setzero_si128(); 4];
    let mut i: ::core::ffi::c_int = 0;
    Y[0 as ::core::ffi::c_int as usize] = mm_bswap_epi32(_mm_loadu_si128(
        block.offset(0 as ::core::ffi::c_int as isize) as *const uint8_t as *const __m128i_u,
    ));
    _mm_storeu_si128(
        W.offset(0 as ::core::ffi::c_int as isize) as *mut uint32_t as *mut __m128i_u,
        Y[0 as ::core::ffi::c_int as usize],
    );
    Y[1 as ::core::ffi::c_int as usize] = mm_bswap_epi32(_mm_loadu_si128(
        block.offset(16 as ::core::ffi::c_int as isize) as *const uint8_t as *const __m128i_u,
    ));
    _mm_storeu_si128(
        W.offset(4 as ::core::ffi::c_int as isize) as *mut uint32_t as *mut __m128i_u,
        Y[1 as ::core::ffi::c_int as usize],
    );
    Y[2 as ::core::ffi::c_int as usize] = mm_bswap_epi32(_mm_loadu_si128(
        block.offset(32 as ::core::ffi::c_int as isize) as *const uint8_t as *const __m128i_u,
    ));
    _mm_storeu_si128(
        W.offset(8 as ::core::ffi::c_int as isize) as *mut uint32_t as *mut __m128i_u,
        Y[2 as ::core::ffi::c_int as usize],
    );
    Y[3 as ::core::ffi::c_int as usize] = mm_bswap_epi32(_mm_loadu_si128(
        block.offset(48 as ::core::ffi::c_int as isize) as *const uint8_t as *const __m128i_u,
    ));
    _mm_storeu_si128(
        W.offset(12 as ::core::ffi::c_int as isize) as *mut uint32_t as *mut __m128i_u,
        Y[3 as ::core::ffi::c_int as usize],
    );
    memcpy(
        S as *mut ::core::ffi::c_void,
        state as *const ::core::ffi::c_void,
        32 as size_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 64 as ::core::ffi::c_int {
        let ref mut fresh0 = *S.offset(
            ((71 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh0 = (*fresh0).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((0 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(0 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh1 = *S.offset(
            ((67 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh1 = (*fresh1).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh2 = *S.offset(
            ((71 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh2 = (*fresh2).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh3 = *S.offset(
            ((71 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh3 = (*fresh3).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((1 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(1 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh4 = *S.offset(
            ((67 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh4 = (*fresh4).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh5 = *S.offset(
            ((71 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh5 = (*fresh5).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh6 = *S.offset(
            ((71 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh6 = (*fresh6).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((2 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(2 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh7 = *S.offset(
            ((67 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh7 = (*fresh7).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh8 = *S.offset(
            ((71 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh8 = (*fresh8).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh9 = *S.offset(
            ((71 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh9 = (*fresh9).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((3 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(3 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh10 = *S.offset(
            ((67 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh10 = (*fresh10).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh11 = *S.offset(
            ((71 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh11 = (*fresh11).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh12 = *S.offset(
            ((71 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh12 = (*fresh12).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((4 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(4 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh13 = *S.offset(
            ((67 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh13 = (*fresh13).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh14 = *S.offset(
            ((71 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh14 = (*fresh14).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 4 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh15 = *S.offset(
            ((71 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh15 = (*fresh15).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((5 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(5 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh16 = *S.offset(
            ((67 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh16 = (*fresh16).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh17 = *S.offset(
            ((71 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh17 = (*fresh17).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 5 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 5 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh18 = *S.offset(
            ((71 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh18 = (*fresh18).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((6 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(6 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh19 = *S.offset(
            ((67 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh19 = (*fresh19).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh20 = *S.offset(
            ((71 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh20 = (*fresh20).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh21 = *S.offset(
            ((71 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh21 = (*fresh21).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((7 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(7 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh22 = *S.offset(
            ((67 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh22 = (*fresh22).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh23 = *S.offset(
            ((71 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh23 = (*fresh23).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 7 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 7 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh24 = *S.offset(
            ((71 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh24 = (*fresh24).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((8 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(8 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh25 = *S.offset(
            ((67 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh25 = (*fresh25).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh26 = *S.offset(
            ((71 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh26 = (*fresh26).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh27 = *S.offset(
            ((71 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh27 = (*fresh27).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((9 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(9 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh28 = *S.offset(
            ((67 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh28 = (*fresh28).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh29 = *S.offset(
            ((71 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh29 = (*fresh29).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 9 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                        as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh30 = *S.offset(
            ((71 as ::core::ffi::c_int - 10 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh30 = (*fresh30).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 10 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((10 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(10 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh31 = *S.offset(
            ((67 as ::core::ffi::c_int - 10 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh31 = (*fresh31).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 10 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh32 = *S.offset(
            ((71 as ::core::ffi::c_int - 10 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh32 = (*fresh32).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 10 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh33 = *S.offset(
            ((71 as ::core::ffi::c_int - 11 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh33 = (*fresh33).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 11 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((11 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(11 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh34 = *S.offset(
            ((67 as ::core::ffi::c_int - 11 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh34 = (*fresh34).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 11 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh35 = *S.offset(
            ((71 as ::core::ffi::c_int - 11 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh35 = (*fresh35).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 11 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh36 = *S.offset(
            ((71 as ::core::ffi::c_int - 12 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh36 = (*fresh36).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 12 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((12 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(12 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh37 = *S.offset(
            ((67 as ::core::ffi::c_int - 12 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh37 = (*fresh37).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 12 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh38 = *S.offset(
            ((71 as ::core::ffi::c_int - 12 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh38 = (*fresh38).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 12 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 12 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh39 = *S.offset(
            ((71 as ::core::ffi::c_int - 13 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh39 = (*fresh39).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 13 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((13 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(13 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh40 = *S.offset(
            ((67 as ::core::ffi::c_int - 13 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh40 = (*fresh40).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 13 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh41 = *S.offset(
            ((71 as ::core::ffi::c_int - 13 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh41 = (*fresh41).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 13 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh42 = *S.offset(
            ((71 as ::core::ffi::c_int - 14 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh42 = (*fresh42).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 14 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((14 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(14 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh43 = *S.offset(
            ((67 as ::core::ffi::c_int - 14 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh43 = (*fresh43).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 14 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh44 = *S.offset(
            ((71 as ::core::ffi::c_int - 14 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh44 = (*fresh44).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        let ref mut fresh45 = *S.offset(
            ((71 as ::core::ffi::c_int - 15 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh45 = (*fresh45).wrapping_add(
            ((*S.offset(
                ((68 as ::core::ffi::c_int - 15 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 6 as ::core::ffi::c_int
                | *S.offset(
                    ((68 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 11 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((68 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 25 as ::core::ffi::c_int
                    | *S.offset(
                        ((68 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 25 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((68 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((69 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) ^ *S.offset(
                        ((70 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                )
                .wrapping_add(*W.offset((15 as ::core::ffi::c_int + i) as isize))
                .wrapping_add(Krnd[(15 as ::core::ffi::c_int + i) as usize]),
        );
        let ref mut fresh46 = *S.offset(
            ((67 as ::core::ffi::c_int - 15 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh46 = (*fresh46).wrapping_add(*S.offset(
            ((71 as ::core::ffi::c_int - 15 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        ));
        let ref mut fresh47 = *S.offset(
            ((71 as ::core::ffi::c_int - 15 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                as isize,
        );
        *fresh47 = (*fresh47).wrapping_add(
            ((*S.offset(
                ((64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int)
                    as isize,
            ) >> 2 as ::core::ffi::c_int
                | *S.offset(
                    ((64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) << 32 as ::core::ffi::c_int - 2 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 13 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int)
                ^ (*S.offset(
                    ((64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                        % 8 as ::core::ffi::c_int) as isize,
                ) >> 22 as ::core::ffi::c_int
                    | *S.offset(
                        ((64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) << 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int))
                .wrapping_add(
                    *S.offset(
                        ((64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & (*S.offset(
                        ((65 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) | *S.offset(
                        ((66 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    )) | *S.offset(
                        ((65 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ) & *S.offset(
                        ((66 as ::core::ffi::c_int - 15 as ::core::ffi::c_int)
                            % 8 as ::core::ffi::c_int) as isize,
                    ),
                ),
        );
        if i == 48 as ::core::ffi::c_int {
            break;
        }
        Y[0 as ::core::ffi::c_int as usize] = MSG4(
            Y[0 as ::core::ffi::c_int as usize],
            Y[1 as ::core::ffi::c_int as usize],
            Y[2 as ::core::ffi::c_int as usize],
            Y[3 as ::core::ffi::c_int as usize],
        );
        _mm_storeu_si128(
            W.offset((16 as ::core::ffi::c_int + i + 0 as ::core::ffi::c_int) as isize)
                as *mut uint32_t as *mut __m128i_u,
            Y[0 as ::core::ffi::c_int as usize],
        );
        Y[1 as ::core::ffi::c_int as usize] = MSG4(
            Y[1 as ::core::ffi::c_int as usize],
            Y[2 as ::core::ffi::c_int as usize],
            Y[3 as ::core::ffi::c_int as usize],
            Y[0 as ::core::ffi::c_int as usize],
        );
        _mm_storeu_si128(
            W.offset((16 as ::core::ffi::c_int + i + 4 as ::core::ffi::c_int) as isize)
                as *mut uint32_t as *mut __m128i_u,
            Y[1 as ::core::ffi::c_int as usize],
        );
        Y[2 as ::core::ffi::c_int as usize] = MSG4(
            Y[2 as ::core::ffi::c_int as usize],
            Y[3 as ::core::ffi::c_int as usize],
            Y[0 as ::core::ffi::c_int as usize],
            Y[1 as ::core::ffi::c_int as usize],
        );
        _mm_storeu_si128(
            W.offset((16 as ::core::ffi::c_int + i + 8 as ::core::ffi::c_int) as isize)
                as *mut uint32_t as *mut __m128i_u,
            Y[2 as ::core::ffi::c_int as usize],
        );
        Y[3 as ::core::ffi::c_int as usize] = MSG4(
            Y[3 as ::core::ffi::c_int as usize],
            Y[0 as ::core::ffi::c_int as usize],
            Y[1 as ::core::ffi::c_int as usize],
            Y[2 as ::core::ffi::c_int as usize],
        );
        _mm_storeu_si128(
            W.offset((16 as ::core::ffi::c_int + i + 12 as ::core::ffi::c_int) as isize)
                as *mut uint32_t as *mut __m128i_u,
            Y[3 as ::core::ffi::c_int as usize],
        );
        i += 16 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 8 as ::core::ffi::c_int {
        let ref mut fresh48 = *state.offset(i as isize);
        *fresh48 = (*fresh48).wrapping_add(*S.offset(i as isize));
        i += 1;
    }
}
