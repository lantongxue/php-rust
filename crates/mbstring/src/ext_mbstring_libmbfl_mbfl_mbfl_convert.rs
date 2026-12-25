extern "C" {
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mbfl_encoding_utf8: mbfl_encoding;
    fn mbfl_no2encoding(no_encoding: mbfl_no_encoding) -> *const mbfl_encoding;
    fn mbfl_filter_output_null(
        c: ::core::ffi::c_int,
        data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    static vtbl_pass: mbfl_convert_vtbl;
    static mbfl_encoding_8bit: mbfl_encoding;
    static mbfl_encoding_wchar: mbfl_encoding;
    static mbfl_encoding_base64: mbfl_encoding;
    static vtbl_b64_8bit: mbfl_convert_vtbl;
    static vtbl_8bit_b64: mbfl_convert_vtbl;
    static mbfl_encoding_qprint: mbfl_encoding;
    static vtbl_8bit_qprint: mbfl_convert_vtbl;
    static vtbl_qprint_8bit: mbfl_convert_vtbl;
    static mbfl_encoding_uuencode: mbfl_encoding;
    static vtbl_uuencode_8bit: mbfl_convert_vtbl;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_memory_device {
    pub buffer: *mut ::core::ffi::c_uchar,
    pub length: size_t,
    pub pos: size_t,
    pub allocsz: size_t,
}
pub type mbfl_memory_device = _mbfl_memory_device;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline]
unsafe extern "C" fn mb_convert_buf_init(
    mut buf: *mut mb_convert_buf,
    mut initsize: size_t,
    mut repl_char: uint32_t,
    mut err_mode: ::core::ffi::c_uint,
) {
    (*buf).errors = 0 as uint32_t;
    (*buf).state = (*buf).errors;
    (*buf).str_0 = (if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(initsize)
                    .wrapping_add(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(initsize)
                    .wrapping_add(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(initsize)
                .wrapping_add(1 as size_t),
        )
    }) as *mut zend_string;
    (*buf).out =
        &raw mut (*(*buf).str_0).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    (*buf).limit = (*buf).out.offset(initsize as isize);
    (*buf).replacement_char = repl_char;
    (*buf).error_mode = err_mode;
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
unsafe extern "C" fn mb_convert_buf_result_raw(mut buf: *mut mb_convert_buf) -> *mut zend_string {
    let mut ret: *mut zend_string = (*buf).str_0;
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = GC_STRING as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = (*buf)
        .out
        .offset_from(&raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
        as ::core::ffi::c_long as size_t;
    *(*buf).out = '\0' as i32 as ::core::ffi::c_uchar;
    return ret;
}
#[inline]
unsafe extern "C" fn mb_convert_buf_result(
    mut buf: *mut mb_convert_buf,
    mut enc: *const mbfl_encoding,
) -> *mut zend_string {
    let mut ret: *mut zend_string = mb_convert_buf_result_raw(buf);
    if enc == &raw const mbfl_encoding_utf8
        && (*buf).error_mode != MBFL_OUTPUTFILTER_ILLEGAL_MODE_BADUTF8 as ::core::ffi::c_uint
    {
        (*ret).gc.u.type_info |=
            (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
    }
    return ret;
}
static mut mbfl_hexchar_table: [::core::ffi::c_char; 16] = [
    0x30 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x36 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x37 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x38 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x45 as ::core::ffi::c_int as ::core::ffi::c_char,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_char,
];
static mut mbfl_special_filter_list: [*const mbfl_convert_vtbl; 7] = unsafe {
    [
        &raw const vtbl_8bit_b64,
        &raw const vtbl_b64_8bit,
        &raw const vtbl_uuencode_8bit,
        &raw const vtbl_8bit_qprint,
        &raw const vtbl_qprint_8bit,
        &raw const vtbl_pass,
        ::core::ptr::null::<mbfl_convert_vtbl>(),
    ]
};
unsafe extern "C" fn mbfl_convert_filter_init(
    mut filter: *mut mbfl_convert_filter,
    mut from: *const mbfl_encoding,
    mut to: *const mbfl_encoding,
    mut vtbl: *const mbfl_convert_vtbl,
    mut output_function: output_function_t,
    mut flush_function: flush_function_t,
    mut data: *mut ::core::ffi::c_void,
) {
    (*filter).from = from;
    (*filter).to = to;
    if output_function.is_some() {
        (*filter).output_function = output_function;
    } else {
        (*filter).output_function = Some(
            mbfl_filter_output_null
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ) as output_function_t;
    }
    (*filter).flush_function = flush_function;
    (*filter).data = data;
    (*filter).illegal_mode = MBFL_OUTPUTFILTER_ILLEGAL_MODE_CHAR;
    (*filter).illegal_substchar = '?' as i32 as uint32_t;
    (*filter).num_illegalchar = 0 as size_t;
    (*filter).filter_dtor =
        (*vtbl).filter_dtor as Option<unsafe extern "C" fn(*mut mbfl_convert_filter) -> ()>;
    (*filter).filter_function = (*vtbl).filter_function
        as Option<
            unsafe extern "C" fn(
                ::core::ffi::c_int,
                *mut mbfl_convert_filter,
            ) -> ::core::ffi::c_int,
        >;
    (*filter).filter_flush = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut _mbfl_convert_filter) -> ::core::ffi::c_int>,
        filter_flush_t,
    >((*vtbl).filter_flush);
    (*filter).filter_copy = (*vtbl).filter_copy
        as Option<unsafe extern "C" fn(*mut mbfl_convert_filter, *mut mbfl_convert_filter) -> ()>;
    Some((*vtbl).filter_ctor.expect("non-null function pointer"))
        .expect("non-null function pointer")(filter as *mut _mbfl_convert_filter);
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_new(
    mut from: *const mbfl_encoding,
    mut to: *const mbfl_encoding,
    mut output_function: output_function_t,
    mut flush_function: flush_function_t,
    mut data: *mut ::core::ffi::c_void,
) -> *mut mbfl_convert_filter {
    let mut vtbl: *const mbfl_convert_vtbl = mbfl_convert_filter_get_vtbl(from, to);
    if php_zend_type_core::ptr_is_absent(vtbl.is_null()) {
        return ::core::ptr::null_mut::<mbfl_convert_filter>();
    }
    let mut filter: *mut mbfl_convert_filter = (if 0 != 0 {
        if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<mbfl_convert_filter>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<mbfl_convert_filter>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<mbfl_convert_filter>() as size_t)
    }) as *mut mbfl_convert_filter;
    mbfl_convert_filter_init(
        filter,
        from,
        to,
        vtbl,
        output_function,
        flush_function,
        data,
    );
    return filter;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_new2(
    mut vtbl: *const mbfl_convert_vtbl,
    mut output_function: output_function_t,
    mut flush_function: flush_function_t,
    mut data: *mut ::core::ffi::c_void,
) -> *mut mbfl_convert_filter {
    let mut from_encoding: *const mbfl_encoding = mbfl_no2encoding((*vtbl).from);
    let mut to_encoding: *const mbfl_encoding = mbfl_no2encoding((*vtbl).to);
    let mut filter: *mut mbfl_convert_filter = (if 0 != 0 {
        if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<mbfl_convert_filter>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<mbfl_convert_filter>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<mbfl_convert_filter>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<mbfl_convert_filter>() as size_t)
    }) as *mut mbfl_convert_filter;
    mbfl_convert_filter_init(
        filter,
        from_encoding,
        to_encoding,
        vtbl,
        output_function,
        flush_function,
        data,
    );
    return filter;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_delete(mut filter: *mut mbfl_convert_filter) {
    if (*filter).filter_dtor.is_some() {
        Some((*filter).filter_dtor.expect("non-null function pointer"))
            .expect("non-null function pointer")(filter);
    }
    _efree(filter as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_feed(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    return Some(
        (*filter)
            .filter_function
            .expect("non-null function pointer"),
    )
    .expect("non-null function pointer")(c, filter);
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_feed_string(
    mut filter: *mut mbfl_convert_filter,
    mut p: *mut ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut ::core::ffi::c_uchar {
    loop {
        let fresh2 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh2)) {
            break;
        }
        let fresh3 = p;
        p = p.offset(1);
        if Some(
            (*filter)
                .filter_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(*fresh3 as ::core::ffi::c_int, filter)
            < 0 as ::core::ffi::c_int
        {
            break;
        }
    }
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    Some((*filter).filter_flush.expect("non-null function pointer"))
        .expect("non-null function pointer")(filter);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_reset(
    mut filter: *mut mbfl_convert_filter,
    mut from: *const mbfl_encoding,
    mut to: *const mbfl_encoding,
) {
    if (*filter).filter_dtor.is_some() {
        Some((*filter).filter_dtor.expect("non-null function pointer"))
            .expect("non-null function pointer")(filter);
    }
    let mut vtbl: *const mbfl_convert_vtbl = mbfl_convert_filter_get_vtbl(from, to);
    if php_zend_type_core::ptr_is_absent(vtbl.is_null()) {
        vtbl = &raw const vtbl_pass;
    }
    mbfl_convert_filter_init(
        filter,
        from,
        to,
        vtbl,
        (*filter).output_function,
        (*filter).flush_function,
        (*filter).data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_copy(
    mut src: *mut mbfl_convert_filter,
    mut dest: *mut mbfl_convert_filter,
) {
    if (*src).filter_copy.is_some() {
        (*src).filter_copy.expect("non-null function pointer")(src, dest);
        return;
    }
    *dest = *src;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_devcat(
    mut filter: *mut mbfl_convert_filter,
    mut src: *mut mbfl_memory_device,
) {
    mbfl_convert_filter_feed_string(filter, (*src).buffer, (*src).pos);
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_strcat(
    mut filter: *mut mbfl_convert_filter,
    mut p: *const ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut c: ::core::ffi::c_int = 0;
    loop {
        let fresh4 = p;
        p = p.offset(1);
        c = *fresh4 as ::core::ffi::c_int;
        if !(php_zend_type_core::value_is_nonzero(c)) {
            break;
        }
        if Some(
            (*filter)
                .filter_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(c, filter)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn mbfl_filt_conv_output_hex(
    mut w: ::core::ffi::c_uint,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut nonzero: bool = php_zend_type_core::value_is_nonzero(false_0);
    let mut shift: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while shift >= 0 as ::core::ffi::c_int {
        let mut n: ::core::ffi::c_int =
            (w >> shift & 0xf as ::core::ffi::c_uint) as ::core::ffi::c_int;
        if php_zend_type_core::value_is_nonzero(n) || php_zend_type_core::value_is_nonzero(nonzero as ::core::ffi::c_int) {
            nonzero = php_zend_type_core::value_is_nonzero(true_0);
            ret = Some(
                (*filter)
                    .filter_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                mbfl_hexchar_table[n as usize] as ::core::ffi::c_int,
                filter,
            );
            if ret < 0 as ::core::ffi::c_int {
                return ret;
            }
        }
        shift -= 4 as ::core::ffi::c_int;
    }
    if !nonzero {
        ret = Some(
            (*filter)
                .filter_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")('0' as i32, filter);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_illegal_output(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut w: ::core::ffi::c_uint = c as ::core::ffi::c_uint;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut mode_backup: ::core::ffi::c_int = (*filter).illegal_mode;
    let mut substchar_backup: uint32_t = (*filter).illegal_substchar;
    if (*filter).illegal_mode == MBFL_OUTPUTFILTER_ILLEGAL_MODE_CHAR
        && (*filter).illegal_substchar != '?' as i32 as uint32_t
    {
        (*filter).illegal_substchar = '?' as i32 as uint32_t;
    } else {
        (*filter).illegal_mode = MBFL_OUTPUTFILTER_ILLEGAL_MODE_NONE;
    }
    match mode_backup {
        MBFL_OUTPUTFILTER_ILLEGAL_MODE_CHAR => {
            ret = Some(
                (*filter)
                    .filter_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(
                substchar_backup as ::core::ffi::c_int, filter
            );
        }
        MBFL_OUTPUTFILTER_ILLEGAL_MODE_LONG => {
            if w != MBFL_BAD_INPUT as ::core::ffi::c_uint {
                ret = mbfl_convert_filter_strcat(
                    filter,
                    b"U+\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_uchar,
                );
                if !(ret < 0 as ::core::ffi::c_int) {
                    ret = mbfl_filt_conv_output_hex(w, filter);
                }
            } else {
                ret = Some(
                    (*filter)
                        .filter_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    substchar_backup as ::core::ffi::c_int,
                    filter,
                );
            }
        }
        MBFL_OUTPUTFILTER_ILLEGAL_MODE_ENTITY => {
            if w != MBFL_BAD_INPUT as ::core::ffi::c_uint {
                ret = mbfl_convert_filter_strcat(
                    filter,
                    b"&#x\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_uchar,
                );
                if !(ret < 0 as ::core::ffi::c_int) {
                    ret = mbfl_filt_conv_output_hex(w, filter);
                    if !(ret < 0 as ::core::ffi::c_int) {
                        ret = mbfl_convert_filter_strcat(
                            filter,
                            b";\0" as *const u8 as *const ::core::ffi::c_char
                                as *const ::core::ffi::c_uchar,
                        );
                    }
                }
            } else {
                ret = Some(
                    (*filter)
                        .filter_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    substchar_backup as ::core::ffi::c_int,
                    filter,
                );
            }
        }
        MBFL_OUTPUTFILTER_ILLEGAL_MODE_NONE | _ => {}
    }
    (*filter).illegal_mode = mode_backup;
    (*filter).illegal_substchar = substchar_backup;
    (*filter).num_illegalchar = (*filter).num_illegalchar.wrapping_add(1);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_convert_filter_get_vtbl(
    mut from: *const mbfl_encoding,
    mut to: *const mbfl_encoding,
) -> *const mbfl_convert_vtbl {
    if (*to).no_encoding as ::core::ffi::c_int == mbfl_no_encoding_base64 as ::core::ffi::c_int
        || (*to).no_encoding as ::core::ffi::c_int == mbfl_no_encoding_qprint as ::core::ffi::c_int
    {
        from = &raw const mbfl_encoding_8bit;
    } else if (*from).no_encoding as ::core::ffi::c_int
        == mbfl_no_encoding_base64 as ::core::ffi::c_int
        || (*from).no_encoding as ::core::ffi::c_int
            == mbfl_no_encoding_qprint as ::core::ffi::c_int
        || (*from).no_encoding as ::core::ffi::c_int
            == mbfl_no_encoding_uuencode as ::core::ffi::c_int
    {
        to = &raw const mbfl_encoding_8bit;
    }
    if to == from && (to == &raw const mbfl_encoding_wchar || to == &raw const mbfl_encoding_8bit) {
        return &raw const vtbl_pass;
    }
    if (*to).no_encoding as ::core::ffi::c_int == mbfl_no_encoding_wchar as ::core::ffi::c_int {
        return (*from).input_filter;
    } else if (*from).no_encoding as ::core::ffi::c_int
        == mbfl_no_encoding_wchar as ::core::ffi::c_int
    {
        return (*to).output_filter;
    } else {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut vtbl: *const mbfl_convert_vtbl = ::core::ptr::null::<mbfl_convert_vtbl>();
        loop {
            let fresh1 = i;
            i = i + 1;
            vtbl = mbfl_special_filter_list[fresh1 as usize];
            if php_zend_type_core::ptr_is_absent(vtbl.is_null()) {
                break;
            }
            if (*vtbl).from as ::core::ffi::c_int == (*from).no_encoding as ::core::ffi::c_int
                && (*vtbl).to as ::core::ffi::c_int == (*to).no_encoding as ::core::ffi::c_int
            {
                return vtbl;
            }
        }
        return ::core::ptr::null::<mbfl_convert_vtbl>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_common_ctor(mut filter: *mut mbfl_convert_filter) {
    (*filter).cache = 0 as ::core::ffi::c_int;
    (*filter).status = (*filter).cache;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_filt_conv_common_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if (*filter).flush_function.is_some() {
        Some((*filter).flush_function.expect("non-null function pointer"))
            .expect("non-null function pointer")((*filter).data);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mb_fast_convert(
    mut in_0: *mut ::core::ffi::c_uchar,
    mut in_len: size_t,
    mut from: *const mbfl_encoding,
    mut to: *const mbfl_encoding,
    mut replacement_char: uint32_t,
    mut error_mode: ::core::ffi::c_uint,
    mut num_errors: *mut ::core::ffi::c_uint,
) -> *mut zend_string {
    let mut wchar_buf: [uint32_t; 128] = [0; 128];
    let mut state: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if to == &raw const mbfl_encoding_base64 || to == &raw const mbfl_encoding_qprint {
        from = &raw const mbfl_encoding_8bit;
    } else if from == &raw const mbfl_encoding_base64
        || from == &raw const mbfl_encoding_qprint
        || from == &raw const mbfl_encoding_uuencode
    {
        to = &raw const mbfl_encoding_8bit;
    }
    let mut buf: mb_convert_buf = mb_convert_buf {
        out: ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
        limit: ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
        state: 0,
        errors: 0,
        replacement_char: 0,
        error_mode: 0,
        str_0: ::core::ptr::null_mut::<zend_string>(),
    };
    mb_convert_buf_init(&raw mut buf, in_len, replacement_char, error_mode);
    while php_zend_type_core::value_is_nonzero(in_len) {
        let mut out_len: size_t = (*from).to_wchar.expect("non-null function pointer")(
            &raw mut in_0,
            &raw mut in_len,
            &raw mut wchar_buf as *mut uint32_t,
            128 as size_t,
            &raw mut state,
        );
        (*to).from_wchar.expect("non-null function pointer")(
            &raw mut wchar_buf as *mut uint32_t,
            out_len,
            &raw mut buf,
            php_zend_type_core::value_is_zero(in_len),
        );
    }
    *num_errors = buf.errors as ::core::ffi::c_uint;
    return mb_convert_buf_result(&raw mut buf, to);
}
unsafe extern "C" fn convert_cp_to_hex(mut cp: uint32_t, mut out: *mut uint32_t) -> *mut uint32_t {
    let mut nonzero: bool = php_zend_type_core::value_is_nonzero(false_0);
    let mut shift: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
    while shift >= 0 as ::core::ffi::c_int {
        let mut n: ::core::ffi::c_int = (cp >> shift & 0xf as uint32_t) as ::core::ffi::c_int;
        if php_zend_type_core::value_is_nonzero(n) || php_zend_type_core::value_is_nonzero(nonzero as ::core::ffi::c_int) {
            nonzero = php_zend_type_core::value_is_nonzero(true_0);
            let fresh8 = out;
            out = out.offset(1);
            *fresh8 = mbfl_hexchar_table[n as usize] as uint32_t;
        }
        shift -= 4 as ::core::ffi::c_int;
    }
    if !nonzero {
        let fresh9 = out;
        out = out.offset(1);
        *fresh9 = '0' as i32 as uint32_t;
    }
    return out;
}
unsafe extern "C" fn mb_illegal_marker(
    mut bad_cp: uint32_t,
    mut out: *mut uint32_t,
    mut err_mode: ::core::ffi::c_uint,
    mut replacement_char: uint32_t,
) -> size_t {
    let mut start: *mut uint32_t = out;
    if bad_cp == MBFL_BAD_INPUT as uint32_t {
        if err_mode != MBFL_OUTPUTFILTER_ILLEGAL_MODE_NONE as ::core::ffi::c_uint {
            let fresh5 = out;
            out = out.offset(1);
            *fresh5 = replacement_char;
        }
    } else {
        match err_mode {
            1 => {
                let fresh6 = out;
                out = out.offset(1);
                *fresh6 = replacement_char;
            }
            2 => {
                *out.offset(0 as ::core::ffi::c_int as isize) = 'U' as i32 as uint32_t;
                *out.offset(1 as ::core::ffi::c_int as isize) = '+' as i32 as uint32_t;
                out = convert_cp_to_hex(
                    bad_cp,
                    out.offset(2 as ::core::ffi::c_int as isize) as *mut uint32_t,
                );
            }
            3 => {
                *out.offset(0 as ::core::ffi::c_int as isize) = '&' as i32 as uint32_t;
                *out.offset(1 as ::core::ffi::c_int as isize) = '#' as i32 as uint32_t;
                *out.offset(2 as ::core::ffi::c_int as isize) = 'x' as i32 as uint32_t;
                out = convert_cp_to_hex(
                    bad_cp,
                    out.offset(3 as ::core::ffi::c_int as isize) as *mut uint32_t,
                );
                let fresh7 = out;
                out = out.offset(1);
                *fresh7 = ';' as i32 as uint32_t;
            }
            _ => {}
        }
    }
    return out.offset_from(start) as ::core::ffi::c_long as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn mb_illegal_output(
    mut bad_cp: uint32_t,
    mut fn_0: mb_from_wchar_fn,
    mut buf: *mut mb_convert_buf,
) {
    (*buf).errors = (*buf).errors.wrapping_add(1);
    let mut temp: [uint32_t; 12] = [0; 12];
    let mut repl_char: uint32_t = (*buf).replacement_char;
    let mut err_mode: ::core::ffi::c_uint = (*buf).error_mode;
    if err_mode == MBFL_OUTPUTFILTER_ILLEGAL_MODE_BADUTF8_0 as ::core::ffi::c_uint {
        if (mb_convert_buf_ensure(buf, &raw mut (*buf).out, &raw mut (*buf).limit, 1 as size_t)
            as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            == 0
        {
            return;
        }
        (*buf).out = mb_convert_buf_add(
            (*buf).out,
            0xff as ::core::ffi::c_int as ::core::ffi::c_char,
        );
        return;
    }
    let mut len: size_t =
        mb_illegal_marker(bad_cp, &raw mut temp as *mut uint32_t, err_mode, repl_char);
    if err_mode == MBFL_OUTPUTFILTER_ILLEGAL_MODE_CHAR as ::core::ffi::c_uint
        && repl_char != '?' as i32 as uint32_t
    {
        (*buf).replacement_char = '?' as i32 as uint32_t;
    } else {
        (*buf).error_mode = MBFL_OUTPUTFILTER_ILLEGAL_MODE_NONE as ::core::ffi::c_uint;
    }
    fn_0.expect("non-null function pointer")(
        &raw mut temp as *mut uint32_t,
        len,
        buf,
        php_zend_type_core::value_is_nonzero(false_0),
    );
    (*buf).replacement_char = repl_char;
    (*buf).error_mode = err_mode;
}
pub const MBFL_OUTPUTFILTER_ILLEGAL_MODE_NONE: ::core::ffi::c_int = 0;
pub const MBFL_OUTPUTFILTER_ILLEGAL_MODE_CHAR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MBFL_OUTPUTFILTER_ILLEGAL_MODE_LONG: ::core::ffi::c_int = 2;
pub const MBFL_OUTPUTFILTER_ILLEGAL_MODE_ENTITY: ::core::ffi::c_int = 3;
pub const MBFL_OUTPUTFILTER_ILLEGAL_MODE_BADUTF8_0: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MBFL_BAD_INPUT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const MBFL_OUTPUTFILTER_ILLEGAL_MODE_BADUTF8: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
