extern "C" {
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn mysqlnd_plugin_register_ex(plugin: *mut st_mysqlnd_plugin_header) -> ::core::ffi::c_uint;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
pub type zend_uchar = ::core::ffi::c_uchar;
pub type func_status = ::core::ffi::c_uint;
pub const FAIL: func_status = 1;
pub const PASS: func_status = 0;
pub type enum_func_status = func_status;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_string {
    pub s: *mut ::core::ffi::c_char,
    pub l: size_t,
}
pub type MYSQLND_STRING = st_mysqlnd_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_charset {
    pub nr: ::core::ffi::c_uint,
    pub name: *const ::core::ffi::c_char,
    pub collation: *const ::core::ffi::c_char,
    pub char_minlen: ::core::ffi::c_uint,
    pub char_maxlen: ::core::ffi::c_uint,
    pub comment: *const ::core::ffi::c_char,
    pub mb_charlen: ::core::ffi::c_short,
    pub mb_valid: ::core::ffi::c_short,
    pub lowest_mb_byte: ::core::ffi::c_uint,
}
pub type MYSQLND_CHARSET = st_mysqlnd_charset;
pub type MYSQLND_STATS = st_mysqlnd_stats;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stats {
    pub count: size_t,
    pub values: [uint64_t; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_plugin_header {
    pub plugin_api_version: ::core::ffi::c_uint,
    pub plugin_name: *const ::core::ffi::c_char,
    pub plugin_version: zend_ulong,
    pub plugin_string_version: *const ::core::ffi::c_char,
    pub plugin_license: *const ::core::ffi::c_char,
    pub plugin_author: *const ::core::ffi::c_char,
    pub plugin_stats: C2RustUnnamed_0,
    pub m: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
    pub plugin_shutdown: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> enum_func_status>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub values: *mut MYSQLND_STATS,
    pub names: *const MYSQLND_STRING,
}
pub const check_null_id: mysqlnd_encoding_valid = 0;
pub const mysqlnd_mbcharlen_null_id: mysqlnd_encoding_charlen = 0;
pub const check_mb_utf8_valid_id: mysqlnd_encoding_valid = 10;
pub const mysqlnd_mbcharlen_utf8_id: mysqlnd_encoding_charlen = 10;
pub const my_ismbchar_gb18030_id: mysqlnd_encoding_valid = 14;
pub const mysqlnd_mbcharlen_gb18030_id: mysqlnd_encoding_charlen = 14;
pub const check_mb_utf8mb3_valid_id: mysqlnd_encoding_valid = 7;
pub const mysqlnd_mbcharlen_utf8mb3_id: mysqlnd_encoding_charlen = 7;
pub const check_mb_utf32_id: mysqlnd_encoding_valid = 12;
pub const mysqlnd_mbcharlen_utf32_id: mysqlnd_encoding_charlen = 12;
pub const check_mb_ucs2_id: mysqlnd_encoding_valid = 8;
pub const mysqlnd_mbcharlen_ucs2_id: mysqlnd_encoding_charlen = 8;
pub const check_mb_eucjpms_id: mysqlnd_encoding_valid = 9;
pub const mysqlnd_mbcharlen_eucjpms_id: mysqlnd_encoding_charlen = 9;
pub const check_mb_cp932_id: mysqlnd_encoding_valid = 13;
pub const mysqlnd_mbcharlen_cp932_id: mysqlnd_encoding_charlen = 13;
pub const check_mb_ujis_id: mysqlnd_encoding_valid = 2;
pub const mysqlnd_mbcharlen_ujis_id: mysqlnd_encoding_charlen = 2;
pub const check_mb_sjis_id: mysqlnd_encoding_valid = 3;
pub const mysqlnd_mbcharlen_sjis_id: mysqlnd_encoding_charlen = 3;
pub const check_mb_gbk_id: mysqlnd_encoding_valid = 6;
pub const mysqlnd_mbcharlen_gbk_id: mysqlnd_encoding_charlen = 6;
pub const check_mb_gb2312_id: mysqlnd_encoding_valid = 5;
pub const mysqlnd_mbcharlen_gb2312_id: mysqlnd_encoding_charlen = 5;
pub const check_mb_euckr_id: mysqlnd_encoding_valid = 4;
pub const mysqlnd_mbcharlen_euckr_id: mysqlnd_encoding_charlen = 4;
pub const check_mb_big5_id: mysqlnd_encoding_valid = 1;
pub const mysqlnd_mbcharlen_big5_id: mysqlnd_encoding_charlen = 1;
pub const check_mb_utf16_id: mysqlnd_encoding_valid = 11;
pub const mysqlnd_mbcharlen_utf16_id: mysqlnd_encoding_charlen = 11;
pub type mysqlnd_encoding_valid = ::core::ffi::c_uint;
pub type mysqlnd_encoding_charlen = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_plugin_charsets {
    pub plugin_header: st_mysqlnd_plugin_header,
    pub methods: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub find_charset_by_nr:
        Option<unsafe extern "C" fn(::core::ffi::c_uint) -> *const MYSQLND_CHARSET>,
    pub find_charset_by_name:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *const MYSQLND_CHARSET>,
    pub escape_quotes: Option<
        unsafe extern "C" fn(
            *const MYSQLND_CHARSET,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            size_t,
        ) -> zend_ulong,
    >,
    pub escape_slashes: Option<
        unsafe extern "C" fn(
            *const MYSQLND_CHARSET,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            size_t,
        ) -> zend_ulong,
    >,
}
#[inline]
unsafe extern "C" fn DBG_INF_FMT(format: *const ::core::ffi::c_char, mut args: ...) {}
#[inline]
unsafe extern "C" fn DBG_ENTER(func_name: *const ::core::ffi::c_char) {}
pub const MYSQLND_VERSION_ID: ::core::ffi::c_int = PHP_VERSION_ID;
pub const MYSQLND_PLUGIN_API_VERSION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LOWEST_MB_BIG5: ::core::ffi::c_int = 0xa1 as ::core::ffi::c_int;
pub const LOWEST_MB_UJIS: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const LOWEST_MB_SJIS: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const LOWEST_MB_EUCKR: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const LOWEST_MB_GB2312: ::core::ffi::c_int = 0xa1 as ::core::ffi::c_int;
pub const LOWEST_MB_GBK: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const LOWEST_MB_UTF8MB3: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const LOWEST_MB_UCS2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LOWEST_MB_EUCJPMS: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const LOWEST_MB_UTF8: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const LOWEST_MB_UTF16: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LOWEST_MB_UTF32: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LOWEST_MB_CP932: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const LOWEST_MB_GB18030: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn check_mb_utf8mb3_sequence(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    let mut c: zend_uchar = 0;
    if (start >= end) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as ::core::ffi::c_uint;
    }
    c = *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar;
    if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_uint;
    }
    if (c as ::core::ffi::c_int) < 0xc2 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_uint;
    }
    if (c as ::core::ffi::c_int) < 0xe0 as ::core::ffi::c_int {
        if start.offset(2 as ::core::ffi::c_int as isize) > end {
            return 0 as ::core::ffi::c_uint;
        }
        if !((*start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            ^ 0x80 as ::core::ffi::c_int)
            < 0x40 as ::core::ffi::c_int)
        {
            return 0 as ::core::ffi::c_uint;
        }
        return 2 as ::core::ffi::c_uint;
    }
    if (c as ::core::ffi::c_int) < 0xf0 as ::core::ffi::c_int {
        if start.offset(3 as ::core::ffi::c_int as isize) > end {
            return 0 as ::core::ffi::c_uint;
        }
        if !((*start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            ^ 0x80 as ::core::ffi::c_int)
            < 0x40 as ::core::ffi::c_int
            && (*start.offset(2 as ::core::ffi::c_int as isize) as zend_uchar
                as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int)
                < 0x40 as ::core::ffi::c_int
            && (c as ::core::ffi::c_int >= 0xe1 as ::core::ffi::c_int
                || *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                    >= 0xa0 as ::core::ffi::c_int))
        {
            return 0 as ::core::ffi::c_uint;
        }
        return 3 as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_utf8_sequence(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    let mut c: zend_uchar = 0;
    if (start >= end) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as ::core::ffi::c_uint;
    }
    c = *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar;
    if (c as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_uint;
    }
    if (c as ::core::ffi::c_int) < 0xc2 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_uint;
    }
    if (c as ::core::ffi::c_int) < 0xe0 as ::core::ffi::c_int {
        if start.offset(2 as ::core::ffi::c_int as isize) > end {
            return 0 as ::core::ffi::c_uint;
        }
        if !((*start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            ^ 0x80 as ::core::ffi::c_int)
            < 0x40 as ::core::ffi::c_int)
        {
            return 0 as ::core::ffi::c_uint;
        }
        return 2 as ::core::ffi::c_uint;
    }
    if (c as ::core::ffi::c_int) < 0xf0 as ::core::ffi::c_int {
        if start.offset(3 as ::core::ffi::c_int as isize) > end {
            return 0 as ::core::ffi::c_uint;
        }
        if !((*start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            ^ 0x80 as ::core::ffi::c_int)
            < 0x40 as ::core::ffi::c_int
            && (*start.offset(2 as ::core::ffi::c_int as isize) as zend_uchar
                as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int)
                < 0x40 as ::core::ffi::c_int
            && (c as ::core::ffi::c_int >= 0xe1 as ::core::ffi::c_int
                || *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                    >= 0xa0 as ::core::ffi::c_int))
        {
            return 0 as ::core::ffi::c_uint;
        }
        return 3 as ::core::ffi::c_uint;
    }
    if (c as ::core::ffi::c_int) < 0xf5 as ::core::ffi::c_int {
        if start.offset(4 as ::core::ffi::c_int as isize) > end {
            return 0 as ::core::ffi::c_uint;
        }
        if !((*start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            ^ 0x80 as ::core::ffi::c_int)
            < 0x40 as ::core::ffi::c_int
            && (*start.offset(2 as ::core::ffi::c_int as isize) as zend_uchar
                as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int)
                < 0x40 as ::core::ffi::c_int
            && (*start.offset(3 as ::core::ffi::c_int as isize) as zend_uchar
                as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int)
                < 0x40 as ::core::ffi::c_int
            && (c as ::core::ffi::c_int >= 0xf1 as ::core::ffi::c_int
                || *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                    >= 0x90 as ::core::ffi::c_int)
            && (c as ::core::ffi::c_int <= 0xf3 as ::core::ffi::c_int
                || *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                    <= 0x8f as ::core::ffi::c_int))
        {
            return 0 as ::core::ffi::c_uint;
        }
        return 4 as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_utf8mb3_valid(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    let mut len: ::core::ffi::c_uint = check_mb_utf8mb3_sequence(start, end);
    return if len > 1 as ::core::ffi::c_uint {
        len
    } else {
        0 as ::core::ffi::c_uint
    };
}
unsafe extern "C" fn check_mb_utf8_valid(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    let mut len: ::core::ffi::c_uint = check_mb_utf8_sequence(start, end);
    return if len > 1 as ::core::ffi::c_uint {
        len
    } else {
        0 as ::core::ffi::c_uint
    };
}
unsafe extern "C" fn mysqlnd_mbcharlen_utf8mb3(utf8: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    if utf8 < 0x80 as ::core::ffi::c_uint {
        return 1 as ::core::ffi::c_uint;
    }
    if utf8 < 0xc2 as ::core::ffi::c_uint {
        return 0 as ::core::ffi::c_uint;
    }
    if utf8 < 0xe0 as ::core::ffi::c_uint {
        return 2 as ::core::ffi::c_uint;
    }
    if utf8 < 0xf0 as ::core::ffi::c_uint {
        return 3 as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_utf8(utf8: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    if utf8 < 0x80 as ::core::ffi::c_uint {
        return 1 as ::core::ffi::c_uint;
    }
    if utf8 < 0xc2 as ::core::ffi::c_uint {
        return 0 as ::core::ffi::c_uint;
    }
    if utf8 < 0xe0 as ::core::ffi::c_uint {
        return 2 as ::core::ffi::c_uint;
    }
    if utf8 < 0xf0 as ::core::ffi::c_uint {
        return 3 as ::core::ffi::c_uint;
    }
    if utf8 < 0xf8 as ::core::ffi::c_uint {
        return 4 as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_big5(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    return (if 0xa1 as ::core::ffi::c_int <= *start as zend_uchar as ::core::ffi::c_int
        && *start as zend_uchar as ::core::ffi::c_int <= 0xf9 as ::core::ffi::c_int
        && end.offset_from(start) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
        && (0x40 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0x7e as ::core::ffi::c_int
            || 0xa1 as ::core::ffi::c_int
                <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                    <= 0xfe as ::core::ffi::c_int)
    {
        2 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_big5(big5: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (if 0xa1 as ::core::ffi::c_int <= big5 as zend_uchar as ::core::ffi::c_int
        && big5 as zend_uchar as ::core::ffi::c_int <= 0xf9 as ::core::ffi::c_int
    {
        2 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_cp932(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    return (if (0x81 as ::core::ffi::c_int
        <= *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
        && *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            <= 0x9f as ::core::ffi::c_int
        || 0xe0 as ::core::ffi::c_int
            <= *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0xfc as ::core::ffi::c_int)
        && end.offset_from(start) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
        && (0x40 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0x7e as ::core::ffi::c_int
            || 0x80 as ::core::ffi::c_int
                <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                    <= 0xfc as ::core::ffi::c_int)
    {
        2 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_cp932(cp932: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (if 0x81 as ::core::ffi::c_int <= cp932 as zend_uchar as ::core::ffi::c_int
        && cp932 as zend_uchar as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int
        || 0xe0 as ::core::ffi::c_int <= cp932 as zend_uchar as ::core::ffi::c_int
            && cp932 as zend_uchar as ::core::ffi::c_int <= 0xfc as ::core::ffi::c_int
    {
        2 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_euckr(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    if end.offset_from(start) as ::core::ffi::c_long <= 1 as ::core::ffi::c_long {
        return 0 as ::core::ffi::c_uint;
    }
    if (*(start as *mut zend_uchar) as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_uint;
    }
    if 0xa1 as ::core::ffi::c_int
        <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
        && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            <= 0xfe as ::core::ffi::c_int
    {
        return 2 as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_euckr(kr: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (if 0xa1 as ::core::ffi::c_int <= kr as zend_uchar as ::core::ffi::c_int
        && kr as zend_uchar as ::core::ffi::c_int <= 0xfe as ::core::ffi::c_int
    {
        2 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_eucjpms(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    if (*(start as *mut zend_uchar) as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_uint;
    }
    if *start.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int
        >= 0xa1 as ::core::ffi::c_int
        && *start.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 0xff as ::core::ffi::c_int
            <= 0xfe as ::core::ffi::c_int
        && end.offset_from(start) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
        && (*start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 0xff as ::core::ffi::c_int
            >= 0xa1 as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
    {
        return 2 as ::core::ffi::c_uint;
    }
    if *start.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int
        == 0x8e as ::core::ffi::c_int
        && end.offset_from(start) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
        && (*start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 0xff as ::core::ffi::c_int
            >= 0xa1 as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
                <= 0xdf as ::core::ffi::c_int)
    {
        return 2 as ::core::ffi::c_uint;
    }
    if *start.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int
        == 0x8f as ::core::ffi::c_int
        && end.offset_from(start) as ::core::ffi::c_long > 2 as ::core::ffi::c_long
        && (*start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 0xff as ::core::ffi::c_int
            >= 0xa1 as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
        && (*start.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 0xff as ::core::ffi::c_int
            >= 0xa1 as ::core::ffi::c_int
            && *start.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
    {
        return 3 as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_eucjpms(jpms: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    if jpms & 0xff as ::core::ffi::c_uint >= 0xa1 as ::core::ffi::c_uint
        && jpms & 0xff as ::core::ffi::c_uint <= 0xfe as ::core::ffi::c_uint
        || jpms & 0xff as ::core::ffi::c_uint == 0x8e as ::core::ffi::c_uint
    {
        return 2 as ::core::ffi::c_uint;
    }
    if jpms & 0xff as ::core::ffi::c_uint == 0x8f as ::core::ffi::c_uint {
        return 3 as ::core::ffi::c_uint;
    }
    return 1 as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_gb2312(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    return (if 0xa1 as ::core::ffi::c_int
        <= *start.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint as zend_uchar
            as ::core::ffi::c_int
        && *start.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint as zend_uchar
            as ::core::ffi::c_int
            <= 0xf7 as ::core::ffi::c_int
        && end.offset_from(start) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
        && (0xa1 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint as zend_uchar
                as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint as zend_uchar
                as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
    {
        2 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_gb2312(gb: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (if 0xa1 as ::core::ffi::c_int <= gb as zend_uchar as ::core::ffi::c_int
        && gb as zend_uchar as ::core::ffi::c_int <= 0xf7 as ::core::ffi::c_int
    {
        2 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_gbk(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    return (if 0x81 as ::core::ffi::c_int
        <= *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
        && *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            <= 0xfe as ::core::ffi::c_int
        && end.offset_from(start) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
        && (0x40 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0x7e as ::core::ffi::c_int
            || 0x80 as ::core::ffi::c_int
                <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                    <= 0xfe as ::core::ffi::c_int)
    {
        2 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_gbk(gbk: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (if 0x81 as ::core::ffi::c_int <= gbk as zend_uchar as ::core::ffi::c_int
        && gbk as zend_uchar as ::core::ffi::c_int <= 0xfe as ::core::ffi::c_int
    {
        2 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_sjis(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    return (if (0x81 as ::core::ffi::c_int
        <= *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
        && *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            <= 0x9f as ::core::ffi::c_int
        || 0xe0 as ::core::ffi::c_int
            <= *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0xfc as ::core::ffi::c_int)
        && end.offset_from(start) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
        && (0x40 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0x7e as ::core::ffi::c_int
            || 0x80 as ::core::ffi::c_int
                <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar
                    as ::core::ffi::c_int
                    <= 0xfc as ::core::ffi::c_int)
    {
        2 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_sjis(sjis: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (if 0x81 as ::core::ffi::c_int <= sjis as zend_uchar as ::core::ffi::c_int
        && sjis as zend_uchar as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int
        || 0xe0 as ::core::ffi::c_int <= sjis as zend_uchar as ::core::ffi::c_int
            && sjis as zend_uchar as ::core::ffi::c_int <= 0xfc as ::core::ffi::c_int
    {
        2 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_ucs2(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    return 2 as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_ucs2(ucs2: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return 2 as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_ujis(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    if (*(start as *mut zend_uchar) as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_uint;
    }
    if 0xa1 as ::core::ffi::c_int <= *start as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        && *start as ::core::ffi::c_int & 0xff as ::core::ffi::c_int <= 0xfe as ::core::ffi::c_int
        && (0xa1 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
    {
        return 2 as ::core::ffi::c_uint;
    }
    if *start as ::core::ffi::c_int & 0xff as ::core::ffi::c_int == 0x8e as ::core::ffi::c_int
        && (0xa1 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
                <= 0xdf as ::core::ffi::c_int)
    {
        return 2 as ::core::ffi::c_uint;
    }
    if *start as ::core::ffi::c_int & 0xff as ::core::ffi::c_int == 0x8f as ::core::ffi::c_int
        && end.offset_from(start) as ::core::ffi::c_long > 2 as ::core::ffi::c_long
        && (0xa1 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
        && (0xa1 as ::core::ffi::c_int
            <= *start.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
            && *start.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
    {
        return 3 as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_ujis(ujis: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (if 0xa1 as ::core::ffi::c_uint <= ujis & 0xff as ::core::ffi::c_uint
        && ujis & 0xff as ::core::ffi::c_uint <= 0xfe as ::core::ffi::c_uint
    {
        2 as ::core::ffi::c_int
    } else if ujis & 0xff as ::core::ffi::c_uint == 0x8e as ::core::ffi::c_uint {
        2 as ::core::ffi::c_int
    } else if ujis & 0xff as ::core::ffi::c_uint == 0x8f as ::core::ffi::c_uint {
        3 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
}
unsafe extern "C" fn check_mb_utf16(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    if start.offset(2 as ::core::ffi::c_int as isize) > end {
        return 0 as ::core::ffi::c_uint;
    }
    if *start as zend_uchar as ::core::ffi::c_int & 0xfc as ::core::ffi::c_int
        == 0xd8 as ::core::ffi::c_int
    {
        return (if start.offset(4 as ::core::ffi::c_int as isize) <= end
            && *start.offset(2 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                & 0xfc as ::core::ffi::c_int
                == 0xdc as ::core::ffi::c_int
        {
            4 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint;
    }
    if *start as zend_uchar as ::core::ffi::c_int & 0xfc as ::core::ffi::c_int
        == 0xdc as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_uint;
    }
    return 2 as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_utf16(utf16: ::core::ffi::c_uint) -> uint32_t {
    return (if utf16 as zend_uchar as ::core::ffi::c_int & 0xfc as ::core::ffi::c_int
        == 0xd8 as ::core::ffi::c_int
    {
        4 as ::core::ffi::c_int
    } else {
        2 as ::core::ffi::c_int
    }) as uint32_t;
}
unsafe extern "C" fn check_mb_utf32(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    return 4 as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_utf32(utf32: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return 4 as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_mbcharlen_gb18030(c: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    if c <= 0xff as ::core::ffi::c_uint {
        return !(0x81 as ::core::ffi::c_int <= c as zend_uchar as ::core::ffi::c_int
            && c as zend_uchar as ::core::ffi::c_int <= 0xfe as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_uint;
    }
    if c > 0xffff as ::core::ffi::c_uint
        || !(0x81 as ::core::ffi::c_int
            <= (c >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_uint) as zend_uchar
                as ::core::ffi::c_int
            && (c >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_uint) as zend_uchar
                as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
    {
        return 0 as ::core::ffi::c_uint;
    }
    if 0x40 as ::core::ffi::c_int
        <= (c & 0xff as ::core::ffi::c_uint) as zend_uchar as ::core::ffi::c_int
        && (c & 0xff as ::core::ffi::c_uint) as zend_uchar as ::core::ffi::c_int
            <= 0x7e as ::core::ffi::c_int
        || 0x80 as ::core::ffi::c_int
            <= (c & 0xff as ::core::ffi::c_uint) as zend_uchar as ::core::ffi::c_int
            && (c & 0xff as ::core::ffi::c_uint) as zend_uchar as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int
    {
        return 2 as ::core::ffi::c_uint;
    }
    if 0x30 as ::core::ffi::c_int
        <= (c & 0xff as ::core::ffi::c_uint) as zend_uchar as ::core::ffi::c_int
        && (c & 0xff as ::core::ffi::c_uint) as zend_uchar as ::core::ffi::c_int
            <= 0x39 as ::core::ffi::c_int
    {
        return 4 as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn my_ismbchar_gb18030(
    mut start: *const ::core::ffi::c_char,
    mut end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    if end.offset_from(start) as ::core::ffi::c_long <= 1 as ::core::ffi::c_long
        || !(0x81 as ::core::ffi::c_int
            <= *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(0 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
    {
        return 0 as ::core::ffi::c_uint;
    }
    if 0x40 as ::core::ffi::c_int
        <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
        && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            <= 0x7e as ::core::ffi::c_int
        || 0x80 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int
    {
        return 2 as ::core::ffi::c_uint;
    } else if end.offset_from(start) as ::core::ffi::c_long > 3 as ::core::ffi::c_long
        && (0x30 as ::core::ffi::c_int
            <= *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(1 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0x39 as ::core::ffi::c_int)
        && (0x81 as ::core::ffi::c_int
            <= *start.offset(2 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(2 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0xfe as ::core::ffi::c_int)
        && (0x30 as ::core::ffi::c_int
            <= *start.offset(3 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
            && *start.offset(3 as ::core::ffi::c_int as isize) as zend_uchar as ::core::ffi::c_int
                <= 0x39 as ::core::ffi::c_int)
    {
        return 4 as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_uint;
}
pub const UTF8_MB4: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"utf8mb4\0") };
pub const UTF8_MB3: [::core::ffi::c_char; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"utf8\0") };
#[inline(always)]
unsafe extern "C" fn mysqlnd_mbcharlen_null(c: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    unreachable!();
}
#[inline(always)]
unsafe extern "C" fn check_null(
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    unreachable!();
}
unsafe extern "C" fn mysqlnd_mbcharlen_dispatch(
    mut encoding: mysqlnd_encoding_charlen,
    c: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    match encoding as ::core::ffi::c_uint {
        0 => return mysqlnd_mbcharlen_null(c),
        1 => return mysqlnd_mbcharlen_big5(c),
        2 => return mysqlnd_mbcharlen_ujis(c),
        3 => return mysqlnd_mbcharlen_sjis(c),
        4 => return mysqlnd_mbcharlen_euckr(c),
        5 => return mysqlnd_mbcharlen_gb2312(c),
        6 => return mysqlnd_mbcharlen_gbk(c),
        7 => return mysqlnd_mbcharlen_utf8mb3(c),
        8 => return mysqlnd_mbcharlen_ucs2(c),
        9 => return mysqlnd_mbcharlen_eucjpms(c),
        10 => return mysqlnd_mbcharlen_utf8(c),
        11 => return mysqlnd_mbcharlen_utf16(c) as ::core::ffi::c_uint,
        12 => return mysqlnd_mbcharlen_utf32(c),
        13 => return mysqlnd_mbcharlen_cp932(c),
        14 => return mysqlnd_mbcharlen_gb18030(c),
        _ => return mysqlnd_mbcharlen_null(c),
    };
}
unsafe extern "C" fn mysqlnd_mbvalid_dispatch(
    mut encoding: mysqlnd_encoding_valid,
    start: *const ::core::ffi::c_char,
    end: *const ::core::ffi::c_char,
) -> ::core::ffi::c_uint {
    match encoding as ::core::ffi::c_uint {
        0 => return check_null(start, end),
        1 => return check_mb_big5(start, end),
        2 => return check_mb_ujis(start, end),
        3 => return check_mb_sjis(start, end),
        4 => return check_mb_euckr(start, end),
        5 => return check_mb_gb2312(start, end),
        6 => return check_mb_gbk(start, end),
        7 => return check_mb_utf8mb3_valid(start, end),
        8 => return check_mb_ucs2(start, end),
        9 => return check_mb_eucjpms(start, end),
        10 => return check_mb_utf8_valid(start, end),
        11 => return check_mb_utf16(start, end),
        12 => return check_mb_utf32(start, end),
        13 => return check_mb_cp932(start, end),
        14 => return my_ismbchar_gb18030(start, end),
        _ => return check_null(start, end),
    };
}
#[no_mangle]
pub static mut mysqlnd_charsets: [MYSQLND_CHARSET; 247] = [
    st_mysqlnd_charset {
        nr: 1 as ::core::ffi::c_uint,
        name: b"big5\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"big5_chinese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_big5_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_big5_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_BIG5 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 3 as ::core::ffi::c_uint,
        name: b"dec8\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"dec8_swedish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 4 as ::core::ffi::c_uint,
        name: b"cp850\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp850_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 6 as ::core::ffi::c_uint,
        name: b"hp8\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"hp8_english_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 7 as ::core::ffi::c_uint,
        name: b"koi8r\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"koi8r_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 8 as ::core::ffi::c_uint,
        name: b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin1_swedish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 5 as ::core::ffi::c_uint,
        name: b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin1_german1_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 9 as ::core::ffi::c_uint,
        name: b"latin2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin2_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 2 as ::core::ffi::c_uint,
        name: b"latin2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin2_czech_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 10 as ::core::ffi::c_uint,
        name: b"swe7\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"swe7_swedish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 11 as ::core::ffi::c_uint,
        name: b"ascii\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ascii_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 12 as ::core::ffi::c_uint,
        name: b"ujis\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ujis_japanese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ujis_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ujis_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UJIS as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 13 as ::core::ffi::c_uint,
        name: b"sjis\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"sjis_japanese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_sjis_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_sjis_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_SJIS as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 16 as ::core::ffi::c_uint,
        name: b"hebrew\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"hebrew_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 17 as ::core::ffi::c_uint,
        name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 5 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 18 as ::core::ffi::c_uint,
        name: b"tis620\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"tis620_thai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 19 as ::core::ffi::c_uint,
        name: b"euckr\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"euckr_korean_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_euckr_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_euckr_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_EUCKR as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 21 as ::core::ffi::c_uint,
        name: b"latin2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin2_hungarian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 27 as ::core::ffi::c_uint,
        name: b"latin2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin2_croatian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 22 as ::core::ffi::c_uint,
        name: b"koi8u\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"koi8u_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 24 as ::core::ffi::c_uint,
        name: b"gb2312\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"gb2312_chinese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_gb2312_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_gb2312_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_GB2312 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 25 as ::core::ffi::c_uint,
        name: b"greek\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"greek_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 26 as ::core::ffi::c_uint,
        name: b"cp1250\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1250_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 28 as ::core::ffi::c_uint,
        name: b"gbk\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"gbk_chinese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_gbk_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_gbk_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_GBK as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 30 as ::core::ffi::c_uint,
        name: b"latin5\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin5_turkish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 31 as ::core::ffi::c_uint,
        name: b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin1_german2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 15 as ::core::ffi::c_uint,
        name: b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin1_danish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 32 as ::core::ffi::c_uint,
        name: b"armscii8\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"armscii8_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 33 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"UTF-8 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 35 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"UCS-2 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 36 as ::core::ffi::c_uint,
        name: b"cp866\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp866_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 37 as ::core::ffi::c_uint,
        name: b"keybcs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"keybcs2_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 38 as ::core::ffi::c_uint,
        name: b"macce\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"macce_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 39 as ::core::ffi::c_uint,
        name: b"macroman\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"macroman_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 40 as ::core::ffi::c_uint,
        name: b"cp852\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp852_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 41 as ::core::ffi::c_uint,
        name: b"latin7\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin7_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 20 as ::core::ffi::c_uint,
        name: b"latin7\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin7_estonian_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 57 as ::core::ffi::c_uint,
        name: b"cp1256\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1256_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 59 as ::core::ffi::c_uint,
        name: b"cp1257\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1257_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 63 as ::core::ffi::c_uint,
        name: b"binary\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"binary\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 97 as ::core::ffi::c_uint,
        name: b"eucjpms\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"eucjpms_japanese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_eucjpms_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_eucjpms_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_EUCJPMS as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 29 as ::core::ffi::c_uint,
        name: b"cp1257\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1257_lithuanian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 31 as ::core::ffi::c_uint,
        name: b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin1_german2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 34 as ::core::ffi::c_uint,
        name: b"cp1250\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1250_czech_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 42 as ::core::ffi::c_uint,
        name: b"latin7\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin7_general_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 43 as ::core::ffi::c_uint,
        name: b"macce\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"macce_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 44 as ::core::ffi::c_uint,
        name: b"cp1250\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1250_croatian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 45 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-8 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 46 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-8 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 47 as ::core::ffi::c_uint,
        name: b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin1_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 48 as ::core::ffi::c_uint,
        name: b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin1_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 49 as ::core::ffi::c_uint,
        name: b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin1_general_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 51 as ::core::ffi::c_uint,
        name: b"cp1251\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1251_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 14 as ::core::ffi::c_uint,
        name: b"cp1251\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1251_bulgarian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 23 as ::core::ffi::c_uint,
        name: b"cp1251\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1251_ukrainian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 50 as ::core::ffi::c_uint,
        name: b"cp1251\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1251_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 52 as ::core::ffi::c_uint,
        name: b"cp1251\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1251_general_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 53 as ::core::ffi::c_uint,
        name: b"macroman\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"macroman_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 54 as ::core::ffi::c_uint,
        name: b"utf16\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf16_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-16 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf16_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf16_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF16 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 55 as ::core::ffi::c_uint,
        name: b"utf16\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf16_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-16 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf16_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf16_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF16 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 56 as ::core::ffi::c_uint,
        name: b"utf16le\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf16le_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-16LE Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf16_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf16_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF16 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 58 as ::core::ffi::c_uint,
        name: b"cp1257\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1257_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 60 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 61 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 62 as ::core::ffi::c_uint,
        name: b"utf16le\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf16le_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-16LE Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf16_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf16_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF16 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 64 as ::core::ffi::c_uint,
        name: b"armscii8\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"armscii8_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 65 as ::core::ffi::c_uint,
        name: b"ascii\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ascii_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 66 as ::core::ffi::c_uint,
        name: b"cp1250\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1250_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 67 as ::core::ffi::c_uint,
        name: b"cp1256\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1256_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 68 as ::core::ffi::c_uint,
        name: b"cp866\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp866_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 69 as ::core::ffi::c_uint,
        name: b"dec8\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"dec8_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 70 as ::core::ffi::c_uint,
        name: b"greek\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"greek_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 71 as ::core::ffi::c_uint,
        name: b"hebrew\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"hebrew_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 72 as ::core::ffi::c_uint,
        name: b"hp8\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"hp8_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 73 as ::core::ffi::c_uint,
        name: b"keybcs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"keybcs2_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 74 as ::core::ffi::c_uint,
        name: b"koi8r\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"koi8r_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 75 as ::core::ffi::c_uint,
        name: b"koi8u\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"koi8u_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 77 as ::core::ffi::c_uint,
        name: b"latin2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin2_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 78 as ::core::ffi::c_uint,
        name: b"latin5\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin5_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 79 as ::core::ffi::c_uint,
        name: b"latin7\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin7_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 80 as ::core::ffi::c_uint,
        name: b"cp850\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp850_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 81 as ::core::ffi::c_uint,
        name: b"cp852\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp852_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 82 as ::core::ffi::c_uint,
        name: b"swe7\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"swe7_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 83 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"UTF-8 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 84 as ::core::ffi::c_uint,
        name: b"big5\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"big5_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_big5_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_big5_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_BIG5 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 85 as ::core::ffi::c_uint,
        name: b"euckr\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"euckr_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_euckr_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_euckr_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_EUCKR as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 86 as ::core::ffi::c_uint,
        name: b"gb2312\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"gb2312_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_gb2312_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_gb2312_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_GB2312 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 87 as ::core::ffi::c_uint,
        name: b"gbk\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"gbk_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_gbk_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_gbk_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_GBK as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 88 as ::core::ffi::c_uint,
        name: b"sjis\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"sjis_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_sjis_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_sjis_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_SJIS as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 89 as ::core::ffi::c_uint,
        name: b"tis620\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"tis620_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 90 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"UCS-2 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 91 as ::core::ffi::c_uint,
        name: b"ujis\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ujis_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ujis_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ujis_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UJIS as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 92 as ::core::ffi::c_uint,
        name: b"geostd8\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"geostd8_general_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 93 as ::core::ffi::c_uint,
        name: b"geostd8\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"geostd8_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 94 as ::core::ffi::c_uint,
        name: b"latin1\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"latin1_spanish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 95 as ::core::ffi::c_uint,
        name: b"cp932\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp932_japanese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_cp932_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_cp932_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_CP932 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 96 as ::core::ffi::c_uint,
        name: b"cp932\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp932_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_cp932_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_cp932_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_CP932 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 97 as ::core::ffi::c_uint,
        name: b"eucjpms\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"eucjpms_japanese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_eucjpms_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_eucjpms_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_EUCJPMS as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 98 as ::core::ffi::c_uint,
        name: b"eucjpms\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"eucjpms_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_eucjpms_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_eucjpms_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_EUCJPMS as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 99 as ::core::ffi::c_uint,
        name: b"cp1250\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"cp1250_polish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 1 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 128 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_unicode_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 129 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_icelandic_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 130 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_latvian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 131 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_romanian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 132 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_slovenian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 133 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_polish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 134 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_estonian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 135 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_spanish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 136 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_swedish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 137 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_turkish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 138 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_czech_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 139 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_danish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 140 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_lithuanian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 141 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_slovak_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 142 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_spanish2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 143 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_roman_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 144 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_persian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 145 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_esperanto_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 146 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_hungarian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 147 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_sinhala_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 148 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_german2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 149 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_croatian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 150 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_unicode_520_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 151 as ::core::ffi::c_uint,
        name: b"ucs2\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"ucs2_vietnamese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 2 as ::core::ffi::c_uint,
        char_maxlen: 2 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_ucs2_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UCS2 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 160 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_unicode_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 161 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_icelandic_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 162 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_latvian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 163 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_romanian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 164 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_slovenian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 165 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_polish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 166 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_estonian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 167 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_spanish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 168 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_swedish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 169 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_turkish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 170 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_czech_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 171 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_danish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 172 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_lithuanian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 173 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_slovak_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 174 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_spanish2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 175 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_roman_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 176 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_persian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 177 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_esperanto_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 178 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_hungarian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 179 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_sinhala_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 180 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_german2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 181 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_croatian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 182 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_unicode_520_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 183 as ::core::ffi::c_uint,
        name: b"utf32\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"utf32_vietnamese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 4 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"UTF-32 Unicode\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf32_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF32 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 192 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_unicode_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 193 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_icelandic_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 194 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_latvian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 195 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_romanian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 196 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_slovenian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 197 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_polish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 198 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_estonian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 199 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_spanish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 200 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_swedish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 201 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_turkish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 202 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_czech_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 203 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_danish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 204 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_lithuanian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 205 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_slovak_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 206 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_spanish2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 207 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_roman_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 208 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_persian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 209 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_esperanto_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 210 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_hungarian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 211 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_sinhala_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 212 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_german2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 213 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_croatian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 214 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_unicode_520_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 215 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_vietnamese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8mb3_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8mb3_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8MB3 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 224 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_unicode_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 225 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_icelandic_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 226 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_latvian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 227 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_romanian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 228 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_slovenian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 229 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_polish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 230 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_estonian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 231 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_spanish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 232 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_swedish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 233 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_turkish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 234 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_czech_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 235 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_danish_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 236 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_lithuanian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 237 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_slovak_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 238 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_spanish2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 239 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_roman_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 240 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_persian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 241 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_esperanto_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 242 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_hungarian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 243 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_sinhala_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 244 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_german2_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 245 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_croatian_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 246 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_unicode_520_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 247 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_vietnamese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 248 as ::core::ffi::c_uint,
        name: b"gb18030\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"gb18030_chinese_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_gb18030_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: my_ismbchar_gb18030_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_GB18030 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 249 as ::core::ffi::c_uint,
        name: b"gb18030\0" as *const u8 as *const ::core::ffi::c_char,
        collation: b"gb18030_bin\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_gb18030_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: my_ismbchar_gb18030_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_GB18030 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 254 as ::core::ffi::c_uint,
        name: UTF8_MB3.as_ptr(),
        collation: b"utf8_general_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 3 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 255 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 256 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_de_pb_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 257 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_is_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 258 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_lv_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 259 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_ro_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 260 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_sl_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 261 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_pl_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 262 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_et_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 263 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_es_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 264 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_sv_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 265 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_tr_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 266 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_cs_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 267 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_da_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 268 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_lt_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 269 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_sk_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 270 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_es_trad_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 271 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_la_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 272 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_fa_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 273 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_eo_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 274 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_hu_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 275 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_hr_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 276 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_si_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 277 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_vi_0900_ai_ci\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 278 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 279 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_de_pb_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 280 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_is_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 281 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_lv_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 282 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_ro_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 283 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_sl_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 284 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_pl_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 285 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_et_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 286 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_es_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 287 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_sv_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 288 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_tr_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 289 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_cs_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 290 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_da_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 291 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_lt_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 292 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_sk_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 293 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_es_trad_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 294 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_la_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 295 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_fa_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 296 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_eo_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 297 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_hu_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 298 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_hr_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 299 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_si_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 300 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_vi_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 303 as ::core::ffi::c_uint,
        name: UTF8_MB4.as_ptr(),
        collation: b"utf8mb4_ja_0900_as_cs\0" as *const u8 as *const ::core::ffi::c_char,
        char_minlen: 1 as ::core::ffi::c_uint,
        char_maxlen: 4 as ::core::ffi::c_uint,
        comment: b"\0" as *const u8 as *const ::core::ffi::c_char,
        mb_charlen: mysqlnd_mbcharlen_utf8_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_mb_utf8_valid_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: LOWEST_MB_UTF8 as ::core::ffi::c_uint,
    },
    st_mysqlnd_charset {
        nr: 0 as ::core::ffi::c_uint,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        collation: ::core::ptr::null::<::core::ffi::c_char>(),
        char_minlen: 0 as ::core::ffi::c_uint,
        char_maxlen: 0 as ::core::ffi::c_uint,
        comment: ::core::ptr::null::<::core::ffi::c_char>(),
        mb_charlen: mysqlnd_mbcharlen_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        mb_valid: check_null_id as ::core::ffi::c_int as ::core::ffi::c_short,
        lowest_mb_byte: 0x100 as ::core::ffi::c_uint,
    },
];
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_find_charset_nr(
    charsetnr: ::core::ffi::c_uint,
) -> *const MYSQLND_CHARSET {
    let mut c: *const MYSQLND_CHARSET = &raw const mysqlnd_charsets as *const MYSQLND_CHARSET;
    loop {
        if (*c).nr == charsetnr {
            return c;
        }
        c = c.offset(1);
        if !((*c.offset(0 as ::core::ffi::c_int as isize)).nr != 0 as ::core::ffi::c_uint) {
            break;
        }
    }
    return ::core::ptr::null::<MYSQLND_CHARSET>();
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_find_charset_name(
    name: *const ::core::ffi::c_char,
) -> *const MYSQLND_CHARSET {
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        let mut c: *const MYSQLND_CHARSET = &raw const mysqlnd_charsets as *const MYSQLND_CHARSET;
        loop {
            if strcasecmp((*c).name, name) == 0 {
                return c;
            }
            c = c.offset(1);
            if !((*c.offset(0 as ::core::ffi::c_int as isize)).nr != 0 as ::core::ffi::c_uint) {
                break;
            }
        }
    }
    return ::core::ptr::null::<MYSQLND_CHARSET>();
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_cset_escape_quotes(
    cset: *const MYSQLND_CHARSET,
    mut newstr: *mut ::core::ffi::c_char,
    mut escapestr: *const ::core::ffi::c_char,
    escapestr_len: size_t,
) -> zend_ulong {
    let mut newstr_s: *const ::core::ffi::c_char = newstr;
    let mut newstr_e: *const ::core::ffi::c_char =
        newstr.offset((2 as size_t).wrapping_mul(escapestr_len) as isize);
    let mut end: *const ::core::ffi::c_char = escapestr.offset(escapestr_len as isize);
    DBG_ENTER(b"mysqlnd_cset_escape_quotes\0" as *const u8 as *const ::core::ffi::c_char);
    while escapestr < end {
        let mut len: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        if *(escapestr as *mut zend_uchar) as ::core::ffi::c_uint >= (*cset).lowest_mb_byte && {
            len = mysqlnd_mbvalid_dispatch(
                (*cset).mb_valid as mysqlnd_encoding_valid,
                escapestr,
                end,
            );
            php_zend_type_core::value_is_nonzero(len)
        } {
            loop {
                let fresh0 = len;
                len = len.wrapping_sub(1);
                if !(php_zend_type_core::value_is_nonzero(fresh0)) {
                    break;
                }
                let fresh1 = escapestr;
                escapestr = escapestr.offset(1);
                let fresh2 = newstr;
                newstr = newstr.offset(1);
                *fresh2 = *fresh1;
            }
            escapestr = escapestr.offset(-1);
        } else if *escapestr as ::core::ffi::c_int == '\'' as i32 {
            let fresh3 = newstr;
            newstr = newstr.offset(1);
            *fresh3 = '\'' as i32 as ::core::ffi::c_char;
            let fresh4 = newstr;
            newstr = newstr.offset(1);
            *fresh4 = '\'' as i32 as ::core::ffi::c_char;
        } else {
            let fresh5 = newstr;
            newstr = newstr.offset(1);
            *fresh5 = *escapestr;
        }
        escapestr = escapestr.offset(1);
    }
    *newstr = '\0' as i32 as ::core::ffi::c_char;
    return newstr.offset_from(newstr_s) as ::core::ffi::c_long as zend_ulong;
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_cset_escape_slashes(
    cset: *const MYSQLND_CHARSET,
    mut newstr: *mut ::core::ffi::c_char,
    mut escapestr: *const ::core::ffi::c_char,
    escapestr_len: size_t,
) -> zend_ulong {
    let mut newstr_s: *const ::core::ffi::c_char = newstr;
    let mut newstr_e: *const ::core::ffi::c_char =
        newstr.offset((2 as size_t).wrapping_mul(escapestr_len) as isize);
    let mut end: *const ::core::ffi::c_char = escapestr.offset(escapestr_len as isize);
    DBG_ENTER(b"mysqlnd_cset_escape_slashes\0" as *const u8 as *const ::core::ffi::c_char);
    DBG_INF_FMT(
        b"charset=%s\0" as *const u8 as *const ::core::ffi::c_char,
        (*cset).name,
    );
    let mut current_block_25: u64;
    while escapestr < end {
        let mut esc: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
        if *(escapestr as *mut zend_uchar) as ::core::ffi::c_uint >= (*cset).lowest_mb_byte {
            let mut len: ::core::ffi::c_uint = mysqlnd_mbvalid_dispatch(
                (*cset).mb_valid as mysqlnd_encoding_valid,
                escapestr,
                end,
            );
            if php_zend_type_core::value_is_nonzero(len) {
                loop {
                    let fresh6 = len;
                    len = len.wrapping_sub(1);
                    if !(php_zend_type_core::value_is_nonzero(fresh6)) {
                        break;
                    }
                    let fresh7 = escapestr;
                    escapestr = escapestr.offset(1);
                    let fresh8 = newstr;
                    newstr = newstr.offset(1);
                    *fresh8 = *fresh7;
                }
                escapestr = escapestr.offset(-1);
                current_block_25 = 12517898123489920830;
            } else {
                if mysqlnd_mbcharlen_dispatch(
                    (*cset).mb_charlen as mysqlnd_encoding_charlen,
                    *escapestr as ::core::ffi::c_uint,
                ) > 1 as ::core::ffi::c_uint
                {
                    esc = *escapestr;
                }
                current_block_25 = 12800627514080957624;
            }
        } else {
            current_block_25 = 12800627514080957624;
        }
        match current_block_25 {
            12800627514080957624 => {
                if php_zend_type_core::value_is_zero(esc) {
                    match *escapestr as ::core::ffi::c_int {
                        0 => {
                            esc = '0' as i32 as ::core::ffi::c_char;
                        }
                        10 => {
                            esc = 'n' as i32 as ::core::ffi::c_char;
                        }
                        13 => {
                            esc = 'r' as i32 as ::core::ffi::c_char;
                        }
                        92 | 39 | 34 => {
                            esc = *escapestr;
                        }
                        26 => {
                            esc = 'Z' as i32 as ::core::ffi::c_char;
                        }
                        _ => {}
                    }
                }
                if php_zend_type_core::value_is_nonzero(esc) {
                    let fresh9 = newstr;
                    newstr = newstr.offset(1);
                    *fresh9 = '\\' as i32 as ::core::ffi::c_char;
                    let fresh10 = newstr;
                    newstr = newstr.offset(1);
                    *fresh10 = esc;
                } else {
                    let fresh11 = newstr;
                    newstr = newstr.offset(1);
                    *fresh11 = *escapestr;
                }
            }
            _ => {}
        }
        escapestr = escapestr.offset(1);
    }
    *newstr = '\0' as i32 as ::core::ffi::c_char;
    return newstr.offset_from(newstr_s) as ::core::ffi::c_long as zend_ulong;
}
static mut mysqlnd_plugin_charsets_plugin: st_mysqlnd_plugin_charsets = unsafe {
    st_mysqlnd_plugin_charsets {
        plugin_header: st_mysqlnd_plugin_header {
            plugin_api_version: MYSQLND_PLUGIN_API_VERSION as ::core::ffi::c_uint,
            plugin_name: b"charsets\0" as *const u8 as *const ::core::ffi::c_char,
            plugin_version: MYSQLND_VERSION_ID as zend_ulong,
            plugin_string_version: b"mysqlnd 8.5.14-dev\0" as *const u8
                as *const ::core::ffi::c_char,
            plugin_license: b"PHP License 3.01\0" as *const u8
                as *const ::core::ffi::c_char,
            plugin_author: b"Andrey Hristov <andrey@php.net>,  Ulf Wendel <uw@php.net>, Georg Richter <georg@php.net>\0"
                as *const u8 as *const ::core::ffi::c_char,
            plugin_stats: C2RustUnnamed_0 {
                values: ::core::ptr::null::<MYSQLND_STATS>() as *mut MYSQLND_STATS,
                names: ::core::ptr::null::<MYSQLND_STRING>(),
            },
            m: C2RustUnnamed {
                plugin_shutdown: None,
            },
        },
        methods: C2RustUnnamed_1 {
            find_charset_by_nr: Some(
                mysqlnd_find_charset_nr
                    as unsafe extern "C" fn(
                        ::core::ffi::c_uint,
                    ) -> *const MYSQLND_CHARSET,
            ),
            find_charset_by_name: Some(
                mysqlnd_find_charset_name
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> *const MYSQLND_CHARSET,
            ),
            escape_quotes: Some(
                mysqlnd_cset_escape_quotes
                    as unsafe extern "C" fn(
                        *const MYSQLND_CHARSET,
                        *mut ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                        size_t,
                    ) -> zend_ulong,
            ),
            escape_slashes: Some(
                mysqlnd_cset_escape_slashes
                    as unsafe extern "C" fn(
                        *const MYSQLND_CHARSET,
                        *mut ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                        size_t,
                    ) -> zend_ulong,
            ),
        },
    }
};
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_charsets_plugin_register() {
    mysqlnd_plugin_register_ex(
        &raw mut mysqlnd_plugin_charsets_plugin as *mut st_mysqlnd_plugin_header,
    );
}
pub const PHP_VERSION_ID: ::core::ffi::c_int = 80514 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
