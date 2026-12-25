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
    fn mbfl_bisec_srch2(
        w: ::core::ffi::c_int,
        tbl: *const ::core::ffi::c_ushort,
        n: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn mbfl_filt_conv_sjis_mobile_flush(filter: *mut mbfl_convert_filter) -> ::core::ffi::c_int;
    fn mbfilter_sjis_emoji_docomo2unicode(
        s: ::core::ffi::c_int,
        snd: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn mbfilter_sjis_emoji_kddi2unicode(
        s: ::core::ffi::c_int,
        snd: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn mbfilter_sjis_emoji_sb2unicode(
        s: ::core::ffi::c_int,
        snd: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn mbfilter_unicode2sjis_emoji_docomo(
        c: ::core::ffi::c_int,
        s1: *mut ::core::ffi::c_int,
        filter: *mut mbfl_convert_filter,
    ) -> ::core::ffi::c_int;
    fn mbfilter_unicode2sjis_emoji_kddi_sjis(
        c: ::core::ffi::c_int,
        s1: *mut ::core::ffi::c_int,
        filter: *mut mbfl_convert_filter,
    ) -> ::core::ffi::c_int;
    fn mbfilter_unicode2sjis_emoji_sb(
        c: ::core::ffi::c_int,
        s1: *mut ::core::ffi::c_int,
        filter: *mut mbfl_convert_filter,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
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
unsafe extern "C" fn mb_convert_buf_add(
    mut out: *mut ::core::ffi::c_uchar,
    mut c: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    let fresh0 = out;
    out = out.offset(1);
    *fresh0 = c as ::core::ffi::c_uchar;
    return out;
}
#[inline]
unsafe extern "C" fn mb_convert_buf_add2(
    mut out: *mut ::core::ffi::c_uchar,
    mut c1: ::core::ffi::c_char,
    mut c2: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    let fresh1 = out;
    out = out.offset(1);
    *fresh1 = c1 as ::core::ffi::c_uchar;
    let fresh2 = out;
    out = out.offset(1);
    *fresh2 = c2 as ::core::ffi::c_uchar;
    return out;
}
#[inline]
unsafe extern "C" fn mb_convert_buf_add3(
    mut out: *mut ::core::ffi::c_uchar,
    mut c1: ::core::ffi::c_char,
    mut c2: ::core::ffi::c_char,
    mut c3: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    let fresh3 = out;
    out = out.offset(1);
    *fresh3 = c1 as ::core::ffi::c_uchar;
    let fresh4 = out;
    out = out.offset(1);
    *fresh4 = c2 as ::core::ffi::c_uchar;
    let fresh5 = out;
    out = out.offset(1);
    *fresh5 = c3 as ::core::ffi::c_uchar;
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
    let fresh6 = out;
    out = out.offset(1);
    *fresh6 = c1 as ::core::ffi::c_uchar;
    let fresh7 = out;
    out = out.offset(1);
    *fresh7 = c2 as ::core::ffi::c_uchar;
    let fresh8 = out;
    out = out.offset(1);
    *fresh8 = c3 as ::core::ffi::c_uchar;
    let fresh9 = out;
    out = out.offset(1);
    *fresh9 = c4 as ::core::ffi::c_uchar;
    return out;
}
#[no_mangle]
pub static mut mblen_table_utf8: [::core::ffi::c_uchar; 256] = [
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
unsafe extern "C" fn mbfilter_conv_map_tbl(
    mut c: ::core::ffi::c_int,
    mut w: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_uint,
    mut map: *const [::core::ffi::c_ushort; 3],
) -> bool {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < n {
        if (*map.offset(i as isize))[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int <= c
            && c <= (*map.offset(i as isize))[1 as ::core::ffi::c_int as usize]
                as ::core::ffi::c_int
        {
            *w = c
                - (*map.offset(i as isize))[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                + (*map.offset(i as isize))[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
            return php_zend_type_core::value_is_nonzero(true_0);
        }
        i = i.wrapping_add(1);
    }
    return php_zend_type_core::value_is_nonzero(false_0);
}
unsafe extern "C" fn mbfilter_conv_r_map_tbl(
    mut c: ::core::ffi::c_int,
    mut w: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_uint,
    mut map: *const [::core::ffi::c_ushort; 3],
) -> bool {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < n {
        if (*map.offset(i as isize))[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int <= c
            && c <= (*map.offset(i as isize))[2 as ::core::ffi::c_int as usize]
                as ::core::ffi::c_int
                - (*map.offset(i as isize))[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                + (*map.offset(i as isize))[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        {
            *w = c
                + (*map.offset(i as isize))[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                - (*map.offset(i as isize))[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
            return php_zend_type_core::value_is_nonzero(true_0);
        }
        i = i.wrapping_add(1);
    }
    return php_zend_type_core::value_is_nonzero(false_0);
}
static mut mbfl_docomo2uni_pua: [[::core::ffi::c_ushort; 3]; 4] = [
    [
        0x28c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x292f as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe63e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2930 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2934 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe6ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2935 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2951 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe6b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2952 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x29db as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe6ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
];
static mut mbfl_kddi2uni_pua: [[::core::ffi::c_ushort; 3]; 7] = [
    [
        0x26ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2838 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe468 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x284c as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2863 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe5b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x24b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x24ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe5cd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x24cb as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2545 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xea80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2839 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x284b as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xeafb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2546 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x25c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xeb0e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x25c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x25c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xeb89 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
];
static mut mbfl_kddi2uni_pua_b: [[::core::ffi::c_ushort; 3]; 8] = [
    [
        0x24b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x24f6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xec40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x24f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2573 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xec80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2574 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x25b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xed40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x25b3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x25c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xed80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x26ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x272a as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xef40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x272b as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x27a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xef80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x27a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x27e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xf040 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x27e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2863 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xf080 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
];
static mut mbfl_sb2uni_pua: [[::core::ffi::c_ushort; 3]; 6] = [
    [
        0x27a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2802 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe101 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2808 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2861 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe201 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2921 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x297a as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe001 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2980 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x29cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe301 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2a99 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2ae4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe401 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
    [
        0x2af8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0x2b35 as ::core::ffi::c_int as ::core::ffi::c_ushort,
        0xe501 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    ],
];
static mut mbfl_encoding_utf8_aliases: [*const ::core::ffi::c_char; 2] = [
    b"utf8\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub static mut mbfl_encoding_utf8: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_utf8,
        name: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_utf8_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: &raw const mblen_table_utf8 as *const ::core::ffi::c_uchar,
        flag: 0 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_utf8_wchar,
        output_filter: &raw const vtbl_wchar_utf8,
        to_wchar: Some(
            mb_utf8_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_utf8
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: Some(
            mb_cut_utf8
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
pub static mut vtbl_utf8_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_utf8,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_utf8_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_utf8_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_utf8: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_utf8,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_utf8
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
static mut mbfl_encoding_utf8_docomo_aliases: [*const ::core::ffi::c_char; 3] = [
    b"UTF-8-DOCOMO\0" as *const u8 as *const ::core::ffi::c_char,
    b"UTF8-DOCOMO\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut mbfl_encoding_utf8_kddi_b_aliases: [*const ::core::ffi::c_char; 4] = [
    b"UTF-8-Mobile#KDDI\0" as *const u8 as *const ::core::ffi::c_char,
    b"UTF-8-KDDI\0" as *const u8 as *const ::core::ffi::c_char,
    b"UTF8-KDDI\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut mbfl_encoding_utf8_sb_aliases: [*const ::core::ffi::c_char; 3] = [
    b"UTF-8-SOFTBANK\0" as *const u8 as *const ::core::ffi::c_char,
    b"UTF8-SOFTBANK\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub static mut mbfl_encoding_utf8_docomo: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_utf8_docomo,
        name: b"UTF-8-Mobile#DOCOMO\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_utf8_docomo_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: &raw const mblen_table_utf8 as *const ::core::ffi::c_uchar,
        flag: 0 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_utf8_docomo_wchar,
        output_filter: &raw const vtbl_wchar_utf8_docomo,
        to_wchar: Some(
            mb_utf8_docomo_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_utf8_docomo
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: Some(
            mb_cut_utf8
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
pub static mut mbfl_encoding_utf8_kddi_a: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_utf8_kddi_a,
        name: b"UTF-8-Mobile#KDDI-A\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: ::core::ptr::null::<*const ::core::ffi::c_char>()
            as *mut *const ::core::ffi::c_char,
        mblen_table: &raw const mblen_table_utf8 as *const ::core::ffi::c_uchar,
        flag: 0 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_utf8_kddi_a_wchar,
        output_filter: &raw const vtbl_wchar_utf8_kddi_a,
        to_wchar: Some(
            mb_utf8_kddi_a_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_utf8_kddi_a
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: Some(
            mb_cut_utf8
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
pub static mut mbfl_encoding_utf8_kddi_b: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_utf8_kddi_b,
        name: b"UTF-8-Mobile#KDDI-B\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_utf8_kddi_b_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: &raw const mblen_table_utf8 as *const ::core::ffi::c_uchar,
        flag: 0 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_utf8_kddi_b_wchar,
        output_filter: &raw const vtbl_wchar_utf8_kddi_b,
        to_wchar: Some(
            mb_utf8_kddi_b_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_utf8_kddi_b
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: Some(
            mb_cut_utf8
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
pub static mut mbfl_encoding_utf8_sb: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_utf8_sb,
        name: b"UTF-8-Mobile#SOFTBANK\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_utf8_sb_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: &raw const mblen_table_utf8 as *const ::core::ffi::c_uchar,
        flag: 0 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_utf8_sb_wchar,
        output_filter: &raw const vtbl_wchar_utf8_sb,
        to_wchar: Some(
            mb_utf8_sb_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_utf8_sb
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: Some(
            mb_cut_utf8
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
pub static mut vtbl_utf8_docomo_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_utf8_docomo,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_utf8_mobile_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_utf8_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_utf8_docomo: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_utf8_docomo,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_utf8_mobile
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_sjis_mobile_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_utf8_kddi_a_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_utf8_kddi_a,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_utf8_mobile_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_utf8_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_utf8_kddi_a: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_utf8_kddi_a,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_utf8_mobile
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_sjis_mobile_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_utf8_kddi_b_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_utf8_kddi_b,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_utf8_mobile_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_utf8_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_utf8_kddi_b: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_utf8_kddi_b,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_utf8_mobile
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_sjis_mobile_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_utf8_sb_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_utf8_sb,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_utf8_mobile_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_utf8_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_utf8_sb: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_utf8_sb,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_utf8_mobile
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_sjis_mobile_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
unsafe extern "C" fn mbfl_filt_put_invalid_char(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    (*filter).cache = 0 as ::core::ffi::c_int;
    (*filter).status = (*filter).cache;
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
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_utf8_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut s: ::core::ffi::c_int = 0;
    let mut c1: ::core::ffi::c_int = 0;
    loop {
        match (*filter).status {
            0 => {
                if c < 0x80 as ::core::ffi::c_int {
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(c, (*filter).data)
                        < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                } else if c >= 0xc2 as ::core::ffi::c_int && c <= 0xdf as ::core::ffi::c_int {
                    (*filter).status = 0x10 as ::core::ffi::c_int;
                    (*filter).cache = c & 0x1f as ::core::ffi::c_int;
                } else if c >= 0xe0 as ::core::ffi::c_int && c <= 0xef as ::core::ffi::c_int {
                    (*filter).status = 0x20 as ::core::ffi::c_int;
                    (*filter).cache = c & 0xf as ::core::ffi::c_int;
                } else if c >= 0xf0 as ::core::ffi::c_int && c <= 0xf4 as ::core::ffi::c_int {
                    (*filter).status = 0x30 as ::core::ffi::c_int;
                    (*filter).cache = c & 0x7 as ::core::ffi::c_int;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
                break;
            }
            16 | 33 | 50 => {
                if c >= 0x80 as ::core::ffi::c_int && c <= 0xbf as ::core::ffi::c_int {
                    s = (*filter).cache << 6 as ::core::ffi::c_int | c & 0x3f as ::core::ffi::c_int;
                    (*filter).cache = 0 as ::core::ffi::c_int;
                    (*filter).status = (*filter).cache;
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(s, (*filter).data)
                        < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    break;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            32 => {
                s = (*filter).cache << 6 as ::core::ffi::c_int | c & 0x3f as ::core::ffi::c_int;
                c1 = (*filter).cache & 0xf as ::core::ffi::c_int;
                if c >= 0x80 as ::core::ffi::c_int
                    && c <= 0xbf as ::core::ffi::c_int
                    && (c1 == 0 as ::core::ffi::c_int && c >= 0xa0 as ::core::ffi::c_int
                        || c1 == 0xd as ::core::ffi::c_int && c < 0xa0 as ::core::ffi::c_int
                        || c1 > 0 as ::core::ffi::c_int && c1 != 0xd as ::core::ffi::c_int)
                {
                    (*filter).cache = s;
                    (*filter).status += 1;
                    break;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            48 => {
                s = (*filter).cache << 6 as ::core::ffi::c_int | c & 0x3f as ::core::ffi::c_int;
                c1 = (*filter).cache & 0x7 as ::core::ffi::c_int;
                if c >= 0x80 as ::core::ffi::c_int
                    && c <= 0xbf as ::core::ffi::c_int
                    && (c1 == 0 as ::core::ffi::c_int && c >= 0x90 as ::core::ffi::c_int
                        || c1 == 0x4 as ::core::ffi::c_int && c < 0x90 as ::core::ffi::c_int
                        || c1 > 0 as ::core::ffi::c_int && c1 != 0x4 as ::core::ffi::c_int)
                {
                    (*filter).cache = s;
                    (*filter).status += 1;
                    break;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            49 => {
                if c >= 0x80 as ::core::ffi::c_int && c <= 0xbf as ::core::ffi::c_int {
                    (*filter).cache =
                        (*filter).cache << 6 as ::core::ffi::c_int | c & 0x3f as ::core::ffi::c_int;
                    (*filter).status += 1;
                    break;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            _ => {
                unreachable!();
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_utf8_wchar_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*filter).status) {
        Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(MBFL_BAD_INPUT, (*filter).data);
        (*filter).status = 0 as ::core::ffi::c_int;
    }
    if (*filter).flush_function.is_some() {
        Some((*filter).flush_function.expect("non-null function pointer"))
            .expect("non-null function pointer")((*filter).data);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_utf8(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if c >= 0 as ::core::ffi::c_int && c < 0x110000 as ::core::ffi::c_int {
        if c < 0x80 as ::core::ffi::c_int {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(c, (*filter).data)
                < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        } else if c < 0x800 as ::core::ffi::c_int {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                c >> 6 as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int
                    | 0xc0 as ::core::ffi::c_int,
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
                c & 0x3f as ::core::ffi::c_int | 0x80 as ::core::ffi::c_int,
                (*filter).data,
            ) < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        } else if c < 0x10000 as ::core::ffi::c_int {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                c >> 12 as ::core::ffi::c_int & 0xf as ::core::ffi::c_int
                    | 0xe0 as ::core::ffi::c_int,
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
                c >> 6 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int
                    | 0x80 as ::core::ffi::c_int,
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
                c & 0x3f as ::core::ffi::c_int | 0x80 as ::core::ffi::c_int,
                (*filter).data,
            ) < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        } else {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                c >> 18 as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int
                    | 0xf0 as ::core::ffi::c_int,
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
                c >> 12 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int
                    | 0x80 as ::core::ffi::c_int,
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
                c >> 6 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int
                    | 0x80 as ::core::ffi::c_int,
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
                c & 0x3f as ::core::ffi::c_int | 0x80 as ::core::ffi::c_int,
                (*filter).data,
            ) < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
    } else if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mb_utf8_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    let mut p: *mut ::core::ffi::c_uchar = *in_0;
    let mut e: *mut ::core::ffi::c_uchar = p.offset(*in_len as isize);
    let mut out: *mut uint32_t = buf;
    let mut limit: *mut uint32_t = buf.offset(bufsize as isize);
    while p < e && out < limit {
        let fresh12 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh12;
        if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            let fresh13 = out;
            out = out.offset(1);
            *fresh13 = c as uint32_t;
        } else if (c as ::core::ffi::c_int) < 0xc2 as ::core::ffi::c_int {
            let fresh14 = out;
            out = out.offset(1);
            *fresh14 = MBFL_BAD_INPUT as uint32_t;
        } else if c as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int {
            if p < e {
                let fresh15 = p;
                p = p.offset(1);
                let mut c2: ::core::ffi::c_uchar = *fresh15;
                if c2 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                    != 0x80 as ::core::ffi::c_int
                {
                    let fresh16 = out;
                    out = out.offset(1);
                    *fresh16 = MBFL_BAD_INPUT as uint32_t;
                    p = p.offset(-1);
                } else {
                    let fresh17 = out;
                    out = out.offset(1);
                    *fresh17 = ((c as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int)
                        << 6 as ::core::ffi::c_int
                        | c2 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                        as uint32_t;
                }
            } else {
                let fresh18 = out;
                out = out.offset(1);
                *fresh18 = MBFL_BAD_INPUT as uint32_t;
            }
        } else if c as ::core::ffi::c_int <= 0xef as ::core::ffi::c_int {
            if e.offset_from(p) as ::core::ffi::c_long >= 2 as ::core::ffi::c_long {
                let fresh19 = p;
                p = p.offset(1);
                let mut c2_0: ::core::ffi::c_uchar = *fresh19;
                let fresh20 = p;
                p = p.offset(1);
                let mut c3: ::core::ffi::c_uchar = *fresh20;
                if c2_0 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                    != 0x80 as ::core::ffi::c_int
                    || c as ::core::ffi::c_int == 0xe0 as ::core::ffi::c_int
                        && (c2_0 as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int
                    || c as ::core::ffi::c_int == 0xed as ::core::ffi::c_int
                        && c2_0 as ::core::ffi::c_int >= 0xa0 as ::core::ffi::c_int
                {
                    let fresh21 = out;
                    out = out.offset(1);
                    *fresh21 = MBFL_BAD_INPUT as uint32_t;
                    p = p.offset(-(2 as ::core::ffi::c_int as isize));
                } else if c3 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                    != 0x80 as ::core::ffi::c_int
                {
                    let fresh22 = out;
                    out = out.offset(1);
                    *fresh22 = MBFL_BAD_INPUT as uint32_t;
                    p = p.offset(-1);
                } else {
                    let mut decoded: uint32_t = ((c as ::core::ffi::c_int
                        & 0xf as ::core::ffi::c_int)
                        << 12 as ::core::ffi::c_int
                        | (c2_0 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            << 6 as ::core::ffi::c_int
                        | c3 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                        as uint32_t;
                    let fresh23 = out;
                    out = out.offset(1);
                    *fresh23 = decoded;
                }
            } else {
                let fresh24 = out;
                out = out.offset(1);
                *fresh24 = MBFL_BAD_INPUT as uint32_t;
                if p < e
                    && (c as ::core::ffi::c_int != 0xe0 as ::core::ffi::c_int
                        || *p as ::core::ffi::c_int >= 0xa0 as ::core::ffi::c_int)
                    && (c as ::core::ffi::c_int != 0xed as ::core::ffi::c_int
                        || (*p as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int)
                    && *p as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                        == 0x80 as ::core::ffi::c_int
                {
                    p = p.offset(1);
                    if p < e
                        && *p as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                            == 0x80 as ::core::ffi::c_int
                    {
                        p = p.offset(1);
                    }
                }
            }
        } else if c as ::core::ffi::c_int <= 0xf4 as ::core::ffi::c_int {
            if e.offset_from(p) as ::core::ffi::c_long >= 3 as ::core::ffi::c_long {
                let fresh25 = p;
                p = p.offset(1);
                let mut c2_1: ::core::ffi::c_uchar = *fresh25;
                let fresh26 = p;
                p = p.offset(1);
                let mut c3_0: ::core::ffi::c_uchar = *fresh26;
                let fresh27 = p;
                p = p.offset(1);
                let mut c4: ::core::ffi::c_uchar = *fresh27;
                if c2_1 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                    != 0x80 as ::core::ffi::c_int
                    || c as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int
                        && (c2_1 as ::core::ffi::c_int) < 0x90 as ::core::ffi::c_int
                    || c as ::core::ffi::c_int == 0xf4 as ::core::ffi::c_int
                        && c2_1 as ::core::ffi::c_int >= 0x90 as ::core::ffi::c_int
                {
                    let fresh28 = out;
                    out = out.offset(1);
                    *fresh28 = MBFL_BAD_INPUT as uint32_t;
                    p = p.offset(-(3 as ::core::ffi::c_int as isize));
                } else if c3_0 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                    != 0x80 as ::core::ffi::c_int
                {
                    let fresh29 = out;
                    out = out.offset(1);
                    *fresh29 = MBFL_BAD_INPUT as uint32_t;
                    p = p.offset(-(2 as ::core::ffi::c_int as isize));
                } else if c4 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                    != 0x80 as ::core::ffi::c_int
                {
                    let fresh30 = out;
                    out = out.offset(1);
                    *fresh30 = MBFL_BAD_INPUT as uint32_t;
                    p = p.offset(-1);
                } else {
                    let mut decoded_0: uint32_t = ((c as ::core::ffi::c_int
                        & 0x7 as ::core::ffi::c_int)
                        << 18 as ::core::ffi::c_int
                        | (c2_1 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            << 12 as ::core::ffi::c_int
                        | (c3_0 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            << 6 as ::core::ffi::c_int
                        | c4 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                        as uint32_t;
                    let fresh31 = out;
                    out = out.offset(1);
                    *fresh31 = decoded_0;
                }
            } else {
                let fresh32 = out;
                out = out.offset(1);
                *fresh32 = MBFL_BAD_INPUT as uint32_t;
                if p < e {
                    let mut c2_2: ::core::ffi::c_uchar = *p;
                    if c as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int
                        && c2_2 as ::core::ffi::c_int >= 0x90 as ::core::ffi::c_int
                        || c as ::core::ffi::c_int == 0xf4 as ::core::ffi::c_int
                            && (c2_2 as ::core::ffi::c_int) < 0x90 as ::core::ffi::c_int
                        || c as ::core::ffi::c_int >= 0xf1 as ::core::ffi::c_int
                            && c as ::core::ffi::c_int <= 0xf3 as ::core::ffi::c_int
                    {
                        while p < e
                            && *p as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                                == 0x80 as ::core::ffi::c_int
                        {
                            p = p.offset(1);
                        }
                    }
                }
            }
        } else {
            let fresh33 = out;
            out = out.offset(1);
            *fresh33 = MBFL_BAD_INPUT as uint32_t;
        }
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_utf8(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    out = (*buf).out;
    limit = (*buf).limit;
    if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        == 0
    {
        return;
    }
    loop {
        let fresh10 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh10)) {
            break;
        }
        let fresh11 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh11;
        if w < 0x80 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else if w < 0x800 as uint32_t {
            if (mb_convert_buf_ensure(
                buf,
                &raw mut out,
                &raw mut limit,
                len.wrapping_add(2 as size_t),
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
            out = mb_convert_buf_add2(
                out,
                (w >> 6 as ::core::ffi::c_int & 0x1f as uint32_t | 0xc0 as uint32_t)
                    as ::core::ffi::c_char,
                (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
            );
        } else if w >= 0xd800 as uint32_t
            && w <= 0xdfff as uint32_t
            && (*buf).error_mode != MBFL_OUTPUTFILTER_ILLEGAL_MODE_BADUTF8 as ::core::ffi::c_uint
        {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_utf8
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
            if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
        } else if w < 0x10000 as uint32_t {
            if (mb_convert_buf_ensure(
                buf,
                &raw mut out,
                &raw mut limit,
                len.wrapping_add(3 as size_t),
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
            out = mb_convert_buf_add3(
                out,
                (w >> 12 as ::core::ffi::c_int & 0xf as uint32_t | 0xe0 as uint32_t)
                    as ::core::ffi::c_char,
                (w >> 6 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                    as ::core::ffi::c_char,
                (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
            );
        } else if w < 0x110000 as uint32_t {
            if (mb_convert_buf_ensure(
                buf,
                &raw mut out,
                &raw mut limit,
                len.wrapping_add(4 as size_t),
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
            out = mb_convert_buf_add4(
                out,
                (w >> 18 as ::core::ffi::c_int & 0x7 as uint32_t | 0xf0 as uint32_t)
                    as ::core::ffi::c_char,
                (w >> 12 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                    as ::core::ffi::c_char,
                (w >> 6 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                    as ::core::ffi::c_char,
                (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
            );
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_utf8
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
            if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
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
unsafe extern "C" fn mb_cut_utf8(
    mut str: *mut ::core::ffi::c_uchar,
    mut from: size_t,
    mut len: size_t,
    mut end: *mut ::core::ffi::c_uchar,
) -> *mut zend_string {
    let mut start: *mut ::core::ffi::c_uchar = str.offset(from as isize);
    while start > str
        && (*start as ::core::ffi::c_schar as ::core::ffi::c_int) < -(64 as ::core::ffi::c_int)
    {
        start = start.offset(-1);
    }
    let mut _end: *mut ::core::ffi::c_uchar = start.offset(len as isize);
    if _end >= end {
        return zend_string_init_fast(
            start as *mut ::core::ffi::c_char,
            end.offset_from(start) as ::core::ffi::c_long as size_t,
        ) as *mut zend_string;
    }
    while _end > start
        && (*_end as ::core::ffi::c_schar as ::core::ffi::c_int) < -(64 as ::core::ffi::c_int)
    {
        _end = _end.offset(-1);
    }
    return zend_string_init_fast(
        start as *mut ::core::ffi::c_char,
        _end.offset_from(start) as ::core::ffi::c_long as size_t,
    ) as *mut zend_string;
}
unsafe extern "C" fn mbfl_filt_conv_utf8_mobile_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut s: ::core::ffi::c_int = 0;
    let mut s1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut c1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut snd: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        match (*filter).status & 0xff as ::core::ffi::c_int {
            0 => {
                if c < 0x80 as ::core::ffi::c_int {
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(c, (*filter).data)
                        < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                } else if c >= 0xc2 as ::core::ffi::c_int && c <= 0xdf as ::core::ffi::c_int {
                    (*filter).status = 0x10 as ::core::ffi::c_int;
                    (*filter).cache = c & 0x1f as ::core::ffi::c_int;
                } else if c >= 0xe0 as ::core::ffi::c_int && c <= 0xef as ::core::ffi::c_int {
                    (*filter).status = 0x20 as ::core::ffi::c_int;
                    (*filter).cache = c & 0xf as ::core::ffi::c_int;
                } else if c >= 0xf0 as ::core::ffi::c_int && c <= 0xf4 as ::core::ffi::c_int {
                    (*filter).status = 0x30 as ::core::ffi::c_int;
                    (*filter).cache = c & 0x7 as ::core::ffi::c_int;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
                break;
            }
            16 | 33 | 50 => {
                (*filter).status = 0 as ::core::ffi::c_int;
                if c >= 0x80 as ::core::ffi::c_int && c <= 0xbf as ::core::ffi::c_int {
                    s = (*filter).cache << 6 as ::core::ffi::c_int | c & 0x3f as ::core::ffi::c_int;
                    (*filter).cache = 0 as ::core::ffi::c_int;
                    if (*(*filter).from).no_encoding as ::core::ffi::c_int
                        == mbfl_no_encoding_utf8_docomo as ::core::ffi::c_int
                        && mbfilter_conv_r_map_tbl(
                            s,
                            &raw mut s1,
                            4 as ::core::ffi::c_uint,
                            &raw const mbfl_docomo2uni_pua as *const [::core::ffi::c_ushort; 3],
                        ) as ::core::ffi::c_int
                            != 0
                    {
                        s = mbfilter_sjis_emoji_docomo2unicode(s1, &raw mut snd);
                    } else if (*(*filter).from).no_encoding as ::core::ffi::c_int
                        == mbfl_no_encoding_utf8_kddi_a as ::core::ffi::c_int
                        && mbfilter_conv_r_map_tbl(
                            s,
                            &raw mut s1,
                            7 as ::core::ffi::c_uint,
                            &raw const mbfl_kddi2uni_pua as *const [::core::ffi::c_ushort; 3],
                        ) as ::core::ffi::c_int
                            != 0
                    {
                        s = mbfilter_sjis_emoji_kddi2unicode(s1, &raw mut snd);
                    } else if (*(*filter).from).no_encoding as ::core::ffi::c_int
                        == mbfl_no_encoding_utf8_kddi_b as ::core::ffi::c_int
                        && mbfilter_conv_r_map_tbl(
                            s,
                            &raw mut s1,
                            8 as ::core::ffi::c_uint,
                            &raw const mbfl_kddi2uni_pua_b as *const [::core::ffi::c_ushort; 3],
                        ) as ::core::ffi::c_int
                            != 0
                    {
                        s = mbfilter_sjis_emoji_kddi2unicode(s1, &raw mut snd);
                    } else if (*(*filter).from).no_encoding as ::core::ffi::c_int
                        == mbfl_no_encoding_utf8_sb as ::core::ffi::c_int
                        && mbfilter_conv_r_map_tbl(
                            s,
                            &raw mut s1,
                            6 as ::core::ffi::c_uint,
                            &raw const mbfl_sb2uni_pua as *const [::core::ffi::c_ushort; 3],
                        ) as ::core::ffi::c_int
                            != 0
                    {
                        s = mbfilter_sjis_emoji_sb2unicode(s1, &raw mut snd);
                    }
                    if snd > 0 as ::core::ffi::c_int {
                        if Some(
                            (*filter)
                                .output_function
                                .expect("non-null function pointer"),
                        )
                        .expect("non-null function pointer")(
                            snd, (*filter).data
                        ) < 0 as ::core::ffi::c_int
                        {
                            return -(1 as ::core::ffi::c_int);
                        }
                    }
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(s, (*filter).data)
                        < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    break;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            32 => {
                s = (*filter).cache << 6 as ::core::ffi::c_int | c & 0x3f as ::core::ffi::c_int;
                c1 = (*filter).cache & 0xf as ::core::ffi::c_int;
                if c >= 0x80 as ::core::ffi::c_int
                    && c <= 0xbf as ::core::ffi::c_int
                    && (c1 == 0 as ::core::ffi::c_int && c >= 0xa0 as ::core::ffi::c_int
                        || c1 == 0xd as ::core::ffi::c_int && c < 0xa0 as ::core::ffi::c_int
                        || c1 > 0 as ::core::ffi::c_int && c1 != 0xd as ::core::ffi::c_int)
                {
                    (*filter).cache = s;
                    (*filter).status += 1;
                    break;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            48 => {
                s = (*filter).cache << 6 as ::core::ffi::c_int | c & 0x3f as ::core::ffi::c_int;
                c1 = (*filter).cache & 0x7 as ::core::ffi::c_int;
                if c >= 0x80 as ::core::ffi::c_int
                    && c <= 0xbf as ::core::ffi::c_int
                    && (c1 == 0 as ::core::ffi::c_int && c >= 0x90 as ::core::ffi::c_int
                        || c1 == 0x4 as ::core::ffi::c_int && c < 0x90 as ::core::ffi::c_int
                        || c1 > 0 as ::core::ffi::c_int && c1 != 0x4 as ::core::ffi::c_int)
                {
                    (*filter).cache = s;
                    (*filter).status += 1;
                    break;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            49 => {
                if c >= 0x80 as ::core::ffi::c_int && c <= 0xbf as ::core::ffi::c_int {
                    (*filter).cache =
                        (*filter).cache << 6 as ::core::ffi::c_int | c & 0x3f as ::core::ffi::c_int;
                    (*filter).status += 1;
                    break;
                } else if mbfl_filt_put_invalid_char(filter) < 0 as ::core::ffi::c_int {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            _ => {
                unreachable!();
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_utf8_mobile(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if c >= 0 as ::core::ffi::c_int && c < 0x110000 as ::core::ffi::c_int {
        let mut s1: ::core::ffi::c_int = 0;
        let mut c1: ::core::ffi::c_int = 0;
        if (*(*filter).to).no_encoding as ::core::ffi::c_int
            == mbfl_no_encoding_utf8_docomo as ::core::ffi::c_int
            && mbfilter_unicode2sjis_emoji_docomo(c, &raw mut s1, filter) > 0 as ::core::ffi::c_int
            && mbfilter_conv_map_tbl(
                s1,
                &raw mut c1,
                4 as ::core::ffi::c_uint,
                &raw const mbfl_docomo2uni_pua as *const [::core::ffi::c_ushort; 3],
            ) as ::core::ffi::c_int
                != 0
            || (*(*filter).to).no_encoding as ::core::ffi::c_int
                == mbfl_no_encoding_utf8_kddi_a as ::core::ffi::c_int
                && mbfilter_unicode2sjis_emoji_kddi_sjis(c, &raw mut s1, filter)
                    > 0 as ::core::ffi::c_int
                && mbfilter_conv_map_tbl(
                    s1,
                    &raw mut c1,
                    7 as ::core::ffi::c_uint,
                    &raw const mbfl_kddi2uni_pua as *const [::core::ffi::c_ushort; 3],
                ) as ::core::ffi::c_int
                    != 0
            || (*(*filter).to).no_encoding as ::core::ffi::c_int
                == mbfl_no_encoding_utf8_kddi_b as ::core::ffi::c_int
                && mbfilter_unicode2sjis_emoji_kddi_sjis(c, &raw mut s1, filter)
                    > 0 as ::core::ffi::c_int
                && mbfilter_conv_map_tbl(
                    s1,
                    &raw mut c1,
                    8 as ::core::ffi::c_uint,
                    &raw const mbfl_kddi2uni_pua_b as *const [::core::ffi::c_ushort; 3],
                ) as ::core::ffi::c_int
                    != 0
            || (*(*filter).to).no_encoding as ::core::ffi::c_int
                == mbfl_no_encoding_utf8_sb as ::core::ffi::c_int
                && mbfilter_unicode2sjis_emoji_sb(c, &raw mut s1, filter) > 0 as ::core::ffi::c_int
                && mbfilter_conv_map_tbl(
                    s1,
                    &raw mut c1,
                    6 as ::core::ffi::c_uint,
                    &raw const mbfl_sb2uni_pua as *const [::core::ffi::c_ushort; 3],
                ) as ::core::ffi::c_int
                    != 0
        {
            c = c1;
        }
        if php_zend_type_core::value_is_nonzero((*filter).status) {
            return 0 as ::core::ffi::c_int;
        }
        if c < 0x80 as ::core::ffi::c_int {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(c, (*filter).data)
                < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        } else if c < 0x800 as ::core::ffi::c_int {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                c >> 6 as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int
                    | 0xc0 as ::core::ffi::c_int,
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
                c & 0x3f as ::core::ffi::c_int | 0x80 as ::core::ffi::c_int,
                (*filter).data,
            ) < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        } else if c < 0x10000 as ::core::ffi::c_int {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                c >> 12 as ::core::ffi::c_int & 0xf as ::core::ffi::c_int
                    | 0xe0 as ::core::ffi::c_int,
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
                c >> 6 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int
                    | 0x80 as ::core::ffi::c_int,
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
                c & 0x3f as ::core::ffi::c_int | 0x80 as ::core::ffi::c_int,
                (*filter).data,
            ) < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        } else {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                c >> 18 as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int
                    | 0xf0 as ::core::ffi::c_int,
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
                c >> 12 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int
                    | 0x80 as ::core::ffi::c_int,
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
                c >> 6 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int
                    | 0x80 as ::core::ffi::c_int,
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
                c & 0x3f as ::core::ffi::c_int | 0x80 as ::core::ffi::c_int,
                (*filter).data,
            ) < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
    } else if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
static mut nflags_s: [[::core::ffi::c_char; 2]; 10] = unsafe {
    [
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"CN"),
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"DE"),
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"ES"),
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"FR"),
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"GB"),
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"IT"),
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"JP"),
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"KR"),
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"RU"),
        ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"US"),
    ]
};
static mut nflags_code_kddi: [::core::ffi::c_int; 10] = [
    0x2549 as ::core::ffi::c_int,
    0x2546 as ::core::ffi::c_int,
    0x24c0 as ::core::ffi::c_int,
    0x2545 as ::core::ffi::c_int,
    0x2548 as ::core::ffi::c_int,
    0x2547 as ::core::ffi::c_int,
    0x2750 as ::core::ffi::c_int,
    0x254a as ::core::ffi::c_int,
    0x24c1 as ::core::ffi::c_int,
    0x27f7 as ::core::ffi::c_int,
];
static mut nflags_code_sb: [::core::ffi::c_int; 10] = [
    0x2b0a as ::core::ffi::c_int,
    0x2b05 as ::core::ffi::c_int,
    0x2b08 as ::core::ffi::c_int,
    0x2b04 as ::core::ffi::c_int,
    0x2b07 as ::core::ffi::c_int,
    0x2b06 as ::core::ffi::c_int,
    0x2b02 as ::core::ffi::c_int,
    0x2b0b as ::core::ffi::c_int,
    0x2b09 as ::core::ffi::c_int,
    0x2b03 as ::core::ffi::c_int,
];
unsafe extern "C" fn mb_mobile_utf8_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
    mut emoji_map: *const [::core::ffi::c_ushort; 3],
    mut convert_emoji: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    mut n: ::core::ffi::c_int,
) -> size_t {
    let mut p: *mut ::core::ffi::c_uchar = *in_0;
    let mut e: *mut ::core::ffi::c_uchar = p.offset(*in_len as isize);
    let mut out: *mut uint32_t = buf;
    let mut limit: *mut uint32_t = buf
        .offset(bufsize as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while p < e && out < limit {
        let fresh37 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh37;
        let mut s: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        if c as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
            let fresh38 = out;
            out = out.offset(1);
            *fresh38 = c as uint32_t;
        } else {
            if c as ::core::ffi::c_int >= 0xc2 as ::core::ffi::c_int
                && c as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int
                && p < e
            {
                let fresh39 = p;
                p = p.offset(1);
                let mut c2: ::core::ffi::c_uchar = *fresh39;
                if c2 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                    == 0x80 as ::core::ffi::c_int
                {
                    s = ((c as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int)
                        << 6 as ::core::ffi::c_int
                        | c2 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                        as ::core::ffi::c_uint;
                } else {
                    let fresh40 = out;
                    out = out.offset(1);
                    *fresh40 = MBFL_BAD_INPUT as uint32_t;
                    p = p.offset(-1);
                    continue;
                }
            } else if c as ::core::ffi::c_int >= 0xe0 as ::core::ffi::c_int
                && c as ::core::ffi::c_int <= 0xef as ::core::ffi::c_int
            {
                if (e.offset_from(p) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
                    let fresh41 = out;
                    out = out.offset(1);
                    *fresh41 = MBFL_BAD_INPUT as uint32_t;
                    if p < e
                        && (c as ::core::ffi::c_int != 0xe0 as ::core::ffi::c_int
                            || *p as ::core::ffi::c_int >= 0xa0 as ::core::ffi::c_int)
                        && (c as ::core::ffi::c_int != 0xed as ::core::ffi::c_int
                            || (*p as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int)
                        && *p as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                            == 0x80 as ::core::ffi::c_int
                    {
                        p = p.offset(1);
                        if p < e
                            && *p as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                                == 0x80 as ::core::ffi::c_int
                        {
                            p = p.offset(1);
                        }
                    }
                    continue;
                } else {
                    let fresh42 = p;
                    p = p.offset(1);
                    let mut c2_0: ::core::ffi::c_uchar = *fresh42;
                    let fresh43 = p;
                    p = p.offset(1);
                    let mut c3: ::core::ffi::c_uchar = *fresh43;
                    if c2_0 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                        != 0x80 as ::core::ffi::c_int
                        || c as ::core::ffi::c_int == 0xe0 as ::core::ffi::c_int
                            && (c2_0 as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int
                        || c as ::core::ffi::c_int == 0xed as ::core::ffi::c_int
                            && c2_0 as ::core::ffi::c_int >= 0xa0 as ::core::ffi::c_int
                    {
                        let fresh44 = out;
                        out = out.offset(1);
                        *fresh44 = MBFL_BAD_INPUT as uint32_t;
                        p = p.offset(-(2 as ::core::ffi::c_int as isize));
                        continue;
                    } else if c3 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                        != 0x80 as ::core::ffi::c_int
                    {
                        let fresh45 = out;
                        out = out.offset(1);
                        *fresh45 = MBFL_BAD_INPUT as uint32_t;
                        p = p.offset(-1);
                        continue;
                    } else {
                        s = ((c as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                            << 12 as ::core::ffi::c_int
                            | (c2_0 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                                << 6 as ::core::ffi::c_int
                            | c3 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as ::core::ffi::c_uint;
                    }
                }
            } else if c as ::core::ffi::c_int >= 0xf0 as ::core::ffi::c_int
                && c as ::core::ffi::c_int <= 0xf4 as ::core::ffi::c_int
            {
                if (e.offset_from(p) as ::core::ffi::c_long) < 3 as ::core::ffi::c_long {
                    let fresh46 = out;
                    out = out.offset(1);
                    *fresh46 = MBFL_BAD_INPUT as uint32_t;
                    if p < e {
                        let mut c2_1: ::core::ffi::c_uchar = *p;
                        if c as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int
                            && c2_1 as ::core::ffi::c_int >= 0x90 as ::core::ffi::c_int
                            || c as ::core::ffi::c_int == 0xf4 as ::core::ffi::c_int
                                && (c2_1 as ::core::ffi::c_int) < 0x90 as ::core::ffi::c_int
                            || c as ::core::ffi::c_int >= 0xf1 as ::core::ffi::c_int
                                && c as ::core::ffi::c_int <= 0xf3 as ::core::ffi::c_int
                        {
                            while p < e
                                && *p as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                                    == 0x80 as ::core::ffi::c_int
                            {
                                p = p.offset(1);
                            }
                        }
                    }
                    continue;
                } else {
                    let fresh47 = p;
                    p = p.offset(1);
                    let mut c2_2: ::core::ffi::c_uchar = *fresh47;
                    let fresh48 = p;
                    p = p.offset(1);
                    let mut c3_0: ::core::ffi::c_uchar = *fresh48;
                    let fresh49 = p;
                    p = p.offset(1);
                    let mut c4: ::core::ffi::c_uchar = *fresh49;
                    if c2_2 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                        != 0x80 as ::core::ffi::c_int
                        || c as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int
                            && (c2_2 as ::core::ffi::c_int) < 0x90 as ::core::ffi::c_int
                        || c as ::core::ffi::c_int == 0xf4 as ::core::ffi::c_int
                            && c2_2 as ::core::ffi::c_int >= 0x90 as ::core::ffi::c_int
                    {
                        let fresh50 = out;
                        out = out.offset(1);
                        *fresh50 = MBFL_BAD_INPUT as uint32_t;
                        p = p.offset(-(3 as ::core::ffi::c_int as isize));
                        continue;
                    } else if c3_0 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                        != 0x80 as ::core::ffi::c_int
                    {
                        let fresh51 = out;
                        out = out.offset(1);
                        *fresh51 = MBFL_BAD_INPUT as uint32_t;
                        p = p.offset(-(2 as ::core::ffi::c_int as isize));
                        continue;
                    } else if c4 as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                        != 0x80 as ::core::ffi::c_int
                    {
                        let fresh52 = out;
                        out = out.offset(1);
                        *fresh52 = MBFL_BAD_INPUT as uint32_t;
                        p = p.offset(-1);
                        continue;
                    } else {
                        s = ((c as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int)
                            << 18 as ::core::ffi::c_int
                            | (c2_2 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                                << 12 as ::core::ffi::c_int
                            | (c3_0 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                                << 6 as ::core::ffi::c_int
                            | c4 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as ::core::ffi::c_uint;
                    }
                }
            } else {
                let fresh53 = out;
                out = out.offset(1);
                *fresh53 = MBFL_BAD_INPUT as uint32_t;
                continue;
            }
            let mut s1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut snd: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            if mbfilter_conv_r_map_tbl(
                s as ::core::ffi::c_int,
                &raw mut s1,
                n as ::core::ffi::c_uint,
                emoji_map,
            ) {
                s = convert_emoji.expect("non-null function pointer")(s1, &raw mut snd)
                    as ::core::ffi::c_uint;
                if php_zend_type_core::value_is_nonzero(snd) {
                    let fresh54 = out;
                    out = out.offset(1);
                    *fresh54 = snd as uint32_t;
                }
            }
            let fresh55 = out;
            out = out.offset(1);
            *fresh55 = s as uint32_t;
        }
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_utf8_docomo_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return mb_mobile_utf8_to_wchar(
        in_0,
        in_len,
        buf,
        bufsize,
        state,
        &raw const mbfl_docomo2uni_pua as *const [::core::ffi::c_ushort; 3],
        Some(
            mbfilter_sjis_emoji_docomo2unicode
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        4 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn mb_wchar_to_utf8_docomo(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    out = (*buf).out;
    limit = (*buf).limit;
    if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        == 0
    {
        return;
    }
    loop {
        let fresh34 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh34)) {
            break;
        }
        let fresh35 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh35;
        let mut s: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        let mut c1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if w < 0x110000 as uint32_t {
            if (w == '#' as i32 as uint32_t
                || w >= '0' as i32 as uint32_t && w <= '9' as i32 as uint32_t)
                && php_zend_type_core::value_is_nonzero(len)
            {
                let fresh36 = in_0;
                in_0 = in_0.offset(1);
                let mut w2: uint32_t = *fresh36;
                len = len.wrapping_sub(1);
                if w2 == 0x20e3 as uint32_t {
                    if w == '#' as i32 as uint32_t {
                        s = 0x2964 as ::core::ffi::c_uint;
                    } else if w == '0' as i32 as uint32_t {
                        s = 0x296f as ::core::ffi::c_uint;
                    } else {
                        s = (0x2966 as uint32_t)
                            .wrapping_add(w.wrapping_sub('1' as i32 as uint32_t))
                            as ::core::ffi::c_uint;
                    }
                } else {
                    in_0 = in_0.offset(-1);
                    len = len.wrapping_add(1);
                }
            } else if w == 0xa9 as uint32_t {
                s = 0x29b5 as ::core::ffi::c_uint;
            } else if w == 0xae as uint32_t {
                s = 0x29ba as ::core::ffi::c_uint;
            } else if w >= mb_tbl_uni_docomo2code2_min as uint32_t
                && w <= mb_tbl_uni_docomo2code2_max as uint32_t
            {
                let mut i: ::core::ffi::c_int = mbfl_bisec_srch2(
                    w as ::core::ffi::c_int,
                    &raw const mb_tbl_uni_docomo2code2_key as *const ::core::ffi::c_ushort,
                    mb_tbl_uni_docomo2code2_len,
                );
                if i >= 0 as ::core::ffi::c_int {
                    s = mb_tbl_uni_docomo2code2_value[i as usize] as ::core::ffi::c_uint;
                }
            } else if w >= mb_tbl_uni_docomo2code3_min as uint32_t
                && w <= mb_tbl_uni_docomo2code3_max as uint32_t
            {
                let mut i_0: ::core::ffi::c_int = mbfl_bisec_srch2(
                    w.wrapping_sub(0x10000 as uint32_t) as ::core::ffi::c_int,
                    &raw const mb_tbl_uni_docomo2code3_key as *const ::core::ffi::c_ushort,
                    mb_tbl_uni_docomo2code3_len,
                );
                if i_0 >= 0 as ::core::ffi::c_int {
                    s = mb_tbl_uni_docomo2code3_value[i_0 as usize] as ::core::ffi::c_uint;
                }
            } else if w >= mb_tbl_uni_docomo2code5_min as uint32_t
                && w <= mb_tbl_uni_docomo2code5_max as uint32_t
            {
                let mut i_1: ::core::ffi::c_int = mbfl_bisec_srch2(
                    w.wrapping_sub(0xf0000 as uint32_t) as ::core::ffi::c_int,
                    &raw const mb_tbl_uni_docomo2code5_key as *const ::core::ffi::c_ushort,
                    mb_tbl_uni_docomo2code5_len as ::core::ffi::c_int,
                );
                if i_1 >= 0 as ::core::ffi::c_int {
                    s = mb_tbl_uni_docomo2code5_val[i_1 as usize] as ::core::ffi::c_uint;
                }
            }
            if php_zend_type_core::value_is_nonzero(s)
                && mbfilter_conv_map_tbl(
                    s as ::core::ffi::c_int,
                    &raw mut c1,
                    4 as ::core::ffi::c_uint,
                    &raw const mbfl_docomo2uni_pua as *const [::core::ffi::c_ushort; 3],
                ) as ::core::ffi::c_int
                    != 0
            {
                w = c1 as uint32_t;
            }
            if w <= 0x7f as uint32_t {
                out = mb_convert_buf_add(out, w as ::core::ffi::c_char);
            } else if w <= 0x7ff as uint32_t {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(2 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add2(
                    out,
                    (w >> 6 as ::core::ffi::c_int & 0x1f as uint32_t | 0xc0 as uint32_t)
                        as ::core::ffi::c_char,
                    (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
                );
            } else if w <= 0xffff as uint32_t {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(3 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add3(
                    out,
                    (w >> 12 as ::core::ffi::c_int & 0xf as uint32_t | 0xe0 as uint32_t)
                        as ::core::ffi::c_char,
                    (w >> 6 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                        as ::core::ffi::c_char,
                    (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
                );
            } else {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(4 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add4(
                    out,
                    (w >> 18 as ::core::ffi::c_int & 0x7 as uint32_t | 0xf0 as uint32_t)
                        as ::core::ffi::c_char,
                    (w >> 12 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                        as ::core::ffi::c_char,
                    (w >> 6 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                        as ::core::ffi::c_char,
                    (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
                );
            }
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_utf8_docomo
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
            if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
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
unsafe extern "C" fn mb_utf8_kddi_a_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return mb_mobile_utf8_to_wchar(
        in_0,
        in_len,
        buf,
        bufsize,
        state,
        &raw const mbfl_kddi2uni_pua as *const [::core::ffi::c_ushort; 3],
        Some(
            mbfilter_sjis_emoji_kddi2unicode
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        7 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn mb_wchar_to_utf8_kddi(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
    mut emoji_map: *const [::core::ffi::c_ushort; 3],
    mut n: ::core::ffi::c_int,
    mut error_handler: mb_from_wchar_fn,
) {
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    out = (*buf).out;
    limit = (*buf).limit;
    if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        == 0
    {
        return;
    }
    let mut current_block_90: u64;
    loop {
        let fresh56 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh56)) {
            break;
        }
        let fresh57 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh57;
        let mut s: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        let mut c1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if w < 0x110000 as uint32_t {
            if (w == '#' as i32 as uint32_t
                || w >= '0' as i32 as uint32_t && w <= '9' as i32 as uint32_t)
                && php_zend_type_core::value_is_nonzero(len)
            {
                let fresh58 = in_0;
                in_0 = in_0.offset(1);
                let mut w2: uint32_t = *fresh58;
                len = len.wrapping_sub(1);
                if w2 == 0x20e3 as uint32_t {
                    if w == '#' as i32 as uint32_t {
                        s = 0x25bc as ::core::ffi::c_uint;
                    } else if w == '0' as i32 as uint32_t {
                        s = 0x2830 as ::core::ffi::c_uint;
                    } else {
                        s = (0x27a6 as uint32_t)
                            .wrapping_add(w.wrapping_sub('1' as i32 as uint32_t))
                            as ::core::ffi::c_uint;
                    }
                } else {
                    in_0 = in_0.offset(-1);
                    len = len.wrapping_add(1);
                }
            } else if w >= (0x1f1a5 as ::core::ffi::c_int + 'C' as i32) as uint32_t
                && w <= (0x1f1a5 as ::core::ffi::c_int + 'U' as i32) as uint32_t
            {
                if php_zend_type_core::value_is_nonzero(len) {
                    let fresh59 = in_0;
                    in_0 = in_0.offset(1);
                    let mut w2_0: uint32_t = *fresh59;
                    len = len.wrapping_sub(1);
                    if w2_0 >= (0x1f1a5 as ::core::ffi::c_int + 'B' as i32) as uint32_t
                        && w2_0 <= (0x1f1a5 as ::core::ffi::c_int + 'U' as i32) as uint32_t
                    {
                        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        loop {
                            if !(i < 10 as ::core::ffi::c_int) {
                                current_block_90 = 15345278821338558188;
                                break;
                            }
                            if w == (0x1f1a5 as ::core::ffi::c_int
                                + nflags_s[i as usize][0 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int)
                                as uint32_t
                                && w2_0
                                    == (0x1f1a5 as ::core::ffi::c_int
                                        + nflags_s[i as usize][1 as ::core::ffi::c_int as usize]
                                            as ::core::ffi::c_int)
                                        as uint32_t
                            {
                                s = nflags_code_kddi[i as usize] as ::core::ffi::c_uint;
                                current_block_90 = 14366300122238087296;
                                break;
                            } else {
                                i += 1;
                            }
                        }
                    } else {
                        current_block_90 = 15345278821338558188;
                    }
                    match current_block_90 {
                        14366300122238087296 => {}
                        _ => {
                            in_0 = in_0.offset(-1);
                            len = len.wrapping_add(1);
                            current_block_90 = 7205609094909031804;
                        }
                    }
                } else {
                    current_block_90 = 7205609094909031804;
                }
                match current_block_90 {
                    14366300122238087296 => {}
                    _ => {
                        (*buf).out = out;
                        (*buf).limit = limit;
                        mb_illegal_output(w, error_handler, buf);
                        out = (*buf).out;
                        limit = (*buf).limit;
                        if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len)
                            as ::core::ffi::c_int
                            == SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            == 0
                        {
                            return;
                        }
                        continue;
                    }
                }
            } else if w == 0xa9 as uint32_t {
                s = 0x27dc as ::core::ffi::c_uint;
            } else if w == 0xae as uint32_t {
                s = 0x27dd as ::core::ffi::c_uint;
            } else if w >= mb_tbl_uni_kddi2code2_min as uint32_t
                && w <= mb_tbl_uni_kddi2code2_max as uint32_t
            {
                let mut i_0: ::core::ffi::c_int = mbfl_bisec_srch2(
                    w as ::core::ffi::c_int,
                    &raw const mb_tbl_uni_kddi2code2_key as *const ::core::ffi::c_ushort,
                    mb_tbl_uni_kddi2code2_len,
                );
                if i_0 >= 0 as ::core::ffi::c_int {
                    s = mb_tbl_uni_kddi2code2_value[i_0 as usize] as ::core::ffi::c_uint;
                }
            } else if w >= mb_tbl_uni_kddi2code3_min as uint32_t
                && w <= mb_tbl_uni_kddi2code3_max as uint32_t
            {
                let mut i_1: ::core::ffi::c_int = mbfl_bisec_srch2(
                    w.wrapping_sub(0x10000 as uint32_t) as ::core::ffi::c_int,
                    &raw const mb_tbl_uni_kddi2code3_key as *const ::core::ffi::c_ushort,
                    mb_tbl_uni_kddi2code3_len,
                );
                if i_1 >= 0 as ::core::ffi::c_int {
                    s = mb_tbl_uni_kddi2code3_value[i_1 as usize] as ::core::ffi::c_uint;
                }
            } else if w >= mb_tbl_uni_kddi2code5_min as uint32_t
                && w <= mb_tbl_uni_kddi2code5_max as uint32_t
            {
                let mut i_2: ::core::ffi::c_int = mbfl_bisec_srch2(
                    w.wrapping_sub(0xf0000 as uint32_t) as ::core::ffi::c_int,
                    &raw const mb_tbl_uni_kddi2code5_key as *const ::core::ffi::c_ushort,
                    mb_tbl_uni_kddi2code5_len as ::core::ffi::c_int,
                );
                if i_2 >= 0 as ::core::ffi::c_int {
                    s = mb_tbl_uni_kddi2code5_val[i_2 as usize] as ::core::ffi::c_uint;
                }
            }
            if php_zend_type_core::value_is_nonzero(s)
                && mbfilter_conv_map_tbl(
                    s as ::core::ffi::c_int,
                    &raw mut c1,
                    n as ::core::ffi::c_uint,
                    emoji_map,
                ) as ::core::ffi::c_int
                    != 0
            {
                w = c1 as uint32_t;
            }
            if w <= 0x7f as uint32_t {
                out = mb_convert_buf_add(out, w as ::core::ffi::c_char);
            } else if w <= 0x7ff as uint32_t {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(2 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add2(
                    out,
                    (w >> 6 as ::core::ffi::c_int & 0x1f as uint32_t | 0xc0 as uint32_t)
                        as ::core::ffi::c_char,
                    (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
                );
            } else if w <= 0xffff as uint32_t {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(3 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add3(
                    out,
                    (w >> 12 as ::core::ffi::c_int & 0xf as uint32_t | 0xe0 as uint32_t)
                        as ::core::ffi::c_char,
                    (w >> 6 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                        as ::core::ffi::c_char,
                    (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
                );
            } else {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(4 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add4(
                    out,
                    (w >> 18 as ::core::ffi::c_int & 0x7 as uint32_t | 0xf0 as uint32_t)
                        as ::core::ffi::c_char,
                    (w >> 12 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                        as ::core::ffi::c_char,
                    (w >> 6 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                        as ::core::ffi::c_char,
                    (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
                );
            }
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(w, error_handler, buf);
            out = (*buf).out;
            limit = (*buf).limit;
            if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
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
unsafe extern "C" fn mb_wchar_to_utf8_kddi_a(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    mb_wchar_to_utf8_kddi(
        in_0,
        len,
        buf,
        end,
        &raw const mbfl_kddi2uni_pua as *const [::core::ffi::c_ushort; 3],
        7 as ::core::ffi::c_int,
        Some(
            mb_wchar_to_utf8_kddi_a
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
    );
}
unsafe extern "C" fn mb_utf8_kddi_b_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return mb_mobile_utf8_to_wchar(
        in_0,
        in_len,
        buf,
        bufsize,
        state,
        &raw const mbfl_kddi2uni_pua_b as *const [::core::ffi::c_ushort; 3],
        Some(
            mbfilter_sjis_emoji_kddi2unicode
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        8 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn mb_wchar_to_utf8_kddi_b(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    mb_wchar_to_utf8_kddi(
        in_0,
        len,
        buf,
        end,
        &raw const mbfl_kddi2uni_pua_b as *const [::core::ffi::c_ushort; 3],
        8 as ::core::ffi::c_int,
        Some(
            mb_wchar_to_utf8_kddi_b
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
    );
}
unsafe extern "C" fn mb_utf8_sb_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return mb_mobile_utf8_to_wchar(
        in_0,
        in_len,
        buf,
        bufsize,
        state,
        &raw const mbfl_sb2uni_pua as *const [::core::ffi::c_ushort; 3],
        Some(
            mbfilter_sjis_emoji_sb2unicode
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        6 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn mb_wchar_to_utf8_sb(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    out = (*buf).out;
    limit = (*buf).limit;
    if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        == 0
    {
        return;
    }
    let mut current_block_90: u64;
    loop {
        let fresh60 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh60)) {
            break;
        }
        let fresh61 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh61;
        let mut s: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        let mut c1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if w < 0x110000 as uint32_t {
            if (w == '#' as i32 as uint32_t
                || w >= '0' as i32 as uint32_t && w <= '9' as i32 as uint32_t)
                && php_zend_type_core::value_is_nonzero(len)
            {
                let fresh62 = in_0;
                in_0 = in_0.offset(1);
                let mut w2: uint32_t = *fresh62;
                len = len.wrapping_sub(1);
                if w2 == 0x20e3 as uint32_t {
                    if w == '#' as i32 as uint32_t {
                        s = 0x2817 as ::core::ffi::c_uint;
                    } else if w == '0' as i32 as uint32_t {
                        s = 0x282c as ::core::ffi::c_uint;
                    } else {
                        s = (0x2823 as uint32_t)
                            .wrapping_add(w.wrapping_sub('1' as i32 as uint32_t))
                            as ::core::ffi::c_uint;
                    }
                } else {
                    in_0 = in_0.offset(-1);
                    len = len.wrapping_add(1);
                }
            } else if w >= (0x1f1a5 as ::core::ffi::c_int + 'C' as i32) as uint32_t
                && w <= (0x1f1a5 as ::core::ffi::c_int + 'U' as i32) as uint32_t
            {
                if php_zend_type_core::value_is_nonzero(len) {
                    let fresh63 = in_0;
                    in_0 = in_0.offset(1);
                    let mut w2_0: uint32_t = *fresh63;
                    len = len.wrapping_sub(1);
                    if w2_0 >= (0x1f1a5 as ::core::ffi::c_int + 'B' as i32) as uint32_t
                        && w2_0 <= (0x1f1a5 as ::core::ffi::c_int + 'U' as i32) as uint32_t
                    {
                        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        loop {
                            if !(i < 10 as ::core::ffi::c_int) {
                                current_block_90 = 15345278821338558188;
                                break;
                            }
                            if w == (0x1f1a5 as ::core::ffi::c_int
                                + nflags_s[i as usize][0 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int)
                                as uint32_t
                                && w2_0
                                    == (0x1f1a5 as ::core::ffi::c_int
                                        + nflags_s[i as usize][1 as ::core::ffi::c_int as usize]
                                            as ::core::ffi::c_int)
                                        as uint32_t
                            {
                                s = nflags_code_sb[i as usize] as ::core::ffi::c_uint;
                                current_block_90 = 13581712674653229217;
                                break;
                            } else {
                                i += 1;
                            }
                        }
                    } else {
                        current_block_90 = 15345278821338558188;
                    }
                    match current_block_90 {
                        13581712674653229217 => {}
                        _ => {
                            in_0 = in_0.offset(-1);
                            len = len.wrapping_add(1);
                            current_block_90 = 7205609094909031804;
                        }
                    }
                } else {
                    current_block_90 = 7205609094909031804;
                }
                match current_block_90 {
                    13581712674653229217 => {}
                    _ => {
                        (*buf).out = out;
                        (*buf).limit = limit;
                        mb_illegal_output(
                            w,
                            Some(
                                mb_wchar_to_utf8_sb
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
                        if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len)
                            as ::core::ffi::c_int
                            == SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            == 0
                        {
                            return;
                        }
                        continue;
                    }
                }
            } else if w == 0xa9 as uint32_t {
                s = 0x2855 as ::core::ffi::c_uint;
            } else if w == 0xae as uint32_t {
                s = 0x2856 as ::core::ffi::c_uint;
            } else if w >= mb_tbl_uni_sb2code2_min as uint32_t
                && w <= mb_tbl_uni_sb2code2_max as uint32_t
            {
                let mut i_0: ::core::ffi::c_int = mbfl_bisec_srch2(
                    w as ::core::ffi::c_int,
                    &raw const mb_tbl_uni_sb2code2_key as *const ::core::ffi::c_ushort,
                    mb_tbl_uni_sb2code2_len,
                );
                if i_0 >= 0 as ::core::ffi::c_int {
                    s = mb_tbl_uni_sb2code2_value[i_0 as usize] as ::core::ffi::c_uint;
                }
            } else if w >= mb_tbl_uni_sb2code3_min as uint32_t
                && w <= mb_tbl_uni_sb2code3_max as uint32_t
            {
                let mut i_1: ::core::ffi::c_int = mbfl_bisec_srch2(
                    w.wrapping_sub(0x10000 as uint32_t) as ::core::ffi::c_int,
                    &raw const mb_tbl_uni_sb2code3_key as *const ::core::ffi::c_ushort,
                    mb_tbl_uni_sb2code3_len,
                );
                if i_1 >= 0 as ::core::ffi::c_int {
                    s = mb_tbl_uni_sb2code3_value[i_1 as usize] as ::core::ffi::c_uint;
                }
            } else if w >= mb_tbl_uni_sb2code5_min as uint32_t
                && w <= mb_tbl_uni_sb2code5_max as uint32_t
            {
                let mut i_2: ::core::ffi::c_int = mbfl_bisec_srch2(
                    w.wrapping_sub(0xf0000 as uint32_t) as ::core::ffi::c_int,
                    &raw const mb_tbl_uni_sb2code5_key as *const ::core::ffi::c_ushort,
                    mb_tbl_uni_sb2code5_len as ::core::ffi::c_int,
                );
                if i_2 >= 0 as ::core::ffi::c_int {
                    s = mb_tbl_uni_sb2code5_val[i_2 as usize] as ::core::ffi::c_uint;
                }
            }
            if php_zend_type_core::value_is_nonzero(s)
                && mbfilter_conv_map_tbl(
                    s as ::core::ffi::c_int,
                    &raw mut c1,
                    6 as ::core::ffi::c_uint,
                    &raw const mbfl_sb2uni_pua as *const [::core::ffi::c_ushort; 3],
                ) as ::core::ffi::c_int
                    != 0
            {
                w = c1 as uint32_t;
            }
            if w <= 0x7f as uint32_t {
                out = mb_convert_buf_add(out, w as ::core::ffi::c_char);
            } else if w <= 0x7ff as uint32_t {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(2 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add2(
                    out,
                    (w >> 6 as ::core::ffi::c_int & 0x1f as uint32_t | 0xc0 as uint32_t)
                        as ::core::ffi::c_char,
                    (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
                );
            } else if w <= 0xffff as uint32_t {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(3 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add3(
                    out,
                    (w >> 12 as ::core::ffi::c_int & 0xf as uint32_t | 0xe0 as uint32_t)
                        as ::core::ffi::c_char,
                    (w >> 6 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                        as ::core::ffi::c_char,
                    (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
                );
            } else {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(4 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add4(
                    out,
                    (w >> 18 as ::core::ffi::c_int & 0x7 as uint32_t | 0xf0 as uint32_t)
                        as ::core::ffi::c_char,
                    (w >> 12 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                        as ::core::ffi::c_char,
                    (w >> 6 as ::core::ffi::c_int & 0x3f as uint32_t | 0x80 as uint32_t)
                        as ::core::ffi::c_char,
                    (w & 0x3f as uint32_t | 0x80 as uint32_t) as ::core::ffi::c_char,
                );
            }
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_utf8_sb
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
            if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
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
pub const MBFL_OUTPUTFILTER_ILLEGAL_MODE_BADUTF8: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
static mut mb_tbl_uni_docomo2code2_min: ::core::ffi::c_int = 0x203c as ::core::ffi::c_int;
static mut mb_tbl_uni_docomo2code2_max: ::core::ffi::c_int = 0x3299 as ::core::ffi::c_int;
static mut mb_tbl_uni_docomo2code2_key: [::core::ffi::c_ushort; 63] = [
    0x203c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2049 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2122 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2194 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2195 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2196 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2197 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2198 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2199 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x21a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x231a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2601 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x260e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2614 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2615 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2648 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2649 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2650 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2651 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2652 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2653 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2660 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2663 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2665 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2666 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2668 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x267b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x267f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2702 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2708 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2709 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2712 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2728 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2757 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2764 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2934 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2935 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3030 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3299 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_docomo2code2_value: [::core::ffi::c_ushort; 63] = [
    0x2988 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2987 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x291b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x291a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2929 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x290b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28f4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28cb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28cd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28cf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2912 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2914 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2911 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2913 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x297b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x291f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28da as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2927 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28ef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28f9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2957 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2917 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2919 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2918 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2932 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x297e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2986 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2970 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2963 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2979 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2984 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_docomo2code2_len: ::core::ffi::c_int = 0;
static mut mb_tbl_uni_docomo2code3_min: ::core::ffi::c_int = 0x1f17f as ::core::ffi::c_int;
static mut mb_tbl_uni_docomo2code3_max: ::core::ffi::c_int = 0x1f6bb as ::core::ffi::c_int;
static mut mb_tbl_uni_docomo2code3_key: [::core::ffi::c_ushort; 169] = [
    0xf17f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf191 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf193 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf194 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf195 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf196 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf197 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf232 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf233 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf234 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf235 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf300 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf301 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf302 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf303 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf30a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf311 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf313 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf314 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf315 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf319 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf331 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf337 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf338 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf340 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf341 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf34c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf34e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf352 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf354 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf359 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf370 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf374 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf375 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf376 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf377 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf378 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf37a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf380 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf381 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf382 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf384 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf40c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf41f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf424 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf427 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf431 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf434 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf436 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf437 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf440 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf442 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf451 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf453 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf455 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf456 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf460 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf463 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf464 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf484 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf493 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf494 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf495 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4dd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4df as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf50d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf511 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf514 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf51a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf51b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf51c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf527 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf601 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf603 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf605 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf606 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf609 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf612 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf613 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf614 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf616 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf61c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf61e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf620 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf621 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf622 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf623 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf62d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf631 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf635 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf683 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf684 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf68c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf697 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf699 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6ad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_docomo2code3_value: [::core::ffi::c_ushort; 169] = [
    0x28f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2961 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28c9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2937 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2920 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2922 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2921 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2924 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2923 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29cb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29cd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29cf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29da as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28f5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28f6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2908 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2909 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x290a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2928 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28fe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28ff as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2900 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2901 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2902 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2930 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x290f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x297a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2983 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28db as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28dd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2996 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28ed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28ee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2926 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2925 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2915 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2916 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2981 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x291e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2992 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2995 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2993 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2906 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2931 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x291d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28f8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x291c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2935 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2994 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x297d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2971 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2972 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2973 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x297c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x297f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2980 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2982 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2985 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2989 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2999 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2936 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2910 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2907 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x290d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28de as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2954 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2953 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x290c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2952 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2905 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x290e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2960 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2997 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2974 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29d6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2977 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2976 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2975 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29db as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2978 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28df as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28e5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28f1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2962 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2998 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2903 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2904 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_docomo2code3_len: ::core::ffi::c_int = 0;
static mut mb_tbl_uni_kddi2code2_min: ::core::ffi::c_int = 0x2002 as ::core::ffi::c_int;
static mut mb_tbl_uni_kddi2code2_max: ::core::ffi::c_int = 0x3299 as ::core::ffi::c_int;
static mut mb_tbl_uni_kddi2code2_key: [::core::ffi::c_ushort; 112] = [
    0x2002 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2003 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2005 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x203c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2049 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2122 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2139 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2194 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2195 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2196 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2197 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2198 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2199 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x21a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x21aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x231a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x231b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25fe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2601 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x260e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2611 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2614 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2615 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x261d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x263a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2648 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2649 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2650 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2651 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2652 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2653 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2660 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2663 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2665 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2666 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2668 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x267b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x267f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2693 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26d4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2702 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2705 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2708 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2709 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2712 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2714 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2716 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2728 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2733 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2734 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2744 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2747 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x274c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x274e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2753 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2757 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2764 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2795 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2796 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2797 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2934 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2935 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b05 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b06 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b07 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b1b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b1c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b50 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b55 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3297 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3299 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_kddi2code2_value: [::core::ffi::c_ushort; 112] = [
    0x2811 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2810 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2812 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2568 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2567 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27da as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ff as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2818 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2700 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2711 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2840 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2710 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x277a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x277f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2713 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2714 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2715 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2716 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2717 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2718 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2719 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x271a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x271b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x271c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x271d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x271e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2825 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2827 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2826 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2740 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2703 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x272d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2705 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x273a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x273e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2709 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2712 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x271f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2708 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2852 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2738 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x279a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2737 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x282b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x282a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2725 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2841 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27db as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2707 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2706 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2819 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2569 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2565 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2566 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27cd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2775 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_kddi2code2_len: ::core::ffi::c_int = 0;
static mut mb_tbl_uni_kddi2code3_min: ::core::ffi::c_int = 0x1f004 as ::core::ffi::c_int;
static mut mb_tbl_uni_kddi2code3_max: ::core::ffi::c_int = 0x1f6c0 as ::core::ffi::c_int;
static mut mb_tbl_uni_kddi2code3_key: [::core::ffi::c_ushort; 508] = [
    0xf004 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf0cf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf170 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf171 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf17e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf17f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf18e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf191 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf192 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf193 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf194 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf195 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf197 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf198 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf199 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf19a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1ee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1ef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf202 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf22f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf233 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf235 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf239 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf23a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf250 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf251 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf300 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf301 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf302 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf303 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf305 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf306 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf308 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf309 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf30a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf30b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf30c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf30f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf311 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf313 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf314 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf319 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf31b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf320 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf330 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf331 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf334 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf335 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf337 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf338 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf339 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf33a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf33b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf33c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf33d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf33f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf340 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf341 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf342 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf344 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf345 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf346 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf347 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf348 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf349 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf34a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf34c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf34d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf34e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf34f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf351 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf352 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf353 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf354 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf355 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf356 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf357 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf358 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf359 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf360 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf361 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf362 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf363 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf364 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf365 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf366 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf367 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf368 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf369 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf36a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf36b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf36c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf36d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf36e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf36f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf370 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf371 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf372 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf373 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf374 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf375 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf376 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf377 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf378 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf379 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf37a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf37b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf380 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf381 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf382 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf383 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf384 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf385 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf386 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf387 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf388 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf389 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf390 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf391 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf392 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf393 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf40c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf40d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf414 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf417 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf418 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf419 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf41a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf41b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf41c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf41d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf41e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf420 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf421 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf422 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf423 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf424 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf425 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf427 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf428 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf429 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf430 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf431 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf432 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf433 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf434 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf435 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf436 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf437 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf438 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf43b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf43c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf43d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf43e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf440 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf442 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf443 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf444 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf445 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf446 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf447 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf448 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf449 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf451 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf452 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf453 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf454 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf455 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf456 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf457 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf458 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf459 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf460 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf462 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf463 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf468 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf469 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf46a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf46e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf46f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf470 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf471 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf472 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf473 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf474 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf475 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf476 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf477 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf478 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf479 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf480 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf483 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf484 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf485 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf486 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf487 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf488 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf489 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf490 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf491 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf493 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf494 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf495 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf496 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf498 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf499 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4cb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4cd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4cf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4da as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4db as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4dd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4de as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4df as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf503 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf50a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf50b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf50c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf50d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf50e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf50f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf510 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf511 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf512 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf514 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf516 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf517 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf518 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf519 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf51e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf51f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf520 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf521 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf522 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf523 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf524 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf525 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf526 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf527 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf528 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf529 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf52a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf52b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf52e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf530 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf534 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf535 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf536 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf537 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf538 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf539 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf53a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf53b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf53c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf53d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5fe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5ff as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf601 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf602 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf603 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf609 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf612 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf613 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf614 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf616 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf618 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf61a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf61c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf620 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf621 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf622 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf623 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf624 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf628 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf629 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf62a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf62b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf62d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf630 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf631 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf632 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf633 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf635 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf637 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf638 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf639 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf63a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf63b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf63c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf63d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf63e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf63f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf640 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf645 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf646 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf647 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf648 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf649 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf64a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf64b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf64c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf64d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf64e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf64f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf680 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf683 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf685 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf687 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf689 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf68c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf68f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf691 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf692 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf693 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf697 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf69a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6ad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_kddi2code3_value: [::core::ffi::c_ushort; 508] = [
    0x24bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2560 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x272a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2561 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x282f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2831 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x276c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2793 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2549 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2546 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2545 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2548 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2547 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2750 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x254a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x277b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2533 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2743 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x258b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2597 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2837 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x282c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x282e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x282d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2570 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2766 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2768 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x274e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2851 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24df as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2767 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2581 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2797 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2752 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2506 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2507 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2751 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2505 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2504 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2592 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2571 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2756 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2758 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x275a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2573 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2748 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2574 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24fe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2759 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24ff as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2501 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2838 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2500 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2572 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2502 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2503 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2771 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2535 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2582 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2583 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2584 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2585 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2586 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2587 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x258e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2591 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2754 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2508 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2509 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2755 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2730 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2745 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2746 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2576 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2747 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2823 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2753 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2824 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2539 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x274d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2863 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2536 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2575 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2532 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2538 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2531 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2530 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x257a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2787 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x279b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x278c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2820 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2540 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2822 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2722 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2742 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2821 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x274a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2749 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2528 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x274c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x257b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2855 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2789 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x278a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2578 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2527 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x278b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2517 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x273b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x273d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x273c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2579 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x273f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2529 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x272f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2847 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2731 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x272e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2727 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2728 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24cb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2541 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2544 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2741 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2542 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2543 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2557 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2537 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2556 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2761 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x258f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2590 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2555 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2757 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2764 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25ae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2760 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2558 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2763 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2553 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2859 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2559 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2857 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x275b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x275f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2577 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x275c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x275d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2765 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2762 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x275e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2858 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x257e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2580 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2772 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2828 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2829 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x257f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2783 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2784 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2777 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2521 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x277d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2520 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2860 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2782 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24de as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24ee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24ef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2791 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2788 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2720 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2563 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x279e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2562 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2780 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x277e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2785 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2526 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2534 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x254b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x254c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x254d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x254e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x254f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2550 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2551 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2552 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x257c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x257d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x274f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2856 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2792 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2770 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2773 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x277c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2554 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x278d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x278f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24ed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2794 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x276f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2798 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2861 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2525 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25ad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x276e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24f5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x258c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2833 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2769 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2834 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2835 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x276a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2778 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2779 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x276d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2594 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2781 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2774 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2776 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x274b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2800 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2801 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2809 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2593 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2806 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2790 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2813 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2814 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2724 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2726 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2849 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2721 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2723 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24dd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x272c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2816 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2817 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27a3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2815 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x259a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x279f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2848 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2846 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24db as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24cf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2799 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2802 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2786 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2850 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2804 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2795 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2808 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x279c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2843 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x279d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2796 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2845 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2842 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2844 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x258d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ff as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2807 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2862 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2805 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2803 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x278e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24da as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2704 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27cf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27cb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27de as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27df as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2854 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2744 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x259c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2518 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2510 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2514 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2519 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x276b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2595 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2511 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x259f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2516 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2515 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2513 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2832 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2512 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x259b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2599 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x259d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2598 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2596 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x259e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2522 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2523 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2524 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2588 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x258a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2589 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2739 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2734 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2853 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2733 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x272b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2735 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2736 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24cd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2564 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2701 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2702 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2732 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2729 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_kddi2code3_len: ::core::ffi::c_int = 0;
static mut mb_tbl_uni_sb2code2_min: ::core::ffi::c_int = 0x2122 as ::core::ffi::c_int;
static mut mb_tbl_uni_sb2code2_max: ::core::ffi::c_int = 0x3299 as ::core::ffi::c_int;
static mut mb_tbl_uni_sb2code2_key: [::core::ffi::c_ushort; 70] = [
    0x2122 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2196 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2197 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2198 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2199 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x23ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2601 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x260e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2614 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2615 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x261d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x263a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2648 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2649 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x264f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2650 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2651 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2652 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2653 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2660 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2663 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2665 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2666 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2668 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x267f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26f5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2702 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2708 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2728 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2733 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2734 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x274c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2753 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2754 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2755 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2757 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2764 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b05 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b06 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b07 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b50 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b55 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x303d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3297 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3299 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_sb2code2_value: [::core::ffi::c_ushort; 70] = [
    0x2b2e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2840 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2843 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2844 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2841 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2842 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x296a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2969 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2929 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x296b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2965 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2846 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2847 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2848 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2849 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x284f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2850 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2851 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2815 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2816 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2813 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2814 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27cb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2811 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2859 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2938 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2936 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2968 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2852 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2957 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2934 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2992 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2930 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2932 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2931 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2940 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2941 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2942 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2818 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2839 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x283a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2994 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_sb2code2_len: ::core::ffi::c_int = 0;
static mut mb_tbl_uni_sb2code3_min: ::core::ffi::c_int = 0x1f004 as ::core::ffi::c_int;
static mut mb_tbl_uni_sb2code3_max: ::core::ffi::c_int = 0x1f6c0 as ::core::ffi::c_int;
static mut mb_tbl_uni_sb2code3_key: [::core::ffi::c_ushort; 387] = [
    0xf004 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf170 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf171 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf17e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf17f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf18e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf192 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf194 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf195 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf197 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf199 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf19a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1ee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1ef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf201 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf202 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf21a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf22f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf233 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf235 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf236 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf237 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf238 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf239 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf23a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf250 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf300 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf302 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf303 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf304 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf305 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf306 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf307 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf308 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf30a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf319 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf31f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf334 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf335 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf337 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf338 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf339 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf33a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf33b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf33e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf340 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf341 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf342 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf343 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf345 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf346 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf349 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf34a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf34e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf353 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf354 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf358 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf359 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf35f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf361 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf362 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf363 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf366 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf367 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf370 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf371 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf372 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf373 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf374 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf375 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf376 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf378 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf37a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf37b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf380 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf381 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf382 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf383 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf384 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf385 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf386 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf387 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf388 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf389 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf38f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf390 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf391 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf392 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf393 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3ef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf40d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf40e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf411 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf412 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf414 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf417 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf418 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf419 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf41a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf41b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf41f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf420 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf424 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf426 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf427 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf428 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf42f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf430 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf431 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf433 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf434 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf435 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf436 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf437 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf438 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf439 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf43a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf43b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf440 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf442 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf443 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf444 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf446 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf447 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf448 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf449 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf44f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf450 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf451 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf452 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf454 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf455 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf457 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf458 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf459 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf45f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf460 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf461 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf462 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf463 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf466 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf467 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf468 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf469 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf46b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf46e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf46f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf471 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf472 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf473 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf474 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf475 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf476 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf477 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf478 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf47f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf480 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf481 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf482 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf483 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf484 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf485 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf486 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf487 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf488 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf489 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf48f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf490 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf491 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf492 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf493 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf494 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf497 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf498 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf499 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf49f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4d6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4dd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4ee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf50a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf50d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf511 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf512 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf513 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf514 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf51d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf51e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf525 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf528 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf52b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf52f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf530 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf531 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf532 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf533 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf534 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf550 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf551 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf552 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf553 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf554 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf555 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf556 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf557 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf558 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf559 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf55a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf55b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf601 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf602 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf603 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf604 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf609 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf60f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf612 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf613 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf614 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf616 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf618 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf61a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf61c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf61d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf61e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf620 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf621 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf622 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf623 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf625 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf628 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf62a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf62d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf630 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf631 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf632 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf633 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf637 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf645 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf646 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf647 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf64c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf64f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf680 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf683 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf684 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf685 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf687 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf689 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf68c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf68f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf691 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf692 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf693 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf695 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf697 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf699 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf69a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6ad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_sb2code3_value: [::core::ffi::c_ushort; 387] = [
    0x27d5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b29 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b2a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b2c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b2b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2830 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2819 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2854 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b0a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b05 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b08 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b04 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b07 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b06 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b02 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b0b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b09 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b03 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x282f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2833 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2832 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2831 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x281f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x282e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2834 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x282d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2adb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ae3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x296d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ae1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ae2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ae4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x296c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2986 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2987 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2983 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2950 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2952 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2982 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2984 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2adc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2adf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2966 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29cb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2963 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2964 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2967 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2993 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2add as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2953 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ae0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2991 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27eb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ace as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ada as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ade as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2acb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2afe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2989 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2af9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2afa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27cd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27db as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2960 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2961 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2962 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2935 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2933 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27da as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2937 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2956 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2958 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2800 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2af8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ff as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2afb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aff as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2afc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2afd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b24 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b20 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b1f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b25 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b26 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b1d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b1c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2939 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b19 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b1a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b18 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2975 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b1e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b27 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b17 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2973 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b22 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2970 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b23 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x296f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2974 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2972 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b28 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b1b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b21 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2971 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2835 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2836 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2837 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2838 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2997 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2981 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2926 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2998 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2927 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2999 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b2d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2921 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2922 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2924 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2925 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b0c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b0d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b0e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b0f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b10 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b11 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b12 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b13 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x296e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b15 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b16 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x299f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2923 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2954 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2955 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2985 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2abd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ad5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2943 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2acf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2990 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x297a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2995 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27cf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2980 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2996 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2857 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2858 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2812 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2928 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27d1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2853 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2845 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2810 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2951 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2821 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2822 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2820 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2944 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2945 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2946 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2947 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2948 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2949 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x295b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b14 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2a9c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aaa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2977 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2a9d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2976 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2a9a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2a9b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2a9f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aaf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27ad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2978 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2979 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2a9e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2a99 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2abb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2abc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2abe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2abf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ab5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2acd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2acc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2959 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2801 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2aca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2802 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2809 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27dd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27df as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x298d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27de as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2808 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27f9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2988 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_sb2code3_len: ::core::ffi::c_int = 0;
static mut mb_tbl_uni_docomo2code5_min: ::core::ffi::c_int = 0xfe82d as ::core::ffi::c_int;
static mut mb_tbl_uni_docomo2code5_max: ::core::ffi::c_int = 0xfee33 as ::core::ffi::c_int;
static mut mb_tbl_uni_docomo2code5_key: [::core::ffi::c_ushort; 37] = [
    0xe82d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee10 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee11 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee12 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee13 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee14 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee15 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee16 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee17 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee18 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee19 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee1a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee1b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee1c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee1d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee1e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee1f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee20 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee21 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee22 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee23 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee24 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee25 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee26 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee27 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee28 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee29 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee2a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee2b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee2c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee2d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee2e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee2f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee30 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee31 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee32 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee33 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_docomo2code5_val: [::core::ffi::c_ushort; 37] = [
    0x2965 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2955 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2956 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2958 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2959 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2990 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2991 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x292f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2933 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2934 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2938 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2939 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x293f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2940 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2941 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2942 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2943 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2944 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2945 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2946 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2947 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2948 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2949 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x294f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2950 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2951 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_docomo2code5_len: ::core::ffi::c_ushort = 0;
static mut mb_tbl_uni_kddi2code5_min: ::core::ffi::c_int = 0xfe82d as ::core::ffi::c_int;
static mut mb_tbl_uni_kddi2code5_max: ::core::ffi::c_int = 0xfee4a as ::core::ffi::c_int;
static mut mb_tbl_uni_kddi2code5_key: [::core::ffi::c_ushort; 14] = [
    0xe82d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe83c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb89 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee41 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee42 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee43 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee44 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee45 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee46 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee47 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee48 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee49 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee4a as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_kddi2code5_val: [::core::ffi::c_ushort; 14] = [
    0x27b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x280a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2839 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x27fb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2836 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_kddi2code5_len: ::core::ffi::c_ushort = 0;
static mut mb_tbl_uni_sb2code5_min: ::core::ffi::c_int = 0xfe4c5 as ::core::ffi::c_int;
static mut mb_tbl_uni_sb2code5_max: ::core::ffi::c_int = 0xfee7d as ::core::ffi::c_int;
static mut mb_tbl_uni_sb2code5_key: [::core::ffi::c_ushort; 15] = [
    0xe4c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee70 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee71 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee72 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee73 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee74 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee75 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee76 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee77 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee78 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee79 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee7a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee7b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee7d as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_sb2code5_val: [::core::ffi::c_ushort; 15] = [
    0x2b01 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b2f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b30 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b31 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b32 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b33 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b34 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b35 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x285f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2860 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2861 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut mb_tbl_uni_sb2code5_len: ::core::ffi::c_ushort = 0;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MBFL_BAD_INPUT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
unsafe extern "C" fn run_static_initializers() {
    mb_tbl_uni_docomo2code5_len = (::core::mem::size_of::<[::core::ffi::c_ushort; 37]>() as usize)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
        as ::core::ffi::c_ushort;
    mb_tbl_uni_docomo2code3_len = (::core::mem::size_of::<[::core::ffi::c_ushort; 169]>() as usize)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
        as ::core::ffi::c_int;
    mb_tbl_uni_docomo2code2_len = (::core::mem::size_of::<[::core::ffi::c_ushort; 63]>() as usize)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
        as ::core::ffi::c_int;
    mb_tbl_uni_kddi2code5_len = (::core::mem::size_of::<[::core::ffi::c_ushort; 14]>() as usize)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
        as ::core::ffi::c_ushort;
    mb_tbl_uni_kddi2code3_len = (::core::mem::size_of::<[::core::ffi::c_ushort; 508]>() as usize)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
        as ::core::ffi::c_int;
    mb_tbl_uni_kddi2code2_len = (::core::mem::size_of::<[::core::ffi::c_ushort; 112]>() as usize)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
        as ::core::ffi::c_int;
    mb_tbl_uni_sb2code5_len = (::core::mem::size_of::<[::core::ffi::c_ushort; 15]>() as usize)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
        as ::core::ffi::c_ushort;
    mb_tbl_uni_sb2code3_len = (::core::mem::size_of::<[::core::ffi::c_ushort; 387]>() as usize)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
        as ::core::ffi::c_int;
    mb_tbl_uni_sb2code2_len = (::core::mem::size_of::<[::core::ffi::c_ushort; 70]>() as usize)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
        as ::core::ffi::c_int;
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
