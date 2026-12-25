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
    fn mbfl_filt_conv_common_flush(filter: *mut mbfl_convert_filter) -> ::core::ffi::c_int;
    fn mb_illegal_output(bad_cp: uint32_t, fn_0: mb_from_wchar_fn, buf: *mut mb_convert_buf);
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
unsafe extern "C" fn coalesce(mut a: uint32_t, mut b: uint32_t) -> uint32_t {
    return if php_zend_type_core::value_is_nonzero(a) { a } else { b };
}
unsafe extern "C" fn mbfl_conv_singlebyte_table(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
    mut tbl_min: ::core::ffi::c_int,
    mut tbl: *const ::core::ffi::c_ushort,
) -> ::core::ffi::c_int {
    if c >= 0 as ::core::ffi::c_int && c < tbl_min {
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
    } else if c < 0 as ::core::ffi::c_int {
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
    } else if Some(
        (*filter)
            .output_function
            .expect("non-null function pointer"),
    )
    .expect("non-null function pointer")(
        coalesce(
            *tbl.offset((c - tbl_min) as isize) as uint32_t,
            -(1 as ::core::ffi::c_int) as uint32_t,
        ) as ::core::ffi::c_int,
        (*filter).data,
    ) < 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_conv_reverselookup_table(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
    mut tbl_min: ::core::ffi::c_int,
    mut tbl: *const ::core::ffi::c_ushort,
) -> ::core::ffi::c_int {
    if c >= 0 as ::core::ffi::c_int && c < tbl_min {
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
    } else if c < 0 as ::core::ffi::c_int || c == MBFL_BAD_INPUT {
        if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < 256 as ::core::ffi::c_int - tbl_min {
            if c == *tbl.offset(i as isize) as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(i + tbl_min, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                return 0 as ::core::ffi::c_int;
            }
            i += 1;
        }
        if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
static mut ascii_aliases: [*const ::core::ffi::c_char; 12] = [
    b"ANSI_X3.4-1968\0" as *const u8 as *const ::core::ffi::c_char,
    b"iso-ir-6\0" as *const u8 as *const ::core::ffi::c_char,
    b"ANSI_X3.4-1986\0" as *const u8 as *const ::core::ffi::c_char,
    b"ISO_646.irv:1991\0" as *const u8 as *const ::core::ffi::c_char,
    b"US-ASCII\0" as *const u8 as *const ::core::ffi::c_char,
    b"ISO646-US\0" as *const u8 as *const ::core::ffi::c_char,
    b"us\0" as *const u8 as *const ::core::ffi::c_char,
    b"IBM367\0" as *const u8 as *const ::core::ffi::c_char,
    b"IBM-367\0" as *const u8 as *const ::core::ffi::c_char,
    b"cp367\0" as *const u8 as *const ::core::ffi::c_char,
    b"csASCII\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut vtbl_wchar_ascii: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_ascii,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_ascii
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
pub static mut mbfl_encoding_ascii: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_ascii,
        name: b"ASCII\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"US-ASCII\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const ascii_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_ascii_wchar,
        output_filter: &raw const vtbl_wchar_ascii,
        to_wchar: Some(
            mb_ascii_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_ascii
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
static mut vtbl_ascii_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_ascii,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_ascii_wchar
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
unsafe extern "C" fn mbfl_filt_conv_ascii_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if Some(
        (*filter)
            .output_function
            .expect("non-null function pointer"),
    )
    .expect("non-null function pointer")(
        (if c < 0x80 as ::core::ffi::c_int {
            c
        } else {
            -(1 as ::core::ffi::c_int)
        }),
        (*filter).data,
    ) < 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_ascii(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if c >= 0 as ::core::ffi::c_int && c < 0x80 as ::core::ffi::c_int && c != MBFL_BAD_INPUT {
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
    } else if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mb_ascii_to_wchar(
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
        let fresh3 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh3;
        let fresh4 = out;
        out = out.offset(1);
        *fresh4 = (if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            c as ::core::ffi::c_int
        } else {
            MBFL_BAD_INPUT
        }) as uint32_t;
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_ascii(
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
        let fresh1 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh1)) {
            break;
        }
        let fresh2 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh2;
        if w < 0x80 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_ascii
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
static mut iso8859_1_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-1\0" as *const u8 as *const ::core::ffi::c_char,
    b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub static mut mbfl_encoding_8859_1: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_1,
        name: b"ISO-8859-1\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-1\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_1_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_1_wchar,
        output_filter: &raw const vtbl_wchar_8859_1,
        to_wchar: Some(
            mb_8859_1_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_1
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
static mut vtbl_wchar_8859_1: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_1,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_1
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
static mut vtbl_8859_1_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_1,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_1_wchar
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
unsafe extern "C" fn mbfl_filt_conv_8859_1_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return Some(
        (*filter)
            .output_function
            .expect("non-null function pointer"),
    )
    .expect("non-null function pointer")(c, (*filter).data);
}
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_1(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if c >= 0 as ::core::ffi::c_int && c < 0x100 as ::core::ffi::c_int && c != MBFL_BAD_INPUT {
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
    } else if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mb_8859_1_to_wchar(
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
        let fresh7 = p;
        p = p.offset(1);
        let fresh8 = out;
        out = out.offset(1);
        *fresh8 = *fresh7 as uint32_t;
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_8859_1(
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
        let fresh5 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh5)) {
            break;
        }
        let fresh6 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh6;
        if w < 0x100 as uint32_t {
            out = mb_convert_buf_add(out, w as ::core::ffi::c_char);
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_8859_1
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
static mut iso8859_2_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-2\0" as *const u8 as *const ::core::ffi::c_char,
    b"latin2\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_2_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x104 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x141 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x160 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x164 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x179 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x105 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2db as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x142 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x161 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x165 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2dd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x154 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x102 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x139 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x106 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x118 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x110 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x143 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x147 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x150 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x158 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x170 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x162 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x155 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x103 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x107 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x119 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x111 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x144 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x148 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x151 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x159 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x171 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x163 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
#[no_mangle]
pub static mut mbfl_encoding_8859_2: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_2,
        name: b"ISO-8859-2\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-2\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_2_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_2_wchar,
        output_filter: &raw const vtbl_wchar_8859_2,
        to_wchar: Some(
            mb_8859_2_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_2
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_wchar_to_8859_2(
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
        let fresh9 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh9)) {
            break;
        }
        let fresh10 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh10;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_2_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_2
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
static mut vtbl_wchar_8859_2: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_2,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_2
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
static mut vtbl_8859_2_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_2,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_2_wchar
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
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_2(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_2_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mbfl_filt_conv_8859_2_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_2_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mb_8859_2_to_wchar(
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
        let fresh11 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh11;
        let fresh12 = out;
        out = out.offset(1);
        *fresh12 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_2_ucs_table[(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut iso8859_3_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-3\0" as *const u8 as *const ::core::ffi::c_char,
    b"latin3\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_3_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x126 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x124 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x130 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x134 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x127 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x125 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x131 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x135 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x108 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x120 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x109 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x121 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
unsafe extern "C" fn mb_8859_3_to_wchar(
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
        let fresh15 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh15;
        let fresh16 = out;
        out = out.offset(1);
        *fresh16 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_3_ucs_table[(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_3(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_3_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_3_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_3,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_3_wchar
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
unsafe extern "C" fn mbfl_filt_conv_8859_3_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_3_ucs_table as *const ::core::ffi::c_ushort,
    );
}
#[no_mangle]
pub static mut mbfl_encoding_8859_3: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_3,
        name: b"ISO-8859-3\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-3\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_3_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_3_wchar,
        output_filter: &raw const vtbl_wchar_8859_3,
        to_wchar: Some(
            mb_8859_3_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_3
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_wchar_to_8859_3(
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
        let fresh13 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh13)) {
            break;
        }
        let fresh14 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh14;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_3_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_3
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
static mut vtbl_wchar_8859_3: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_3,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_3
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
static mut iso8859_4_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-4\0" as *const u8 as *const ::core::ffi::c_char,
    b"latin4\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_4_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x104 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x138 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x156 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x128 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x160 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x112 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x122 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x166 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x105 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2db as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x157 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x129 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x161 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x113 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x123 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x167 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x100 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x118 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x116 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x110 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x145 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x136 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x172 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x168 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x101 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x119 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x117 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x111 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x146 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x137 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x173 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x169 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
#[no_mangle]
pub static mut mbfl_encoding_8859_4: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_4,
        name: b"ISO-8859-4\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-4\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_4_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_4_wchar,
        output_filter: &raw const vtbl_wchar_8859_4,
        to_wchar: Some(
            mb_8859_4_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_4
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_wchar_to_8859_4(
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
        let fresh17 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh17)) {
            break;
        }
        let fresh18 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh18;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_4_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_4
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
unsafe extern "C" fn mb_8859_4_to_wchar(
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
        let fresh19 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh19;
        let fresh20 = out;
        out = out.offset(1);
        *fresh20 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_4_ucs_table[(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_4(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_4_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_4_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_4,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_4_wchar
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
static mut vtbl_wchar_8859_4: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_4,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_4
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
unsafe extern "C" fn mbfl_filt_conv_8859_4_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_4_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut iso8859_5_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-5\0" as *const u8 as *const ::core::ffi::c_char,
    b"cyrillic\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_5_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x401 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x402 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x403 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x404 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x405 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x406 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x407 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x408 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x409 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x410 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x411 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x412 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x413 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x414 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x415 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x416 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x417 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x418 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x419 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x420 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x421 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x422 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x423 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x424 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x425 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x426 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x427 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x428 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x429 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x430 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x431 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x432 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x433 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x434 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x435 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x436 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x437 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x438 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x439 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x440 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x441 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x442 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x443 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x444 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x445 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x446 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x447 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x448 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x449 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2116 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x451 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x452 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x453 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x454 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x455 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x456 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x457 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x458 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x459 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45f as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut vtbl_wchar_8859_5: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_5,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_5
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
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_5(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_5_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mb_8859_5_to_wchar(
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
        let fresh23 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh23;
        let fresh24 = out;
        out = out.offset(1);
        *fresh24 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_5_ucs_table[(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mbfl_filt_conv_8859_5_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_5_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_5_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_5,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_5_wchar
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
unsafe extern "C" fn mb_wchar_to_8859_5(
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
        let fresh21 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh21)) {
            break;
        }
        let fresh22 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh22;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_5_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_5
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
#[no_mangle]
pub static mut mbfl_encoding_8859_5: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_5,
        name: b"ISO-8859-5\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-5\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_5_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_5_wchar,
        output_filter: &raw const vtbl_wchar_8859_5,
        to_wchar: Some(
            mb_8859_5_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_5
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
static mut iso8859_6_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-6\0" as *const u8 as *const ::core::ffi::c_char,
    b"arabic\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_6_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x60c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x61b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x61f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x621 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x622 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x623 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x624 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x625 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x626 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x627 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x628 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x629 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x62a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x62b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x62c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x62d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x62e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x62f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x630 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x631 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x632 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x633 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x634 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x635 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x636 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x637 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x638 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x639 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x63a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x640 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x641 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x642 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x643 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x644 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x645 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x646 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x647 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x648 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x649 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x64a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x64b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x64c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x64d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x64e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x64f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x650 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x651 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x652 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_6(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_6_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mb_wchar_to_8859_6(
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
        let fresh25 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh25)) {
            break;
        }
        let fresh26 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh26;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_6_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_6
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
static mut vtbl_8859_6_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_6,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_6_wchar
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
unsafe extern "C" fn mbfl_filt_conv_8859_6_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_6_ucs_table as *const ::core::ffi::c_ushort,
    );
}
#[no_mangle]
pub static mut mbfl_encoding_8859_6: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_6,
        name: b"ISO-8859-6\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-6\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_6_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_6_wchar,
        output_filter: &raw const vtbl_wchar_8859_6,
        to_wchar: Some(
            mb_8859_6_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_6
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
static mut vtbl_wchar_8859_6: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_6,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_6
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
unsafe extern "C" fn mb_8859_6_to_wchar(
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
        let fresh27 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh27;
        let fresh28 = out;
        out = out.offset(1);
        *fresh28 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_6_ucs_table[(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut iso8859_7_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-7\0" as *const u8 as *const ::core::ffi::c_char,
    b"greek\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_7_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2018 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2019 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x20ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x20af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x37a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2015 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x384 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x385 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x386 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x388 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x389 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x38a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x38c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x38e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x38f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x390 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x391 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x392 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x393 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x394 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x395 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x396 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x397 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x398 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x399 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x39a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x39b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x39c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x39d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x39e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x39f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3aa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3ab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3ad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3ae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3af as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3ba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3bb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3bd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3be as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3bf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3ca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3cb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3cd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3ce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
#[no_mangle]
pub static mut mbfl_encoding_8859_7: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_7,
        name: b"ISO-8859-7\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-7\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_7_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_7_wchar,
        output_filter: &raw const vtbl_wchar_8859_7,
        to_wchar: Some(
            mb_8859_7_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_7
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_wchar_to_8859_7(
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
        let fresh29 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh29)) {
            break;
        }
        let fresh30 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh30;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_7_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_7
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
unsafe extern "C" fn mb_8859_7_to_wchar(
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
        let fresh31 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh31;
        let fresh32 = out;
        out = out.offset(1);
        *fresh32 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_7_ucs_table[(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_7(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_7_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_7_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_7,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_7_wchar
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
static mut vtbl_wchar_8859_7: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_7,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_7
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
unsafe extern "C" fn mbfl_filt_conv_8859_7_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_7_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut iso8859_8_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-8\0" as *const u8 as *const ::core::ffi::c_char,
    b"hebrew\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_8_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2017 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5da as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5db as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5dd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5de as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5df as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5ea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x200e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x200f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
unsafe extern "C" fn mb_8859_8_to_wchar(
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
        let fresh35 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh35;
        let fresh36 = out;
        out = out.offset(1);
        *fresh36 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_8_ucs_table[(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_wchar_8859_8: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_8,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_8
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
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_8(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_8_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_8_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_8,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_8_wchar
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
unsafe extern "C" fn mbfl_filt_conv_8859_8_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_8_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mb_wchar_to_8859_8(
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
        let fresh33 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh33)) {
            break;
        }
        let fresh34 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh34;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_8_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_8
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
#[no_mangle]
pub static mut mbfl_encoding_8859_8: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_8,
        name: b"ISO-8859-8\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-8\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_8_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_8_wchar,
        output_filter: &raw const vtbl_wchar_8859_8,
        to_wchar: Some(
            mb_8859_8_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_8
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
static mut iso8859_9_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-9\0" as *const u8 as *const ::core::ffi::c_char,
    b"latin5\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_9_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x130 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x131 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
#[no_mangle]
pub static mut mbfl_encoding_8859_9: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_9,
        name: b"ISO-8859-9\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-9\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_9_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_9_wchar,
        output_filter: &raw const vtbl_wchar_8859_9,
        to_wchar: Some(
            mb_8859_9_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_9
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_wchar_to_8859_9(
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
        let fresh37 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh37)) {
            break;
        }
        let fresh38 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh38;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_9_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_9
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
unsafe extern "C" fn mb_8859_9_to_wchar(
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
        let fresh39 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh39;
        let fresh40 = out;
        out = out.offset(1);
        *fresh40 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_9_ucs_table[(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_8859_9_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_9,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_9_wchar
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
static mut vtbl_wchar_8859_9: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_9,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_9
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
unsafe extern "C" fn mbfl_filt_conv_8859_9_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_9_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_9(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_9_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut iso8859_10_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-10\0" as *const u8 as *const ::core::ffi::c_char,
    b"latin6\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_10_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x104 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x112 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x122 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x128 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x136 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x110 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x160 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x166 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x105 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x113 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x123 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x129 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x137 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x111 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x161 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x167 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2015 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x100 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x118 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x116 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x145 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x168 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x172 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xde as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x101 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x119 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x117 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x146 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x169 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x173 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x138 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
#[no_mangle]
pub static mut mbfl_encoding_8859_10: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_10,
        name: b"ISO-8859-10\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-10\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_10_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_10_wchar,
        output_filter: &raw const vtbl_wchar_8859_10,
        to_wchar: Some(
            mb_8859_10_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_10
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_8859_10_to_wchar(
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
        let fresh43 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh43;
        let fresh44 = out;
        out = out.offset(1);
        *fresh44 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_10_ucs_table
                    [(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_wchar_8859_10: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_10,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_10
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
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_10(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_10_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_10_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_10,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_10_wchar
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
unsafe extern "C" fn mbfl_filt_conv_8859_10_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_10_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mb_wchar_to_8859_10(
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
        let fresh41 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh41)) {
            break;
        }
        let fresh42 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh42;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_10_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_10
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
static mut iso8859_13_aliases: [*const ::core::ffi::c_char; 2] = [
    b"ISO8859-13\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_13_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x156 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x157 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x104 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x100 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x106 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x118 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x112 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x179 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x116 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x122 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x136 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x160 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x143 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x145 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x172 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x141 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x105 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x101 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x107 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x119 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x113 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x117 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x123 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x137 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x161 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x144 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x146 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x173 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x142 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2019 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
unsafe extern "C" fn mb_wchar_to_8859_13(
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
        let fresh45 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh45)) {
            break;
        }
        let fresh46 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh46;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_13_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_13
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
#[no_mangle]
pub static mut mbfl_encoding_8859_13: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_13,
        name: b"ISO-8859-13\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-13\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_13_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_13_wchar,
        output_filter: &raw const vtbl_wchar_8859_13,
        to_wchar: Some(
            mb_8859_13_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_13
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_8859_13_to_wchar(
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
        let fresh47 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh47;
        let fresh48 = out;
        out = out.offset(1);
        *fresh48 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_13_ucs_table
                    [(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_wchar_8859_13: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_13,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_13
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
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_13(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_13_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_13_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_13,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_13_wchar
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
unsafe extern "C" fn mbfl_filt_conv_8859_13_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_13_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut iso8859_14_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO8859-14\0" as *const u8 as *const ::core::ffi::c_char,
    b"latin8\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_14_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e02 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e03 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e0a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e82 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e0b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1ef2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x178 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e1e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e1f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x120 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x121 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e41 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e56 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e81 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e57 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e83 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e60 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1ef3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e85 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e61 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x174 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e6a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x176 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x175 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e6b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x177 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
unsafe extern "C" fn mb_8859_14_to_wchar(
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
        let fresh51 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh51;
        let fresh52 = out;
        out = out.offset(1);
        *fresh52 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_14_ucs_table
                    [(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_wchar_8859_14: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_14,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_14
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
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_14(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_14_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_14_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_14,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_14_wchar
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
unsafe extern "C" fn mbfl_filt_conv_8859_14_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_14_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mb_wchar_to_8859_14(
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
        let fresh49 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh49)) {
            break;
        }
        let fresh50 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh50;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_14_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_14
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
#[no_mangle]
pub static mut mbfl_encoding_8859_14: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_14,
        name: b"ISO-8859-14\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-14\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_14_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_14_wchar,
        output_filter: &raw const vtbl_wchar_8859_14,
        to_wchar: Some(
            mb_8859_14_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_14
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
static mut iso8859_15_aliases: [*const ::core::ffi::c_char; 2] = [
    b"ISO8859-15\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_15_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x20ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x160 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x161 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x152 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x153 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x178 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xde as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
#[no_mangle]
pub static mut mbfl_encoding_8859_15: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_15,
        name: b"ISO-8859-15\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-15\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_15_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_15_wchar,
        output_filter: &raw const vtbl_wchar_8859_15,
        to_wchar: Some(
            mb_8859_15_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_15
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_8859_15_to_wchar(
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
        let fresh55 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh55;
        let fresh56 = out;
        out = out.offset(1);
        *fresh56 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_15_ucs_table
                    [(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_wchar_8859_15: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_15,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_15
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
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_15(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_15_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_15_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_15,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_15_wchar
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
unsafe extern "C" fn mbfl_filt_conv_8859_15_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_15_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mb_wchar_to_8859_15(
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
        let fresh53 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh53)) {
            break;
        }
        let fresh54 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh54;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_15_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_15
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
static mut iso8859_16_aliases: [*const ::core::ffi::c_char; 2] = [
    b"ISO8859-16\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut iso8859_16_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x104 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x105 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x141 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x20ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x160 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x161 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x218 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x179 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x142 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x219 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x152 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x153 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x178 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x102 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x106 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x110 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x143 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x150 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x170 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x118 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x21a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x103 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x107 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x111 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x144 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x151 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x171 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x119 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x21b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
unsafe extern "C" fn mb_wchar_to_8859_16(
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
        let fresh57 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh57)) {
            break;
        }
        let fresh58 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh58;
        if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == iso8859_16_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0xa0 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_8859_16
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
#[no_mangle]
pub static mut mbfl_encoding_8859_16: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_8859_16,
        name: b"ISO-8859-16\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ISO-8859-16\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const iso8859_16_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_8859_16_wchar,
        output_filter: &raw const vtbl_wchar_8859_16,
        to_wchar: Some(
            mb_8859_16_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_8859_16
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_8859_16_to_wchar(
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
        let fresh59 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh59;
        let fresh60 = out;
        out = out.offset(1);
        *fresh60 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                iso8859_16_ucs_table
                    [(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_wchar_8859_16: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_8859_16,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_8859_16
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
unsafe extern "C" fn mbfl_filt_conv_wchar_8859_16(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_16_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_8859_16_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8859_16,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_8859_16_wchar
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
unsafe extern "C" fn mbfl_filt_conv_8859_16_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0xa0 as ::core::ffi::c_int,
        &raw const iso8859_16_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut cp1251_aliases: [*const ::core::ffi::c_char; 4] = [
    b"CP1251\0" as *const u8 as *const ::core::ffi::c_char,
    b"CP-1251\0" as *const u8 as *const ::core::ffi::c_char,
    b"WINDOWS-1251\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut cp1251_ucs_table: [::core::ffi::c_ushort; 128] = [
    0x402 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x403 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x453 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2026 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2020 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2021 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x20ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2030 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x409 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2039 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x452 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2018 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2019 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2022 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2013 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2014 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2122 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x459 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x203a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x408 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x490 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x401 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x404 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x407 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x406 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x456 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x491 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x451 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2116 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x454 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x458 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x405 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x455 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x457 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x410 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x411 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x412 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x413 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x414 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x415 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x416 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x417 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x418 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x419 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x420 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x421 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x422 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x423 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x424 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x425 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x426 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x427 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x428 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x429 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x430 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x431 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x432 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x433 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x434 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x435 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x436 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x437 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x438 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x439 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x440 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x441 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x442 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x443 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x444 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x445 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x446 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x447 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x448 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x449 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44f as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
unsafe extern "C" fn mb_wchar_to_cp1251(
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
        let fresh61 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh61)) {
            break;
        }
        let fresh62 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh62;
        if w < 0x80 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == cp1251_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0x80 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_cp1251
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
#[no_mangle]
pub static mut mbfl_encoding_cp1251: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_cp1251,
        name: b"Windows-1251\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"Windows-1251\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const cp1251_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_cp1251_wchar,
        output_filter: &raw const vtbl_wchar_cp1251,
        to_wchar: Some(
            mb_cp1251_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_cp1251
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
static mut vtbl_wchar_cp1251: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_cp1251,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_cp1251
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
unsafe extern "C" fn mb_cp1251_to_wchar(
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
        let fresh63 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh63;
        let fresh64 = out;
        out = out.offset(1);
        *fresh64 = if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                cp1251_ucs_table[(c as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_cp1251(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const cp1251_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mbfl_filt_conv_cp1251_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const cp1251_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_cp1251_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_cp1251,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_cp1251_wchar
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
static mut cp1252_aliases: [*const ::core::ffi::c_char; 2] = [
    b"cp1252\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut cp1252_ucs_table: [::core::ffi::c_ushort; 32] = [
    0x20ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x81 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x192 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2026 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2020 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2021 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2030 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x160 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2039 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x152 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x90 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2018 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2019 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2022 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2013 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2014 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2122 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x161 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x203a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x153 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x178 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut vtbl_cp1252_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_cp1252,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_cp1252_wchar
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
static mut vtbl_wchar_cp1252: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_cp1252,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_cp1252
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
pub static mut mbfl_encoding_cp1252: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_cp1252,
        name: b"Windows-1252\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"Windows-1252\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const cp1252_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_cp1252_wchar,
        output_filter: &raw const vtbl_wchar_cp1252,
        to_wchar: Some(
            mb_cp1252_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_cp1252
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mbfl_filt_conv_wchar_cp1252(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if c < 0 as ::core::ffi::c_int || c == MBFL_BAD_INPUT {
        if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
    } else if c >= 0x100 as ::core::ffi::c_int {
        let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while n < 32 as ::core::ffi::c_int {
            if c == cp1252_ucs_table[n as usize] as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    0x80 as ::core::ffi::c_int + n, (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                return 0 as ::core::ffi::c_int;
            }
            n += 1;
        }
        if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
    } else if c <= 0x7f as ::core::ffi::c_int
        || c >= 0xa0 as ::core::ffi::c_int
        || c == 0x81 as ::core::ffi::c_int
        || c == 0x8d as ::core::ffi::c_int
        || c == 0x8f as ::core::ffi::c_int
        || c == 0x90 as ::core::ffi::c_int
        || c == 0x9d as ::core::ffi::c_int
    {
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
    } else if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_cp1252_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut s: ::core::ffi::c_int = 0;
    if c >= 0x80 as ::core::ffi::c_int && c < 0xa0 as ::core::ffi::c_int {
        s = coalesce(
            cp1252_ucs_table[(c - 0x80 as ::core::ffi::c_int) as usize] as uint32_t,
            MBFL_BAD_INPUT as uint32_t,
        ) as ::core::ffi::c_int;
    } else {
        s = c;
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
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mb_cp1252_to_wchar(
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
        let fresh67 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh67;
        if c as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int
            && (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int
        {
            let fresh68 = out;
            out = out.offset(1);
            *fresh68 = coalesce(
                cp1252_ucs_table[(c as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            );
        } else {
            let fresh69 = out;
            out = out.offset(1);
            *fresh69 = c as uint32_t;
        }
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_cp1252(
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
        let fresh65 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh65)) {
            break;
        }
        let mut current_block_29: u64;
        let fresh66 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh66;
        if w >= 0x100 as uint32_t {
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 32 as ::core::ffi::c_int) {
                    current_block_29 = 13109137661213826276;
                    break;
                }
                if w == cp1252_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0x80 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_29 = 15125582407903384992;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_29 {
                15125582407903384992 => {}
                _ => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_cp1252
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
            }
        } else if w <= 0x7f as uint32_t
            || w >= 0xa0 as uint32_t
            || w == 0x81 as uint32_t
            || w == 0x8d as uint32_t
            || w == 0x8f as uint32_t
            || w == 0x90 as uint32_t
            || w == 0x9d as uint32_t
        {
            out = mb_convert_buf_add(out, w as ::core::ffi::c_char);
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_cp1252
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
static mut cp1254_aliases: [*const ::core::ffi::c_char; 4] = [
    b"CP1254\0" as *const u8 as *const ::core::ffi::c_char,
    b"CP-1254\0" as *const u8 as *const ::core::ffi::c_char,
    b"WINDOWS-1254\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut cp1254_ucs_table: [::core::ffi::c_ushort; 128] = [
    0x20ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x192 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2026 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2020 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2021 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2c6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2030 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x160 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2039 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x152 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2018 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2019 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x201d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2022 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2013 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2014 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2122 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x161 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x203a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x153 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x178 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x130 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x131 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
#[no_mangle]
pub static mut mbfl_encoding_cp1254: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_cp1254,
        name: b"Windows-1254\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"Windows-1254\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const cp1254_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_cp1254_wchar,
        output_filter: &raw const vtbl_wchar_cp1254,
        to_wchar: Some(
            mb_cp1254_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_cp1254
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_wchar_to_cp1254(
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
        let fresh70 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh70)) {
            break;
        }
        let fresh71 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh71;
        if w < 0x80 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == cp1254_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0x80 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_cp1254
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
unsafe extern "C" fn mb_cp1254_to_wchar(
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
        let fresh72 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh72;
        let fresh73 = out;
        out = out.offset(1);
        *fresh73 = if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                cp1254_ucs_table[(c as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_cp1254(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const cp1254_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_cp1254_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_cp1254,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_cp1254_wchar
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
static mut vtbl_wchar_cp1254: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_cp1254,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_cp1254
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
unsafe extern "C" fn mbfl_filt_conv_cp1254_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const cp1254_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut cp866_aliases: [*const ::core::ffi::c_char; 4] = [
    b"CP-866\0" as *const u8 as *const ::core::ffi::c_char,
    b"IBM866\0" as *const u8 as *const ::core::ffi::c_char,
    b"IBM-866\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut cp866_ucs_table: [::core::ffi::c_ushort; 128] = [
    0x410 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x411 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x412 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x413 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x414 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x415 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x416 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x417 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x418 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x419 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x420 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x421 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x422 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x423 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x424 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x425 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x426 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x427 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x428 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x429 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x430 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x431 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x432 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x433 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x434 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x435 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x436 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x437 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x438 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x439 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2591 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2592 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2593 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2502 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2524 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2561 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2562 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2556 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2555 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2563 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2551 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2557 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2510 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2514 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2534 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2500 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2554 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2569 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2566 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2560 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2550 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2567 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2568 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2564 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2565 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2559 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2558 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2552 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2553 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2518 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2588 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2584 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x258c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2590 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2580 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x440 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x441 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x442 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x443 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x444 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x445 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x446 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x447 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x448 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x449 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x401 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x451 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x404 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x454 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x407 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x457 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2219 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x221a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2116 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
unsafe extern "C" fn mb_cp866_to_wchar(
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
        let fresh76 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh76;
        let fresh77 = out;
        out = out.offset(1);
        *fresh77 = if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                cp866_ucs_table[(c as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_wchar_cp866: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_cp866,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_cp866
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
unsafe extern "C" fn mbfl_filt_conv_wchar_cp866(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const cp866_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_cp866_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_cp866,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_cp866_wchar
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
unsafe extern "C" fn mbfl_filt_conv_cp866_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const cp866_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mb_wchar_to_cp866(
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
        let fresh74 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh74)) {
            break;
        }
        let fresh75 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh75;
        if w < 0x80 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == cp866_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0x80 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_cp866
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
#[no_mangle]
pub static mut mbfl_encoding_cp866: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_cp866,
        name: b"CP866\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"CP866\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const cp866_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_cp866_wchar,
        output_filter: &raw const vtbl_wchar_cp866,
        to_wchar: Some(
            mb_cp866_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_cp866
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
static mut cp850_aliases: [*const ::core::ffi::c_char; 4] = [
    b"CP-850\0" as *const u8 as *const ::core::ffi::c_char,
    b"IBM850\0" as *const u8 as *const ::core::ffi::c_char,
    b"IBM-850\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut cp850_ucs_table: [::core::ffi::c_ushort; 128] = [
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xea as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x192 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaa as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xba as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2591 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2592 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2593 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2502 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2524 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2563 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2551 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2557 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2510 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2514 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2534 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2500 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2554 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2569 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2566 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2560 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2550 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xca as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x131 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xce as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2518 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2588 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2584 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2580 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xde as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xda as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xad as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2017 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbe as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
#[no_mangle]
pub static mut mbfl_encoding_cp850: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_cp850,
        name: b"CP850\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"CP850\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const cp850_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_cp850_wchar,
        output_filter: &raw const vtbl_wchar_cp850,
        to_wchar: Some(
            mb_cp850_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_cp850
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_wchar_to_cp850(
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
        let fresh78 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh78)) {
            break;
        }
        let fresh79 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh79;
        if w < 0x80 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == cp850_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0x80 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_cp850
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
unsafe extern "C" fn mb_cp850_to_wchar(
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
        let fresh80 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh80;
        let fresh81 = out;
        out = out.offset(1);
        *fresh81 = if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                cp850_ucs_table[(c as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_cp850_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_cp850,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_cp850_wchar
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
unsafe extern "C" fn mbfl_filt_conv_cp850_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const cp850_ucs_table as *const ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn mbfl_filt_conv_wchar_cp850(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const cp850_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_wchar_cp850: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_cp850,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_cp850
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
static mut koi8r_aliases: [*const ::core::ffi::c_char; 2] = [
    b"KOI8R\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut koi8r_ucs_table: [::core::ffi::c_ushort; 128] = [
    0x2500 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2502 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2510 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2514 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2518 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2524 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2534 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2580 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2584 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2588 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x258c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2590 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2591 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2592 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2593 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2320 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2219 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x221a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2248 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2264 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2265 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2321 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2550 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2551 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2552 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x451 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2553 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2554 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2555 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2556 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2557 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2558 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2559 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2560 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2561 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x401 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2562 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2563 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2564 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2565 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2566 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2567 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2568 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2569 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x430 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x431 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x446 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x434 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x435 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x444 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x433 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x445 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x438 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x439 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x440 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x441 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x442 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x443 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x436 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x432 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x437 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x448 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x449 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x447 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x410 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x411 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x426 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x414 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x415 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x424 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x413 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x425 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x418 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x419 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x420 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x421 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x422 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x423 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x416 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x412 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x417 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x428 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x429 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x427 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42a as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
unsafe extern "C" fn mb_koi8r_to_wchar(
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
        let fresh84 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh84;
        let fresh85 = out;
        out = out.offset(1);
        *fresh85 = if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                koi8r_ucs_table[(c as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
#[no_mangle]
pub static mut mbfl_encoding_koi8r: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_koi8r,
        name: b"KOI8-R\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"KOI8-R\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const koi8r_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_koi8r_wchar,
        output_filter: &raw const vtbl_wchar_koi8r,
        to_wchar: Some(
            mb_koi8r_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_koi8r
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_wchar_to_koi8r(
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
        let fresh82 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh82)) {
            break;
        }
        let fresh83 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh83;
        if w < 0x80 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == koi8r_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0x80 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_koi8r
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
unsafe extern "C" fn mbfl_filt_conv_koi8r_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const koi8r_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_koi8r_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_koi8r,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_koi8r_wchar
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
static mut vtbl_wchar_koi8r: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_koi8r,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_koi8r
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
unsafe extern "C" fn mbfl_filt_conv_wchar_koi8r(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const koi8r_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut koi8u_aliases: [*const ::core::ffi::c_char; 2] = [
    b"KOI8U\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut koi8u_ucs_table: [::core::ffi::c_ushort; 128] = [
    0x2500 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2502 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2510 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2514 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2518 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x251c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2524 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x252c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2534 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x253c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2580 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2584 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2588 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x258c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2590 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2591 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2592 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2593 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2320 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x25a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2219 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x221a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2248 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2264 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2265 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2321 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2550 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2551 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2552 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x451 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x454 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2554 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x456 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x457 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2557 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2558 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2559 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x491 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x255f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2560 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2561 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x401 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x404 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2563 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x406 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x407 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2566 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2567 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2568 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2569 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x490 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x256c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x430 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x431 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x446 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x434 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x435 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x444 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x433 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x445 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x438 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x439 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x43f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x440 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x441 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x442 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x443 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x436 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x432 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x437 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x448 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x449 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x447 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x44a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x410 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x411 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x426 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x414 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x415 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x424 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x413 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x425 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x418 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x419 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x420 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x421 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x422 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x423 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x416 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x412 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x417 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x428 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x429 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x427 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x42a as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
#[no_mangle]
pub static mut mbfl_encoding_koi8u: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_koi8u,
        name: b"KOI8-U\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"KOI8-U\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const koi8u_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_koi8u_wchar,
        output_filter: &raw const vtbl_wchar_koi8u,
        to_wchar: Some(
            mb_koi8u_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_koi8u
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
unsafe extern "C" fn mb_wchar_to_koi8u(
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
        let fresh86 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh86)) {
            break;
        }
        let fresh87 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh87;
        if w < 0x80 as uint32_t {
            out = mb_convert_buf_add(out, (w & 0xff as uint32_t) as ::core::ffi::c_char);
        } else {
            let mut current_block_18: u64;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 256 as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) {
                    current_block_18 = 12209867499936983673;
                    break;
                }
                if w == koi8u_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (i + 0x80 as ::core::ffi::c_int) as ::core::ffi::c_char,
                    );
                    current_block_18 = 15904375183555213903;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_18 {
                12209867499936983673 => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_koi8u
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
unsafe extern "C" fn mb_koi8u_to_wchar(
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
        let fresh88 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh88;
        let fresh89 = out;
        out = out.offset(1);
        *fresh89 = if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                koi8u_ucs_table[(c as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
static mut vtbl_wchar_koi8u: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_koi8u,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_koi8u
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
unsafe extern "C" fn mbfl_filt_conv_wchar_koi8u(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_reverselookup_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const koi8u_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut vtbl_koi8u_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_koi8u,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_koi8u_wchar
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
unsafe extern "C" fn mbfl_filt_conv_koi8u_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return mbfl_conv_singlebyte_table(
        c,
        filter,
        0x80 as ::core::ffi::c_int,
        &raw const koi8u_ucs_table as *const ::core::ffi::c_ushort,
    );
}
static mut armscii8_aliases: [*const ::core::ffi::c_char; 4] = [
    b"ArmSCII8\0" as *const u8 as *const ::core::ffi::c_char,
    b"ARMSCII-8\0" as *const u8 as *const ::core::ffi::c_char,
    b"ARMSCII8\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut armscii8_ucs_table: [::core::ffi::c_ushort; 96] = [
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x587 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x589 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xab as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2014 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x55d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x58a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2026 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x55c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x55b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x55e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x531 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x561 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x532 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x562 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x533 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x563 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x534 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x564 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x535 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x565 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x536 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x566 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x537 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x567 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x538 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x568 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x539 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x569 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x53a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x56a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x53b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x56b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x53c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x56c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x53d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x56d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x53e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x56e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x53f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x56f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x540 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x570 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x541 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x571 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x542 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x572 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x543 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x573 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x544 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x574 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x545 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x575 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x546 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x576 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x547 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x577 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x548 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x578 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x549 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x579 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x54a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x57a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x54b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x57b as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x54c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x57c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x54d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x57d as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x54e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x57e as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x54f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x57f as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x550 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x580 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x551 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x581 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x552 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x582 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x553 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x583 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x554 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x584 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x555 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x585 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x556 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x586 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x55a as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];
static mut ucs_armscii8_table: [::core::ffi::c_uchar; 8] = [
    0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
#[no_mangle]
pub static mut mbfl_encoding_armscii8: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_armscii8,
        name: b"ArmSCII-8\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"ArmSCII-8\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const armscii8_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_armscii8_wchar,
        output_filter: &raw const vtbl_wchar_armscii8,
        to_wchar: Some(
            mb_armscii8_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_armscii8
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
static mut vtbl_armscii8_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_armscii8,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_armscii8_wchar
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
static mut vtbl_wchar_armscii8: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_armscii8,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_armscii8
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
unsafe extern "C" fn mbfl_filt_conv_armscii8_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if Some(
        (*filter)
            .output_function
            .expect("non-null function pointer"),
    )
    .expect("non-null function pointer")(
        (if c < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                armscii8_ucs_table[(c - 0xa0 as ::core::ffi::c_int) as usize] as uint32_t,
                -(1 as ::core::ffi::c_int) as uint32_t,
            )
        }) as ::core::ffi::c_int,
        (*filter).data,
    ) < 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_wchar_armscii8(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if c >= 0x28 as ::core::ffi::c_int && c <= 0x2f as ::core::ffi::c_int {
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            ucs_armscii8_table[(c - 0x28 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int,
            (*filter).data,
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if c < 0 as ::core::ffi::c_int || c == MBFL_BAD_INPUT {
        if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
    } else if c < 0xa0 as ::core::ffi::c_int {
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
    } else {
        let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while n < 0x60 as ::core::ffi::c_int {
            if c == armscii8_ucs_table[n as usize] as ::core::ffi::c_int {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    0xa0 as ::core::ffi::c_int + n, (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                return 0 as ::core::ffi::c_int;
            }
            n += 1;
        }
        if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mb_armscii8_to_wchar(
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
        let fresh92 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh92;
        let fresh93 = out;
        out = out.offset(1);
        *fresh93 = if (c as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
            c as uint32_t
        } else {
            coalesce(
                armscii8_ucs_table[(c as ::core::ffi::c_int - 0xa0 as ::core::ffi::c_int) as usize]
                    as uint32_t,
                MBFL_BAD_INPUT as uint32_t,
            )
        };
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_armscii8(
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
        let fresh90 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh90)) {
            break;
        }
        let mut current_block_20: u64;
        let fresh91 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh91;
        if w >= 0x28 as uint32_t && w <= 0x2f as uint32_t {
            out = mb_convert_buf_add(
                out,
                ucs_armscii8_table[w.wrapping_sub(0x28 as uint32_t) as usize]
                    as ::core::ffi::c_char,
            );
        } else if w < 0xa0 as uint32_t {
            out = mb_convert_buf_add(out, w as ::core::ffi::c_char);
        } else {
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                if !(i < 0x60 as ::core::ffi::c_int) {
                    current_block_20 = 4166486009154926805;
                    break;
                }
                if w == armscii8_ucs_table[i as usize] as uint32_t {
                    out = mb_convert_buf_add(
                        out,
                        (0xa0 as ::core::ffi::c_int + i) as ::core::ffi::c_char,
                    );
                    current_block_20 = 5783071609795492627;
                    break;
                } else {
                    i += 1;
                }
            }
            match current_block_20 {
                5783071609795492627 => {}
                _ => {
                    (*buf).out = out;
                    (*buf).limit = limit;
                    mb_illegal_output(
                        w,
                        Some(
                            mb_wchar_to_armscii8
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
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                }
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MBFL_ENCTYPE_SBCS: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const MBFL_BAD_INPUT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
