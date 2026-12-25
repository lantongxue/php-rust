extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn mbfl_filt_conv_common_ctor(filter: *mut mbfl_convert_filter);
    static mbfl_html_entity_list: [mbfl_html_entity_entry; 0];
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
pub type mbfl_html_entity_entry = _mbfl_html_entity_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_html_entity_entry {
    pub name: *mut ::core::ffi::c_char,
    pub code: ::core::ffi::c_int,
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
static mut htmlentitifieds: [::core::ffi::c_int; 256] = [
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
];
static mut mbfl_encoding_html_ent_aliases: [*const ::core::ffi::c_char; 3] = [
    b"HTML\0" as *const u8 as *const ::core::ffi::c_char,
    b"html\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub static mut mbfl_encoding_html_ent: mbfl_encoding = unsafe {
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_html_ent,
        name: b"HTML-ENTITIES\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"HTML-ENTITIES\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_html_ent_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_GL_UNSAFE as ::core::ffi::c_uint,
        input_filter: &raw const vtbl_html_wchar,
        output_filter: &raw const vtbl_wchar_html,
        to_wchar: Some(
            mb_htmlent_to_wchar
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *mut uint32_t,
                    size_t,
                    *mut ::core::ffi::c_uint,
                ) -> size_t,
        ),
        from_wchar: Some(
            mb_wchar_to_htmlent
                as unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> (),
        ),
        check: None,
        cut: None,
    }
};
#[no_mangle]
pub static mut vtbl_wchar_html: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_wchar,
        to: mbfl_no_encoding_html_ent,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_html_enc
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_html_enc_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: None,
    }
};
#[no_mangle]
pub static mut vtbl_html_wchar: mbfl_convert_vtbl = unsafe {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_html_ent,
        to: mbfl_no_encoding_wchar,
        filter_ctor: Some(
            mbfl_filt_conv_html_dec_ctor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_dtor: Some(
            mbfl_filt_conv_html_dec_dtor as unsafe extern "C" fn(*mut mbfl_convert_filter) -> (),
        ),
        filter_function: Some(
            mbfl_filt_conv_html_dec
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut mbfl_convert_filter,
                ) -> ::core::ffi::c_int,
        ),
        filter_flush: Some(
            mbfl_filt_conv_html_dec_flush
                as unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int,
        ),
        filter_copy: Some(
            mbfl_filt_conv_html_dec_copy
                as unsafe extern "C" fn(*mut mbfl_convert_filter, *mut mbfl_convert_filter) -> (),
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_html_enc(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut tmp: [::core::ffi::c_int; 64] = [0; 64];
    let mut i: ::core::ffi::c_int = 0;
    let mut uc: ::core::ffi::c_uint = 0;
    let mut e: *const mbfl_html_entity_entry = ::core::ptr::null::<mbfl_html_entity_entry>();
    if (c as usize)
        < (::core::mem::size_of::<[::core::ffi::c_int; 256]>() as usize)
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        && htmlentitifieds[c as usize] != 1 as ::core::ffi::c_int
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
    } else {
        let mut current_block_37: u64;
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")('&' as i32, (*filter).data)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        i = 0 as ::core::ffi::c_int;
        loop {
            e = (&raw const mbfl_html_entity_list as *const mbfl_html_entity_entry)
                .offset(i as isize) as *const mbfl_html_entity_entry;
            if php_zend_type_core::ptr_is_absent((*e).name.is_null()) {
                current_block_37 = 11584701595673473500;
                break;
            }
            if c == (*e).code {
                let mut p: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                p = (*e).name;
                while *p as ::core::ffi::c_int != '\0' as i32 {
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        *p as ::core::ffi::c_int, (*filter).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    p = p.offset(1);
                }
                current_block_37 = 13835847469329555364;
                break;
            } else {
                i += 1;
            }
        }
        match current_block_37 {
            11584701595673473500 => {
                let mut p_0: *mut ::core::ffi::c_int = (&raw mut tmp as *mut ::core::ffi::c_int)
                    .offset(
                        (::core::mem::size_of::<[::core::ffi::c_int; 64]>() as usize)
                            .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            as isize,
                    );
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")('#' as i32, (*filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                uc = c as ::core::ffi::c_uint;
                p_0 = p_0.offset(-1);
                *p_0 = '\0' as i32;
                loop {
                    p_0 = p_0.offset(-1);
                    *p_0 = ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(
                        *b"0123456789\0",
                    )[uc.wrapping_rem(10 as ::core::ffi::c_uint) as usize]
                        as ::core::ffi::c_int;
                    uc = uc.wrapping_div(10 as ::core::ffi::c_uint);
                    if !(php_zend_type_core::value_is_nonzero(uc)) {
                        break;
                    }
                }
                while *p_0 != '\0' as i32 {
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(*p_0, (*filter).data)
                        < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    p_0 = p_0.offset(1);
                }
            }
            _ => {}
        }
        if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(';' as i32, (*filter).data)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_html_enc_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    (*filter).status = 0 as ::core::ffi::c_int;
    (*filter).opaque = NULL;
    if (*filter).flush_function.is_some() {
        Some((*filter).flush_function.expect("non-null function pointer"))
            .expect("non-null function pointer")((*filter).data);
    }
    return 0 as ::core::ffi::c_int;
}
pub const html_enc_buffer_size: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
static mut html_entity_chars: [::core::ffi::c_char; 64] = unsafe {
    ::core::mem::transmute::<[u8; 64], [::core::ffi::c_char; 64]>(
        *b"#0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ\0",
    )
};
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_html_dec_ctor(mut filter: *mut mbfl_convert_filter) {
    (*filter).status = 0 as ::core::ffi::c_int;
    (*filter).opaque = if 0 != 0 {
        if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if (16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large((16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
        } else {
            _emalloc_huge((16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
        }
    } else {
        _emalloc((16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
    };
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_html_dec_dtor(mut filter: *mut mbfl_convert_filter) {
    (*filter).status = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present((*filter).opaque.is_null()) {
        _efree((*filter).opaque);
    }
    (*filter).opaque = NULL;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_html_dec(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut pos: ::core::ffi::c_int = 0;
    let mut ent: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut entity: *mut mbfl_html_entity_entry = ::core::ptr::null_mut::<mbfl_html_entity_entry>();
    let mut buffer: *mut ::core::ffi::c_uchar = (*filter).opaque as *mut ::core::ffi::c_uchar;
    if php_zend_type_core::value_is_zero((*filter).status) {
        if c == '&' as i32 {
            (*filter).status = 1 as ::core::ffi::c_int;
            *buffer.offset(0 as ::core::ffi::c_int as isize) = '&' as i32 as ::core::ffi::c_uchar;
        } else if Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(c, (*filter).data)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if c == ';' as i32 {
        if *buffer.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '#' as i32 {
            if (*filter).status > 2 as ::core::ffi::c_int
                && (*buffer.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 'x' as i32
                    || *buffer.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == 'X' as i32)
            {
                if (*filter).status > 3 as ::core::ffi::c_int {
                    pos = 3 as ::core::ffi::c_int;
                    while pos < (*filter).status {
                        let mut v: ::core::ffi::c_int =
                            *buffer.offset(pos as isize) as ::core::ffi::c_int;
                        if v >= '0' as i32 && v <= '9' as i32 {
                            v = v - '0' as i32;
                        } else if v >= 'A' as i32 && v <= 'F' as i32 {
                            v = v - 'A' as i32 + 10 as ::core::ffi::c_int;
                        } else if v >= 'a' as i32 && v <= 'f' as i32 {
                            v = v - 'a' as i32 + 10 as ::core::ffi::c_int;
                        } else {
                            ent = -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                            break;
                        }
                        ent = ent
                            .wrapping_mul(16 as ::core::ffi::c_uint)
                            .wrapping_add(v as ::core::ffi::c_uint);
                        pos += 1;
                    }
                } else {
                    ent = -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                }
            } else if (*filter).status > 2 as ::core::ffi::c_int {
                pos = 2 as ::core::ffi::c_int;
                while pos < (*filter).status {
                    if ent > 0x19999999 as ::core::ffi::c_int as ::core::ffi::c_uint {
                        ent = -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                        break;
                    } else {
                        let mut v_0: ::core::ffi::c_int =
                            *buffer.offset(pos as isize) as ::core::ffi::c_int;
                        if v_0 >= '0' as i32 && v_0 <= '9' as i32 {
                            v_0 = v_0 - '0' as i32;
                            ent = ent
                                .wrapping_mul(10 as ::core::ffi::c_uint)
                                .wrapping_add(v_0 as ::core::ffi::c_uint);
                            pos += 1;
                        } else {
                            ent = -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                            break;
                        }
                    }
                }
            } else {
                ent = -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
            }
            if ent < 0x110000 as ::core::ffi::c_int as ::core::ffi::c_uint {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    ent as ::core::ffi::c_int, (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else {
                pos = 0 as ::core::ffi::c_int;
                while pos < (*filter).status {
                    if Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        *buffer.offset(pos as isize) as ::core::ffi::c_int,
                        (*filter).data,
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    pos += 1;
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
            }
            (*filter).status = 0 as ::core::ffi::c_int;
        } else {
            *buffer.offset((*filter).status as isize) = 0 as ::core::ffi::c_uchar;
            entity = &raw const mbfl_html_entity_list as *const mbfl_html_entity_entry
                as *mut mbfl_html_entity_entry;
            while php_zend_type_core::ptr_is_present((*entity).name.is_null()) {
                if strcmp(
                    (buffer as *const ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize),
                    (*entity).name,
                ) == 0
                {
                    ent = (*entity).code as ::core::ffi::c_uint;
                    break;
                } else {
                    entity = entity.offset(1);
                }
            }
            if php_zend_type_core::value_is_nonzero(ent) {
                if Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    ent as ::core::ffi::c_int, (*filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                (*filter).status = 0 as ::core::ffi::c_int;
            } else {
                let fresh17 = (*filter).status;
                (*filter).status = (*filter).status + 1;
                *buffer.offset(fresh17 as isize) = ';' as i32 as ::core::ffi::c_uchar;
                *buffer.offset((*filter).status as isize) = 0 as ::core::ffi::c_uchar;
                pos = 0 as ::core::ffi::c_int;
                loop {
                    let fresh18 = (*filter).status;
                    (*filter).status = (*filter).status - 1;
                    if !(php_zend_type_core::value_is_nonzero(fresh18)) {
                        break;
                    }
                    let fresh19 = pos;
                    pos = pos + 1;
                    let mut e: ::core::ffi::c_int = Some(
                        (*filter)
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        *buffer.offset(fresh19 as isize) as ::core::ffi::c_int,
                        (*filter).data,
                    );
                    if e != 0 as ::core::ffi::c_int {
                        return e;
                    }
                }
                (*filter).status = 0 as ::core::ffi::c_int;
            }
        }
    } else {
        let fresh20 = (*filter).status;
        (*filter).status = (*filter).status + 1;
        *buffer.offset(fresh20 as isize) = c as ::core::ffi::c_uchar;
        if strchr(
            &raw const html_entity_chars as *const ::core::ffi::c_char,
            c,
        )
        .is_null()
            || (*filter).status + 1 as ::core::ffi::c_int == html_enc_buffer_size
            || c == '#' as i32 && (*filter).status > 2 as ::core::ffi::c_int
        {
            if c == '&' as i32 {
                (*filter).status -= 1;
            }
            *buffer.offset((*filter).status as isize) = 0 as ::core::ffi::c_uchar;
            pos = 0 as ::core::ffi::c_int;
            loop {
                let fresh21 = (*filter).status;
                (*filter).status = (*filter).status - 1;
                if !(php_zend_type_core::value_is_nonzero(fresh21)) {
                    break;
                }
                let fresh22 = pos;
                pos = pos + 1;
                let mut e_0: ::core::ffi::c_int = Some(
                    (*filter)
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    *buffer.offset(fresh22 as isize) as ::core::ffi::c_int,
                    (*filter).data,
                );
                if e_0 != 0 as ::core::ffi::c_int {
                    return e_0;
                }
            }
            (*filter).status = 0 as ::core::ffi::c_int;
            if c == '&' as i32 {
                let fresh23 = (*filter).status;
                (*filter).status = (*filter).status + 1;
                *buffer.offset(fresh23 as isize) = '&' as i32 as ::core::ffi::c_uchar;
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_html_dec_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut status: ::core::ffi::c_int = 0;
    let mut pos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut buffer: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut err: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    buffer = (*filter).opaque as *mut ::core::ffi::c_uchar;
    status = (*filter).status;
    (*filter).status = 0 as ::core::ffi::c_int;
    loop {
        let fresh15 = status;
        status = status - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh15)) {
            break;
        }
        let fresh16 = pos;
        pos = pos + 1;
        let mut e: ::core::ffi::c_int = Some(
            (*filter)
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(
            *buffer.offset(fresh16 as isize) as ::core::ffi::c_int,
            (*filter).data,
        );
        if e != 0 as ::core::ffi::c_int {
            err = e;
        }
    }
    if (*filter).flush_function.is_some() {
        Some((*filter).flush_function.expect("non-null function pointer"))
            .expect("non-null function pointer")((*filter).data);
    }
    return err;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_html_dec_copy(
    mut src: *mut mbfl_convert_filter,
    mut dest: *mut mbfl_convert_filter,
) {
    *dest = *src;
    (*dest).opaque = if 0 != 0 {
        if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if 16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if (16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large((16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
        } else {
            _emalloc_huge((16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
        }
    } else {
        _emalloc((16 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t)
    };
    memcpy(
        (*dest).opaque,
        (*src).opaque,
        (html_enc_buffer_size + 1 as ::core::ffi::c_int) as size_t,
    );
}
unsafe extern "C" fn is_html_entity_char(mut c: ::core::ffi::c_uchar) -> bool {
    return c as ::core::ffi::c_int >= '0' as i32 && c as ::core::ffi::c_int <= '9' as i32
        || c as ::core::ffi::c_int >= 'A' as i32 && c as ::core::ffi::c_int <= 'Z' as i32
        || c as ::core::ffi::c_int >= 'a' as i32 && c as ::core::ffi::c_int <= 'z' as i32
        || c as ::core::ffi::c_int == '#' as i32;
}
unsafe extern "C" fn mb_htmlent_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    let mut current_block: u64;
    let mut p: *mut ::core::ffi::c_uchar = *in_0;
    let mut e: *mut ::core::ffi::c_uchar = p.offset(*in_len as isize);
    let mut out: *mut uint32_t = buf;
    let mut limit: *mut uint32_t = buf.offset(bufsize as isize);
    's_5: while p < e && out < limit {
        let fresh4 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh4;
        if c as ::core::ffi::c_int == '&' as i32 {
            let mut terminator: *mut ::core::ffi::c_uchar = p;
            while terminator < e && php_zend_type_core::value_is_nonzero(is_html_entity_char(*terminator) as ::core::ffi::c_int) {
                terminator = terminator.offset(1);
            }
            if terminator < e && *terminator as ::core::ffi::c_int == ';' as i32 {
                if *p as ::core::ffi::c_int == '#' as i32
                    && e.offset_from(p) as ::core::ffi::c_long >= 2 as ::core::ffi::c_long
                {
                    let mut value: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                    let mut digits: *mut ::core::ffi::c_uchar =
                        p.offset(1 as ::core::ffi::c_int as isize);
                    if *digits as ::core::ffi::c_int == 'x' as i32
                        || *digits as ::core::ffi::c_int == 'X' as i32
                    {
                        digits = digits.offset(1);
                        if digits == terminator {
                            current_block = 373500111467125354;
                        } else {
                            loop {
                                if !(digits < terminator) {
                                    current_block = 14763689060501151050;
                                    break;
                                }
                                let fresh5 = digits;
                                digits = digits.offset(1);
                                let mut digit: ::core::ffi::c_uchar = *fresh5;
                                if digit as ::core::ffi::c_int >= '0' as i32
                                    && digit as ::core::ffi::c_int <= '9' as i32
                                {
                                    value =
                                        value.wrapping_mul(16 as ::core::ffi::c_uint).wrapping_add(
                                            (digit as ::core::ffi::c_int - '0' as i32)
                                                as ::core::ffi::c_uint,
                                        );
                                } else if digit as ::core::ffi::c_int >= 'A' as i32
                                    && digit as ::core::ffi::c_int <= 'F' as i32
                                {
                                    value =
                                        value.wrapping_mul(16 as ::core::ffi::c_uint).wrapping_add(
                                            (digit as ::core::ffi::c_int - 'A' as i32
                                                + 10 as ::core::ffi::c_int)
                                                as ::core::ffi::c_uint,
                                        );
                                } else {
                                    if !(digit as ::core::ffi::c_int >= 'a' as i32
                                        && digit as ::core::ffi::c_int <= 'f' as i32)
                                    {
                                        current_block = 373500111467125354;
                                        break;
                                    }
                                    value =
                                        value.wrapping_mul(16 as ::core::ffi::c_uint).wrapping_add(
                                            (digit as ::core::ffi::c_int - 'a' as i32
                                                + 10 as ::core::ffi::c_int)
                                                as ::core::ffi::c_uint,
                                        );
                                }
                            }
                        }
                    } else if digits == terminator {
                        current_block = 373500111467125354;
                    } else {
                        loop {
                            if !(digits < terminator) {
                                current_block = 14763689060501151050;
                                break;
                            }
                            let fresh6 = digits;
                            digits = digits.offset(1);
                            let mut digit_0: ::core::ffi::c_uchar = *fresh6;
                            if !(digit_0 as ::core::ffi::c_int >= '0' as i32
                                && digit_0 as ::core::ffi::c_int <= '9' as i32)
                            {
                                current_block = 373500111467125354;
                                break;
                            }
                            value = value.wrapping_mul(10 as ::core::ffi::c_uint).wrapping_add(
                                (digit_0 as ::core::ffi::c_int - '0' as i32) as ::core::ffi::c_uint,
                            );
                        }
                    }
                    match current_block {
                        373500111467125354 => {}
                        _ => {
                            if !(value > 0x10ffff as ::core::ffi::c_int as ::core::ffi::c_uint) {
                                let fresh7 = out;
                                out = out.offset(1);
                                *fresh7 = value as uint32_t;
                                p = terminator.offset(1 as ::core::ffi::c_int as isize);
                                continue;
                            }
                        }
                    }
                } else if terminator > p && terminator < e {
                    let mut entity: *mut mbfl_html_entity_entry = &raw const mbfl_html_entity_list
                        as *const mbfl_html_entity_entry
                        as *mut mbfl_html_entity_entry;
                    while php_zend_type_core::ptr_is_present((*entity).name.is_null()) {
                        if strncmp(
                            p as *mut ::core::ffi::c_char,
                            (*entity).name,
                            terminator.offset_from(p) as ::core::ffi::c_long as size_t,
                        ) == 0
                            && strlen((*entity).name)
                                == terminator.offset_from(p) as ::core::ffi::c_long as size_t
                        {
                            let fresh8 = out;
                            out = out.offset(1);
                            *fresh8 = (*entity).code as uint32_t;
                            p = terminator.offset(1 as ::core::ffi::c_int as isize);
                            continue 's_5;
                        } else {
                            entity = entity.offset(1);
                        }
                    }
                }
            }
            let fresh9 = out;
            out = out.offset(1);
            *fresh9 = '&' as i32 as uint32_t;
            while p < terminator && out < limit {
                let fresh10 = p;
                p = p.offset(1);
                let fresh11 = out;
                out = out.offset(1);
                *fresh11 = *fresh10 as uint32_t;
            }
            if terminator < e && *terminator as ::core::ffi::c_int == ';' as i32 && out < limit {
                let fresh12 = p;
                p = p.offset(1);
                let fresh13 = out;
                out = out.offset(1);
                *fresh13 = *fresh12 as uint32_t;
            }
        } else {
            let fresh14 = out;
            out = out.offset(1);
            *fresh14 = c as uint32_t;
        }
    }
    *in_len = e.offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.offset_from(buf) as ::core::ffi::c_long as size_t;
}
unsafe extern "C" fn mb_wchar_to_htmlent(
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
        let mut current_block_35: u64;
        let fresh2 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh2;
        if (w as usize)
            < (::core::mem::size_of::<[::core::ffi::c_int; 256]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            && htmlentitifieds[w as usize] != 1 as ::core::ffi::c_int
        {
            out = mb_convert_buf_add(out, w as ::core::ffi::c_char);
        } else {
            out = mb_convert_buf_add(out, '&' as i32 as ::core::ffi::c_char);
            let mut entity: *mut mbfl_html_entity_entry = &raw const mbfl_html_entity_list
                as *const mbfl_html_entity_entry
                as *mut mbfl_html_entity_entry;
            loop {
                if php_zend_type_core::ptr_is_absent((*entity).name.is_null()) {
                    current_block_35 = 15904375183555213903;
                    break;
                }
                if w == (*entity).code as uint32_t {
                    if (mb_convert_buf_ensure(
                        buf,
                        &raw mut out,
                        &raw mut limit,
                        len.wrapping_add(1 as size_t)
                            .wrapping_add(strlen((*entity).name)),
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                    let mut str: *mut ::core::ffi::c_char = (*entity).name;
                    while *str != 0 {
                        out = mb_convert_buf_add(out, *str);
                        str = str.offset(1);
                    }
                    out = mb_convert_buf_add(out, ';' as i32 as ::core::ffi::c_char);
                    current_block_35 = 9853141518545631134;
                    break;
                } else {
                    entity = entity.offset(1);
                }
            }
            match current_block_35 {
                9853141518545631134 => {}
                _ => {
                    if (mb_convert_buf_ensure(
                        buf,
                        &raw mut out,
                        &raw mut limit,
                        len.wrapping_add(12 as size_t),
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        == 0
                    {
                        return;
                    }
                    out = mb_convert_buf_add(out, '#' as i32 as ::core::ffi::c_char);
                    if php_zend_type_core::value_is_zero(w) {
                        out = mb_convert_buf_add(out, '0' as i32 as ::core::ffi::c_char);
                    } else {
                        let mut buf_0: [::core::ffi::c_uchar; 12] = [0; 12];
                        let mut converted: *mut ::core::ffi::c_uchar =
                            (&raw mut buf_0 as *mut ::core::ffi::c_uchar)
                                .offset(::core::mem::size_of::<[::core::ffi::c_uchar; 12]>()
                                    as usize as isize);
                        while php_zend_type_core::value_is_nonzero(w) {
                            converted = converted.offset(-1);
                            *converted = ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(
                                *b"0123456789\0",
                            )[w.wrapping_rem(10 as uint32_t) as usize]
                                as ::core::ffi::c_uchar;
                            w = w.wrapping_div(10 as uint32_t);
                        }
                        while converted
                            < (&raw mut buf_0 as *mut ::core::ffi::c_uchar)
                                .offset(::core::mem::size_of::<[::core::ffi::c_uchar; 12]>()
                                    as usize as isize)
                        {
                            let fresh3 = converted;
                            converted = converted.offset(1);
                            out = mb_convert_buf_add(out, *fresh3 as ::core::ffi::c_char);
                        }
                    }
                    out = mb_convert_buf_add(out, ';' as i32 as ::core::ffi::c_char);
                }
            }
        }
    }
    (*buf).out = out;
    (*buf).limit = limit;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MBFL_ENCTYPE_GL_UNSAFE: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
