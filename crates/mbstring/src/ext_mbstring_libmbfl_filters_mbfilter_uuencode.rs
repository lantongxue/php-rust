extern "C" {
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn mbfl_filt_conv_common_ctor(filter: *mut mbfl_convert_filter);
    fn mbfl_filt_conv_common_flush(filter: *mut mbfl_convert_filter) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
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
pub const uudec_state_size: C2RustUnnamed_0 = 3;
pub const uudec_state_skip_newline: C2RustUnnamed_0 = 8;
pub const uudec_state_a: C2RustUnnamed_0 = 4;
pub const uudec_state_ground: C2RustUnnamed_0 = 0;
pub const uudec_state_d: C2RustUnnamed_0 = 7;
pub const uudec_state_c: C2RustUnnamed_0 = 6;
pub const uudec_state_b: C2RustUnnamed_0 = 5;
pub const uudec_state_until_newline: C2RustUnnamed_0 = 2;
pub const uudec_state_inbegin: C2RustUnnamed_0 = 1;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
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
pub static mut mbfl_encoding_uuencode: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_uuencode,
        name: b"UUENCODE\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"x-uuencode\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: ::core::ptr::null::<*const ::core::ffi::c_char>()
            as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: ::core::ptr::null::<mbfl_convert_vtbl>(),
        output_filter: ::core::ptr::null::<mbfl_convert_vtbl>(),
        to_wchar: Some(
            mb_uuencode_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_uuencode
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
#[no_mangle]
pub static mut vtbl_uuencode_8bit: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_uuencode,
        to: mbfl_no_encoding_8bit,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_uudec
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
static mut uuenc_begin_text: *const ::core::ffi::c_char =
    b"begin \0" as *const u8 as *const ::core::ffi::c_char;
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_uudec(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    match (*filter).status {
        0 => {
            if (*filter).cache == 0 as ::core::ffi::c_int && c == 'b' as i32 {
                (*filter).status = uudec_state_inbegin as ::core::ffi::c_int;
                (*filter).cache = 1 as ::core::ffi::c_int;
            } else if c == '\n' as i32 {
                (*filter).cache = 0 as ::core::ffi::c_int;
            } else {
                (*filter).cache += 1;
            }
        }
        1 => {
            let fresh25 = (*filter).cache;
            (*filter).cache = (*filter).cache + 1;
            if *uuenc_begin_text.offset(fresh25 as isize) as ::core::ffi::c_int != c {
                (*filter).status = uudec_state_ground as ::core::ffi::c_int;
            } else if (*filter).cache == 5 as ::core::ffi::c_int {
                (*filter).status = uudec_state_until_newline as ::core::ffi::c_int;
                (*filter).cache = 0 as ::core::ffi::c_int;
            }
        }
        2 => {
            if c == '\n' as i32 {
                (*filter).status = uudec_state_size as ::core::ffi::c_int;
            }
        }
        3 => {
            n = (c - ' ' as i32 & 0o77 as ::core::ffi::c_int) as ::core::ffi::c_char
                as ::core::ffi::c_int;
            (*filter).cache = n << 24 as ::core::ffi::c_int;
            (*filter).status = uudec_state_a as ::core::ffi::c_int;
        }
        4 => {
            n = (c - ' ' as i32 & 0o77 as ::core::ffi::c_int) as ::core::ffi::c_char
                as ::core::ffi::c_int;
            (*filter).cache |= n << 16 as ::core::ffi::c_int;
            (*filter).status = uudec_state_b as ::core::ffi::c_int;
        }
        5 => {
            n = (c - ' ' as i32 & 0o77 as ::core::ffi::c_int) as ::core::ffi::c_char
                as ::core::ffi::c_int;
            (*filter).cache |= n << 8 as ::core::ffi::c_int;
            (*filter).status = uudec_state_c as ::core::ffi::c_int;
        }
        6 => {
            n = (c - ' ' as i32 & 0o77 as ::core::ffi::c_int) as ::core::ffi::c_char
                as ::core::ffi::c_int;
            (*filter).cache |= n;
            (*filter).status = uudec_state_d as ::core::ffi::c_int;
        }
        7 => {
            let mut A: ::core::ffi::c_int = 0;
            let mut B: ::core::ffi::c_int = 0;
            let mut C: ::core::ffi::c_int = 0;
            let mut D: ::core::ffi::c_int = (c - ' ' as i32 & 0o77 as ::core::ffi::c_int)
                as ::core::ffi::c_char
                as ::core::ffi::c_int;
            A = (*filter).cache >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int;
            B = (*filter).cache >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int;
            C = (*filter).cache & 0xff as ::core::ffi::c_int;
            n = (*filter).cache >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int;
            let fresh26 = n;
            n = n - 1;
            if fresh26 > 0 as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    A << 2 as ::core::ffi::c_int | B >> 4 as ::core::ffi::c_int,
                    (*filter).data,
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            let fresh27 = n;
            n = n - 1;
            if fresh27 > 0 as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    B << 4 as ::core::ffi::c_int | C >> 2 as ::core::ffi::c_int,
                    (*filter).data,
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            let fresh28 = n;
            n = n - 1;
            if fresh28 > 0 as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    C << 6 as ::core::ffi::c_int | D,
                    (*filter).data,
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            if n < 0 as ::core::ffi::c_int {
                n = 0 as ::core::ffi::c_int;
            }
            (*filter).cache = n << 24 as ::core::ffi::c_int;
            if n == 0 as ::core::ffi::c_int {
                (*filter).status = uudec_state_skip_newline as ::core::ffi::c_int;
            } else {
                (*filter).status = uudec_state_a as ::core::ffi::c_int;
            }
        }
        8 => {
            (*filter).status = uudec_state_size as ::core::ffi::c_int;
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mb_uuencode_to_wchar(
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
    let mut _state: ::core::ffi::c_uint = *state & 0xff as ::core::ffi::c_uint;
    let mut size: ::core::ffi::c_uint = *state >> 8 as ::core::ffi::c_int;
    while p < e && limit.offset_from(out) as ::core::ffi::c_long >= 3 as ::core::ffi::c_long {
        let fresh17 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh17;
        let mut a: ::core::ffi::c_uint = 0;
        let mut b: ::core::ffi::c_uint = 0;
        let mut c_0: ::core::ffi::c_uint = 0;
        let mut d: ::core::ffi::c_uint = 0;
        match _state {
            0 => {
                if c as ::core::ffi::c_int == 'b' as i32 {
                    if e.offset_from(p) as ::core::ffi::c_long >= 5 as ::core::ffi::c_long
                        && memcmp(
                            p as *const ::core::ffi::c_void,
                            uuenc_begin_text.offset(1 as ::core::ffi::c_int as isize)
                                as *const ::core::ffi::c_void,
                            5 as size_t,
                        ) == 0 as ::core::ffi::c_int
                    {
                        p = p.offset(5 as ::core::ffi::c_int as isize);
                        while p < e && {
                            let fresh18 = p;
                            p = p.offset(1);
                            *fresh18 as ::core::ffi::c_int != '\n' as i32
                        } {}
                        _state = uudec_state_size as ::core::ffi::c_int as ::core::ffi::c_uint;
                    }
                }
            }
            3 => {
                size = (c as ::core::ffi::c_int - ' ' as i32 & 0o77 as ::core::ffi::c_int)
                    as ::core::ffi::c_char as ::core::ffi::c_uint;
                _state = uudec_state_a as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
            4 => {
                if (e.offset_from(p) as ::core::ffi::c_long) < 4 as ::core::ffi::c_long {
                    p = e;
                } else {
                    a = (c as ::core::ffi::c_int - ' ' as i32 & 0o77 as ::core::ffi::c_int)
                        as ::core::ffi::c_char as ::core::ffi::c_uint;
                    let fresh19 = p;
                    p = p.offset(1);
                    b = (*fresh19 as ::core::ffi::c_int - ' ' as i32 & 0o77 as ::core::ffi::c_int)
                        as ::core::ffi::c_char as ::core::ffi::c_uint;
                    let fresh20 = p;
                    p = p.offset(1);
                    c_0 = (*fresh20 as ::core::ffi::c_int - ' ' as i32 & 0o77 as ::core::ffi::c_int)
                        as ::core::ffi::c_char as ::core::ffi::c_uint;
                    let fresh21 = p;
                    p = p.offset(1);
                    d = (*fresh21 as ::core::ffi::c_int - ' ' as i32 & 0o77 as ::core::ffi::c_int)
                        as ::core::ffi::c_char as ::core::ffi::c_uint;
                    if size > 0 as ::core::ffi::c_uint {
                        let fresh22 = out;
                        out = out.offset(1);
                        *fresh22 = ((a << 2 as ::core::ffi::c_int | b >> 4 as ::core::ffi::c_int)
                            & 0xff as ::core::ffi::c_uint)
                            as uint32_t;
                        size = size.wrapping_sub(1);
                    }
                    if size > 0 as ::core::ffi::c_uint {
                        let fresh23 = out;
                        out = out.offset(1);
                        *fresh23 = ((b << 4 as ::core::ffi::c_int | c_0 >> 2 as ::core::ffi::c_int)
                            & 0xff as ::core::ffi::c_uint)
                            as uint32_t;
                        size = size.wrapping_sub(1);
                    }
                    if size > 0 as ::core::ffi::c_uint {
                        let fresh24 = out;
                        out = out.offset(1);
                        *fresh24 = ((c_0 << 6 as ::core::ffi::c_int | d)
                            & 0xff as ::core::ffi::c_uint)
                            as uint32_t;
                        size = size.wrapping_sub(1);
                    }
                    _state = (if php_zend_type_core::value_is_nonzero(size) {
                        uudec_state_a as ::core::ffi::c_int
                    } else {
                        uudec_state_skip_newline as ::core::ffi::c_int
                    }) as ::core::ffi::c_uint;
                }
            }
            8 => {
                _state = uudec_state_size as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
            _ => {}
        }
    }
    *state = size << 8 as ::core::ffi::c_int | _state;
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn uuencode_six_bits(mut bits: ::core::ffi::c_uint) -> ::core::ffi::c_uchar {
    if bits == 0 as ::core::ffi::c_uint {
        return '`' as i32 as ::core::ffi::c_uchar;
    } else {
        return bits.wrapping_add(32 as ::core::ffi::c_uint) as ::core::ffi::c_uchar;
    };
}
unsafe extern "C" fn mb_wchar_to_uuencode(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    let mut w_0: uint32_t = 0;
    let mut w2_1: uint32_t = 0;
    let mut w3_1: uint32_t = 0;
    let mut current_block: u64;
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    out = (*buf).out;
    limit = (*buf).limit;
    if (mb_convert_buf_ensure(
        buf,
        &raw mut out,
        &raw mut limit,
        len.wrapping_add(2 as size_t)
            .wrapping_mul(4 as size_t)
            .wrapping_div(3 as size_t)
            .wrapping_add(
                len.wrapping_add(44 as size_t)
                    .wrapping_div(45 as size_t)
                    .wrapping_mul(2 as size_t),
            )
            .wrapping_add(
                (if php_zend_type_core::value_is_nonzero((*buf).state) {
                    0 as size_t
                } else {
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t
                }),
            )
            .wrapping_add(4 as size_t),
    ) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        == 0
    {
        return;
    }
    let mut bytes_encoded: ::core::ffi::c_uint = (*buf).state as ::core::ffi::c_uint
        >> 1 as ::core::ffi::c_int
        & 0x7f as ::core::ffi::c_uint;
    let mut n_cached_bits: ::core::ffi::c_uint = (*buf).state as ::core::ffi::c_uint
        >> 8 as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_uint;
    let mut cached_bits: ::core::ffi::c_uint =
        (*buf).state as ::core::ffi::c_uint >> 16 as ::core::ffi::c_int;
    if php_zend_type_core::value_is_zero((*buf).state) {
        let mut s: *mut ::core::ffi::c_char = b"begin 0644 filename\n\0" as *const u8
            as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        while *s != 0 {
            out = mb_convert_buf_add(out, *s);
            s = s.offset(1);
        }
        out = mb_convert_buf_add(
            out,
            (if len < 45 as size_t {
                len
            } else {
                45 as size_t
            })
            .wrapping_add(32 as size_t) as ::core::ffi::c_char,
        );
        (*buf).state |= 1 as uint32_t;
        current_block = 7333393191927787629;
    } else if php_zend_type_core::value_is_zero(len) && php_zend_type_core::value_is_nonzero(end as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(bytes_encoded) && php_zend_type_core::value_is_zero(n_cached_bits)
    {
        /* C: `MB_CONVERT_BUF_STORE(buf, out - 1, limit)` — remove the
         * trailing length byte the previous call left behind. The old
         * code stored `(*buf).out - 1`, the stale write position from
         * function entry, which after a realloc in
         * mb_convert_buf_ensure points into the freed buffer and makes
         * the result length garbage (GH-26110, R214). Store the local
         * `out`, rebased by ensure, instead. */
        (*buf).out = out.offset(-1);
        (*buf).limit = limit;
        return;
    } else {
        let mut len_byte: *mut ::core::ffi::c_uchar = out
            .offset(
                -(bytes_encoded
                    .wrapping_mul(4 as ::core::ffi::c_uint)
                    .wrapping_div(3 as ::core::ffi::c_uint) as isize),
            )
            .offset(-(1 as ::core::ffi::c_int as isize));
        if php_zend_type_core::value_is_nonzero(n_cached_bits) {
            len_byte = len_byte.offset(
                -((if n_cached_bits == 2 as ::core::ffi::c_uint {
                    1 as ::core::ffi::c_int
                } else {
                    2 as ::core::ffi::c_int
                }) as isize),
            );
        }
        *len_byte = (if (bytes_encoded as size_t).wrapping_add(len).wrapping_add(
            (if php_zend_type_core::value_is_nonzero(n_cached_bits) {
                (if n_cached_bits == 2 as ::core::ffi::c_uint {
                    1 as ::core::ffi::c_int
                } else {
                    2 as ::core::ffi::c_int
                })
            } else {
                0 as ::core::ffi::c_int
            }) as size_t,
        ) < 45 as size_t
        {
            (bytes_encoded as size_t).wrapping_add(len).wrapping_add(
                (if php_zend_type_core::value_is_nonzero(n_cached_bits) {
                    (if n_cached_bits == 2 as ::core::ffi::c_uint {
                        1 as ::core::ffi::c_int
                    } else {
                        2 as ::core::ffi::c_int
                    })
                } else {
                    0 as ::core::ffi::c_int
                }) as size_t,
            )
        } else {
            45 as size_t
        })
        .wrapping_add(32 as size_t) as ::core::ffi::c_uchar;
        if php_zend_type_core::value_is_nonzero(n_cached_bits) {
            if n_cached_bits == 2 as ::core::ffi::c_uint {
                let mut w: uint32_t = cached_bits as uint32_t;
                let mut w2: uint32_t = 0 as uint32_t;
                let mut w3: uint32_t = 0 as uint32_t;
                if php_zend_type_core::value_is_nonzero(len) {
                    let fresh10 = in_0;
                    in_0 = in_0.offset(1);
                    w2 = *fresh10;
                    len = len.wrapping_sub(1);
                }
                if php_zend_type_core::value_is_nonzero(len) {
                    let fresh11 = in_0;
                    in_0 = in_0.offset(1);
                    w3 = *fresh11;
                    len = len.wrapping_sub(1);
                }
                out = mb_convert_buf_add3(
                    out,
                    uuencode_six_bits(
                        ((w as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int).wrapping_add(
                            w2 as ::core::ffi::c_uint >> 4 as ::core::ffi::c_int
                                & 0xf as ::core::ffi::c_uint,
                        ),
                    ) as ::core::ffi::c_char,
                    uuencode_six_bits(
                        ((w2 as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int)
                            .wrapping_add(
                                w3 as ::core::ffi::c_uint >> 6 as ::core::ffi::c_int
                                    & 0x3 as ::core::ffi::c_uint,
                            ),
                    ) as ::core::ffi::c_char,
                    uuencode_six_bits(w3 as ::core::ffi::c_uint & 0x3f as ::core::ffi::c_uint)
                        as ::core::ffi::c_char,
                );
            } else {
                let mut w2_0: uint32_t = cached_bits as uint32_t;
                let mut w3_0: uint32_t = 0 as uint32_t;
                if php_zend_type_core::value_is_nonzero(len) {
                    let fresh12 = in_0;
                    in_0 = in_0.offset(1);
                    w3_0 = *fresh12;
                    len = len.wrapping_sub(1);
                }
                out = mb_convert_buf_add2(
                    out,
                    uuencode_six_bits(
                        ((w2_0 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int).wrapping_add(
                            w3_0 as ::core::ffi::c_uint >> 6 as ::core::ffi::c_int
                                & 0x3 as ::core::ffi::c_uint,
                        ),
                    ) as ::core::ffi::c_char,
                    uuencode_six_bits(w3_0 as ::core::ffi::c_uint & 0x3f as ::core::ffi::c_uint)
                        as ::core::ffi::c_char,
                );
            }
            cached_bits = 0 as ::core::ffi::c_uint;
            n_cached_bits = cached_bits;
            current_block = 16040860246843474171;
        } else {
            current_block = 7333393191927787629;
        }
    }
    loop {
        match current_block {
            16040860246843474171 => {
                bytes_encoded = bytes_encoded.wrapping_add(3 as ::core::ffi::c_uint);
                if bytes_encoded >= 45 as ::core::ffi::c_uint {
                    out = mb_convert_buf_add(out, '\n' as i32 as ::core::ffi::c_char);
                    if php_zend_type_core::value_is_nonzero(len) || !end {
                        out = mb_convert_buf_add(
                            out,
                            (if len < 45 as size_t {
                                len
                            } else {
                                45 as size_t
                            })
                            .wrapping_add(32 as size_t)
                                as ::core::ffi::c_char,
                        );
                    }
                    bytes_encoded = 0 as ::core::ffi::c_uint;
                }
                current_block = 7333393191927787629;
            }
            _ => {
                let fresh13 = len;
                len = len.wrapping_sub(1);
                if !(php_zend_type_core::value_is_nonzero(fresh13)) {
                    break;
                }
                let fresh14 = in_0;
                in_0 = in_0.offset(1);
                w_0 = *fresh14;
                w2_1 = 0 as uint32_t;
                w3_1 = 0 as uint32_t;
                if php_zend_type_core::value_is_zero(len) {
                    if !end {
                        out = mb_convert_buf_add(
                            out,
                            uuencode_six_bits(
                                w_0 as ::core::ffi::c_uint >> 2 as ::core::ffi::c_int
                                    & 0x3f as ::core::ffi::c_uint,
                            ) as ::core::ffi::c_char,
                        );
                        cached_bits = (w_0 & 0x3 as uint32_t) as ::core::ffi::c_uint;
                        n_cached_bits = 2 as ::core::ffi::c_uint;
                        break;
                    }
                } else {
                    let fresh15 = in_0;
                    in_0 = in_0.offset(1);
                    w2_1 = *fresh15;
                    len = len.wrapping_sub(1);
                }
                if php_zend_type_core::value_is_zero(len) {
                    if !end {
                        out = mb_convert_buf_add2(
                            out,
                            uuencode_six_bits(
                                w_0 as ::core::ffi::c_uint >> 2 as ::core::ffi::c_int
                                    & 0x3f as ::core::ffi::c_uint,
                            ) as ::core::ffi::c_char,
                            uuencode_six_bits(
                                ((w_0 as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint)
                                    << 4 as ::core::ffi::c_int)
                                    .wrapping_add(
                                        w2_1 as ::core::ffi::c_uint >> 4 as ::core::ffi::c_int
                                            & 0xf as ::core::ffi::c_uint,
                                    ),
                            ) as ::core::ffi::c_char,
                        );
                        cached_bits = (w2_1 & 0xf as uint32_t) as ::core::ffi::c_uint;
                        n_cached_bits = 4 as ::core::ffi::c_uint;
                        break;
                    }
                } else {
                    let fresh16 = in_0;
                    in_0 = in_0.offset(1);
                    w3_1 = *fresh16;
                    len = len.wrapping_sub(1);
                }
                out = mb_convert_buf_add4(
                    out,
                    uuencode_six_bits(
                        w_0 as ::core::ffi::c_uint >> 2 as ::core::ffi::c_int
                            & 0x3f as ::core::ffi::c_uint,
                    ) as ::core::ffi::c_char,
                    uuencode_six_bits(
                        ((w_0 as ::core::ffi::c_uint & 0x3 as ::core::ffi::c_uint)
                            << 4 as ::core::ffi::c_int)
                            .wrapping_add(
                                w2_1 as ::core::ffi::c_uint >> 4 as ::core::ffi::c_int
                                    & 0xf as ::core::ffi::c_uint,
                            ),
                    ) as ::core::ffi::c_char,
                    uuencode_six_bits(
                        ((w2_1 as ::core::ffi::c_uint & 0xf as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int)
                            .wrapping_add(
                                w3_1 as ::core::ffi::c_uint >> 6 as ::core::ffi::c_int
                                    & 0x3 as ::core::ffi::c_uint,
                            ),
                    ) as ::core::ffi::c_char,
                    uuencode_six_bits(w3_1 as ::core::ffi::c_uint & 0x3f as ::core::ffi::c_uint)
                        as ::core::ffi::c_char,
                );
                current_block = 16040860246843474171;
            }
        }
    }
    if php_zend_type_core::value_is_nonzero(bytes_encoded) && php_zend_type_core::value_is_nonzero(end as ::core::ffi::c_int) {
        out = mb_convert_buf_add(out, '\n' as i32 as ::core::ffi::c_char);
    }
    (*buf).state = (cached_bits as uint32_t & 0xff as uint32_t) << 16 as ::core::ffi::c_int
        | (n_cached_bits as uint32_t & 0xff as uint32_t) << 8 as ::core::ffi::c_int
        | (bytes_encoded as uint32_t & 0x7f as uint32_t) << 1 as ::core::ffi::c_int
        | (*buf).state & 1 as uint32_t;
    (*buf).out = out;
    (*buf).limit = limit;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MBFL_ENCTYPE_SBCS: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
