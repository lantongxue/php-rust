extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn mbfl_convert_filter_new(
        from: *const mbfl_encoding,
        to: *const mbfl_encoding,
        output_function: output_function_t,
        flush_function: flush_function_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut mbfl_convert_filter;
    fn mbfl_convert_filter_delete(filter: *mut mbfl_convert_filter);
    fn mbfl_convert_filter_copy(src: *mut mbfl_convert_filter, dist: *mut mbfl_convert_filter);
    fn mbfl_string_init(string: *mut mbfl_string);
    fn mbfl_memory_device_init(device: *mut mbfl_memory_device, initsz: size_t, allocsz: size_t);
    fn mbfl_memory_device_clear(device: *mut mbfl_memory_device);
    fn mbfl_memory_device_result(
        device: *mut mbfl_memory_device,
        result: *mut mbfl_string,
    ) -> *mut mbfl_string;
    fn mbfl_memory_device_output(
        c: ::core::ffi::c_int,
        data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn mbfl_filter_output_null(
        c: ::core::ffi::c_int,
        data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    static mbfl_encoding_wchar: mbfl_encoding;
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
pub struct C2RustUnnamed_0 {
    pub encoder: mbfl_convert_filter,
    pub decoder: mbfl_convert_filter,
    pub p: *const ::core::ffi::c_uchar,
    pub pos: size_t,
}
pub const MBFL_OUTPUTFILTER_ILLEGAL_MODE_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn mbfl_strcut(
    mut string: *mut mbfl_string,
    mut result: *mut mbfl_string,
    mut from: size_t,
    mut length: size_t,
) -> *mut mbfl_string {
    let mut current_block: u64;
    let mut encoding: *const mbfl_encoding = (*string).encoding;
    let mut device: mbfl_memory_device = _mbfl_memory_device {
        buffer: ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
        length: 0,
        pos: 0,
        allocsz: 0,
    };
    if from >= (*string).len {
        from = (*string).len;
    }
    mbfl_string_init(result);
    (*result).encoding = (*string).encoding;
    if (*encoding).flag
        & (MBFL_ENCTYPE_SBCS | MBFL_ENCTYPE_WCS2 | MBFL_ENCTYPE_WCS4) as ::core::ffi::c_uint
        != 0
        || php_zend_type_core::ptr_is_present((*encoding).mblen_table.is_null())
    {
        let mut start: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
        let mut end: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
        let mut w: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
        let mut sz: size_t = 0;
        if php_zend_type_core::flags_any_set((*encoding).flag, MBFL_ENCTYPE_WCS2 as ::core::ffi::c_uint) {
            from &= -(2 as ::core::ffi::c_int) as size_t;
            if length >= (*string).len.wrapping_sub(from) {
                length = (*string).len.wrapping_sub(from);
            }
            start = (*string).val.offset(from as isize);
            end = start.offset((length & -(2 as ::core::ffi::c_int) as size_t) as isize);
        } else if php_zend_type_core::flags_any_set((*encoding).flag, MBFL_ENCTYPE_WCS4 as ::core::ffi::c_uint) {
            from &= -(4 as ::core::ffi::c_int) as size_t;
            if length >= (*string).len.wrapping_sub(from) {
                length = (*string).len.wrapping_sub(from);
            }
            start = (*string).val.offset(from as isize);
            end = start.offset((length & -(4 as ::core::ffi::c_int) as size_t) as isize);
        } else if php_zend_type_core::flags_any_set((*encoding).flag, MBFL_ENCTYPE_SBCS as ::core::ffi::c_uint) {
            if length >= (*string).len.wrapping_sub(from) {
                length = (*string).len.wrapping_sub(from);
            }
            start = (*string).val.offset(from as isize);
            end = start.offset(length as isize);
        } else if php_zend_type_core::ptr_is_present((*encoding).mblen_table.is_null()) {
            let mut mbtab: *const ::core::ffi::c_uchar = (*encoding).mblen_table;
            let mut p: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
            let mut q: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
            let mut m: ::core::ffi::c_int = 0;
            m = 0 as ::core::ffi::c_int;
            p = (*string).val;
            q = p.offset(from as isize);
            while p < q {
                m = *mbtab.offset(*p as isize) as ::core::ffi::c_int;
                p = p.offset(m as isize);
            }
            if p > q {
                p = p.offset(-(m as isize));
            }
            start = p;
            if length
                >= (*string)
                    .len
                    .wrapping_sub(start.offset_from((*string).val) as ::core::ffi::c_long as size_t)
            {
                end = (*string).val.offset((*string).len as isize);
            } else {
                q = p.offset(length as isize);
                while p < q {
                    m = *mbtab.offset(*p as isize) as ::core::ffi::c_int;
                    p = p.offset(m as isize);
                }
                if p > q {
                    p = p.offset(-(m as isize));
                }
                end = p;
            }
        } else {
            return ::core::ptr::null_mut::<mbfl_string>();
        }
        sz = end.offset_from(start) as ::core::ffi::c_long as size_t;
        w = _ecalloc(
            sz.wrapping_add(8 as size_t),
            ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
        ) as *mut ::core::ffi::c_uchar;
        memcpy(
            w as *mut ::core::ffi::c_void,
            start as *const ::core::ffi::c_void,
            sz,
        );
        *w.offset(sz as isize) = '\0' as i32 as ::core::ffi::c_uchar;
        *w.offset(sz.wrapping_add(1 as size_t) as isize) = '\0' as i32 as ::core::ffi::c_uchar;
        *w.offset(sz.wrapping_add(2 as size_t) as isize) = '\0' as i32 as ::core::ffi::c_uchar;
        *w.offset(sz.wrapping_add(3 as size_t) as isize) = '\0' as i32 as ::core::ffi::c_uchar;
        (*result).val = w;
        (*result).len = sz;
        return result;
    } else {
        let mut encoder: *mut mbfl_convert_filter = ::core::ptr::null_mut::<mbfl_convert_filter>();
        let mut decoder: *mut mbfl_convert_filter = ::core::ptr::null_mut::<mbfl_convert_filter>();
        let mut p_0: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
        let mut q_0: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
        let mut r: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
        let mut bk: C2RustUnnamed_0 = C2RustUnnamed_0 {
            encoder: _mbfl_convert_filter {
                filter_dtor: None,
                filter_copy: None,
                filter_function: None,
                filter_flush: None,
                output_function: None,
                flush_function: None,
                data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                status: 0,
                cache: 0,
                from: ::core::ptr::null::<mbfl_encoding>(),
                to: ::core::ptr::null::<mbfl_encoding>(),
                illegal_mode: 0,
                illegal_substchar: 0,
                num_illegalchar: 0,
                opaque: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
            decoder: _mbfl_convert_filter {
                filter_dtor: None,
                filter_copy: None,
                filter_function: None,
                filter_flush: None,
                output_function: None,
                flush_function: None,
                data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                status: 0,
                cache: 0,
                from: ::core::ptr::null::<mbfl_encoding>(),
                to: ::core::ptr::null::<mbfl_encoding>(),
                illegal_mode: 0,
                illegal_substchar: 0,
                num_illegalchar: 0,
                opaque: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
            p: ::core::ptr::null::<::core::ffi::c_uchar>(),
            pos: 0,
        };
        let mut _bk: C2RustUnnamed_0 = C2RustUnnamed_0 {
            encoder: _mbfl_convert_filter {
                filter_dtor: None,
                filter_copy: None,
                filter_function: None,
                filter_flush: None,
                output_function: None,
                flush_function: None,
                data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                status: 0,
                cache: 0,
                from: ::core::ptr::null::<mbfl_encoding>(),
                to: ::core::ptr::null::<mbfl_encoding>(),
                illegal_mode: 0,
                illegal_substchar: 0,
                num_illegalchar: 0,
                opaque: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
            decoder: _mbfl_convert_filter {
                filter_dtor: None,
                filter_copy: None,
                filter_function: None,
                filter_flush: None,
                output_function: None,
                flush_function: None,
                data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                status: 0,
                cache: 0,
                from: ::core::ptr::null::<mbfl_encoding>(),
                to: ::core::ptr::null::<mbfl_encoding>(),
                illegal_mode: 0,
                illegal_substchar: 0,
                num_illegalchar: 0,
                opaque: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
            p: ::core::ptr::null::<::core::ffi::c_uchar>(),
            pos: 0,
        };
        decoder = mbfl_convert_filter_new(
            &raw const mbfl_encoding_wchar,
            (*string).encoding,
            Some(
                mbfl_memory_device_output
                    as unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            None,
            &raw mut device as *mut ::core::ffi::c_void,
        );
        if php_zend_type_core::ptr_is_absent(decoder.is_null()) {
            return ::core::ptr::null_mut::<mbfl_string>();
        }
        encoder = mbfl_convert_filter_new(
            (*string).encoding,
            &raw const mbfl_encoding_wchar,
            Some(
                mbfl_filter_output_null
                    as unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            None,
            NULL,
        );
        if php_zend_type_core::ptr_is_absent(encoder.is_null()) {
            mbfl_convert_filter_delete(decoder);
            return ::core::ptr::null_mut::<mbfl_string>();
        }
        let mut init_size: size_t = (if (*string).len < length {
            (*string).len
        } else {
            length
        })
        .wrapping_add(8 as size_t);
        mbfl_memory_device_init(&raw mut device, init_size, 0 as size_t);
        p_0 = (*string).val;
        q_0 = (*string).val.offset(from as isize);
        loop {
            if !(p_0 < q_0) {
                current_block = 9925100494328262799;
                break;
            }
            if Some(
                (*encoder)
                    .filter_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(*p_0 as ::core::ffi::c_int, encoder)
                < 0 as ::core::ffi::c_int
            {
                current_block = 4668086371602749480;
                break;
            }
            p_0 = p_0.offset(1);
        }
        match current_block {
            9925100494328262799 => {
                (*encoder).output_function = ::core::mem::transmute::<
                    Option<
                        unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut mbfl_convert_filter,
                        ) -> ::core::ffi::c_int,
                    >,
                    output_function_t,
                >((*decoder).filter_function);
                (*encoder).flush_function = ::core::mem::transmute::<
                    filter_flush_t,
                    flush_function_t,
                >((*decoder).filter_flush);
                (*encoder).data = decoder as *mut ::core::ffi::c_void;
                q_0 = (*string).val.offset((*string).len as isize);
                mbfl_convert_filter_copy(decoder, &raw mut _bk.decoder);
                mbfl_convert_filter_copy(encoder, &raw mut _bk.encoder);
                _bk.p = p_0;
                _bk.pos = device.pos;
                if length > q_0.offset_from(p_0) as ::core::ffi::c_long as size_t {
                    length = q_0.offset_from(p_0) as ::core::ffi::c_long as size_t;
                }
                if length >= 20 as size_t {
                    r = p_0
                        .offset(length as isize)
                        .offset(-(20 as ::core::ffi::c_int as isize));
                    loop {
                        if !(p_0 < r) {
                            current_block = 9437375157805982253;
                            break;
                        }
                        if Some(
                            (*encoder)
                                .filter_function
                                .expect("non-null function pointer"),
                        )
                        .expect("non-null function pointer")(
                            *p_0 as ::core::ffi::c_int, encoder
                        ) < 0 as ::core::ffi::c_int
                        {
                            current_block = 10259526341714736988;
                            break;
                        }
                        p_0 = p_0.offset(1);
                    }
                    match current_block {
                        10259526341714736988 => {
                            if _bk.decoder.filter_dtor.is_some() {
                                _bk.decoder.filter_dtor.expect("non-null function pointer")(
                                    &raw mut _bk.decoder,
                                );
                            }
                            if _bk.encoder.filter_dtor.is_some() {
                                _bk.encoder.filter_dtor.expect("non-null function pointer")(
                                    &raw mut _bk.encoder,
                                );
                            }
                            current_block = 4668086371602749480;
                        }
                        _ => {
                            if device.pos > length {
                                p_0 = _bk.p;
                                device.pos = _bk.pos;
                                if (*decoder).filter_dtor.is_some() {
                                    (*decoder).filter_dtor.expect("non-null function pointer")(
                                        decoder,
                                    );
                                }
                                if (*encoder).filter_dtor.is_some() {
                                    (*encoder).filter_dtor.expect("non-null function pointer")(
                                        encoder,
                                    );
                                }
                                mbfl_convert_filter_copy(&raw mut _bk.decoder, decoder);
                                mbfl_convert_filter_copy(&raw mut _bk.encoder, encoder);
                                bk = _bk;
                            } else {
                                mbfl_convert_filter_copy(decoder, &raw mut bk.decoder);
                                mbfl_convert_filter_copy(encoder, &raw mut bk.encoder);
                                bk.p = p_0;
                                bk.pos = device.pos;
                                Some((*encoder).filter_flush.expect("non-null function pointer"))
                                    .expect("non-null function pointer")(
                                    encoder
                                );
                                if device.pos > length {
                                    if bk.decoder.filter_dtor.is_some() {
                                        bk.decoder.filter_dtor.expect("non-null function pointer")(
                                            &raw mut bk.decoder,
                                        );
                                    }
                                    if bk.encoder.filter_dtor.is_some() {
                                        bk.encoder.filter_dtor.expect("non-null function pointer")(
                                            &raw mut bk.encoder,
                                        );
                                    }
                                    p_0 = _bk.p;
                                    device.pos = _bk.pos;
                                    if (*decoder).filter_dtor.is_some() {
                                        (*decoder).filter_dtor.expect("non-null function pointer")(
                                            decoder,
                                        );
                                    }
                                    if (*encoder).filter_dtor.is_some() {
                                        (*encoder).filter_dtor.expect("non-null function pointer")(
                                            encoder,
                                        );
                                    }
                                    mbfl_convert_filter_copy(&raw mut _bk.decoder, decoder);
                                    mbfl_convert_filter_copy(&raw mut _bk.encoder, encoder);
                                    bk = _bk;
                                } else {
                                    if _bk.decoder.filter_dtor.is_some() {
                                        _bk.decoder.filter_dtor.expect("non-null function pointer")(
                                            &raw mut _bk.decoder,
                                        );
                                    }
                                    if _bk.encoder.filter_dtor.is_some() {
                                        _bk.encoder.filter_dtor.expect("non-null function pointer")(
                                            &raw mut _bk.encoder,
                                        );
                                    }
                                    p_0 = bk.p;
                                    device.pos = bk.pos;
                                    if (*decoder).filter_dtor.is_some() {
                                        (*decoder).filter_dtor.expect("non-null function pointer")(
                                            decoder,
                                        );
                                    }
                                    if (*encoder).filter_dtor.is_some() {
                                        (*encoder).filter_dtor.expect("non-null function pointer")(
                                            encoder,
                                        );
                                    }
                                    mbfl_convert_filter_copy(&raw mut bk.decoder, decoder);
                                    mbfl_convert_filter_copy(&raw mut bk.encoder, encoder);
                                }
                            }
                            current_block = 3575278370434307847;
                        }
                    }
                } else {
                    bk = _bk;
                    current_block = 3575278370434307847;
                }
                match current_block {
                    4668086371602749480 => {}
                    _ => {
                        loop {
                            if !(p_0 < q_0) {
                                current_block = 7545150590528655645;
                                break;
                            }
                            if Some(
                                (*encoder)
                                    .filter_function
                                    .expect("non-null function pointer"),
                            )
                            .expect("non-null function pointer")(
                                *p_0 as ::core::ffi::c_int,
                                encoder,
                            ) < 0 as ::core::ffi::c_int
                            {
                                current_block = 7714427928343585654;
                                break;
                            }
                            if device.pos > length {
                                p_0 = bk.p;
                                device.pos = bk.pos;
                                if (*decoder).filter_dtor.is_some() {
                                    (*decoder).filter_dtor.expect("non-null function pointer")(
                                        decoder,
                                    );
                                }
                                if (*encoder).filter_dtor.is_some() {
                                    (*encoder).filter_dtor.expect("non-null function pointer")(
                                        encoder,
                                    );
                                }
                                mbfl_convert_filter_copy(&raw mut bk.decoder, decoder);
                                mbfl_convert_filter_copy(&raw mut bk.encoder, encoder);
                                current_block = 7545150590528655645;
                                break;
                            } else {
                                p_0 = p_0.offset(1);
                                mbfl_convert_filter_copy(decoder, &raw mut _bk.decoder);
                                mbfl_convert_filter_copy(encoder, &raw mut _bk.encoder);
                                _bk.pos = device.pos;
                                _bk.p = p_0;
                                Some((*encoder).filter_flush.expect("non-null function pointer"))
                                    .expect("non-null function pointer")(
                                    encoder
                                );
                                if device.pos > length {
                                    if _bk.decoder.filter_dtor.is_some() {
                                        _bk.decoder.filter_dtor.expect("non-null function pointer")(
                                            &raw mut _bk.decoder,
                                        );
                                    }
                                    if _bk.encoder.filter_dtor.is_some() {
                                        _bk.encoder.filter_dtor.expect("non-null function pointer")(
                                            &raw mut _bk.encoder,
                                        );
                                    }
                                    p_0 = bk.p;
                                    device.pos = bk.pos;
                                    if (*decoder).filter_dtor.is_some() {
                                        (*decoder).filter_dtor.expect("non-null function pointer")(
                                            decoder,
                                        );
                                    }
                                    if (*encoder).filter_dtor.is_some() {
                                        (*encoder).filter_dtor.expect("non-null function pointer")(
                                            encoder,
                                        );
                                    }
                                    mbfl_convert_filter_copy(&raw mut bk.decoder, decoder);
                                    mbfl_convert_filter_copy(&raw mut bk.encoder, encoder);
                                    current_block = 7545150590528655645;
                                    break;
                                } else {
                                    if bk.decoder.filter_dtor.is_some() {
                                        bk.decoder.filter_dtor.expect("non-null function pointer")(
                                            &raw mut bk.decoder,
                                        );
                                    }
                                    if bk.encoder.filter_dtor.is_some() {
                                        bk.encoder.filter_dtor.expect("non-null function pointer")(
                                            &raw mut bk.encoder,
                                        );
                                    }
                                    p_0 = _bk.p;
                                    device.pos = _bk.pos;
                                    if (*decoder).filter_dtor.is_some() {
                                        (*decoder).filter_dtor.expect("non-null function pointer")(
                                            decoder,
                                        );
                                    }
                                    if (*encoder).filter_dtor.is_some() {
                                        (*encoder).filter_dtor.expect("non-null function pointer")(
                                            encoder,
                                        );
                                    }
                                    mbfl_convert_filter_copy(&raw mut _bk.decoder, decoder);
                                    mbfl_convert_filter_copy(&raw mut _bk.encoder, encoder);
                                    bk = _bk;
                                }
                            }
                        }
                        match current_block {
                            7714427928343585654 => {
                                if bk.decoder.filter_dtor.is_some() {
                                    bk.decoder.filter_dtor.expect("non-null function pointer")(
                                        &raw mut bk.decoder,
                                    );
                                }
                                if bk.encoder.filter_dtor.is_some() {
                                    bk.encoder.filter_dtor.expect("non-null function pointer")(
                                        &raw mut bk.encoder,
                                    );
                                }
                            }
                            _ => {
                                (*decoder).illegal_mode = MBFL_OUTPUTFILTER_ILLEGAL_MODE_NONE;
                                Some((*encoder).filter_flush.expect("non-null function pointer"))
                                    .expect("non-null function pointer")(
                                    encoder
                                );
                                if bk.decoder.filter_dtor.is_some() {
                                    bk.decoder.filter_dtor.expect("non-null function pointer")(
                                        &raw mut bk.decoder,
                                    );
                                }
                                if bk.encoder.filter_dtor.is_some() {
                                    bk.encoder.filter_dtor.expect("non-null function pointer")(
                                        &raw mut bk.encoder,
                                    );
                                }
                                result = mbfl_memory_device_result(&raw mut device, result);
                                mbfl_convert_filter_delete(encoder);
                                mbfl_convert_filter_delete(decoder);
                                return result;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        mbfl_convert_filter_delete(encoder);
        mbfl_convert_filter_delete(decoder);
        mbfl_memory_device_clear(&raw mut device);
        return ::core::ptr::null_mut::<mbfl_string>();
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MBFL_ENCTYPE_SBCS: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const MBFL_ENCTYPE_WCS2: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MBFL_ENCTYPE_WCS4: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
