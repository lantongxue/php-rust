extern "C" {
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
    fn mbfl_filt_conv_illegal_output(
        c: ::core::ffi::c_int,
        filter: *mut mbfl_convert_filter,
    ) -> ::core::ffi::c_int;
    fn mbfl_filt_conv_common_ctor(filter: *mut mbfl_convert_filter);
    fn mb_illegal_output(bad_cp: uint32_t, fn_0: mb_from_wchar_fn, buf: *mut mb_convert_buf);
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint16_t = __uint16_t;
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
static mut mbfl_encoding_utf7imap_aliases: [*const ::core::ffi::c_char; 2] = [
    b"mUTF-7\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub static mut mbfl_encoding_utf7imap: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_utf7imap,
        name: b"UTF7-IMAP\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: ::core::ptr::null::<::core::ffi::c_char>(),
        aliases: &raw const mbfl_encoding_utf7imap_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: 0 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_utf7imap_wchar,
        output_filter: &raw const vtbl_wchar_utf7imap,
        to_wchar: Some(
            mb_utf7imap_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_utf7imap
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: Some(
            mb_check_utf7imap as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, size_t) -> bool,
        ),
        cut: None,
    }
};
#[no_mangle]
pub static mut vtbl_utf7imap_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_utf7imap,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_utf7imap_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_utf7imap_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_utf7imap: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_utf7imap,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_utf7imap
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_wchar_utf7imap_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_utf7imap_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut s: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if (*filter).status != 0 as ::core::ffi::c_int {
        if c >= 'A' as i32 && c <= 'Z' as i32 {
            n = c - 65 as ::core::ffi::c_int;
        } else if c >= 'a' as i32 && c <= 'z' as i32 {
            n = c - 71 as ::core::ffi::c_int;
        } else if c >= '0' as i32 && c <= '9' as i32 {
            n = c + 4 as ::core::ffi::c_int;
        } else if c == '+' as i32 {
            n = 62 as ::core::ffi::c_int;
        } else if c == ',' as i32 {
            n = 63 as ::core::ffi::c_int;
        }
        if n < 0 as ::core::ffi::c_int || n > 63 as ::core::ffi::c_int {
            if c == '-' as i32 {
                if (*filter).status == 1 as ::core::ffi::c_int {
                    (*filter).status = 0 as ::core::ffi::c_int;
                    (*filter).cache = (*filter).status;
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        '&' as i32, (*filter).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                } else if php_zend_type_core::value_is_nonzero((*filter).cache) {
                    (*filter).status = 0 as ::core::ffi::c_int;
                    (*filter).cache = (*filter).status;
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
                    (*filter).cache = (*filter).status;
                }
            } else {
                (*filter).status = 0 as ::core::ffi::c_int;
                (*filter).cache = (*filter).status;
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
            }
            return 0 as ::core::ffi::c_int;
        }
    }
    match (*filter).status {
        0 => {
            if c == '&' as i32 {
                (*filter).status += 1;
            } else if c >= 0x20 as ::core::ffi::c_int && c <= 0x7e as ::core::ffi::c_int {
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
            } else if Some(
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
        }
        1 | 2 => {
            (*filter).cache |= n << 10 as ::core::ffi::c_int;
            (*filter).status = 3 as ::core::ffi::c_int;
        }
        3 => {
            (*filter).cache |= n << 4 as ::core::ffi::c_int;
            (*filter).status = 4 as ::core::ffi::c_int;
        }
        4 => {
            s = n >> 2 as ::core::ffi::c_int & 0xf as ::core::ffi::c_int
                | (*filter).cache & 0xffff as ::core::ffi::c_int;
            n = (n & 0x3 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
            (*filter).status = 5 as ::core::ffi::c_int;
            if s >= 0xd800 as ::core::ffi::c_int && s < 0xdc00 as ::core::ffi::c_int {
                s = ((s & 0x3ff as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                    + 0x400000 as ::core::ffi::c_int
                    | n;
                (*filter).cache = s;
            } else if s >= 0xdc00 as ::core::ffi::c_int && s < 0xe000 as ::core::ffi::c_int {
                if (*filter).cache & 0xfff0000 as ::core::ffi::c_int != 0 {
                    s &= 0x3ff as ::core::ffi::c_int;
                    s |= ((*filter).cache & 0xfff0000 as ::core::ffi::c_int)
                        >> 6 as ::core::ffi::c_int;
                    (*filter).cache = n;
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
                } else if Some(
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
                (*filter).cache = n;
                if s < 0x20 as ::core::ffi::c_int
                    || s > 0x7e as ::core::ffi::c_int
                    || s == '&' as i32
                {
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
                } else if Some(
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
            }
        }
        5 => {
            (*filter).cache |= n << 8 as ::core::ffi::c_int;
            (*filter).status = 6 as ::core::ffi::c_int;
        }
        6 => {
            (*filter).cache |= n << 2 as ::core::ffi::c_int;
            (*filter).status = 7 as ::core::ffi::c_int;
        }
        7 => {
            s = n >> 4 as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int
                | (*filter).cache & 0xffff as ::core::ffi::c_int;
            n = (n & 0xf as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
            (*filter).status = 8 as ::core::ffi::c_int;
            if s >= 0xd800 as ::core::ffi::c_int && s < 0xdc00 as ::core::ffi::c_int {
                s = ((s & 0x3ff as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                    + 0x400000 as ::core::ffi::c_int
                    | n;
                (*filter).cache = s;
            } else if s >= 0xdc00 as ::core::ffi::c_int && s < 0xe000 as ::core::ffi::c_int {
                if (*filter).cache & 0xfff0000 as ::core::ffi::c_int != 0 {
                    s &= 0x3ff as ::core::ffi::c_int;
                    s |= ((*filter).cache & 0xfff0000 as ::core::ffi::c_int)
                        >> 6 as ::core::ffi::c_int;
                    (*filter).cache = n;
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
                } else if Some(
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
                (*filter).cache = n;
                if s < 0x20 as ::core::ffi::c_int
                    || s > 0x7e as ::core::ffi::c_int
                    || s == '&' as i32
                {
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
                } else if Some(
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
            }
        }
        8 => {
            (*filter).cache |= n << 6 as ::core::ffi::c_int;
            (*filter).status = 9 as ::core::ffi::c_int;
        }
        9 => {
            s = n | (*filter).cache & 0xffff as ::core::ffi::c_int;
            (*filter).status = 2 as ::core::ffi::c_int;
            if s >= 0xd800 as ::core::ffi::c_int && s < 0xdc00 as ::core::ffi::c_int {
                s = ((s & 0x3ff as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                    + 0x400000 as ::core::ffi::c_int;
                (*filter).cache = s;
            } else if s >= 0xdc00 as ::core::ffi::c_int && s < 0xe000 as ::core::ffi::c_int {
                if (*filter).cache & 0xfff0000 as ::core::ffi::c_int != 0 {
                    s &= 0x3ff as ::core::ffi::c_int;
                    s |= ((*filter).cache & 0xfff0000 as ::core::ffi::c_int)
                        >> 6 as ::core::ffi::c_int;
                    (*filter).cache = 0 as ::core::ffi::c_int;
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
                } else if Some(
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
                (*filter).cache = 0 as ::core::ffi::c_int;
                if s < 0x20 as ::core::ffi::c_int
                    || s > 0x7e as ::core::ffi::c_int
                    || s == '&' as i32
                {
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
                } else if Some(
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
            }
        }
        _ => {
            unreachable!();
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_utf7imap_wchar_flush(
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
static mut mbfl_utf7imap_base64_table: [::core::ffi::c_uchar; 65] = [
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_wchar_utf7imap(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut s: ::core::ffi::c_int = 0;
    if c == '&' as i32 {
        n = 1 as ::core::ffi::c_int;
    } else if c >= 0x20 as ::core::ffi::c_int && c <= 0x7e as ::core::ffi::c_int
        || c == 0 as ::core::ffi::c_int
    {
        n = 2 as ::core::ffi::c_int;
    } else if c >= 0 as ::core::ffi::c_int && c < MBFL_WCSPLANE_UCS2MAX {
    } else if c >= MBFL_WCSPLANE_SUPMIN && c < MBFL_WCSPLANE_SUPMAX {
        s = (c >> 10 as ::core::ffi::c_int) - 0x40 as ::core::ffi::c_int
            | 0xd800 as ::core::ffi::c_int;
        if Some(
            (*filter)
                .filter_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(s, filter)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        s = c & 0x3ff as ::core::ffi::c_int | 0xdc00 as ::core::ffi::c_int;
        if Some(
            (*filter)
                .filter_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(s, filter)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 0 as ::core::ffi::c_int;
    } else {
        if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
        return 0 as ::core::ffi::c_int;
    }
    match (*filter).status {
        0 => {
            if n != 0 as ::core::ffi::c_int {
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
                if n == 1 as ::core::ffi::c_int {
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        0x2d as ::core::ffi::c_int, (*filter).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            } else {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    0x26 as ::core::ffi::c_int, (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                (*filter).status = 1 as ::core::ffi::c_int;
                (*filter).cache = c;
            }
        }
        1 => {
            s = (*filter).cache;
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                mbfl_utf7imap_base64_table
                    [(s >> 10 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(s >> 4 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
                (*filter).data,
            ) < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
            if n != 0 as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    mbfl_utf7imap_base64_table
                        [(s << 2 as ::core::ffi::c_int & 0x3c as ::core::ffi::c_int) as usize]
                        as ::core::ffi::c_int,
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
                .expect("non-null function pointer")('-' as i32, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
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
                if n == 1 as ::core::ffi::c_int {
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        '-' as i32, (*filter).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                (*filter).status = 0 as ::core::ffi::c_int;
            } else {
                (*filter).status = 2 as ::core::ffi::c_int;
                (*filter).cache = (s & 0xf as ::core::ffi::c_int) << 16 as ::core::ffi::c_int | c;
            }
        }
        2 => {
            s = (*filter).cache;
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                mbfl_utf7imap_base64_table
                    [(s >> 14 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(s >> 8 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(s >> 2 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
                (*filter).data,
            ) < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
            if n != 0 as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    mbfl_utf7imap_base64_table
                        [(s << 4 as ::core::ffi::c_int & 0x30 as ::core::ffi::c_int) as usize]
                        as ::core::ffi::c_int,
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
                .expect("non-null function pointer")('-' as i32, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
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
                if n == 1 as ::core::ffi::c_int {
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        '-' as i32, (*filter).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                (*filter).status = 0 as ::core::ffi::c_int;
            } else {
                (*filter).status = 3 as ::core::ffi::c_int;
                (*filter).cache = (s & 0x3 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int | c;
            }
        }
        3 => {
            s = (*filter).cache;
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                mbfl_utf7imap_base64_table
                    [(s >> 12 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(s >> 6 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table[(s & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
                (*filter).data,
            ) < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
            if n != 0 as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")('-' as i32, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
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
                if n == 1 as ::core::ffi::c_int {
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        '-' as i32, (*filter).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                (*filter).status = 0 as ::core::ffi::c_int;
            } else {
                (*filter).status = 1 as ::core::ffi::c_int;
                (*filter).cache = c;
            }
        }
        _ => {
            unreachable!();
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_utf7imap_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut status: ::core::ffi::c_int = (*filter).status;
    let mut cache: ::core::ffi::c_int = (*filter).cache;
    (*filter).cache = 0 as ::core::ffi::c_int;
    (*filter).status = (*filter).cache;
    match status {
        1 => {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                mbfl_utf7imap_base64_table
                    [(cache >> 10 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(cache >> 4 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(cache << 2 as ::core::ffi::c_int & 0x3c as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
            .expect("non-null function pointer")('-' as i32, (*filter).data)
                < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        2 => {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                mbfl_utf7imap_base64_table
                    [(cache >> 14 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(cache >> 8 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(cache >> 2 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(cache << 4 as ::core::ffi::c_int & 0x30 as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
            .expect("non-null function pointer")('-' as i32, (*filter).data)
                < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        3 => {
            if Some(
                (*filter)
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                mbfl_utf7imap_base64_table
                    [(cache >> 12 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table
                    [(cache >> 6 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
                mbfl_utf7imap_base64_table[(cache & 0x3f as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int,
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
            .expect("non-null function pointer")('-' as i32, (*filter).data)
                < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn is_base64_end(mut c: ::core::ffi::c_uchar) -> bool {
    return c as ::core::ffi::c_int >= DASH;
}
unsafe extern "C" fn decode_base64(mut c: ::core::ffi::c_uchar) -> ::core::ffi::c_uchar {
    if c as ::core::ffi::c_int >= 'A' as i32 && c as ::core::ffi::c_int <= 'Z' as i32 {
        return (c as ::core::ffi::c_int - 65 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    } else if c as ::core::ffi::c_int >= 'a' as i32 && c as ::core::ffi::c_int <= 'z' as i32 {
        return (c as ::core::ffi::c_int - 71 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    } else if c as ::core::ffi::c_int >= '0' as i32 && c as ::core::ffi::c_int <= '9' as i32 {
        return (c as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    } else if c as ::core::ffi::c_int == '+' as i32 {
        return 62 as ::core::ffi::c_uchar;
    } else if c as ::core::ffi::c_int == ',' as i32 {
        return 63 as ::core::ffi::c_uchar;
    } else if c as ::core::ffi::c_int == '-' as i32 {
        return DASH as ::core::ffi::c_uchar;
    }
    return ILLEGAL as ::core::ffi::c_uchar;
}
unsafe extern "C" fn handle_utf16_cp(
    mut cp: uint16_t,
    mut out: *mut uint32_t,
    mut surrogate1: *mut uint16_t,
) -> *mut uint32_t {
    loop {
        if *surrogate1 != 0 {
            if cp as ::core::ffi::c_int >= 0xdc00 as ::core::ffi::c_int
                && cp as ::core::ffi::c_int <= 0xdfff as ::core::ffi::c_int
            {
                let fresh29 = out;
                out = out.offset(1);
                *fresh29 = (((*surrogate1 as ::core::ffi::c_int & 0x3ff as ::core::ffi::c_int)
                    << 10 as ::core::ffi::c_int)
                    + (cp as ::core::ffi::c_int & 0x3ff as ::core::ffi::c_int)
                    + 0x10000 as ::core::ffi::c_int) as uint32_t;
                *surrogate1 = 0 as uint16_t;
                break;
            } else {
                let fresh30 = out;
                out = out.offset(1);
                *fresh30 = MBFL_BAD_INPUT as uint32_t;
                *surrogate1 = 0 as uint16_t;
            }
        } else {
            if cp as ::core::ffi::c_int >= 0xd800 as ::core::ffi::c_int
                && cp as ::core::ffi::c_int <= 0xdbff as ::core::ffi::c_int
            {
                *surrogate1 = cp;
            } else if cp as ::core::ffi::c_int >= 0xdc00 as ::core::ffi::c_int
                && cp as ::core::ffi::c_int <= 0xdfff as ::core::ffi::c_int
            {
                let fresh31 = out;
                out = out.offset(1);
                *fresh31 = MBFL_BAD_INPUT as uint32_t;
            } else if cp as ::core::ffi::c_int >= 0x20 as ::core::ffi::c_int
                && cp as ::core::ffi::c_int <= 0x7e as ::core::ffi::c_int
                && cp as ::core::ffi::c_int != '&' as i32
            {
                let fresh32 = out;
                out = out.offset(1);
                *fresh32 = MBFL_BAD_INPUT as uint32_t;
            } else {
                let fresh33 = out;
                out = out.offset(1);
                *fresh33 = cp as uint32_t;
            }
            break;
        }
    }
    return out;
}
unsafe extern "C" fn handle_base64_end(
    mut n: ::core::ffi::c_uchar,
    mut out: *mut uint32_t,
    mut base64: *mut bool,
    mut abrupt: bool,
    mut surrogate1: *mut uint16_t,
) -> *mut uint32_t {
    if php_zend_type_core::value_is_nonzero(abrupt as ::core::ffi::c_int)
        || n as ::core::ffi::c_int == ILLEGAL
        || php_zend_type_core::value_is_nonzero(*surrogate1 as ::core::ffi::c_int)
    {
        let fresh34 = out;
        out = out.offset(1);
        *fresh34 = MBFL_BAD_INPUT as uint32_t;
        *surrogate1 = 0 as uint16_t;
    }
    *base64 = php_zend_type_core::value_is_nonzero(false_0);
    return out;
}
unsafe extern "C" fn mb_utf7imap_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    let mut p: *mut ::core::ffi::c_uchar = *in_0;
    let mut e: *mut ::core::ffi::c_uchar = p.offset(*in_len as isize);
    let mut out: *mut uint32_t = buf;
    let mut limit: *mut uint32_t = buf
        .offset(bufsize as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut base64: bool = *state & 1 as ::core::ffi::c_uint != 0;
    let mut surrogate1: uint16_t = (*state >> 1 as ::core::ffi::c_int) as uint16_t;
    while p < e && out < limit {
        if base64 {
            if (limit.offset_from(out) as ::core::ffi::c_long) < 4 as ::core::ffi::c_long {
                break;
            }
            let fresh14 = p;
            p = p.offset(1);
            let mut n1: ::core::ffi::c_uchar = decode_base64(*fresh14);
            if is_base64_end(n1) {
                out =
                    handle_base64_end(n1, out, &raw mut base64, php_zend_type_core::value_is_nonzero(false_0), &raw mut surrogate1);
            } else if p == e {
                out = handle_base64_end(n1, out, &raw mut base64, php_zend_type_core::value_is_nonzero(true_0), &raw mut surrogate1);
            } else {
                let fresh15 = p;
                p = p.offset(1);
                let mut n2: ::core::ffi::c_uchar = decode_base64(*fresh15);
                if is_base64_end(n2) as ::core::ffi::c_int != 0 || p == e {
                    out = handle_base64_end(
                        n2,
                        out,
                        &raw mut base64,
                        php_zend_type_core::value_is_nonzero(true_0),
                        &raw mut surrogate1,
                    );
                } else {
                    let fresh16 = p;
                    p = p.offset(1);
                    let mut n3: ::core::ffi::c_uchar = decode_base64(*fresh16);
                    if is_base64_end(n3) {
                        out = handle_base64_end(
                            n3,
                            out,
                            &raw mut base64,
                            php_zend_type_core::value_is_nonzero(true_0),
                            &raw mut surrogate1,
                        );
                    } else {
                        out = handle_utf16_cp(
                            ((n1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                                | (n2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (n3 as ::core::ffi::c_int & 0x3c as ::core::ffi::c_int)
                                    >> 2 as ::core::ffi::c_int)
                                as uint16_t,
                            out,
                            &raw mut surrogate1,
                        );
                        if p == e {
                            if n3 as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int != 0
                                || php_zend_type_core::value_is_nonzero(surrogate1 as ::core::ffi::c_int)
                            {
                                let fresh17 = out;
                                out = out.offset(1);
                                *fresh17 = MBFL_BAD_INPUT as uint32_t;
                            }
                            break;
                        } else {
                            let fresh18 = p;
                            p = p.offset(1);
                            let mut n4: ::core::ffi::c_uchar = decode_base64(*fresh18);
                            if is_base64_end(n4) {
                                out = handle_base64_end(
                                    n4,
                                    out,
                                    &raw mut base64,
                                    n3 as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int != 0,
                                    &raw mut surrogate1,
                                );
                            } else if p == e {
                                out = handle_base64_end(
                                    n4,
                                    out,
                                    &raw mut base64,
                                    php_zend_type_core::value_is_nonzero(true_0),
                                    &raw mut surrogate1,
                                );
                            } else {
                                let fresh19 = p;
                                p = p.offset(1);
                                let mut n5: ::core::ffi::c_uchar = decode_base64(*fresh19);
                                if is_base64_end(n5) as ::core::ffi::c_int != 0 || p == e {
                                    out = handle_base64_end(
                                        n5,
                                        out,
                                        &raw mut base64,
                                        php_zend_type_core::value_is_nonzero(true_0),
                                        &raw mut surrogate1,
                                    );
                                } else {
                                    let fresh20 = p;
                                    p = p.offset(1);
                                    let mut n6: ::core::ffi::c_uchar = decode_base64(*fresh20);
                                    if is_base64_end(n6) {
                                        out = handle_base64_end(
                                            n6,
                                            out,
                                            &raw mut base64,
                                            php_zend_type_core::value_is_nonzero(true_0),
                                            &raw mut surrogate1,
                                        );
                                    } else {
                                        out = handle_utf16_cp(
                                            ((n3 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                                                | (n4 as ::core::ffi::c_int)
                                                    << 8 as ::core::ffi::c_int
                                                | (n5 as ::core::ffi::c_int)
                                                    << 2 as ::core::ffi::c_int
                                                | (n6 as ::core::ffi::c_int
                                                    & 0x30 as ::core::ffi::c_int)
                                                    >> 4 as ::core::ffi::c_int)
                                                as uint16_t,
                                            out,
                                            &raw mut surrogate1,
                                        );
                                        if p == e {
                                            if n6 as ::core::ffi::c_int & 0xf as ::core::ffi::c_int
                                                != 0
                                                || php_zend_type_core::value_is_nonzero(surrogate1 as ::core::ffi::c_int)
                                            {
                                                let fresh21 = out;
                                                out = out.offset(1);
                                                *fresh21 = MBFL_BAD_INPUT as uint32_t;
                                            }
                                            break;
                                        } else {
                                            let fresh22 = p;
                                            p = p.offset(1);
                                            let mut n7: ::core::ffi::c_uchar =
                                                decode_base64(*fresh22);
                                            if is_base64_end(n7) {
                                                out = handle_base64_end(
                                                    n7,
                                                    out,
                                                    &raw mut base64,
                                                    n6 as ::core::ffi::c_int
                                                        & 0xf as ::core::ffi::c_int
                                                        != 0,
                                                    &raw mut surrogate1,
                                                );
                                            } else if p == e {
                                                out = handle_base64_end(
                                                    n7,
                                                    out,
                                                    &raw mut base64,
                                                    php_zend_type_core::value_is_nonzero(true_0),
                                                    &raw mut surrogate1,
                                                );
                                            } else {
                                                let fresh23 = p;
                                                p = p.offset(1);
                                                let mut n8: ::core::ffi::c_uchar =
                                                    decode_base64(*fresh23);
                                                if is_base64_end(n8) {
                                                    out = handle_base64_end(
                                                        n8,
                                                        out,
                                                        &raw mut base64,
                                                        php_zend_type_core::value_is_nonzero(true_0),
                                                        &raw mut surrogate1,
                                                    );
                                                } else {
                                                    out = handle_utf16_cp(
                                                        ((n6 as ::core::ffi::c_int)
                                                            << 12 as ::core::ffi::c_int
                                                            | (n7 as ::core::ffi::c_int)
                                                                << 6 as ::core::ffi::c_int
                                                            | n8 as ::core::ffi::c_int)
                                                            as uint16_t,
                                                        out,
                                                        &raw mut surrogate1,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            let fresh24 = p;
            p = p.offset(1);
            let mut c: ::core::ffi::c_uchar = *fresh24;
            if c as ::core::ffi::c_int == '&' as i32 {
                if p < e && *p as ::core::ffi::c_int == '-' as i32 {
                    let fresh25 = out;
                    out = out.offset(1);
                    *fresh25 = '&' as i32 as uint32_t;
                    p = p.offset(1);
                } else {
                    base64 = php_zend_type_core::value_is_nonzero(true_0);
                }
            } else if c as ::core::ffi::c_int >= 0x20 as ::core::ffi::c_int
                && c as ::core::ffi::c_int <= 0x7e as ::core::ffi::c_int
            {
                let fresh26 = out;
                out = out.offset(1);
                *fresh26 = c as uint32_t;
            } else {
                let fresh27 = out;
                out = out.offset(1);
                *fresh27 = MBFL_BAD_INPUT as uint32_t;
            }
        }
    }
    if p == e && php_zend_type_core::value_is_nonzero(base64 as ::core::ffi::c_int) {
        let fresh28 = out;
        out = out.offset(1);
        *fresh28 = MBFL_BAD_INPUT as uint32_t;
    }
    *state = ((surrogate1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
        | base64 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut mbfl_base64_table: [::core::ffi::c_uchar; 65] = [
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
unsafe extern "C" fn mb_wchar_to_utf7imap(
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
    let mut base64: bool = false;
    let mut nbits: ::core::ffi::c_uchar = 0;
    let mut cache: ::core::ffi::c_uchar = 0;
    base64 = (*buf).state & 1 as uint32_t != 0;
    nbits = ((*buf).state >> 1 as ::core::ffi::c_int & 0x7 as uint32_t) as ::core::ffi::c_uchar;
    cache = ((*buf).state >> 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    loop {
        let fresh12 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh12)) {
            break;
        }
        let fresh13 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh13;
        if base64 {
            if w >= 0x20 as uint32_t && w <= 0x7e as uint32_t {
                base64 = php_zend_type_core::value_is_nonzero(false_0);
                in_0 = in_0.offset(-1);
                len = len.wrapping_add(1);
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
                if php_zend_type_core::value_is_nonzero(nbits) {
                    out = mb_convert_buf_add(
                        out,
                        mbfl_base64_table[((cache as ::core::ffi::c_int)
                            << 6 as ::core::ffi::c_int - nbits as ::core::ffi::c_int
                            & 0x3f as ::core::ffi::c_int)
                            as usize] as ::core::ffi::c_char,
                    );
                }
                cache = 0 as ::core::ffi::c_uchar;
                nbits = cache;
                out = mb_convert_buf_add(out, '-' as i32 as ::core::ffi::c_char);
            } else if w >= MBFL_WCSPLANE_UTF32MAX as uint32_t {
                (*buf).state = ((cache as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (nbits as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | base64 as ::core::ffi::c_int) as uint32_t;
                (*buf).out = out;
                (*buf).limit = limit;
                mb_illegal_output(
                    w,
                    Some(
                        mb_wchar_to_utf7imap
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
                if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len)
                    as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                base64 = (*buf).state & 1 as uint32_t != 0;
                nbits = ((*buf).state >> 1 as ::core::ffi::c_int & 0x7 as uint32_t)
                    as ::core::ffi::c_uchar;
                cache = ((*buf).state >> 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
            } else {
                let mut bits: uint64_t = 0;
                if w >= MBFL_WCSPLANE_SUPMIN as uint32_t {
                    if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, 7 as size_t)
                        as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                    w = w.wrapping_sub(0x10000 as uint32_t);
                    bits = (cache as uint64_t) << 32 as ::core::ffi::c_int
                        | 0xd800dc00 as uint64_t
                        | ((w & 0xffc00 as uint32_t) << 6 as ::core::ffi::c_int) as uint64_t
                        | (w & 0x3ff as uint32_t) as uint64_t;
                    nbits = (nbits as ::core::ffi::c_int + 32 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar;
                } else {
                    if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, 4 as size_t)
                        as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                    bits = (((cache as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as uint32_t
                        | w) as uint64_t;
                    nbits = (nbits as ::core::ffi::c_int + 16 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar;
                }
                while nbits as ::core::ffi::c_int >= 6 as ::core::ffi::c_int {
                    out = mb_convert_buf_add(
                        out,
                        mbfl_base64_table[(bits
                            >> nbits as ::core::ffi::c_int - 6 as ::core::ffi::c_int
                            & 0x3f as uint64_t) as usize]
                            as ::core::ffi::c_char,
                    );
                    nbits = (nbits as ::core::ffi::c_int - 6 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar;
                }
                cache = bits as ::core::ffi::c_uchar;
            }
        } else if w == '&' as i32 as uint32_t {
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
                '&' as i32 as ::core::ffi::c_char,
                '-' as i32 as ::core::ffi::c_char,
            );
        } else if w >= 0x20 as uint32_t && w <= 0x7e as uint32_t {
            out = mb_convert_buf_add(out, w as ::core::ffi::c_char);
        } else if w >= MBFL_WCSPLANE_UTF32MAX as uint32_t {
            (*buf).state = 0 as uint32_t;
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_utf7imap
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
            base64 = (*buf).state & 1 as uint32_t != 0;
            nbits =
                ((*buf).state >> 1 as ::core::ffi::c_int & 0x7 as uint32_t) as ::core::ffi::c_uchar;
            cache = ((*buf).state >> 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        } else {
            out = mb_convert_buf_add(out, '&' as i32 as ::core::ffi::c_char);
            base64 = php_zend_type_core::value_is_nonzero(true_0);
            in_0 = in_0.offset(-1);
            len = len.wrapping_add(1);
        }
    }
    if end {
        if php_zend_type_core::value_is_nonzero(nbits) {
            out = mb_convert_buf_add(
                out,
                mbfl_base64_table[((cache as ::core::ffi::c_int)
                    << 6 as ::core::ffi::c_int - nbits as ::core::ffi::c_int
                    & 0x3f as ::core::ffi::c_int) as usize] as ::core::ffi::c_char,
            );
        }
        if base64 {
            if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, 1 as size_t)
                as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
            out = mb_convert_buf_add(out, '-' as i32 as ::core::ffi::c_char);
        }
    } else {
        (*buf).state = ((cache as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (nbits as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
            | base64 as ::core::ffi::c_int) as uint32_t;
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
unsafe extern "C" fn is_utf16_cp_valid(mut cp: uint16_t, mut is_surrogate: bool) -> bool {
    if is_surrogate {
        return cp as ::core::ffi::c_int >= 0xdc00 as ::core::ffi::c_int
            && cp as ::core::ffi::c_int <= 0xdfff as ::core::ffi::c_int;
    } else if cp as ::core::ffi::c_int >= 0xdc00 as ::core::ffi::c_int
        && cp as ::core::ffi::c_int <= 0xdfff as ::core::ffi::c_int
    {
        return php_zend_type_core::value_is_nonzero(false_0);
    } else if cp as ::core::ffi::c_int >= 0x20 as ::core::ffi::c_int
        && cp as ::core::ffi::c_int <= 0x7e as ::core::ffi::c_int
        && cp as ::core::ffi::c_int != '&' as i32
    {
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    return php_zend_type_core::value_is_nonzero(true_0);
}
unsafe extern "C" fn mb_check_utf7imap(
    mut in_0: *mut ::core::ffi::c_uchar,
    mut in_len: size_t,
) -> bool {
    let mut p: *mut ::core::ffi::c_uchar = in_0;
    let mut e: *mut ::core::ffi::c_uchar = p.offset(in_len as isize);
    let mut base64: bool = php_zend_type_core::value_is_nonzero(false_0);
    let mut is_surrogate: bool = php_zend_type_core::value_is_nonzero(false_0);
    while p < e {
        if base64 {
            let fresh3 = p;
            p = p.offset(1);
            let mut n1: ::core::ffi::c_uchar = decode_base64(*fresh3);
            if is_base64_end(n1) {
                if !is_base64_end_valid(n1, php_zend_type_core::value_is_nonzero(false_0), is_surrogate) {
                    return php_zend_type_core::value_is_nonzero(false_0);
                }
                base64 = php_zend_type_core::value_is_nonzero(false_0);
            } else {
                if p == e {
                    return php_zend_type_core::value_is_nonzero(false_0);
                }
                let fresh4 = p;
                p = p.offset(1);
                let mut n2: ::core::ffi::c_uchar = decode_base64(*fresh4);
                if is_base64_end(n2) as ::core::ffi::c_int != 0 || p == e {
                    return php_zend_type_core::value_is_nonzero(false_0);
                }
                let fresh5 = p;
                p = p.offset(1);
                let mut n3: ::core::ffi::c_uchar = decode_base64(*fresh5);
                if is_base64_end(n3) {
                    return php_zend_type_core::value_is_nonzero(false_0);
                }
                let mut cp1: uint16_t = ((n1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                    | (n2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (n3 as ::core::ffi::c_int & 0x3c as ::core::ffi::c_int)
                        >> 2 as ::core::ffi::c_int)
                    as uint16_t;
                if !is_utf16_cp_valid(cp1, is_surrogate) {
                    return php_zend_type_core::value_is_nonzero(false_0);
                }
                is_surrogate = has_surrogate(cp1, is_surrogate);
                if p == e {
                    return php_zend_type_core::value_is_nonzero(false_0);
                }
                let fresh6 = p;
                p = p.offset(1);
                let mut n4: ::core::ffi::c_uchar = decode_base64(*fresh6);
                if is_base64_end(n4) {
                    if !is_base64_end_valid(
                        n4,
                        n3 as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int != 0,
                        is_surrogate,
                    ) {
                        return php_zend_type_core::value_is_nonzero(false_0);
                    }
                    base64 = php_zend_type_core::value_is_nonzero(false_0);
                } else {
                    if p == e {
                        return php_zend_type_core::value_is_nonzero(false_0);
                    }
                    let fresh7 = p;
                    p = p.offset(1);
                    let mut n5: ::core::ffi::c_uchar = decode_base64(*fresh7);
                    if is_base64_end(n5) as ::core::ffi::c_int != 0 || p == e {
                        return php_zend_type_core::value_is_nonzero(false_0);
                    }
                    let fresh8 = p;
                    p = p.offset(1);
                    let mut n6: ::core::ffi::c_uchar = decode_base64(*fresh8);
                    if is_base64_end(n6) {
                        return php_zend_type_core::value_is_nonzero(false_0);
                    }
                    let mut cp2: uint16_t = ((n3 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        | (n4 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (n5 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (n6 as ::core::ffi::c_int & 0x30 as ::core::ffi::c_int)
                            >> 4 as ::core::ffi::c_int)
                        as uint16_t;
                    if !is_utf16_cp_valid(cp2, is_surrogate) {
                        return php_zend_type_core::value_is_nonzero(false_0);
                    }
                    is_surrogate = has_surrogate(cp2, is_surrogate);
                    if p == e {
                        return php_zend_type_core::value_is_nonzero(false_0);
                    }
                    let fresh9 = p;
                    p = p.offset(1);
                    let mut n7: ::core::ffi::c_uchar = decode_base64(*fresh9);
                    if is_base64_end(n7) {
                        if !is_base64_end_valid(
                            n7,
                            n6 as ::core::ffi::c_int & 0xf as ::core::ffi::c_int != 0,
                            is_surrogate,
                        ) {
                            return php_zend_type_core::value_is_nonzero(false_0);
                        }
                        base64 = php_zend_type_core::value_is_nonzero(false_0);
                    } else {
                        if p == e {
                            return php_zend_type_core::value_is_nonzero(false_0);
                        }
                        let fresh10 = p;
                        p = p.offset(1);
                        let mut n8: ::core::ffi::c_uchar = decode_base64(*fresh10);
                        if is_base64_end(n8) {
                            return php_zend_type_core::value_is_nonzero(false_0);
                        }
                        let mut cp3: uint16_t =
                            ((n6 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                                | (n7 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | n8 as ::core::ffi::c_int) as uint16_t;
                        if !is_utf16_cp_valid(cp3, is_surrogate) {
                            return php_zend_type_core::value_is_nonzero(false_0);
                        }
                        is_surrogate = has_surrogate(cp3, is_surrogate);
                    }
                }
            }
        } else {
            let fresh11 = p;
            p = p.offset(1);
            let mut c: ::core::ffi::c_uchar = *fresh11;
            if c as ::core::ffi::c_int == '&' as i32 {
                if p == e {
                    return php_zend_type_core::value_is_nonzero(false_0);
                }
                let mut n: ::core::ffi::c_uchar = decode_base64(*p);
                if n as ::core::ffi::c_int == DASH {
                    p = p.offset(1);
                } else if n as ::core::ffi::c_int == ILLEGAL {
                    return php_zend_type_core::value_is_nonzero(false_0);
                } else {
                    base64 = php_zend_type_core::value_is_nonzero(true_0);
                }
            } else {
                if c as ::core::ffi::c_int >= 0x20 as ::core::ffi::c_int
                    && c as ::core::ffi::c_int <= 0x7e as ::core::ffi::c_int
                {
                    continue;
                }
                return php_zend_type_core::value_is_nonzero(false_0);
            }
        }
    }
    return !base64;
}
pub const DASH: ::core::ffi::c_int = 0xfc as ::core::ffi::c_int;
pub const ASCII: ::core::ffi::c_int = 0xfe as ::core::ffi::c_int;
pub const ILLEGAL: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn is_base64_end_valid(
    mut n: ::core::ffi::c_uchar,
    mut gap: bool,
    mut is_surrogate: bool,
) -> bool {
    return !(php_zend_type_core::value_is_nonzero(gap as ::core::ffi::c_int)
        || php_zend_type_core::value_is_nonzero(is_surrogate as ::core::ffi::c_int)
        || n as ::core::ffi::c_int == ASCII
        || n as ::core::ffi::c_int == ILLEGAL);
}
#[inline]
unsafe extern "C" fn has_surrogate(mut cp: uint16_t, mut is_surrogate: bool) -> bool {
    return !is_surrogate
        && cp as ::core::ffi::c_int >= 0xd800 as ::core::ffi::c_int
        && cp as ::core::ffi::c_int <= 0xdbff as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MBFL_WCSPLANE_UCS2MAX: ::core::ffi::c_int = 0x10000 as ::core::ffi::c_int;
pub const MBFL_WCSPLANE_UTF32MAX: ::core::ffi::c_int = 0x110000 as ::core::ffi::c_int;
pub const MBFL_WCSPLANE_SUPMIN: ::core::ffi::c_int = 0x10000 as ::core::ffi::c_int;
pub const MBFL_WCSPLANE_SUPMAX: ::core::ffi::c_int = 0x200000 as ::core::ffi::c_int;
pub const MBFL_BAD_INPUT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
