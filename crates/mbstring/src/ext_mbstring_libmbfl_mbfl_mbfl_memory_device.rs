extern "C" {

    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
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
pub type mb_from_wchar_fn =
    Option<unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> ()>;
pub type mb_check_fn = Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, size_t) -> bool>;
pub type mb_cut_fn = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_uchar,
        size_t,
        size_t,
        *mut ::core::ffi::c_uchar,
    ) -> *mut zend_string,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_string {
    pub encoding: *const mbfl_encoding,
    pub val: *mut ::core::ffi::c_uchar,
    pub len: size_t,
}
pub type mbfl_string = _mbfl_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_memory_device {
    pub buffer: *mut ::core::ffi::c_uchar,
    pub length: size_t,
    pub pos: size_t,
    pub allocsz: size_t,
}
pub type mbfl_memory_device = _mbfl_memory_device;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_wchar_device {
    pub buffer: *mut ::core::ffi::c_uint,
    pub length: size_t,
    pub pos: size_t,
    pub allocsz: size_t,
}
pub type mbfl_wchar_device = _mbfl_wchar_device;
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const MBFL_MEMORY_DEVICE_ALLOC_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_init(
    mut device: *mut mbfl_memory_device,
    mut initsz: size_t,
    mut allocsz: size_t,
) {
    (*device).buffer = (if php_zend_type_core::value_is_positive(initsz) {
        if 0 != 0 {
            if initsz <= 8 as size_t {
                _emalloc_8()
            } else if initsz <= 16 as size_t {
                _emalloc_16()
            } else if initsz <= 24 as size_t {
                _emalloc_24()
            } else if initsz <= 32 as size_t {
                _emalloc_32()
            } else if initsz <= 40 as size_t {
                _emalloc_40()
            } else if initsz <= 48 as size_t {
                _emalloc_48()
            } else if initsz <= 56 as size_t {
                _emalloc_56()
            } else if initsz <= 64 as size_t {
                _emalloc_64()
            } else if initsz <= 80 as size_t {
                _emalloc_80()
            } else if initsz <= 96 as size_t {
                _emalloc_96()
            } else if initsz <= 112 as size_t {
                _emalloc_112()
            } else if initsz <= 128 as size_t {
                _emalloc_128()
            } else if initsz <= 160 as size_t {
                _emalloc_160()
            } else if initsz <= 192 as size_t {
                _emalloc_192()
            } else if initsz <= 224 as size_t {
                _emalloc_224()
            } else if initsz <= 256 as size_t {
                _emalloc_256()
            } else if initsz <= 320 as size_t {
                _emalloc_320()
            } else if initsz <= 384 as size_t {
                _emalloc_384()
            } else if initsz <= 448 as size_t {
                _emalloc_448()
            } else if initsz <= 512 as size_t {
                _emalloc_512()
            } else if initsz <= 640 as size_t {
                _emalloc_640()
            } else if initsz <= 768 as size_t {
                _emalloc_768()
            } else if initsz <= 896 as size_t {
                _emalloc_896()
            } else if initsz <= 1024 as size_t {
                _emalloc_1024()
            } else if initsz <= 1280 as size_t {
                _emalloc_1280()
            } else if initsz <= 1536 as size_t {
                _emalloc_1536()
            } else if initsz <= 1792 as size_t {
                _emalloc_1792()
            } else if initsz <= 2048 as size_t {
                _emalloc_2048()
            } else if initsz <= 2560 as size_t {
                _emalloc_2560()
            } else if initsz <= 3072 as size_t {
                _emalloc_3072()
            } else if initsz <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(initsz)
            } else {
                _emalloc_huge(initsz)
            }
        } else {
            _emalloc(initsz)
        }
    } else {
        NULL
    }) as *mut ::core::ffi::c_uchar;
    (*device).length = initsz;
    (*device).pos = 0 as size_t;
    (*device).allocsz = if allocsz > 64 as size_t {
        allocsz
    } else {
        64 as size_t
    };
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_realloc(
    mut device: *mut mbfl_memory_device,
    mut initsz: size_t,
    mut allocsz: size_t,
) {
    if initsz > (*device).length {
        (*device).buffer = _erealloc((*device).buffer as *mut ::core::ffi::c_void, initsz)
            as *mut ::core::ffi::c_uchar;
        (*device).length = initsz;
    }
    (*device).allocsz = if allocsz > 64 as size_t {
        allocsz
    } else {
        64 as size_t
    };
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_clear(mut device: *mut mbfl_memory_device) {
    if php_zend_type_core::ptr_is_present((*device).buffer.is_null()) {
        _efree((*device).buffer as *mut ::core::ffi::c_void);
    }
    (*device).buffer = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    (*device).pos = 0 as size_t;
    (*device).length = (*device).pos;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_reset(mut device: *mut mbfl_memory_device) {
    (*device).pos = 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_unput(mut device: *mut mbfl_memory_device) {
    if php_zend_type_core::value_is_positive((*device).pos) {
        (*device).pos = (*device).pos.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_result(
    mut device: *mut mbfl_memory_device,
    mut result: *mut mbfl_string,
) -> *mut mbfl_string {
    (*result).len = (*device).pos;
    mbfl_memory_device_output('\0' as i32, device as *mut ::core::ffi::c_void);
    (*result).val = (*device).buffer;
    (*device).buffer = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    (*device).pos = 0 as size_t;
    (*device).length = (*device).pos;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_output(
    mut c: ::core::ffi::c_int,
    mut data: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut device: *mut mbfl_memory_device = data as *mut mbfl_memory_device;
    if (*device).pos >= (*device).length {
        if (*device).length > (SIZE_MAX as size_t).wrapping_sub((*device).allocsz) {
            return -(1 as ::core::ffi::c_int);
        }
        let mut newlen: size_t = (*device).length.wrapping_add((*device).allocsz);
        let mut newbuffer: *mut ::core::ffi::c_uchar = (if 1 as ::core::ffi::c_int != 0 {
            _safe_ferealloc(
                (*device).buffer as *mut ::core::ffi::c_void,
                1 as size_t,
                newlen,
                0 as size_t,
            )
        } else {
            _safe_erealloc(
                (*device).buffer as *mut ::core::ffi::c_void,
                1 as size_t,
                newlen,
                0 as size_t,
            )
        }) as *mut ::core::ffi::c_uchar;
        if php_zend_type_core::ptr_is_absent(newbuffer.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        (*device).buffer = newbuffer;
        (*device).length = newlen;
    }
    let fresh0 = (*device).pos;
    (*device).pos = (*device).pos.wrapping_add(1);
    *(*device).buffer.offset(fresh0 as isize) = c as ::core::ffi::c_uchar;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_strcat(
    mut device: *mut mbfl_memory_device,
    mut psrc: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return mbfl_memory_device_strncat(device, psrc, strlen(psrc));
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_strncat(
    mut device: *mut mbfl_memory_device,
    mut psrc: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    if len > (*device).length.wrapping_sub((*device).pos) {
        if len > (SIZE_MAX as size_t).wrapping_sub(MBFL_MEMORY_DEVICE_ALLOC_SIZE as size_t)
            || (*device).length
                > (SIZE_MAX as size_t)
                    .wrapping_sub(len.wrapping_add(MBFL_MEMORY_DEVICE_ALLOC_SIZE as size_t))
        {
            return -(1 as ::core::ffi::c_int);
        }
        let mut newlen: size_t = (*device)
            .length
            .wrapping_add(len)
            .wrapping_add(MBFL_MEMORY_DEVICE_ALLOC_SIZE as size_t);
        let mut newbuffer: *mut ::core::ffi::c_uchar = (if 1 as ::core::ffi::c_int != 0 {
            _safe_ferealloc(
                (*device).buffer as *mut ::core::ffi::c_void,
                1 as size_t,
                newlen,
                0 as size_t,
            )
        } else {
            _safe_erealloc(
                (*device).buffer as *mut ::core::ffi::c_void,
                1 as size_t,
                newlen,
                0 as size_t,
            )
        }) as *mut ::core::ffi::c_uchar;
        if php_zend_type_core::ptr_is_absent(newbuffer.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        (*device).buffer = newbuffer;
        (*device).length = newlen;
    }
    let mut w: *mut ::core::ffi::c_uchar =
        (*device).buffer.offset((*device).pos as isize) as *mut ::core::ffi::c_uchar;
    memcpy(
        w as *mut ::core::ffi::c_void,
        psrc as *const ::core::ffi::c_void,
        len,
    );
    (*device).pos = (*device).pos.wrapping_add(len);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_memory_device_devcat(
    mut dest: *mut mbfl_memory_device,
    mut src: *mut mbfl_memory_device,
) -> ::core::ffi::c_int {
    return mbfl_memory_device_strncat(
        dest,
        (*src).buffer as *const ::core::ffi::c_char,
        (*src).pos,
    );
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_wchar_device_init(mut device: *mut mbfl_wchar_device) {
    (*device).buffer = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    (*device).length = 0 as size_t;
    (*device).pos = 0 as size_t;
    (*device).allocsz = MBFL_MEMORY_DEVICE_ALLOC_SIZE as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_wchar_device_clear(mut device: *mut mbfl_wchar_device) {
    if php_zend_type_core::ptr_is_present((*device).buffer.is_null()) {
        _efree((*device).buffer as *mut ::core::ffi::c_void);
    }
    (*device).buffer = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    (*device).pos = 0 as size_t;
    (*device).length = (*device).pos;
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_wchar_device_output(
    mut c: ::core::ffi::c_int,
    mut data: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut device: *mut mbfl_wchar_device = data as *mut mbfl_wchar_device;
    if (*device).pos >= (*device).length {
        let mut newlen: size_t = 0;
        if (*device).length > (SIZE_MAX as size_t).wrapping_sub((*device).allocsz) {
            return -(1 as ::core::ffi::c_int);
        }
        newlen = (*device).length.wrapping_add((*device).allocsz);
        if newlen
            > (SIZE_MAX as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        {
            return -(1 as ::core::ffi::c_int);
        }
        let mut newbuffer: *mut ::core::ffi::c_uint = (if 1 as ::core::ffi::c_int != 0 {
            _safe_ferealloc(
                (*device).buffer as *mut ::core::ffi::c_void,
                newlen,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                0 as size_t,
            )
        } else {
            _safe_erealloc(
                (*device).buffer as *mut ::core::ffi::c_void,
                newlen,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                0 as size_t,
            )
        }) as *mut ::core::ffi::c_uint;
        if php_zend_type_core::ptr_is_absent(newbuffer.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        (*device).buffer = newbuffer;
        (*device).length = newlen;
    }
    let fresh1 = (*device).pos;
    (*device).pos = (*device).pos.wrapping_add(1);
    *(*device).buffer.offset(fresh1 as isize) = c as ::core::ffi::c_uint;
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _mbfl_convert_filter {
    _private: [u8; 0],
}
