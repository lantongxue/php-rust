extern "C" {
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    static mbfl_encoding_utf8: mbfl_encoding;
    static mbfl_encoding_8bit: mbfl_encoding;
    static mbfl_encoding_base64: mbfl_encoding;
    static mbfl_encoding_jis: mbfl_encoding;
    static mbfl_encoding_2022jp: mbfl_encoding;
    static mbfl_encoding_2022jp_kddi: mbfl_encoding;
    static mbfl_encoding_2022jpms: mbfl_encoding;
    static mbfl_encoding_2022jp_2004: mbfl_encoding;
    static mbfl_encoding_cp50220: mbfl_encoding;
    static mbfl_encoding_cp50221: mbfl_encoding;
    static mbfl_encoding_cp50222: mbfl_encoding;
    static mbfl_encoding_2022kr: mbfl_encoding;
    static mbfl_encoding_sjis: mbfl_encoding;
    static mbfl_encoding_sjis_mac: mbfl_encoding;
    static mbfl_encoding_sjis_docomo: mbfl_encoding;
    static mbfl_encoding_sjis_kddi: mbfl_encoding;
    static mbfl_encoding_sjis_sb: mbfl_encoding;
    static mbfl_encoding_sjis2004: mbfl_encoding;
    static mbfl_encoding_cp932: mbfl_encoding;
    static mbfl_encoding_sjiswin: mbfl_encoding;
    static mbfl_encoding_euc_jp: mbfl_encoding;
    static mbfl_encoding_eucjp_win: mbfl_encoding;
    static mbfl_encoding_eucjp2004: mbfl_encoding;
    static mbfl_encoding_cp51932: mbfl_encoding;
    static mbfl_encoding_euc_cn: mbfl_encoding;
    static mbfl_encoding_euc_tw: mbfl_encoding;
    static mbfl_encoding_euc_kr: mbfl_encoding;
    static mbfl_encoding_uhc: mbfl_encoding;
    static mbfl_encoding_gb18030: mbfl_encoding;
    static mbfl_encoding_gb18030_2022: mbfl_encoding;
    static mbfl_encoding_cp936: mbfl_encoding;
    static mbfl_encoding_big5: mbfl_encoding;
    static mbfl_encoding_cp950: mbfl_encoding;
    static mbfl_encoding_hz: mbfl_encoding;
    static mbfl_encoding_uuencode: mbfl_encoding;
    static mbfl_encoding_qprint: mbfl_encoding;
    static mbfl_encoding_7bit: mbfl_encoding;
    static mbfl_encoding_utf7: mbfl_encoding;
    static mbfl_encoding_utf7imap: mbfl_encoding;
    static mbfl_encoding_utf8_docomo: mbfl_encoding;
    static mbfl_encoding_utf8_kddi_a: mbfl_encoding;
    static mbfl_encoding_utf8_kddi_b: mbfl_encoding;
    static mbfl_encoding_utf8_sb: mbfl_encoding;
    static mbfl_encoding_ucs4: mbfl_encoding;
    static mbfl_encoding_ucs4le: mbfl_encoding;
    static mbfl_encoding_ucs4be: mbfl_encoding;
    static mbfl_encoding_ucs2: mbfl_encoding;
    static mbfl_encoding_ucs2be: mbfl_encoding;
    static mbfl_encoding_ucs2le: mbfl_encoding;
    static mbfl_encoding_html_ent: mbfl_encoding;
    static mbfl_encoding_utf16: mbfl_encoding;
    static mbfl_encoding_utf16be: mbfl_encoding;
    static mbfl_encoding_utf16le: mbfl_encoding;
    static mbfl_encoding_ascii: mbfl_encoding;
    static mbfl_encoding_8859_1: mbfl_encoding;
    static mbfl_encoding_8859_2: mbfl_encoding;
    static mbfl_encoding_8859_3: mbfl_encoding;
    static mbfl_encoding_8859_4: mbfl_encoding;
    static mbfl_encoding_8859_5: mbfl_encoding;
    static mbfl_encoding_8859_6: mbfl_encoding;
    static mbfl_encoding_8859_7: mbfl_encoding;
    static mbfl_encoding_8859_8: mbfl_encoding;
    static mbfl_encoding_8859_9: mbfl_encoding;
    static mbfl_encoding_8859_10: mbfl_encoding;
    static mbfl_encoding_8859_13: mbfl_encoding;
    static mbfl_encoding_8859_14: mbfl_encoding;
    static mbfl_encoding_8859_15: mbfl_encoding;
    static mbfl_encoding_8859_16: mbfl_encoding;
    static mbfl_encoding_cp1251: mbfl_encoding;
    static mbfl_encoding_cp1252: mbfl_encoding;
    static mbfl_encoding_cp1254: mbfl_encoding;
    static mbfl_encoding_cp866: mbfl_encoding;
    static mbfl_encoding_cp850: mbfl_encoding;
    static mbfl_encoding_koi8r: mbfl_encoding;
    static mbfl_encoding_koi8u: mbfl_encoding;
    static mbfl_encoding_armscii8: mbfl_encoding;
    static mbfl_encoding_utf32: mbfl_encoding;
    static mbfl_encoding_utf32be: mbfl_encoding;
    static mbfl_encoding_utf32le: mbfl_encoding;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type int8_t = __int8_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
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
static mut mbfl_encoding_ptr_list: [*const mbfl_encoding; 80] = unsafe {
    [
        &raw const mbfl_encoding_base64,
        &raw const mbfl_encoding_uuencode,
        &raw const mbfl_encoding_html_ent,
        &raw const mbfl_encoding_qprint,
        &raw const mbfl_encoding_7bit,
        &raw const mbfl_encoding_8bit,
        &raw const mbfl_encoding_ucs4,
        &raw const mbfl_encoding_ucs4be,
        &raw const mbfl_encoding_ucs4le,
        &raw const mbfl_encoding_ucs2,
        &raw const mbfl_encoding_ucs2be,
        &raw const mbfl_encoding_ucs2le,
        &raw const mbfl_encoding_utf32,
        &raw const mbfl_encoding_utf32be,
        &raw const mbfl_encoding_utf32le,
        &raw const mbfl_encoding_utf16,
        &raw const mbfl_encoding_utf16be,
        &raw const mbfl_encoding_utf16le,
        &raw const mbfl_encoding_utf8,
        &raw const mbfl_encoding_utf7,
        &raw const mbfl_encoding_utf7imap,
        &raw const mbfl_encoding_ascii,
        &raw const mbfl_encoding_euc_jp,
        &raw const mbfl_encoding_sjis,
        &raw const mbfl_encoding_eucjp_win,
        &raw const mbfl_encoding_eucjp2004,
        &raw const mbfl_encoding_sjis_docomo,
        &raw const mbfl_encoding_sjis_kddi,
        &raw const mbfl_encoding_sjis_sb,
        &raw const mbfl_encoding_sjis_mac,
        &raw const mbfl_encoding_sjis2004,
        &raw const mbfl_encoding_utf8_docomo,
        &raw const mbfl_encoding_utf8_kddi_a,
        &raw const mbfl_encoding_utf8_kddi_b,
        &raw const mbfl_encoding_utf8_sb,
        &raw const mbfl_encoding_cp932,
        &raw const mbfl_encoding_sjiswin,
        &raw const mbfl_encoding_cp51932,
        &raw const mbfl_encoding_jis,
        &raw const mbfl_encoding_2022jp,
        &raw const mbfl_encoding_2022jpms,
        &raw const mbfl_encoding_gb18030,
        &raw const mbfl_encoding_gb18030_2022,
        &raw const mbfl_encoding_cp1252,
        &raw const mbfl_encoding_cp1254,
        &raw const mbfl_encoding_8859_1,
        &raw const mbfl_encoding_8859_2,
        &raw const mbfl_encoding_8859_3,
        &raw const mbfl_encoding_8859_4,
        &raw const mbfl_encoding_8859_5,
        &raw const mbfl_encoding_8859_6,
        &raw const mbfl_encoding_8859_7,
        &raw const mbfl_encoding_8859_8,
        &raw const mbfl_encoding_8859_9,
        &raw const mbfl_encoding_8859_10,
        &raw const mbfl_encoding_8859_13,
        &raw const mbfl_encoding_8859_14,
        &raw const mbfl_encoding_8859_15,
        &raw const mbfl_encoding_8859_16,
        &raw const mbfl_encoding_euc_cn,
        &raw const mbfl_encoding_cp936,
        &raw const mbfl_encoding_hz,
        &raw const mbfl_encoding_euc_tw,
        &raw const mbfl_encoding_big5,
        &raw const mbfl_encoding_cp950,
        &raw const mbfl_encoding_euc_kr,
        &raw const mbfl_encoding_uhc,
        &raw const mbfl_encoding_2022kr,
        &raw const mbfl_encoding_cp1251,
        &raw const mbfl_encoding_cp866,
        &raw const mbfl_encoding_koi8r,
        &raw const mbfl_encoding_koi8u,
        &raw const mbfl_encoding_armscii8,
        &raw const mbfl_encoding_cp850,
        &raw const mbfl_encoding_2022jp_2004,
        &raw const mbfl_encoding_2022jp_kddi,
        &raw const mbfl_encoding_cp50220,
        &raw const mbfl_encoding_cp50221,
        &raw const mbfl_encoding_cp50222,
        ::core::ptr::null::<mbfl_encoding>(),
    ]
};
static mut mbfl_encoding_ptr_list_after_hashing: [int8_t; 109] = [
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    66 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    73 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    78 as ::core::ffi::c_int as int8_t,
    61 as ::core::ffi::c_int as int8_t,
    76 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    59 as ::core::ffi::c_int as int8_t,
    46 as ::core::ffi::c_int as int8_t,
    52 as ::core::ffi::c_int as int8_t,
    54 as ::core::ffi::c_int as int8_t,
    49 as ::core::ffi::c_int as int8_t,
    57 as ::core::ffi::c_int as int8_t,
    69 as ::core::ffi::c_int as int8_t,
    21 as ::core::ffi::c_int as int8_t,
    50 as ::core::ffi::c_int as int8_t,
    58 as ::core::ffi::c_int as int8_t,
    75 as ::core::ffi::c_int as int8_t,
    35 as ::core::ffi::c_int as int8_t,
    9 as ::core::ffi::c_int as int8_t,
    64 as ::core::ffi::c_int as int8_t,
    48 as ::core::ffi::c_int as int8_t,
    56 as ::core::ffi::c_int as int8_t,
    74 as ::core::ffi::c_int as int8_t,
    47 as ::core::ffi::c_int as int8_t,
    55 as ::core::ffi::c_int as int8_t,
    40 as ::core::ffi::c_int as int8_t,
    45 as ::core::ffi::c_int as int8_t,
    53 as ::core::ffi::c_int as int8_t,
    18 as ::core::ffi::c_int as int8_t,
    39 as ::core::ffi::c_int as int8_t,
    72 as ::core::ffi::c_int as int8_t,
    60 as ::core::ffi::c_int as int8_t,
    23 as ::core::ffi::c_int as int8_t,
    10 as ::core::ffi::c_int as int8_t,
    30 as ::core::ffi::c_int as int8_t,
    36 as ::core::ffi::c_int as int8_t,
    67 as ::core::ffi::c_int as int8_t,
    71 as ::core::ffi::c_int as int8_t,
    37 as ::core::ffi::c_int as int8_t,
    27 as ::core::ffi::c_int as int8_t,
    77 as ::core::ffi::c_int as int8_t,
    26 as ::core::ffi::c_int as int8_t,
    51 as ::core::ffi::c_int as int8_t,
    12 as ::core::ffi::c_int as int8_t,
    6 as ::core::ffi::c_int as int8_t,
    11 as ::core::ffi::c_int as int8_t,
    7 as ::core::ffi::c_int as int8_t,
    29 as ::core::ffi::c_int as int8_t,
    5 as ::core::ffi::c_int as int8_t,
    24 as ::core::ffi::c_int as int8_t,
    0 as ::core::ffi::c_int as int8_t,
    2 as ::core::ffi::c_int as int8_t,
    13 as ::core::ffi::c_int as int8_t,
    43 as ::core::ffi::c_int as int8_t,
    31 as ::core::ffi::c_int as int8_t,
    33 as ::core::ffi::c_int as int8_t,
    38 as ::core::ffi::c_int as int8_t,
    63 as ::core::ffi::c_int as int8_t,
    8 as ::core::ffi::c_int as int8_t,
    1 as ::core::ffi::c_int as int8_t,
    15 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    16 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    14 as ::core::ffi::c_int as int8_t,
    3 as ::core::ffi::c_int as int8_t,
    44 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    20 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    32 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    68 as ::core::ffi::c_int as int8_t,
    25 as ::core::ffi::c_int as int8_t,
    17 as ::core::ffi::c_int as int8_t,
    28 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    22 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    4 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    62 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    34 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    41 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    42 as ::core::ffi::c_int as int8_t,
    70 as ::core::ffi::c_int as int8_t,
    19 as ::core::ffi::c_int as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    -(1 as ::core::ffi::c_int) as int8_t,
    65 as ::core::ffi::c_int as int8_t,
];
unsafe extern "C" fn mbfl_name2encoding_perfect_hash(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_uint {
    static mut asso_values: [::core::ffi::c_uchar; 256] = [
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    let mut hval: ::core::ffi::c_uint = len as ::core::ffi::c_uint;
    let mut current_block_8: u64;
    match hval {
        6 => {
            current_block_8 = 14864365438945223307;
        }
        5 => {
            current_block_8 = 12950396180099082897;
        }
        4 | 3 => {
            current_block_8 = 15458994107111533207;
        }
        2 | 1 => {
            current_block_8 = 14634362771539837894;
        }
        _ => {
            hval = hval.wrapping_add(
                asso_values
                    [*str.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar as usize]
                    as ::core::ffi::c_uint,
            );
            current_block_8 = 14864365438945223307;
        }
    }
    match current_block_8 {
        14864365438945223307 => {
            hval = hval.wrapping_add(
                asso_values
                    [*str.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar as usize]
                    as ::core::ffi::c_uint,
            );
            current_block_8 = 12950396180099082897;
        }
        _ => {}
    }
    match current_block_8 {
        12950396180099082897 => {
            hval = hval.wrapping_add(
                asso_values
                    [*str.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar as usize]
                    as ::core::ffi::c_uint,
            );
            current_block_8 = 15458994107111533207;
        }
        _ => {}
    }
    match current_block_8 {
        15458994107111533207 => {
            hval = hval.wrapping_add(
                asso_values
                    [*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar as usize]
                    as ::core::ffi::c_uint,
            );
        }
        _ => {}
    }
    hval = hval.wrapping_add(
        asso_values[*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar as usize]
            as ::core::ffi::c_uint,
    );
    return hval.wrapping_add(
        asso_values
            [*str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_uchar as usize]
            as ::core::ffi::c_uint,
    );
}
pub const NAME_HASH_MIN_NAME_LENGTH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const NAME_HASH_MAX_NAME_LENGTH: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn mbfl_name2encoding(
    mut name: *const ::core::ffi::c_char,
) -> *const mbfl_encoding {
    return mbfl_name2encoding_ex(name, strlen(name));
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_name2encoding_ex(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> *const mbfl_encoding {
    let mut encoding: *const *const mbfl_encoding = ::core::ptr::null::<*const mbfl_encoding>();
    if name_len <= NAME_HASH_MAX_NAME_LENGTH as size_t
        && name_len >= NAME_HASH_MIN_NAME_LENGTH as size_t
    {
        let mut key: ::core::ffi::c_uint = mbfl_name2encoding_perfect_hash(name, name_len);
        if (key as usize)
            < (::core::mem::size_of::<[int8_t; 109]>() as usize)
                .wrapping_div(::core::mem::size_of::<int8_t>() as usize)
        {
            let mut offset: int8_t = mbfl_encoding_ptr_list_after_hashing[key as usize];
            if php_zend_type_core::value_is_nonnegative(offset as ::core::ffi::c_int) {
                encoding = (&raw mut mbfl_encoding_ptr_list as *mut *const mbfl_encoding)
                    .offset(offset as ::core::ffi::c_int as isize);
                if strlen((**encoding).name) == name_len
                    && strncasecmp((**encoding).name, name, name_len) == 0 as ::core::ffi::c_int
                {
                    return *encoding;
                }
            }
        }
    }
    encoding = &raw mut mbfl_encoding_ptr_list as *mut *const mbfl_encoding;
    while php_zend_type_core::ptr_is_present((*encoding).is_null()) {
        if !(**encoding).mime_name.is_null() {
            let mut mime_len: size_t = strlen((**encoding).mime_name);
            if mime_len == name_len
                && strncasecmp((**encoding).mime_name, name, name_len) == 0 as ::core::ffi::c_int
            {
                return *encoding;
            }
        }
        encoding = encoding.offset(1);
    }
    encoding = &raw mut mbfl_encoding_ptr_list as *mut *const mbfl_encoding;
    while php_zend_type_core::ptr_is_present((*encoding).is_null()) {
        if !(**encoding).aliases.is_null() {
            let mut alias: *mut *const ::core::ffi::c_char = (**encoding).aliases;
            while php_zend_type_core::ptr_is_present((*alias).is_null()) {
                let mut alias_len: size_t = strlen(*alias);
                if alias_len == name_len
                    && strncasecmp(name, *alias, name_len) == 0 as ::core::ffi::c_int
                {
                    return *encoding;
                }
                alias = alias.offset(1);
            }
        }
        encoding = encoding.offset(1);
    }
    return ::core::ptr::null::<mbfl_encoding>();
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_no2encoding(
    mut no_encoding: mbfl_no_encoding,
) -> *const mbfl_encoding {
    let mut encoding: *mut *const mbfl_encoding = ::core::ptr::null_mut::<*const mbfl_encoding>();
    encoding = &raw mut mbfl_encoding_ptr_list as *mut *const mbfl_encoding;
    while php_zend_type_core::ptr_is_present((*encoding).is_null()) {
        if (**encoding).no_encoding as ::core::ffi::c_int == no_encoding as ::core::ffi::c_int {
            return *encoding;
        }
        encoding = encoding.offset(1);
    }
    return ::core::ptr::null::<mbfl_encoding>();
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_no_encoding2name(
    mut no_encoding: mbfl_no_encoding,
) -> *const ::core::ffi::c_char {
    let mut encoding: *const mbfl_encoding = mbfl_no2encoding(no_encoding);
    return if php_zend_type_core::ptr_is_present(encoding.is_null()) {
        (*encoding).name
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_get_supported_encodings() -> *mut *const mbfl_encoding {
    return &raw mut mbfl_encoding_ptr_list as *mut *const mbfl_encoding;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_encoding_preferred_mime_name(
    mut encoding: *const mbfl_encoding,
) -> *const ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present((*encoding).mime_name.is_null())
        && *(*encoding)
            .mime_name
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\0' as i32
    {
        return (*encoding).mime_name;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
