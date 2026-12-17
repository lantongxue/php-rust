#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, _mm_xor_si128, _mm_loadu_si128, _mm_set_epi8, _mm_set1_epi8,
    _mm_storeu_si128, _mm_setzero_si128,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, _mm_xor_si128, _mm_loadu_si128, _mm_set_epi8, _mm_set1_epi8,
    _mm_storeu_si128, _mm_setzero_si128,
};
// c2rust skipped the __m128i_u typedef (Unsupported type Vector);
// the unaligned vector type is __m128i for these pointer-cast uses
// (round 529, after ext_mbstring_mbstring).
pub type __m128i_u = __m128i;
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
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
pub type BC_VECTOR = uint64_t;
pub const SWAR_ONES: size_t = (!(0 as ::core::ffi::c_int as size_t))
    .wrapping_div(0xff as size_t);
#[no_mangle]
pub unsafe extern "C" fn bc_copy_and_toggle_bcd(
    mut dest: *mut ::core::ffi::c_char,
    mut source: *const ::core::ffi::c_char,
    mut source_end: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let bulk_shift: size_t = SWAR_ONES.wrapping_mul('0' as i32 as size_t);
    let mut shift_vector: __m128i = _mm_set1_epi8('0' as i32 as ::core::ffi::c_char);
    while source.offset(::core::mem::size_of::<__m128i>() as usize as isize)
        <= source_end
    {
        let mut bytes: __m128i = _mm_loadu_si128(source as *const __m128i_u);
        bytes = _mm_xor_si128(bytes, shift_vector);
        _mm_storeu_si128(dest as *mut __m128i_u, bytes);
        source = source.offset(::core::mem::size_of::<__m128i>() as usize as isize);
        dest = dest.offset(::core::mem::size_of::<__m128i>() as usize as isize);
    }
    while source.offset(::core::mem::size_of::<size_t>() as usize as isize) <= source_end
    {
        let mut bytes_0: size_t = 0;
        memcpy(
            &raw mut bytes_0 as *mut ::core::ffi::c_void,
            source as *const ::core::ffi::c_void,
            ::core::mem::size_of::<size_t>() as size_t,
        );
        bytes_0 ^= bulk_shift;
        memcpy(
            dest as *mut ::core::ffi::c_void,
            &raw mut bytes_0 as *const ::core::ffi::c_void,
            ::core::mem::size_of::<size_t>() as size_t,
        );
        source = source.offset(::core::mem::size_of::<size_t>() as usize as isize);
        dest = dest.offset(::core::mem::size_of::<size_t>() as usize as isize);
    }
    while source < source_end {
        *dest = (*source as ::core::ffi::c_int ^ '0' as i32) as ::core::ffi::c_char;
        dest = dest.offset(1);
        source = source.offset(1);
    }
    return dest;
}
#[no_mangle]
pub unsafe extern "C" fn bc_parse_chunk_chars(
    mut str: *const ::core::ffi::c_char,
) -> BC_VECTOR {
    let mut tmp: BC_VECTOR = 0;
    memcpy(
        &raw mut tmp as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        ::core::mem::size_of::<BC_VECTOR>() as size_t,
    );
    let mut lower_digits: BC_VECTOR = (tmp & 0xf000f000f000f00 as BC_VECTOR)
        >> 8 as ::core::ffi::c_int;
    let mut upper_digits: BC_VECTOR = (tmp & 0xf000f000f000f as BC_VECTOR)
        .wrapping_mul(10 as BC_VECTOR);
    tmp = lower_digits.wrapping_add(upper_digits);
    lower_digits = (tmp & 0xff000000ff0000 as BC_VECTOR) >> 16 as ::core::ffi::c_int;
    upper_digits = (tmp & 0xff000000ff as BC_VECTOR).wrapping_mul(100 as BC_VECTOR);
    tmp = lower_digits.wrapping_add(upper_digits);
    lower_digits = (tmp & 0xffff00000000 as BC_VECTOR) >> 32 as ::core::ffi::c_int;
    upper_digits = (tmp & 0xffff as BC_VECTOR).wrapping_mul(10000 as BC_VECTOR);
    return lower_digits.wrapping_add(upper_digits);
}
static mut LUT: [::core::ffi::c_uchar; 100] = [
    (0 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (0 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (0 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (0 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (0 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (0 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (0 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (0 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (0 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (1 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (2 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (3 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (4 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (5 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (6 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (7 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (8 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (4 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (5 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (6 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (7 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (8 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
    (9 as ::core::ffi::c_int | (9 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar,
];
#[inline]
unsafe extern "C" fn bc_expand_lut(
    mut c: ::core::ffi::c_uchar,
) -> ::core::ffi::c_ushort {
    return (c as ::core::ffi::c_int & 0xf as ::core::ffi::c_int
        | (c as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int) as ::core::ffi::c_ushort;
}
#[no_mangle]
pub unsafe extern "C" fn bc_write_bcd_representation(
    mut value: uint32_t,
    mut str: *mut ::core::ffi::c_char,
) {
    let mut upper: uint32_t = value.wrapping_div(100 as uint32_t);
    let mut lower: uint32_t = value.wrapping_rem(100 as uint32_t);
    let mut digits: uint32_t = ((bc_expand_lut(LUT[lower as usize])
        as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
        | bc_expand_lut(LUT[upper as usize]) as ::core::ffi::c_int) as uint32_t;
    memcpy(
        str as *mut ::core::ffi::c_void,
        &raw mut digits as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
}
