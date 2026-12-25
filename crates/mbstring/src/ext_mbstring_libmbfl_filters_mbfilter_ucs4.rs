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
unsafe extern "C" fn mb_convert_buf_add4(
    mut out: *mut ::core::ffi::c_uchar,
    mut c1: ::core::ffi::c_char,
    mut c2: ::core::ffi::c_char,
    mut c3: ::core::ffi::c_char,
    mut c4: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    let fresh0 = out;
    out = out.offset(1);
    *fresh0 = c1 as ::core::ffi::c_uchar;
    let fresh1 = out;
    out = out.offset(1);
    *fresh1 = c2 as ::core::ffi::c_uchar;
    let fresh2 = out;
    out = out.offset(1);
    *fresh2 = c3 as ::core::ffi::c_uchar;
    let fresh3 = out;
    out = out.offset(1);
    *fresh3 = c4 as ::core::ffi::c_uchar;
    return out;
}
static mut mbfl_encoding_ucs4_aliases: [*const ::core::ffi::c_char; 3] = [
    b"ISO-10646-UCS-4\0" as *const u8 as *const ::core::ffi::c_char,
    b"UCS4\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut mbfl_encoding_ucs4be_aliases: [*const ::core::ffi::c_char; 2] = [
    b"byte4be\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
static mut mbfl_encoding_ucs4le_aliases: [*const ::core::ffi::c_char; 2] = [
    b"byte4le\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub static mut mbfl_encoding_ucs4: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_ucs4,
        name: b"UCS-4\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UCS-4\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_ucs4_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_WCS4 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_ucs4_wchar,
        output_filter: &raw const vtbl_wchar_ucs4,
        to_wchar: Some(
            mb_ucs4_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_ucs4be
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
#[no_mangle]
pub static mut mbfl_encoding_ucs4be: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_ucs4be,
        name: b"UCS-4BE\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UCS-4BE\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_ucs4be_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_WCS4 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_ucs4be_wchar,
        output_filter: &raw const vtbl_wchar_ucs4be,
        to_wchar: Some(
            mb_ucs4be_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_ucs4be
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
#[no_mangle]
pub static mut mbfl_encoding_ucs4le: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_ucs4le,
        name: b"UCS-4LE\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"UCS-4LE\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_ucs4le_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_WCS4 as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_ucs4le_wchar,
        output_filter: &raw const vtbl_wchar_ucs4le,
        to_wchar: Some(
            mb_ucs4le_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_ucs4le
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
#[no_mangle]
pub static mut vtbl_ucs4_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_ucs4,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_ucs4_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_ucs4_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_ucs4: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_ucs4,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_ucs4be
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
pub static mut vtbl_ucs4be_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_ucs4be,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_ucs4be_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_ucs4_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_ucs4be: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_ucs4be,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_ucs4be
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
pub static mut vtbl_ucs4le_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_ucs4le,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_ucs4le_wchar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_ucs4_wchar_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_ucs4le: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_ucs4le,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_wchar_ucs4le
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
pub unsafe extern "C" fn mbfl_filt_conv_ucs4_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut endian: ::core::ffi::c_int = 0;
    endian = (*filter).status & 0xff00 as ::core::ffi::c_int;
    match (*filter).status & 0xff as ::core::ffi::c_int {
        0 => {
            if php_zend_type_core::value_is_nonzero(endian) {
                n = c & 0xff as ::core::ffi::c_int;
            } else {
                n = ((c as ::core::ffi::c_uint & 0xff as ::core::ffi::c_uint)
                    << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
            }
            (*filter).cache = n;
            (*filter).status += 1;
        }
        1 => {
            if php_zend_type_core::value_is_nonzero(endian) {
                n = (c & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
            } else {
                n = (c & 0xff as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
            }
            (*filter).cache |= n;
            (*filter).status += 1;
        }
        2 => {
            if php_zend_type_core::value_is_nonzero(endian) {
                n = (c & 0xff as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
            } else {
                n = (c & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
            }
            (*filter).cache |= n;
            (*filter).status += 1;
        }
        _ => {
            if php_zend_type_core::value_is_nonzero(endian) {
                n = ((c as ::core::ffi::c_uint & 0xff as ::core::ffi::c_uint)
                    << 24 as ::core::ffi::c_int) as ::core::ffi::c_int;
            } else {
                n = c & 0xff as ::core::ffi::c_int;
            }
            n |= (*filter).cache;
            (*filter).status &= !(0xff as ::core::ffi::c_int);
            if n & 0xffff as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                && n >> 16 as ::core::ffi::c_int & 0xffff as ::core::ffi::c_int
                    == 0xfffe as ::core::ffi::c_int
            {
                if php_zend_type_core::value_is_nonzero(endian) {
                    (*filter).status = 0 as ::core::ffi::c_int;
                } else {
                    (*filter).status = 0x100 as ::core::ffi::c_int;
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
pub unsafe extern "C" fn mbfl_filt_conv_ucs4be_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    if (*filter).status == 0 as ::core::ffi::c_int {
        (*filter).status = 1 as ::core::ffi::c_int;
        n = ((c as ::core::ffi::c_uint & 0xff as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int)
            as ::core::ffi::c_int;
        (*filter).cache = n;
    } else if (*filter).status == 1 as ::core::ffi::c_int {
        (*filter).status = 2 as ::core::ffi::c_int;
        n = (c & 0xff as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
        (*filter).cache |= n;
    } else if (*filter).status == 2 as ::core::ffi::c_int {
        (*filter).status = 3 as ::core::ffi::c_int;
        n = (c & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
        (*filter).cache |= n;
    } else {
        (*filter).status = 0 as ::core::ffi::c_int;
        n = c & 0xff as ::core::ffi::c_int | (*filter).cache;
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
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_wchar_ucs4be(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if c != MBFL_BAD_INPUT {
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            c >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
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
            c >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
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
    } else if mbfl_filt_conv_illegal_output(c, filter) < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_ucs4le_wchar(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    if (*filter).status == 0 as ::core::ffi::c_int {
        (*filter).status = 1 as ::core::ffi::c_int;
        n = c & 0xff as ::core::ffi::c_int;
        (*filter).cache = n;
    } else if (*filter).status == 1 as ::core::ffi::c_int {
        (*filter).status = 2 as ::core::ffi::c_int;
        n = (c & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
        (*filter).cache |= n;
    } else if (*filter).status == 2 as ::core::ffi::c_int {
        (*filter).status = 3 as ::core::ffi::c_int;
        n = (c & 0xff as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
        (*filter).cache |= n;
    } else {
        (*filter).status = 0 as ::core::ffi::c_int;
        n = ((c as ::core::ffi::c_uint & 0xff as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int
            | (*filter).cache as ::core::ffi::c_uint) as ::core::ffi::c_int;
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
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_wchar_ucs4le(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if c != MBFL_BAD_INPUT {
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
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            c >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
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
            c >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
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
unsafe extern "C" fn mbfl_filt_conv_ucs4_wchar_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if (*filter).status & 0xf as ::core::ffi::c_int != 0 {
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
    (*filter).status = 0 as ::core::ffi::c_int;
    if (*filter).flush_function.is_some() {
        Some((*filter).flush_function.expect("non-null function pointer"))
            .expect("non-null function pointer")((*filter).data);
    }
    return 0 as ::core::ffi::c_int;
}
pub const DETECTED_BE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DETECTED_LE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
unsafe extern "C" fn mb_ucs4_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    if *state == DETECTED_BE as ::core::ffi::c_uint {
        return mb_ucs4be_to_wchar(
            in_0,
            in_len,
            buf,
            bufsize,
            ::core::ptr::null_mut::<::core::ffi::c_uint>(),
        );
    } else if *state == DETECTED_LE as ::core::ffi::c_uint {
        return mb_ucs4le_to_wchar(
            in_0,
            in_len,
            buf,
            bufsize,
            ::core::ptr::null_mut::<::core::ffi::c_uint>(),
        );
    } else if *in_len >= 4 as size_t {
        let mut p: *mut ::core::ffi::c_uchar = *in_0;
        let fresh6 = p;
        p = p.offset(1);
        let mut c1: uint32_t = *fresh6 as uint32_t;
        let fresh7 = p;
        p = p.offset(1);
        let mut c2: uint32_t = *fresh7 as uint32_t;
        let fresh8 = p;
        p = p.offset(1);
        let mut c3: uint32_t = *fresh8 as uint32_t;
        let fresh9 = p;
        p = p.offset(1);
        let mut c4: uint32_t = *fresh9 as uint32_t;
        let mut w: uint32_t = c1 << 24 as ::core::ffi::c_int
            | c2 << 16 as ::core::ffi::c_int
            | c3 << 8 as ::core::ffi::c_int
            | c4;
        if w == 0xfffe0000 as uint32_t {
            *in_0 = p;
            *in_len = (*in_len).wrapping_sub(4 as size_t);
            *state = DETECTED_LE as ::core::ffi::c_uint;
            return mb_ucs4le_to_wchar(
                in_0,
                in_len,
                buf,
                bufsize,
                ::core::ptr::null_mut::<::core::ffi::c_uint>(),
            );
        } else if w == 0xfeff as uint32_t {
            *in_0 = p;
            *in_len = (*in_len).wrapping_sub(4 as size_t);
        }
    }
    *state = DETECTED_BE as ::core::ffi::c_uint;
    return mb_ucs4be_to_wchar(
        in_0,
        in_len,
        buf,
        bufsize,
        ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    );
}
unsafe extern "C" fn mb_ucs4be_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    let mut p: *mut ::core::ffi::c_uchar = *in_0;
    let mut e: *mut ::core::ffi::c_uchar =
        p.offset((*in_len & !(3 as ::core::ffi::c_int) as size_t) as isize);
    let mut out: *mut uint32_t = buf;
    let mut limit: *mut uint32_t = buf.offset(bufsize as isize);
    while p < e && out < limit {
        let fresh10 = p;
        p = p.offset(1);
        let mut c1: uint32_t = *fresh10 as uint32_t;
        let fresh11 = p;
        p = p.offset(1);
        let mut c2: uint32_t = *fresh11 as uint32_t;
        let fresh12 = p;
        p = p.offset(1);
        let mut c3: uint32_t = *fresh12 as uint32_t;
        let fresh13 = p;
        p = p.offset(1);
        let mut c4: uint32_t = *fresh13 as uint32_t;
        let mut w: uint32_t = c1 << 24 as ::core::ffi::c_int
            | c2 << 16 as ::core::ffi::c_int
            | c3 << 8 as ::core::ffi::c_int
            | c4;
        let fresh14 = out;
        out = out.offset(1);
        *fresh14 = w;
    }
    if p == e && *in_len & 0x3 as size_t != 0 && out < limit {
        let fresh15 = out;
        out = out.offset(1);
        *fresh15 = MBFL_BAD_INPUT as uint32_t;
        p = (*in_0).offset(*in_len as isize);
    }
    *in_len = (*in_len).wrapping_sub(p.offset_from(*in_0) as ::core::ffi::c_long as size_t);
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_ucs4be(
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
        len.wrapping_mul(4 as size_t),
    ) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        == 0
    {
        return;
    }
    loop {
        let fresh4 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh4)) {
            break;
        }
        let fresh5 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh5;
        if w != MBFL_BAD_INPUT as uint32_t {
            out = mb_convert_buf_add4(
                out,
                (w >> 24 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_char,
                (w >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_char,
                (w >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_char,
                (w & 0xff as uint32_t) as ::core::ffi::c_char,
            );
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_ucs4be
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
                len.wrapping_mul(4 as size_t),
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
unsafe extern "C" fn mb_ucs4le_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    let mut p: *mut ::core::ffi::c_uchar = *in_0;
    let mut e: *mut ::core::ffi::c_uchar =
        p.offset((*in_len & !(3 as ::core::ffi::c_int) as size_t) as isize);
    let mut out: *mut uint32_t = buf;
    let mut limit: *mut uint32_t = buf.offset(bufsize as isize);
    while p < e && out < limit {
        let fresh16 = p;
        p = p.offset(1);
        let mut c1: uint32_t = *fresh16 as uint32_t;
        let fresh17 = p;
        p = p.offset(1);
        let mut c2: uint32_t = *fresh17 as uint32_t;
        let fresh18 = p;
        p = p.offset(1);
        let mut c3: uint32_t = *fresh18 as uint32_t;
        let fresh19 = p;
        p = p.offset(1);
        let mut c4: uint32_t = *fresh19 as uint32_t;
        let mut w: uint32_t = c4 << 24 as ::core::ffi::c_int
            | c3 << 16 as ::core::ffi::c_int
            | c2 << 8 as ::core::ffi::c_int
            | c1;
        let fresh20 = out;
        out = out.offset(1);
        *fresh20 = w;
    }
    if p == e && *in_len & 0x3 as size_t != 0 && out < limit {
        let fresh21 = out;
        out = out.offset(1);
        *fresh21 = MBFL_BAD_INPUT as uint32_t;
        p = (*in_0).offset(*in_len as isize);
    }
    *in_len = (*in_len).wrapping_sub(p.offset_from(*in_0) as ::core::ffi::c_long as size_t);
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_ucs4le(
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
        len.wrapping_mul(4 as size_t),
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
        if w != MBFL_BAD_INPUT as uint32_t {
            out = mb_convert_buf_add4(
                out,
                (w & 0xff as uint32_t) as ::core::ffi::c_char,
                (w >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_char,
                (w >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_char,
                (w >> 24 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_char,
            );
        } else {
            (*buf).out = out;
            (*buf).limit = limit;
            mb_illegal_output(
                w,
                Some(
                    mb_wchar_to_ucs4le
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
                len.wrapping_mul(4 as size_t),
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MBFL_ENCTYPE_WCS4: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const MBFL_BAD_INPUT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
