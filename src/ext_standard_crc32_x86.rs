#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, _mm_cvtsi32_si128, _mm_loadu_si128, _mm_move_epi64, _mm_setzero_si128,
    _mm_shuffle_epi8, _mm_slli_si128, _mm_xor_si128,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, _mm_cvtsi32_si128, _mm_loadu_si128, _mm_move_epi64, _mm_setzero_si128,
    _mm_shuffle_epi8, _mm_slli_si128, _mm_xor_si128,
};
// __m128i_u is the unaligned 128-bit vector type from emmintrin.h
// (typedef __m128i __m128i_u); c2rust skipped the typedef
// ("Unsupported type Vector"); alias of the already-imported
// __m128i (same as zend_operators.rs / ext_standard_url.rs).
pub type __m128i_u = __m128i;
extern "C" {
    fn zend_cpu_supports(feature: zend_cpu_feature) -> ::core::ffi::c_int;
    fn zend_cpu_supports_sse42() -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si128 {
    pub __v: __m128i_u,
}
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type X86_CRC32_TYPE = ::core::ffi::c_uint;
pub const X86_CRC32_MAX: X86_CRC32_TYPE = 3;
pub const X86_CRC32C: X86_CRC32_TYPE = 2;
pub const X86_CRC32B: X86_CRC32_TYPE = 1;
pub const X86_CRC32: X86_CRC32_TYPE = 0;
pub type crc32_pclmul_consts = _crc32_pclmul_bit_consts;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _crc32_pclmul_bit_consts {
    pub k1k2: [uint64_t; 2],
    pub k3k4: [uint64_t; 2],
    pub k5k6: [uint64_t; 2],
    pub uPx: [uint64_t; 2],
}
pub type zend_cpu_feature = _zend_cpu_feature;
pub type _zend_cpu_feature = ::core::ffi::c_uint;
pub const ZEND_CPU_FEATURE_TM: _zend_cpu_feature = 2684354560;
pub const ZEND_CPU_FEATURE_HT: _zend_cpu_feature = 2415919104;
pub const ZEND_CPU_FEATURE_SS: _zend_cpu_feature = 2281701376;
pub const ZEND_CPU_FEATURE_SSE2: _zend_cpu_feature = 2214592512;
pub const ZEND_CPU_FEATURE_SSE: _zend_cpu_feature = 2181038080;
pub const ZEND_CPU_FEATURE_FXSR: _zend_cpu_feature = 2164260864;
pub const ZEND_CPU_FEATURE_MMX: _zend_cpu_feature = 2155872256;
pub const ZEND_CPU_FEATURE_ACPI: _zend_cpu_feature = 2151677952;
pub const ZEND_CPU_FEATURE_DS: _zend_cpu_feature = 2149580800;
pub const ZEND_CPU_FEATURE_CLFLUSH: _zend_cpu_feature = 2148007936;
pub const ZEND_CPU_FEATURE_PN: _zend_cpu_feature = 2147745792;
pub const ZEND_CPU_FEATURE_PSE36: _zend_cpu_feature = 2147614720;
pub const ZEND_CPU_FEATURE_PAT: _zend_cpu_feature = 2147549184;
pub const ZEND_CPU_FEATURE_CMOV: _zend_cpu_feature = 2147516416;
pub const ZEND_CPU_FEATURE_MCA: _zend_cpu_feature = 2147500032;
pub const ZEND_CPU_FEATURE_PGE: _zend_cpu_feature = 2147491840;
pub const ZEND_CPU_FEATURE_MTRR: _zend_cpu_feature = 2147487744;
pub const ZEND_CPU_FEATURE_SEP: _zend_cpu_feature = 2147485696;
pub const ZEND_CPU_FEATURE_APIC: _zend_cpu_feature = 2147484160;
pub const ZEND_CPU_FEATURE_CX8: _zend_cpu_feature = 2147483904;
pub const ZEND_CPU_FEATURE_MCE: _zend_cpu_feature = 2147483776;
pub const ZEND_CPU_FEATURE_PAE: _zend_cpu_feature = 2147483712;
pub const ZEND_CPU_FEATURE_MSR: _zend_cpu_feature = 2147483680;
pub const ZEND_CPU_FEATURE_TSC: _zend_cpu_feature = 2147483664;
pub const ZEND_CPU_FEATURE_PSE: _zend_cpu_feature = 2147483656;
pub const ZEND_CPU_FEATURE_DE: _zend_cpu_feature = 2147483652;
pub const ZEND_CPU_FEATURE_VME: _zend_cpu_feature = 2147483650;
pub const ZEND_CPU_FEATURE_FPU: _zend_cpu_feature = 2147483649;
pub const ZEND_CPU_FEATURE_SHA: _zend_cpu_feature = 1610612736;
pub const ZEND_CPU_FEATURE_AVX512CD: _zend_cpu_feature = 1342177280;
pub const ZEND_CPU_FEATURE_AVX512DQ: _zend_cpu_feature = 1073872896;
pub const ZEND_CPU_FEATURE_AVX512F: _zend_cpu_feature = 1073807360;
pub const ZEND_CPU_FEATURE_AVX2: _zend_cpu_feature = 1073741856;
pub const ZEND_CPU_FEATURE_F16C: _zend_cpu_feature = 536870912;
pub const ZEND_CPU_FEATURE_AVX: _zend_cpu_feature = 268435456;
pub const ZEND_CPU_FEATURE_OSXSAVE: _zend_cpu_feature = 134217728;
pub const ZEND_CPU_FEATURE_XSAVE: _zend_cpu_feature = 67108864;
pub const ZEND_CPU_FEATURE_AES: _zend_cpu_feature = 33554432;
pub const ZEND_CPU_FEATURE_TSC_DEADLINE: _zend_cpu_feature = 16777216;
pub const ZEND_CPU_FEATURE_POPCNT: _zend_cpu_feature = 8388608;
pub const ZEND_CPU_FEATURE_MOVBE: _zend_cpu_feature = 4194304;
pub const ZEND_CPU_FEATURE_X2APIC: _zend_cpu_feature = 2097152;
pub const ZEND_CPU_FEATURE_SSE42: _zend_cpu_feature = 1048576;
pub const ZEND_CPU_FEATURE_SSE41: _zend_cpu_feature = 524288;
pub const ZEND_CPU_FEATURE_DCA: _zend_cpu_feature = 262144;
pub const ZEND_CPU_FEATURE_PCID: _zend_cpu_feature = 131072;
pub const ZEND_CPU_FEATURE_PDCM: _zend_cpu_feature = 32768;
pub const ZEND_CPU_FEATURE_XTPR: _zend_cpu_feature = 16384;
pub const ZEND_CPU_FEATURE_CX16: _zend_cpu_feature = 8192;
pub const ZEND_CPU_FEATURE_FMA: _zend_cpu_feature = 4096;
pub const ZEND_CPU_FEATURE_SDBG: _zend_cpu_feature = 2048;
pub const ZEND_CPU_FEATURE_CID: _zend_cpu_feature = 1024;
pub const ZEND_CPU_FEATURE_SSSE3: _zend_cpu_feature = 512;
pub const ZEND_CPU_FEATURE_TM2: _zend_cpu_feature = 256;
pub const ZEND_CPU_FEATURE_EST: _zend_cpu_feature = 128;
pub const ZEND_CPU_FEATURE_SMX: _zend_cpu_feature = 64;
pub const ZEND_CPU_FEATURE_VMX: _zend_cpu_feature = 32;
pub const ZEND_CPU_FEATURE_DSCPL: _zend_cpu_feature = 16;
pub const ZEND_CPU_FEATURE_MONITOR: _zend_cpu_feature = 8;
pub const ZEND_CPU_FEATURE_DTES64: _zend_cpu_feature = 4;
pub const ZEND_CPU_FEATURE_PCLMULQDQ: _zend_cpu_feature = 2;
pub const ZEND_CPU_FEATURE_SSE3: _zend_cpu_feature = 1;
static mut crc32_pclmul_consts_maps: [crc32_pclmul_consts; 3] = [
    _crc32_pclmul_bit_consts {
        k1k2: [
            0xe6228b11 as ::core::ffi::c_uint as uint64_t,
            0x8833794c as ::core::ffi::c_uint as uint64_t,
        ],
        k3k4: [
            0xe8a45605 as ::core::ffi::c_uint as uint64_t,
            0xc5b9cd4c as ::core::ffi::c_uint as uint64_t,
        ],
        k5k6: [
            0x490d678d as ::core::ffi::c_int as uint64_t,
            0xf200aa66 as ::core::ffi::c_uint as uint64_t,
        ],
        uPx: [
            0x104d101df as ::core::ffi::c_long as uint64_t,
            0x104c11db7 as ::core::ffi::c_long as uint64_t,
        ],
    },
    _crc32_pclmul_bit_consts {
        k1k2: [
            0x154442bd4 as ::core::ffi::c_long as uint64_t,
            0x1c6e41596 as ::core::ffi::c_long as uint64_t,
        ],
        k3k4: [
            0x1751997d0 as ::core::ffi::c_long as uint64_t,
            0xccaa009e as ::core::ffi::c_uint as uint64_t,
        ],
        k5k6: [
            0x163cd6124 as ::core::ffi::c_long as uint64_t,
            0x1db710640 as ::core::ffi::c_long as uint64_t,
        ],
        uPx: [
            0x1f7011641 as ::core::ffi::c_long as uint64_t,
            0x1db710641 as ::core::ffi::c_long as uint64_t,
        ],
    },
    _crc32_pclmul_bit_consts {
        k1k2: [
            0x740eef02 as ::core::ffi::c_int as uint64_t,
            0x9e4addf8 as ::core::ffi::c_uint as uint64_t,
        ],
        k3k4: [
            0xf20c0dfe as ::core::ffi::c_uint as uint64_t,
            0x14cd00bd6 as ::core::ffi::c_long as uint64_t,
        ],
        k5k6: [
            0xdd45aab8 as ::core::ffi::c_uint as uint64_t,
            0 as ::core::ffi::c_int as uint64_t,
        ],
        uPx: [
            0xdea713f1 as ::core::ffi::c_uint as uint64_t,
            0x105ec76f0 as ::core::ffi::c_long as uint64_t,
        ],
    },
];
static mut pclmul_shuf_mask_table: [uint8_t; 16] = [
    0xf as ::core::ffi::c_int as uint8_t,
    0xe as ::core::ffi::c_int as uint8_t,
    0xd as ::core::ffi::c_int as uint8_t,
    0xc as ::core::ffi::c_int as uint8_t,
    0xb as ::core::ffi::c_int as uint8_t,
    0xa as ::core::ffi::c_int as uint8_t,
    0x9 as ::core::ffi::c_int as uint8_t,
    0x8 as ::core::ffi::c_int as uint8_t,
    0x7 as ::core::ffi::c_int as uint8_t,
    0x6 as ::core::ffi::c_int as uint8_t,
    0x5 as ::core::ffi::c_int as uint8_t,
    0x4 as ::core::ffi::c_int as uint8_t,
    0x3 as ::core::ffi::c_int as uint8_t,
    0x2 as ::core::ffi::c_int as uint8_t,
    0x1 as ::core::ffi::c_int as uint8_t,
    0 as ::core::ffi::c_int as uint8_t,
];
pub const CRC32_FOLDING_BLOCK_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn crc32_sse42_pclmul_update(
    type_0: X86_CRC32_TYPE,
    crc: *mut uint32_t,
    p: *const ::core::ffi::c_uchar,
    nr: size_t,
) -> size_t {
    // Deliberate scalar fallback (round 11): the PCLMUL batch
    // functions (crc32_pclmul_batch / crc32_pclmul_reflected_batch)
    // could not be translated — c2rust fails on
    // __builtin_ia32_pclmulqdq128 ("Unimplemented builtin"), so
    // both were dropped. Returning 0 means "0 bytes processed by
    // SIMD", and php_crc32_bulk_update (crc32.c) then runs the
    // scalar table loop over the whole input — exactly the path C
    // takes on a CPU without PCLMUL. CRC results are identical;
    // only the acceleration is missing.
    let _ = (type_0, crc, p, nr);
    0 as size_t
}
unsafe extern "C" fn crc32_x86_simd_update_default(
    mut type_0: X86_CRC32_TYPE,
    mut crc: *mut uint32_t,
    mut p: *const ::core::ffi::c_uchar,
    mut nr: size_t,
) -> size_t {
    return 0 as size_t;
}
static mut crc32_x86_simd_ptr: Option<
    unsafe extern "C" fn(
        X86_CRC32_TYPE,
        *mut uint32_t,
        *const ::core::ffi::c_uchar,
        size_t,
    ) -> size_t,
> = unsafe {
    Some(
        crc32_x86_simd_update_default
            as unsafe extern "C" fn(
                X86_CRC32_TYPE,
                *mut uint32_t,
                *const ::core::ffi::c_uchar,
                size_t,
            ) -> size_t,
    )
};
#[no_mangle]
pub unsafe extern "C" fn crc32_x86_simd_update(
    mut type_0: X86_CRC32_TYPE,
    mut crc: *mut uint32_t,
    mut p: *const ::core::ffi::c_uchar,
    mut nr: size_t,
) -> size_t {
    return crc32_x86_simd_ptr.expect("non-null function pointer")(type_0, crc, p, nr);
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_crc32_x86_intrin(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if zend_cpu_supports_sse42() != 0 && zend_cpu_supports_pclmul() != 0 {
        crc32_x86_simd_ptr = Some(
            crc32_sse42_pclmul_update
                as unsafe extern "C" fn(
                    X86_CRC32_TYPE,
                    *mut uint32_t,
                    *const ::core::ffi::c_uchar,
                    size_t,
                ) -> size_t,
        )
            as Option<
                unsafe extern "C" fn(
                    X86_CRC32_TYPE,
                    *mut uint32_t,
                    *const ::core::ffi::c_uchar,
                    size_t,
                ) -> size_t,
            >;
    }
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn zend_cpu_supports_pclmul() -> ::core::ffi::c_int {
    return zend_cpu_supports(ZEND_CPU_FEATURE_PCLMULQDQ);
}
