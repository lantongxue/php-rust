#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, __m256i, _mm256_alignr_epi8, _mm256_and_si256, _mm256_castsi256_si128,
    _mm256_cmpeq_epi16, _mm256_cmpeq_epi32, _mm256_cvtepu16_epi32, _mm256_loadu_si256,
    _mm256_movemask_epi8, _mm256_permute2x128_si256, _mm256_set1_epi16, _mm256_set1_epi32,
    _mm256_set_epi16, _mm256_set_epi32, _mm256_set_epi8, _mm256_setzero_si256, _mm256_shuffle_epi8,
    _mm256_storeu_si256, _mm_storeu_si128,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, __m256i, _mm256_alignr_epi8, _mm256_and_si256, _mm256_castsi256_si128,
    _mm256_cmpeq_epi16, _mm256_cmpeq_epi32, _mm256_cvtepu16_epi32, _mm256_loadu_si256,
    _mm256_movemask_epi8, _mm256_permute2x128_si256, _mm256_set1_epi16, _mm256_set1_epi32,
    _mm256_set_epi16, _mm256_set_epi32, _mm256_set_epi8, _mm256_setzero_si256, _mm256_shuffle_epi8,
    _mm256_storeu_si256, _mm_storeu_si128,
};
// c2rust skipped the `__m128i_u` / `__m256i_u` typedefs (Unsupported
// type Vector), but the translated AVX2 bodies use them as cast targets
// for `_mm_storeu_si128` and in the packed `__storeu_si128` /
// `__loadu_si256` / `__storeu_si256` structs. The unaligned vector types
// are the aligned `__m128i` / `__m256i` (imported from core::arch::x86_64
// above) for these pointer-cast uses.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub type __m128i_u = __m128i;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub type __m256i_u = __m256i;

extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    fn mbfl_filt_conv_illegal_output(
        c: ::core::ffi::c_int,
        filter: *mut mbfl_convert_filter,
    ) -> ::core::ffi::c_int;
    fn mbfl_filt_conv_common_ctor(filter: *mut mbfl_convert_filter);
    fn mbfl_filt_conv_common_flush(filter: *mut mbfl_convert_filter) -> ::core::ffi::c_int;
    fn mb_illegal_output(bad_cp: uint32_t, fn_0: mb_from_wchar_fn, buf: *mut mb_convert_buf);
}
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type size_t = usize;
pub type zend_ulong = uint64_t;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __storeu_si128 {
    pub __v: __m128i_u,
}
pub type zend_uchar = ::core::ffi::c_uchar;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub type_info: uint32_t,
}
pub type mbfl_no_encoding = ::core::ffi::c_int;
pub const mbfl_no_encoding_charset_max: mbfl_no_encoding = 82;
pub const mbfl_no_encoding_cp50222: mbfl_no_encoding = 81;
pub const mbfl_no_encoding_cp50221: mbfl_no_encoding = 80;
pub const mbfl_no_encoding_cp50220: mbfl_no_encoding = 79;
pub const mbfl_no_encoding_cp850: mbfl_no_encoding = 78;
pub const mbfl_no_encoding_armscii8: mbfl_no_encoding = 77;
pub const mbfl_no_encoding_8859_16: mbfl_no_encoding = 76;
pub const mbfl_no_encoding_koi8u: mbfl_no_encoding = 75;
pub const mbfl_no_encoding_koi8r: mbfl_no_encoding = 74;
pub const mbfl_no_encoding_cp866: mbfl_no_encoding = 73;
pub const mbfl_no_encoding_cp1251: mbfl_no_encoding = 72;
pub const mbfl_no_encoding_hz: mbfl_no_encoding = 71;
pub const mbfl_no_encoding_uhc: mbfl_no_encoding = 70;
pub const mbfl_no_encoding_2022kr: mbfl_no_encoding = 69;
pub const mbfl_no_encoding_euc_kr: mbfl_no_encoding = 68;
pub const mbfl_no_encoding_cp950: mbfl_no_encoding = 67;
pub const mbfl_no_encoding_big5: mbfl_no_encoding = 66;
pub const mbfl_no_encoding_euc_tw: mbfl_no_encoding = 65;
pub const mbfl_no_encoding_cp936: mbfl_no_encoding = 64;
pub const mbfl_no_encoding_euc_cn: mbfl_no_encoding = 63;
pub const mbfl_no_encoding_8859_15: mbfl_no_encoding = 62;
pub const mbfl_no_encoding_8859_14: mbfl_no_encoding = 61;
pub const mbfl_no_encoding_8859_13: mbfl_no_encoding = 60;
pub const mbfl_no_encoding_8859_10: mbfl_no_encoding = 59;
pub const mbfl_no_encoding_8859_9: mbfl_no_encoding = 58;
pub const mbfl_no_encoding_8859_8: mbfl_no_encoding = 57;
pub const mbfl_no_encoding_8859_7: mbfl_no_encoding = 56;
pub const mbfl_no_encoding_8859_6: mbfl_no_encoding = 55;
pub const mbfl_no_encoding_8859_5: mbfl_no_encoding = 54;
pub const mbfl_no_encoding_8859_4: mbfl_no_encoding = 53;
pub const mbfl_no_encoding_8859_3: mbfl_no_encoding = 52;
pub const mbfl_no_encoding_8859_2: mbfl_no_encoding = 51;
pub const mbfl_no_encoding_8859_1: mbfl_no_encoding = 50;
pub const mbfl_no_encoding_cp1254: mbfl_no_encoding = 49;
pub const mbfl_no_encoding_cp1252: mbfl_no_encoding = 48;
pub const mbfl_no_encoding_gb18030_2022: mbfl_no_encoding = 47;
pub const mbfl_no_encoding_gb18030: mbfl_no_encoding = 46;
pub const mbfl_no_encoding_2022jpms: mbfl_no_encoding = 45;
pub const mbfl_no_encoding_2022jp_kddi: mbfl_no_encoding = 44;
pub const mbfl_no_encoding_2022jp_2004: mbfl_no_encoding = 43;
pub const mbfl_no_encoding_2022jp: mbfl_no_encoding = 42;
pub const mbfl_no_encoding_jis: mbfl_no_encoding = 41;
pub const mbfl_no_encoding_cp51932: mbfl_no_encoding = 40;
pub const mbfl_no_encoding_sjiswin: mbfl_no_encoding = 39;
pub const mbfl_no_encoding_cp932: mbfl_no_encoding = 38;
pub const mbfl_no_encoding_sjis2004: mbfl_no_encoding = 37;
pub const mbfl_no_encoding_sjis_mac: mbfl_no_encoding = 36;
pub const mbfl_no_encoding_sjis_sb: mbfl_no_encoding = 35;
pub const mbfl_no_encoding_sjis_kddi: mbfl_no_encoding = 34;
pub const mbfl_no_encoding_sjis_docomo: mbfl_no_encoding = 33;
pub const mbfl_no_encoding_eucjp_win: mbfl_no_encoding = 32;
pub const mbfl_no_encoding_sjis: mbfl_no_encoding = 31;
pub const mbfl_no_encoding_eucjp2004: mbfl_no_encoding = 30;
pub const mbfl_no_encoding_euc_jp: mbfl_no_encoding = 29;
pub const mbfl_no_encoding_ascii: mbfl_no_encoding = 28;
pub const mbfl_no_encoding_utf7imap: mbfl_no_encoding = 27;
pub const mbfl_no_encoding_utf7: mbfl_no_encoding = 26;
pub const mbfl_no_encoding_utf8_sb: mbfl_no_encoding = 25;
pub const mbfl_no_encoding_utf8_kddi_b: mbfl_no_encoding = 24;
pub const mbfl_no_encoding_utf8_kddi_a: mbfl_no_encoding = 23;
pub const mbfl_no_encoding_utf8_docomo: mbfl_no_encoding = 22;
pub const mbfl_no_encoding_utf8: mbfl_no_encoding = 21;
pub const mbfl_no_encoding_utf16le: mbfl_no_encoding = 20;
pub const mbfl_no_encoding_utf16be: mbfl_no_encoding = 19;
pub const mbfl_no_encoding_utf16: mbfl_no_encoding = 18;
pub const mbfl_no_encoding_utf32le: mbfl_no_encoding = 17;
pub const mbfl_no_encoding_utf32be: mbfl_no_encoding = 16;
pub const mbfl_no_encoding_utf32: mbfl_no_encoding = 15;
pub const mbfl_no_encoding_ucs2le: mbfl_no_encoding = 14;
pub const mbfl_no_encoding_ucs2be: mbfl_no_encoding = 13;
pub const mbfl_no_encoding_ucs2: mbfl_no_encoding = 12;
pub const mbfl_no_encoding_ucs4le: mbfl_no_encoding = 11;
pub const mbfl_no_encoding_ucs4be: mbfl_no_encoding = 10;
pub const mbfl_no_encoding_ucs4: mbfl_no_encoding = 9;
pub const mbfl_no_encoding_charset_min: mbfl_no_encoding = 8;
pub const mbfl_no_encoding_8bit: mbfl_no_encoding = 7;
pub const mbfl_no_encoding_7bit: mbfl_no_encoding = 6;
pub const mbfl_no_encoding_qprint: mbfl_no_encoding = 5;
pub const mbfl_no_encoding_html_ent: mbfl_no_encoding = 4;
pub const mbfl_no_encoding_uuencode: mbfl_no_encoding = 3;
pub const mbfl_no_encoding_base64: mbfl_no_encoding = 2;
pub const mbfl_no_encoding_wchar: mbfl_no_encoding = 1;
pub const mbfl_no_encoding_pass: mbfl_no_encoding = 0;
pub const mbfl_no_encoding_invalid: mbfl_no_encoding = -1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_convert_filter {
    pub filter_dtor: Option<unsafe extern "C" fn(*mut mbfl_convert_filter) -> ()>,
    pub filter_copy:
        Option<unsafe extern "C" fn(*mut mbfl_convert_filter, *mut mbfl_convert_filter) -> ()>,
    pub filter_function: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *mut mbfl_convert_filter) -> ::core::ffi::c_int,
    >,
    pub filter_flush: filter_flush_t,
    pub output_function: output_function_t,
    pub flush_function: flush_function_t,
    pub data: *mut ::core::ffi::c_void,
    pub status: ::core::ffi::c_int,
    pub cache: ::core::ffi::c_int,
    pub from: *const mbfl_encoding,
    pub to: *const mbfl_encoding,
    pub illegal_mode: ::core::ffi::c_int,
    pub illegal_substchar: uint32_t,
    pub num_illegalchar: size_t,
    pub opaque: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mbfl_encoding {
    pub no_encoding: mbfl_no_encoding,
    pub name: *const ::core::ffi::c_char,
    pub mime_name: *const ::core::ffi::c_char,
    pub aliases: *mut *const ::core::ffi::c_char,
    pub mblen_table: *const ::core::ffi::c_uchar,
    pub flag: ::core::ffi::c_uint,
    pub input_filter: *const mbfl_convert_vtbl,
    pub output_filter: *const mbfl_convert_vtbl,
    pub to_wchar: mb_to_wchar_fn,
    pub from_wchar: mb_from_wchar_fn,
    pub check: mb_check_fn,
    pub cut: mb_cut_fn,
}
pub type mb_cut_fn = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_uchar,
        size_t,
        size_t,
        *mut ::core::ffi::c_uchar,
    ) -> *mut zend_string,
>;
pub type mb_check_fn = Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, size_t) -> bool>;
pub type mb_from_wchar_fn =
    Option<unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mb_convert_buf {
    pub out: *mut ::core::ffi::c_uchar,
    pub limit: *mut ::core::ffi::c_uchar,
    pub state: uint32_t,
    pub errors: uint32_t,
    pub replacement_char: uint32_t,
    pub error_mode: ::core::ffi::c_uint,
    pub str_0: *mut zend_string,
}
pub type mb_to_wchar_fn = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *mut uint32_t,
        size_t,
        *mut ::core::ffi::c_uint,
    ) -> size_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mbfl_convert_vtbl {
    pub from: mbfl_no_encoding,
    pub to: mbfl_no_encoding,
    pub filter_ctor: Option<unsafe extern "C" fn(*mut _mbfl_convert_filter) -> ()>,
    pub filter_dtor: Option<unsafe extern "C" fn(*mut _mbfl_convert_filter) -> ()>,
    pub filter_function: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *mut _mbfl_convert_filter) -> ::core::ffi::c_int,
    >,
    pub filter_flush: Option<unsafe extern "C" fn(*mut _mbfl_convert_filter) -> ::core::ffi::c_int>,
    pub filter_copy:
        Option<unsafe extern "C" fn(*mut _mbfl_convert_filter, *mut _mbfl_convert_filter) -> ()>,
}
pub type flush_function_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int>;
pub type output_function_t = Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type filter_flush_t =
    Option<unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int>;
pub type mbfl_convert_filter = _mbfl_convert_filter;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si256 {
    pub __v: __m256i_u,
}
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __storeu_si256 {
    pub __v: __m256i_u,
}
#[inline(always)]
unsafe extern "C" fn zend_ulong_ntz(mut num: zend_ulong) -> ::core::ffi::c_int {
    return num.trailing_zeros() as i32;
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible);
    } else if php_zend_type_core::value_is_zero(len) {
        return zend_empty_string;
    } else {
        return zend_one_char_string[*str as zend_uchar as usize];
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_init_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_string {
    return zend_string_finit_fast(str, len, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline]
unsafe extern "C" fn mb_convert_buf_ensure(
    mut buf: *mut mb_convert_buf,
    mut out: *mut *mut ::core::ffi::c_uchar,
    mut limit: *mut *mut ::core::ffi::c_uchar,
    mut needed: size_t,
) -> zend_result {
    if ((*limit).offset_from(*out) as ::core::ffi::c_long as size_t) < needed {
        let mut oldsize: size_t = (*limit).offset_from(
            &raw mut (*(*buf).str_0).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        ) as ::core::ffi::c_long as size_t;
        let mut newsize: size_t = oldsize.wrapping_add(
            (if oldsize >> 1 as ::core::ffi::c_int > needed {
                oldsize >> 1 as ::core::ffi::c_int
            } else {
                needed
            }),
        );
        let mut newstr: *mut zend_string = (if 1 as ::core::ffi::c_int != 0 {
            _safe_ferealloc(
                (*buf).str_0 as *mut ::core::ffi::c_void,
                1 as size_t,
                newsize,
                (24 as size_t)
                    .wrapping_add(0 as size_t)
                    .wrapping_add(1 as size_t),
            )
        } else {
            _safe_erealloc(
                (*buf).str_0 as *mut ::core::ffi::c_void,
                1 as size_t,
                newsize,
                (24 as size_t)
                    .wrapping_add(0 as size_t)
                    .wrapping_add(1 as size_t),
            )
        }) as *mut zend_string;
        if php_zend_type_core::ptr_is_absent(newstr.is_null()) {
            (*buf).out = *out;
            (*buf).limit = *limit;
            return FAILURE;
        }
        *out = (&raw mut (*newstr).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
            .offset((*out).offset_from(
                &raw mut (*(*buf).str_0).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_uchar,
            ) as ::core::ffi::c_long as isize);
        *limit = (&raw mut (*newstr).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
            .offset(newsize as isize);
        (*buf).str_0 = newstr;
    }
    return SUCCESS;
}
#[inline]
unsafe extern "C" fn mb_convert_buf_add2(
    mut out: *mut ::core::ffi::c_uchar,
    mut c1: ::core::ffi::c_char,
    mut c2: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    let fresh0 = out;
    out = out.offset(1);
    *fresh0 = c1 as ::core::ffi::c_uchar;
    let fresh1 = out;
    out = out.offset(1);
    *fresh1 = c2 as ::core::ffi::c_uchar;
    return out;
}
#[inline]
unsafe extern "C" fn mb_convert_buf_add4(
    mut out: *mut ::core::ffi::c_uchar,
    mut c1: ::core::ffi::c_char,
    mut c2: ::core::ffi::c_char,
    mut c3: ::core::ffi::c_char,
    mut c4: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    let fresh2 = out;
    out = out.offset(1);
    *fresh2 = c1 as ::core::ffi::c_uchar;
    let fresh3 = out;
    out = out.offset(1);
    *fresh3 = c2 as ::core::ffi::c_uchar;
    let fresh4 = out;
    out = out.offset(1);
    *fresh4 = c3 as ::core::ffi::c_uchar;
    let fresh5 = out;
    out = out.offset(1);
    *fresh5 = c4 as ::core::ffi::c_uchar;
    return out;
}
static mut utf16be_to_wchar_ptr: mb_to_wchar_fn = None;
static mut wchar_to_utf16be_ptr: mb_from_wchar_fn = None;
static mut utf16le_to_wchar_ptr: mb_to_wchar_fn = None;
static mut wchar_to_utf16le_ptr: mb_from_wchar_fn = None;
// `mb_utf16be_to_wchar_avx2` / `mb_utf16le_to_wchar_avx2` failed to
// translate (Unimplemented builtin `__builtin_ia32_extract128i256`).
// Hand-written scalar fallbacks (round 36): they delegate to the
// translated `_default` implementations — behavior-identical conversion,
// no AVX2. Same deliberate-scalar-fallback precedent as round 11's
// base64 AVX512 entry points.
#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn mb_utf16be_to_wchar_avx2(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return mb_utf16be_to_wchar_default(in_0, in_len, buf, bufsize, state);
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn mb_utf16le_to_wchar_avx2(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return mb_utf16le_to_wchar_default(in_0, in_len, buf, bufsize, state);
}

unsafe extern "C" fn mb_utf16be_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return utf16be_to_wchar_ptr.expect("non-null function pointer")(
        in_0,
        in_len,
        buf,
        bufsize,
        ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    );
}
unsafe extern "C" fn mb_wchar_to_utf16be(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    wchar_to_utf16be_ptr.expect("non-null function pointer")(in_0, len, buf, end);
}
unsafe extern "C" fn mb_utf16le_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return utf16le_to_wchar_ptr.expect("non-null function pointer")(
        in_0,
        in_len,
        buf,
        bufsize,
        ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    );
}
unsafe extern "C" fn mb_wchar_to_utf16le(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    wchar_to_utf16le_ptr.expect("non-null function pointer")(in_0, len, buf, end);
}
#[no_mangle]
pub unsafe extern "C" fn init_convert_utf16() {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        utf16be_to_wchar_ptr = Some(
            mb_utf16be_to_wchar_avx2
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ) as mb_to_wchar_fn;
        wchar_to_utf16be_ptr = Some(
            mb_wchar_to_utf16be_avx2
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ) as mb_from_wchar_fn;
        utf16le_to_wchar_ptr = Some(
            mb_utf16le_to_wchar_avx2
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ) as mb_to_wchar_fn;
        wchar_to_utf16le_ptr = Some(
            mb_wchar_to_utf16le_avx2
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ) as mb_from_wchar_fn;
        return;
    }
    {
        utf16be_to_wchar_ptr = Some(
            mb_utf16be_to_wchar_default
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ) as mb_to_wchar_fn;
        wchar_to_utf16be_ptr = Some(
            mb_wchar_to_utf16be_default
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ) as mb_from_wchar_fn;
        utf16le_to_wchar_ptr = Some(
            mb_utf16le_to_wchar_default
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ) as mb_to_wchar_fn;
        wchar_to_utf16le_ptr = Some(
            mb_wchar_to_utf16le_default
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ) as mb_from_wchar_fn;
    };
}
static mut mbfl_encoding_utf16_aliases: [*const ::core::ffi::c_char; 2] = [
    b"utf16\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub static mut mbfl_encoding_utf16: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_utf16,
        name: b"UTF-16\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UTF-16\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_utf16_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: 0 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_utf16_wchar,
        output_filter: &raw const vtbl_wchar_utf16,
        to_wchar: Some(
            mb_utf16_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_utf16be
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: Some(
            mb_cut_utf16
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_uchar,
                    size_t,
                    size_t,
                    *mut ::core::ffi::c_uchar,
                ) -> *mut zend_string,
        ),
    }
};
#[no_mangle]
pub static mut mbfl_encoding_utf16be: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_utf16be,
        name: b"UTF-16BE\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UTF-16BE\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: ::core::ptr::null::<*const ::core::ffi::c_char>()
            as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: 0 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_utf16be_wchar,
        output_filter: &raw const vtbl_wchar_utf16be,
        to_wchar: Some(
            mb_utf16be_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_utf16be
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: Some(
            mb_cut_utf16be
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_uchar,
                    size_t,
                    size_t,
                    *mut ::core::ffi::c_uchar,
                ) -> *mut zend_string,
        ),
    }
};
#[no_mangle]
pub static mut mbfl_encoding_utf16le: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_utf16le,
        name: b"UTF-16LE\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UTF-16LE\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: ::core::ptr::null::<*const ::core::ffi::c_char>()
            as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: 0 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_utf16le_wchar,
        output_filter: &raw const vtbl_wchar_utf16le,
        to_wchar: Some(
            mb_utf16le_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_utf16le
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: Some(
            mb_cut_utf16le
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_uchar,
                    size_t,
                    size_t,
                    *mut ::core::ffi::c_uchar,
                ) -> *mut zend_string,
        ),
    }
};
#[no_mangle]
pub static mut vtbl_utf16_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_utf16,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_utf16_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_utf16_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_utf16: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_utf16,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_utf16be
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_common_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_utf16be_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_utf16be,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_utf16be_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_utf16_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_utf16be: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_utf16be,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_utf16be
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_common_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_utf16le_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_utf16le,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_utf16le_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_utf16_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_utf16le: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_utf16le,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_utf16le
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_common_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_utf16_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if (*filter).status == 0 as ::core::ffi::c_int {
        (*filter).cache = c & 0xff as ::core::ffi::c_int;
        (*filter).status = 1 as ::core::ffi::c_int;
    } else {
        let mut n: ::core::ffi::c_int =
            (*filter).cache << 8 as ::core::ffi::c_int | c & 0xff as ::core::ffi::c_int;
        (*filter).status = 0 as ::core::ffi::c_int;
        (*filter).cache = (*filter).status;
        if n == 0xfffe as ::core::ffi::c_int {
            (*filter).filter_function = Some(
                mbfl_filt_conv_utf16le_wchar
                    as unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut mbfl_convert_filter,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut mbfl_convert_filter,
                    ) -> ::core::ffi::c_int,
                >;
        } else {
            (*filter).filter_function = Some(
                mbfl_filt_conv_utf16be_wchar
                    as unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut mbfl_convert_filter,
                    ) -> ::core::ffi::c_int,
            )
                as Option<
                    unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut mbfl_convert_filter,
                    ) -> ::core::ffi::c_int,
                >;
            if n >= 0xd800 as ::core::ffi::c_int && n <= 0xdbff as ::core::ffi::c_int {
                (*filter).cache = n & 0x3ff as ::core::ffi::c_int;
                (*filter).status = 2 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_int;
            } else if n >= 0xdc00 as ::core::ffi::c_int && n <= 0xdfff as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    -(1 as ::core::ffi::c_int), (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else if n != 0xfeff as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(n, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_utf16be_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    match (*filter).status {
        0 => {
            (*filter).cache = c & 0xff as ::core::ffi::c_int;
            (*filter).status = 1 as ::core::ffi::c_int;
        }
        1 => {
            n = (*filter).cache << 8 as ::core::ffi::c_int | c & 0xff as ::core::ffi::c_int;
            if n >= 0xd800 as ::core::ffi::c_int && n <= 0xdbff as ::core::ffi::c_int {
                (*filter).cache = n & 0x3ff as ::core::ffi::c_int;
                (*filter).status = 2 as ::core::ffi::c_int;
            } else if n >= 0xdc00 as ::core::ffi::c_int && n <= 0xdfff as ::core::ffi::c_int {
                (*filter).status = 0 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    -(1 as ::core::ffi::c_int), (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else {
                (*filter).status = 0 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(n, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
        2 => {
            (*filter).cache =
                (*filter).cache << 8 as ::core::ffi::c_int | c & 0xff as ::core::ffi::c_int;
            (*filter).status = 3 as ::core::ffi::c_int;
        }
        3 => {
            n = ((*filter).cache & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | c & 0xff as ::core::ffi::c_int;
            if n >= 0xd800 as ::core::ffi::c_int && n <= 0xdbff as ::core::ffi::c_int {
                (*filter).cache = n & 0x3ff as ::core::ffi::c_int;
                (*filter).status = 2 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    -(1 as ::core::ffi::c_int), (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else if n >= 0xdc00 as ::core::ffi::c_int && n <= 0xdfff as ::core::ffi::c_int {
                (*filter).status = 0 as ::core::ffi::c_int;
                n = (((*filter).cache & 0x3ff00 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    + (n & 0x3ff as ::core::ffi::c_int)
                    + 0x10000 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(n, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else {
                (*filter).status = 0 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    -(1 as ::core::ffi::c_int), (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(n, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_wchar_utf16be(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    if c >= 0 as ::core::ffi::c_int && c < MBFL_WCSPLANE_UCS2MAX {
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            c >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
            (*filter).data,
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            c & 0xff as ::core::ffi::c_int, (*filter).data
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if c >= MBFL_WCSPLANE_SUPMIN && c < MBFL_WCSPLANE_SUPMAX {
        n = (c >> 10 as ::core::ffi::c_int) - 0x40 as ::core::ffi::c_int
            | 0xd800 as ::core::ffi::c_int;
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            n >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
            (*filter).data,
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            n & 0xff as ::core::ffi::c_int, (*filter).data
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        n = c & 0x3ff as ::core::ffi::c_int | 0xdc00 as ::core::ffi::c_int;
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            n >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
            (*filter).data,
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            n & 0xff as ::core::ffi::c_int, (*filter).data
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_utf16le_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    match (*filter).status {
        0 => {
            (*filter).cache = c & 0xff as ::core::ffi::c_int;
            (*filter).status = 1 as ::core::ffi::c_int;
        }
        1 => {
            if c & 0xfc as ::core::ffi::c_int == 0xd8 as ::core::ffi::c_int {
                (*filter).cache += (c & 0x3 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
                (*filter).status = 2 as ::core::ffi::c_int;
            } else if c & 0xfc as ::core::ffi::c_int == 0xdc as ::core::ffi::c_int {
                (*filter).status = 0 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    -(1 as ::core::ffi::c_int), (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else {
                (*filter).status = 0 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    (*filter).cache + ((c & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int),
                    (*filter).data,
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
        2 => {
            (*filter).cache =
                ((*filter).cache << 10 as ::core::ffi::c_int) + (c & 0xff as ::core::ffi::c_int);
            (*filter).status = 3 as ::core::ffi::c_int;
        }
        3 => {
            n = (*filter).cache & 0xff as ::core::ffi::c_int
                | (c & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
            if n >= 0xd800 as ::core::ffi::c_int && n <= 0xdbff as ::core::ffi::c_int {
                (*filter).cache = n & 0x3ff as ::core::ffi::c_int;
                (*filter).status = 2 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    -(1 as ::core::ffi::c_int), (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else if n >= 0xdc00 as ::core::ffi::c_int && n <= 0xdfff as ::core::ffi::c_int {
                n = (*filter).cache
                    + ((c & 0x3 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                    + 0x10000 as ::core::ffi::c_int;
                (*filter).status = 0 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(n, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else {
                (*filter).status = 0 as ::core::ffi::c_int;
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    -(1 as ::core::ffi::c_int), (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(n, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_wchar_utf16le(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    if c >= 0 as ::core::ffi::c_int && c < MBFL_WCSPLANE_UCS2MAX {
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            c & 0xff as ::core::ffi::c_int, (*filter).data
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            c >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
            (*filter).data,
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if c >= MBFL_WCSPLANE_SUPMIN && c < MBFL_WCSPLANE_SUPMAX {
        n = (c >> 10 as ::core::ffi::c_int) - 0x40 as ::core::ffi::c_int
            | 0xd800 as ::core::ffi::c_int;
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            n & 0xff as ::core::ffi::c_int, (*filter).data
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            n >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
            (*filter).data,
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        n = c & 0x3ff as ::core::ffi::c_int | 0xdc00 as ::core::ffi::c_int;
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            n & 0xff as ::core::ffi::c_int, (*filter).data
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            n >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
            (*filter).data,
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_utf16_wchar_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*filter).status) {
        (*filter).status = 0 as ::core::ffi::c_int;
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(-(1 as ::core::ffi::c_int), (*filter).data)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if (*filter).flush_function.is_some() {
        Some((*filter).flush_function.expect("non-null function pointer"))
            .expect("non-null function pointer")((*filter).data);
    }
    return 0 as ::core::ffi::c_int;
}
pub const DETECTED_BE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DETECTED_LE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
unsafe extern "C" fn mb_utf16_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    if *state == DETECTED_BE as ::core::ffi::c_uint {
        return mb_utf16be_to_wchar(
            in_0,
            in_len,
            buf,
            bufsize,
            ::core::ptr::null_mut::<::core::ffi::c_uint>(),
        );
    } else if *state == DETECTED_LE as ::core::ffi::c_uint {
        return mb_utf16le_to_wchar(
            in_0,
            in_len,
            buf,
            bufsize,
            ::core::ptr::null_mut::<::core::ffi::c_uint>(),
        );
    } else if *in_len >= 2 as size_t {
        let mut p: *mut ::core::ffi::c_uchar = *in_0;
        let fresh6 = p;
        p = p.offset(1);
        let mut c1: ::core::ffi::c_uchar = *fresh6;
        let fresh7 = p;
        p = p.offset(1);
        let mut c2: ::core::ffi::c_uchar = *fresh7;
        let mut n: uint16_t = ((c1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | c2 as ::core::ffi::c_int) as uint16_t;
        if n as ::core::ffi::c_int == 0xfffe as ::core::ffi::c_int {
            *in_0 = p;
            *in_len = (*in_len).wrapping_sub(2 as size_t);
            *state = DETECTED_LE as ::core::ffi::c_uint;
            return mb_utf16le_to_wchar(
                in_0,
                in_len,
                buf,
                bufsize,
                ::core::ptr::null_mut::<::core::ffi::c_uint>(),
            );
        }
        if n as ::core::ffi::c_int == 0xfeff as ::core::ffi::c_int {
            *in_0 = p;
            *in_len = (*in_len).wrapping_sub(2 as size_t);
        }
    }
    *state = DETECTED_BE as ::core::ffi::c_uint;
    return mb_utf16be_to_wchar(
        in_0,
        in_len,
        buf,
        bufsize,
        ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    );
}
unsafe extern "C" fn mb_utf16be_to_wchar_default(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    let mut p: *mut ::core::ffi::c_uchar = *in_0;
    let mut e: *mut ::core::ffi::c_uchar =
        p.offset((*in_len & !(1 as ::core::ffi::c_int) as size_t) as isize);
    let mut out: *mut uint32_t = buf;
    let mut limit: *mut uint32_t = buf
        .offset(bufsize as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while p < e && out < limit {
        let fresh24 = p;
        p = p.offset(1);
        let mut c1: ::core::ffi::c_uchar = *fresh24;
        let fresh25 = p;
        p = p.offset(1);
        let mut c2: ::core::ffi::c_uchar = *fresh25;
        let mut n: uint16_t = ((c1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | c2 as ::core::ffi::c_int) as uint16_t;
        if n as ::core::ffi::c_int >= 0xd800 as ::core::ffi::c_int
            && n as ::core::ffi::c_int <= 0xdbff as ::core::ffi::c_int
        {
            if p < e {
                let fresh26 = p;
                p = p.offset(1);
                let mut c3: ::core::ffi::c_uchar = *fresh26;
                let fresh27 = p;
                p = p.offset(1);
                let mut c4: ::core::ffi::c_uchar = *fresh27;
                let mut n2: uint16_t = ((c3 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | c4 as ::core::ffi::c_int) as uint16_t;
                if n2 as ::core::ffi::c_int >= 0xd800 as ::core::ffi::c_int
                    && n2 as ::core::ffi::c_int <= 0xdbff as ::core::ffi::c_int
                {
                    let fresh28 = out;
                    out = out.offset(1);
                    *fresh28 = MBFL_BAD_INPUT as uint32_t;
                    p = p.offset(-(2 as ::core::ffi::c_int as isize));
                } else if n2 as ::core::ffi::c_int >= 0xdc00 as ::core::ffi::c_int
                    && n2 as ::core::ffi::c_int <= 0xdfff as ::core::ffi::c_int
                {
                    let fresh29 = out;
                    out = out.offset(1);
                    *fresh29 = (((n as ::core::ffi::c_int & 0x3ff as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                        | n2 as ::core::ffi::c_int & 0x3ff as ::core::ffi::c_int)
                        + 0x10000 as ::core::ffi::c_int) as uint32_t;
                } else {
                    let fresh30 = out;
                    out = out.offset(1);
                    *fresh30 = MBFL_BAD_INPUT as uint32_t;
                    let fresh31 = out;
                    out = out.offset(1);
                    *fresh31 = n2 as uint32_t;
                }
            } else {
                let fresh32 = out;
                out = out.offset(1);
                *fresh32 = MBFL_BAD_INPUT as uint32_t;
            }
        } else if n as ::core::ffi::c_int >= 0xdc00 as ::core::ffi::c_int
            && n as ::core::ffi::c_int <= 0xdfff as ::core::ffi::c_int
        {
            let fresh33 = out;
            out = out.offset(1);
            *fresh33 = MBFL_BAD_INPUT as uint32_t;
        } else {
            let fresh34 = out;
            out = out.offset(1);
            *fresh34 = n as uint32_t;
        }
    }
    if p == e && *in_len & 0x1 as size_t != 0 && out < limit {
        let fresh35 = out;
        out = out.offset(1);
        *fresh35 = MBFL_BAD_INPUT as uint32_t;
        p = p.offset(1);
    }
    *in_len = (*in_len).wrapping_sub(p.offset_from(*in_0) as ::core::ffi::c_long as size_t);
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_utf16be_default(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    out = (*buf).out;
    limit = (*buf).limit;
    if (mb_convert_buf_ensure(
        buf,
        &raw mut out,
        &raw mut limit,
        len.wrapping_mul(2 as size_t),
    ) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        == 0
    {
        return;
    }
    loop {
        let fresh22 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh22)) {
            break;
        }
        let fresh23 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh23;
        if w < MBFL_WCSPLANE_UCS2MAX as uint32_t {
            out = mb_convert_buf_add2(
                out,
                (w >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_char,
                (w & 0xff as uint32_t) as ::core::ffi::c_char,
            );
        } else if w < MBFL_WCSPLANE_UTF32MAX as uint32_t {
            let mut n1: uint16_t = ((w >> 10 as ::core::ffi::c_int).wrapping_sub(0x40 as uint32_t)
                | 0xd800 as uint32_t) as uint16_t;
            let mut n2: uint16_t = (w & 0x3ff as uint32_t | 0xdc00 as uint32_t) as uint16_t;
            if (mb_convert_buf_ensure(
                buf,
                &raw mut out,
                &raw mut limit,
                len.wrapping_mul(2 as size_t).wrapping_add(4 as size_t),
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
            out = mb_convert_buf_add4(
                out,
                (n1 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    as ::core::ffi::c_char,
                (n1 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                (n2 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    as ::core::ffi::c_char,
                (n2 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
            );
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_utf16be_default
                        as unsafe extern "C" fn(
                            *mut uint32_t,
                            size_t,
                            *mut mb_convert_buf,
                            bool,
                        ) -> (),
                ),
                buf,
            );
            out = (*buf).out;
            limit = (*buf).limit;
            if (mb_convert_buf_ensure(
                buf,
                &raw mut out,
                &raw mut limit,
                len.wrapping_mul(2 as size_t),
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
unsafe extern "C" fn mb_utf16le_to_wchar_default(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    let mut p: *mut ::core::ffi::c_uchar = *in_0;
    let mut e: *mut ::core::ffi::c_uchar =
        p.offset((*in_len & !(1 as ::core::ffi::c_int) as size_t) as isize);
    let mut out: *mut uint32_t = buf;
    let mut limit: *mut uint32_t = buf
        .offset(bufsize as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while p < e && out < limit {
        let fresh10 = p;
        p = p.offset(1);
        let mut c1: ::core::ffi::c_uchar = *fresh10;
        let fresh11 = p;
        p = p.offset(1);
        let mut c2: ::core::ffi::c_uchar = *fresh11;
        let mut n: uint16_t = ((c2 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | c1 as ::core::ffi::c_int) as uint16_t;
        if n as ::core::ffi::c_int >= 0xd800 as ::core::ffi::c_int
            && n as ::core::ffi::c_int <= 0xdbff as ::core::ffi::c_int
        {
            if p < e {
                let fresh12 = p;
                p = p.offset(1);
                let mut c3: ::core::ffi::c_uchar = *fresh12;
                let fresh13 = p;
                p = p.offset(1);
                let mut c4: ::core::ffi::c_uchar = *fresh13;
                let mut n2: uint16_t = ((c4 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | c3 as ::core::ffi::c_int) as uint16_t;
                if n2 as ::core::ffi::c_int >= 0xd800 as ::core::ffi::c_int
                    && n2 as ::core::ffi::c_int <= 0xdbff as ::core::ffi::c_int
                {
                    let fresh14 = out;
                    out = out.offset(1);
                    *fresh14 = MBFL_BAD_INPUT as uint32_t;
                    p = p.offset(-(2 as ::core::ffi::c_int as isize));
                } else if n2 as ::core::ffi::c_int >= 0xdc00 as ::core::ffi::c_int
                    && n2 as ::core::ffi::c_int <= 0xdfff as ::core::ffi::c_int
                {
                    let fresh15 = out;
                    out = out.offset(1);
                    *fresh15 = (((n as ::core::ffi::c_int & 0x3ff as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                        | n2 as ::core::ffi::c_int & 0x3ff as ::core::ffi::c_int)
                        + 0x10000 as ::core::ffi::c_int) as uint32_t;
                } else {
                    let fresh16 = out;
                    out = out.offset(1);
                    *fresh16 = MBFL_BAD_INPUT as uint32_t;
                    let fresh17 = out;
                    out = out.offset(1);
                    *fresh17 = n2 as uint32_t;
                }
            } else {
                let fresh18 = out;
                out = out.offset(1);
                *fresh18 = MBFL_BAD_INPUT as uint32_t;
            }
        } else if n as ::core::ffi::c_int >= 0xdc00 as ::core::ffi::c_int
            && n as ::core::ffi::c_int <= 0xdfff as ::core::ffi::c_int
        {
            let fresh19 = out;
            out = out.offset(1);
            *fresh19 = MBFL_BAD_INPUT as uint32_t;
        } else {
            let fresh20 = out;
            out = out.offset(1);
            *fresh20 = n as uint32_t;
        }
    }
    if p == e && *in_len & 0x1 as size_t != 0 && out < limit {
        let fresh21 = out;
        out = out.offset(1);
        *fresh21 = MBFL_BAD_INPUT as uint32_t;
        p = p.offset(1);
    }
    *in_len = (*in_len).wrapping_sub(p.offset_from(*in_0) as ::core::ffi::c_long as size_t);
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_utf16le_default(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    out = (*buf).out;
    limit = (*buf).limit;
    if (mb_convert_buf_ensure(
        buf,
        &raw mut out,
        &raw mut limit,
        len.wrapping_mul(2 as size_t),
    ) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        == 0
    {
        return;
    }
    loop {
        let fresh8 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh8)) {
            break;
        }
        let fresh9 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh9;
        if w < MBFL_WCSPLANE_UCS2MAX as uint32_t {
            out = mb_convert_buf_add2(
                out,
                (w & 0xff as uint32_t) as ::core::ffi::c_char,
                (w >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_char,
            );
        } else if w < MBFL_WCSPLANE_UTF32MAX as uint32_t {
            let mut n1: uint16_t = ((w >> 10 as ::core::ffi::c_int).wrapping_sub(0x40 as uint32_t)
                | 0xd800 as uint32_t) as uint16_t;
            let mut n2: uint16_t = (w & 0x3ff as uint32_t | 0xdc00 as uint32_t) as uint16_t;
            if (mb_convert_buf_ensure(
                buf,
                &raw mut out,
                &raw mut limit,
                len.wrapping_mul(2 as size_t).wrapping_add(4 as size_t),
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
            out = mb_convert_buf_add4(
                out,
                (n1 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                (n1 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    as ::core::ffi::c_char,
                (n2 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as ::core::ffi::c_char,
                (n2 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    as ::core::ffi::c_char,
            );
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_utf16le_default
                        as unsafe extern "C" fn(
                            *mut uint32_t,
                            size_t,
                            *mut mb_convert_buf,
                            bool,
                        ) -> (),
                ),
                buf,
            );
            out = (*buf).out;
            limit = (*buf).limit;
            if (mb_convert_buf_ensure(
                buf,
                &raw mut out,
                &raw mut limit,
                len.wrapping_mul(2 as size_t),
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn mb_wchar_to_utf16be_avx2(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    if len >= 8 as size_t {
        let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
        let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
        out = (*buf).out;
        limit = (*buf).limit;
        if (mb_convert_buf_ensure(
            buf,
            &raw mut out,
            &raw mut limit,
            len.wrapping_mul(2 as size_t),
        ) as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            == 0
        {
            return;
        }
        let bmp_mask: __m256i = _mm256_set1_epi32(0xffff as ::core::ffi::c_int) as __m256i;
        let pack_8x16: __m256i = _mm256_set_epi8(
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            12 as ::core::ffi::c_char,
            13 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            12 as ::core::ffi::c_char,
            13 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
        ) as __m256i;
        loop {
            let mut operand: __m256i = _mm256_loadu_si256(in_0 as *mut __m256i);
            let mut bmp_bitvec: uint32_t = _mm256_movemask_epi8(_mm256_cmpeq_epi32(
                _mm256_and_si256(operand, bmp_mask),
                operand,
            )) as uint32_t;
            if bmp_bitvec == 0xffffffff as uint32_t {
                operand = _mm256_shuffle_epi8(operand, pack_8x16);
                let mut operand2: __m256i =
                    _mm256_permute2x128_si256(operand, operand, 1 as ::core::ffi::c_int);
                operand = _mm256_alignr_epi8(operand2, operand, 8 as ::core::ffi::c_int);
                _mm_storeu_si128(out as *mut __m128i_u, _mm256_castsi256_si128(operand));
                out = out.offset(16 as ::core::ffi::c_int as isize);
                len = len.wrapping_sub(8 as size_t);
                in_0 = in_0.offset(8 as ::core::ffi::c_int as isize);
            } else if bmp_bitvec & 1 as uint32_t != 0 {
                let mut n_bytes: ::core::ffi::c_uint =
                    zend_ulong_ntz(!bmp_bitvec as zend_ulong) as ::core::ffi::c_uint;
                operand = _mm256_shuffle_epi8(operand, pack_8x16);
                let mut operand2_0: __m256i =
                    _mm256_permute2x128_si256(operand, operand, 1 as ::core::ffi::c_int);
                operand = _mm256_alignr_epi8(operand2_0, operand, 8 as ::core::ffi::c_int);
                _mm_storeu_si128(out as *mut __m128i_u, _mm256_castsi256_si128(operand));
                out = out.offset((n_bytes >> 1 as ::core::ffi::c_int) as isize);
                len = len.wrapping_sub((n_bytes >> 2 as ::core::ffi::c_int) as size_t);
                in_0 = in_0.offset((n_bytes >> 2 as ::core::ffi::c_int) as isize);
            } else {
                let mut n_words: ::core::ffi::c_uint = (if php_zend_type_core::value_is_nonzero(bmp_bitvec) {
                    zend_ulong_ntz(bmp_bitvec as zend_ulong) >> 2 as ::core::ffi::c_int
                } else {
                    8 as ::core::ffi::c_int
                }) as ::core::ffi::c_uint;
                loop {
                    let fresh37 = in_0;
                    in_0 = in_0.offset(1);
                    let mut w: uint32_t = *fresh37;
                    n_words = n_words.wrapping_sub(1);
                    len = len.wrapping_sub(1);
                    if w < MBFL_WCSPLANE_UTF32MAX as uint32_t {
                        let mut n1: uint16_t =
                            ((w >> 10 as ::core::ffi::c_int).wrapping_sub(0x40 as uint32_t)
                                | 0xd800 as uint32_t) as uint16_t;
                        let mut n2: uint16_t =
                            (w & 0x3ff as uint32_t | 0xdc00 as uint32_t) as uint16_t;
                        if (mb_convert_buf_ensure(
                            buf,
                            &raw mut out,
                            &raw mut limit,
                            len.wrapping_mul(2 as size_t).wrapping_add(4 as size_t),
                        ) as ::core::ffi::c_int
                            == SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            == 0
                        {
                            return;
                        }
                        out = mb_convert_buf_add4(
                            out,
                            (n1 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_char,
                            (n1 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_char,
                            (n2 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_char,
                            (n2 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_char,
                        );
                    } else {
                        (*buf).out = out;
                        (*buf).limit = limit;
                        mb_illegal_output(
                            w,
                            Some(
                                mb_wchar_to_utf16be_default
                                    as unsafe extern "C" fn(
                                        *mut uint32_t,
                                        size_t,
                                        *mut mb_convert_buf,
                                        bool,
                                    )
                                        -> (),
                            ),
                            buf,
                        );
                        out = (*buf).out;
                        limit = (*buf).limit;
                        if (mb_convert_buf_ensure(
                            buf,
                            &raw mut out,
                            &raw mut limit,
                            len.wrapping_mul(2 as size_t),
                        ) as ::core::ffi::c_int
                            == SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            == 0
                        {
                            return;
                        }
                    }
                    if !(php_zend_type_core::value_is_nonzero(n_words)) {
                        break;
                    }
                }
            }
            if !(len >= 8 as size_t) {
                break;
            }
        }
        (*buf).out = out;
        (*buf).limit = limit;
    }
    if php_zend_type_core::value_is_nonzero(len) {
        mb_wchar_to_utf16be_default(in_0, len, buf, end);
    }
}
#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn mb_wchar_to_utf16le_avx2(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    if len >= 8 as size_t {
        let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
        let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
        out = (*buf).out;
        limit = (*buf).limit;
        if (mb_convert_buf_ensure(
            buf,
            &raw mut out,
            &raw mut limit,
            len.wrapping_mul(2 as size_t),
        ) as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            == 0
        {
            return;
        }
        let bmp_mask: __m256i = _mm256_set1_epi32(0xffff as ::core::ffi::c_int) as __m256i;
        let pack_8x16: __m256i = _mm256_set_epi8(
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            13 as ::core::ffi::c_char,
            12 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            13 as ::core::ffi::c_char,
            12 as ::core::ffi::c_char,
            9 as ::core::ffi::c_char,
            8 as ::core::ffi::c_char,
            5 as ::core::ffi::c_char,
            4 as ::core::ffi::c_char,
            1 as ::core::ffi::c_char,
            0 as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_char,
        ) as __m256i;
        loop {
            let mut operand: __m256i = _mm256_loadu_si256(in_0 as *mut __m256i);
            let mut bmp_bitvec: uint32_t = _mm256_movemask_epi8(_mm256_cmpeq_epi32(
                _mm256_and_si256(operand, bmp_mask),
                operand,
            )) as uint32_t;
            if bmp_bitvec == 0xffffffff as uint32_t {
                operand = _mm256_shuffle_epi8(operand, pack_8x16);
                let mut operand2: __m256i =
                    _mm256_permute2x128_si256(operand, operand, 1 as ::core::ffi::c_int);
                operand = _mm256_alignr_epi8(operand2, operand, 8 as ::core::ffi::c_int);
                _mm_storeu_si128(out as *mut __m128i_u, _mm256_castsi256_si128(operand));
                out = out.offset(16 as ::core::ffi::c_int as isize);
                len = len.wrapping_sub(8 as size_t);
                in_0 = in_0.offset(8 as ::core::ffi::c_int as isize);
            } else if bmp_bitvec & 1 as uint32_t != 0 {
                let mut n_bytes: ::core::ffi::c_uint =
                    zend_ulong_ntz(!bmp_bitvec as zend_ulong) as ::core::ffi::c_uint;
                operand = _mm256_shuffle_epi8(operand, pack_8x16);
                let mut operand2_0: __m256i =
                    _mm256_permute2x128_si256(operand, operand, 1 as ::core::ffi::c_int);
                operand = _mm256_alignr_epi8(operand2_0, operand, 8 as ::core::ffi::c_int);
                _mm_storeu_si128(out as *mut __m128i_u, _mm256_castsi256_si128(operand));
                out = out.offset((n_bytes >> 1 as ::core::ffi::c_int) as isize);
                len = len.wrapping_sub((n_bytes >> 2 as ::core::ffi::c_int) as size_t);
                in_0 = in_0.offset((n_bytes >> 2 as ::core::ffi::c_int) as isize);
            } else {
                let mut n_words: ::core::ffi::c_uint = (if php_zend_type_core::value_is_nonzero(bmp_bitvec) {
                    zend_ulong_ntz(bmp_bitvec as zend_ulong) >> 2 as ::core::ffi::c_int
                } else {
                    8 as ::core::ffi::c_int
                }) as ::core::ffi::c_uint;
                loop {
                    let fresh36 = in_0;
                    in_0 = in_0.offset(1);
                    let mut w: uint32_t = *fresh36;
                    n_words = n_words.wrapping_sub(1);
                    len = len.wrapping_sub(1);
                    if w < MBFL_WCSPLANE_UTF32MAX as uint32_t {
                        let mut n1: uint16_t =
                            ((w >> 10 as ::core::ffi::c_int).wrapping_sub(0x40 as uint32_t)
                                | 0xd800 as uint32_t) as uint16_t;
                        let mut n2: uint16_t =
                            (w & 0x3ff as uint32_t | 0xdc00 as uint32_t) as uint16_t;
                        if (mb_convert_buf_ensure(
                            buf,
                            &raw mut out,
                            &raw mut limit,
                            len.wrapping_mul(2 as size_t).wrapping_add(4 as size_t),
                        ) as ::core::ffi::c_int
                            == SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            == 0
                        {
                            return;
                        }
                        out = mb_convert_buf_add4(
                            out,
                            (n1 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_char,
                            (n1 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_char,
                            (n2 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_char,
                            (n2 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int)
                                as ::core::ffi::c_char,
                        );
                    } else {
                        (*buf).out = out;
                        (*buf).limit = limit;
                        mb_illegal_output(
                            w,
                            Some(
                                mb_wchar_to_utf16le_default
                                    as unsafe extern "C" fn(
                                        *mut uint32_t,
                                        size_t,
                                        *mut mb_convert_buf,
                                        bool,
                                    )
                                        -> (),
                            ),
                            buf,
                        );
                        out = (*buf).out;
                        limit = (*buf).limit;
                        if (mb_convert_buf_ensure(
                            buf,
                            &raw mut out,
                            &raw mut limit,
                            len.wrapping_mul(2 as size_t),
                        ) as ::core::ffi::c_int
                            == SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            == 0
                        {
                            return;
                        }
                    }
                    if !(php_zend_type_core::value_is_nonzero(n_words)) {
                        break;
                    }
                }
            }
            if !(len >= 8 as size_t) {
                break;
            }
        }
        (*buf).out = out;
        (*buf).limit = limit;
    }
    if php_zend_type_core::value_is_nonzero(len) {
        mb_wchar_to_utf16le_default(in_0, len, buf, end);
    }
}
unsafe extern "C" fn mb_cut_utf16be(
    mut str: *mut ::core::ffi::c_uchar,
    mut from: size_t,
    mut len: size_t,
    mut end: *mut ::core::ffi::c_uchar,
) -> *mut zend_string {
    if len > end.offset_from(str.offset(from as isize)) as ::core::ffi::c_long as size_t {
        len = end.offset_from(str.offset(from as isize)) as ::core::ffi::c_long as size_t;
    }
    from &= !(1 as ::core::ffi::c_int) as size_t;
    len &= !(1 as ::core::ffi::c_int) as size_t;
    let mut start: *mut ::core::ffi::c_uchar = str.offset(from as isize);
    if len < 2 as size_t
        || (end.offset_from(start) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long
    {
        return zend_empty_string as *mut zend_string;
    }
    if php_zend_type_core::value_is_positive(from) {
        let mut start_cp: uint32_t = (((*start as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
            + *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            as uint32_t;
        if start_cp >= 0xdc00 as uint32_t && start_cp <= 0xdfff as uint32_t {
            let mut preceding_cp: uint32_t = (((*start.offset(-(2 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int)
                + *start.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int)
                as uint32_t;
            if preceding_cp >= 0xd800 as uint32_t && preceding_cp <= 0xdbff as uint32_t {
                from = from.wrapping_sub(2 as size_t);
            }
        }
    }
    let mut _end: *mut ::core::ffi::c_uchar = start.offset(len as isize);
    if _end > end {
        _end = end;
    }
    let mut ending_cp: uint32_t = (((*_end.offset(-(2 as ::core::ffi::c_int as isize))
        as ::core::ffi::c_int)
        << 8 as ::core::ffi::c_int)
        + *_end.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int)
        as uint32_t;
    if ending_cp >= 0xd800 as uint32_t && ending_cp <= 0xdbff as uint32_t {
        _end = _end.offset(-(2 as ::core::ffi::c_int as isize));
    }
    return zend_string_init_fast(
        start as *mut ::core::ffi::c_char,
        _end.offset_from(start) as ::core::ffi::c_long as size_t,
    ) as *mut zend_string;
}
unsafe extern "C" fn mb_cut_utf16le(
    mut str: *mut ::core::ffi::c_uchar,
    mut from: size_t,
    mut len: size_t,
    mut end: *mut ::core::ffi::c_uchar,
) -> *mut zend_string {
    if len > end.offset_from(str.offset(from as isize)) as ::core::ffi::c_long as size_t {
        len = end.offset_from(str.offset(from as isize)) as ::core::ffi::c_long as size_t;
    }
    from &= !(1 as ::core::ffi::c_int) as size_t;
    len &= !(1 as ::core::ffi::c_int) as size_t;
    let mut start: *mut ::core::ffi::c_uchar = str.offset(from as isize);
    if len < 2 as size_t
        || (end.offset_from(start) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long
    {
        return zend_empty_string as *mut zend_string;
    }
    if php_zend_type_core::value_is_positive(from) {
        let mut start_cp: uint32_t = (((*start.offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int)
            + *start as ::core::ffi::c_int) as uint32_t;
        if start_cp >= 0xdc00 as uint32_t && start_cp <= 0xdfff as uint32_t {
            let mut preceding_cp: uint32_t = (((*start.offset(-(1 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int)
                + *start.offset(-(2 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int)
                as uint32_t;
            if preceding_cp >= 0xd800 as uint32_t && preceding_cp <= 0xdbff as uint32_t {
                from = from.wrapping_sub(2 as size_t);
            }
        }
    }
    let mut _end: *mut ::core::ffi::c_uchar = start.offset(len as isize);
    if _end > end {
        _end = end;
    }
    let mut ending_cp: uint32_t = (((*_end.offset(-(1 as ::core::ffi::c_int as isize))
        as ::core::ffi::c_int)
        << 8 as ::core::ffi::c_int)
        + *_end.offset(-(2 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int)
        as uint32_t;
    if ending_cp >= 0xd800 as uint32_t && ending_cp <= 0xdbff as uint32_t {
        _end = _end.offset(-(2 as ::core::ffi::c_int as isize));
    }
    return zend_string_init_fast(
        start as *mut ::core::ffi::c_char,
        _end.offset_from(start) as ::core::ffi::c_long as size_t,
    ) as *mut zend_string;
}
unsafe extern "C" fn mb_cut_utf16(
    mut str: *mut ::core::ffi::c_uchar,
    mut from: size_t,
    mut len: size_t,
    mut end: *mut ::core::ffi::c_uchar,
) -> *mut zend_string {
    if len < 2 as size_t || (end.offset_from(str) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long
    {
        return zend_empty_string as *mut zend_string;
    }
    let mut cp: uint32_t = (((*str as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        + *str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as uint32_t;
    if cp == 0xfffe as uint32_t {
        if from < 2 as size_t {
            from = 2 as size_t;
        }
        return mb_cut_utf16le(str, from, len, end);
    } else {
        if cp == 0xfeff as uint32_t && from < 2 as size_t {
            from = 2 as size_t;
        }
        return mb_cut_utf16be(str, from, len, end);
    };
}
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MBFL_WCSPLANE_UCS2MAX: ::core::ffi::c_int = 0x10000 as ::core::ffi::c_int;
pub const MBFL_WCSPLANE_UTF32MAX: ::core::ffi::c_int = 0x110000 as ::core::ffi::c_int;
pub const MBFL_WCSPLANE_SUPMIN: ::core::ffi::c_int = 0x10000 as ::core::ffi::c_int;
pub const MBFL_WCSPLANE_SUPMAX: ::core::ffi::c_int = 0x200000 as ::core::ffi::c_int;
pub const MBFL_BAD_INPUT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
