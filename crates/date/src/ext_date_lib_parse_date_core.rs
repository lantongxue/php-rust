extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn pow(
        __x: ::core::ffi::c_double,
        __y: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn timelib_date_from_isodate(
        iy: timelib_sll,
        iw: timelib_sll,
        id: timelib_sll,
        y: *mut timelib_sll,
        m: *mut timelib_sll,
        d: *mut timelib_sll,
    );
    fn timelib_valid_time(
        h: timelib_sll,
        i: timelib_sll,
        s: timelib_sll,
    ) -> ::core::ffi::c_int;
    fn timelib_valid_date(
        y: timelib_sll,
        m: timelib_sll,
        d: timelib_sll,
    ) -> ::core::ffi::c_int;
    fn timelib_parse_zone(
        ptr: *mut *const ::core::ffi::c_char,
        dst: *mut ::core::ffi::c_int,
        t: *mut timelib_time,
        tz_not_found: *mut ::core::ffi::c_int,
        tzdb: *const timelib_tzdb,
        tz_wrapper: timelib_tz_get_wrapper,
    ) -> timelib_long;
    fn timelib_do_normalize(base: *mut timelib_time);
    fn timelib_update_from_sse(tm: *mut timelib_time);
    fn timelib_tzinfo_clone(tz: *mut timelib_tzinfo) -> *mut timelib_tzinfo;
    fn timelib_time_ctor() -> *mut timelib_time;
    fn timelib_error_container_dtor(errors: *mut timelib_error_container);
    fn timelib_strcasecmp(
        s1: *const ::core::ffi::c_char,
        s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn timelib_strncasecmp(
        s1: *const ::core::ffi::c_char,
        s2: *const ::core::ffi::c_char,
        n: size_t,
    ) -> ::core::ffi::c_int;
    fn timelib_scan(
        s: *mut Scanner,
        tz_get_wrapper: timelib_tz_get_wrapper,
    ) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
}
pub type size_t = usize;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type timelib_long = int64_t;
pub type timelib_ull = ::core::ffi::c_ulonglong;
pub type timelib_sll = ::core::ffi::c_longlong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ttinfo {
    pub offset: int32_t,
    pub isdst: ::core::ffi::c_int,
    pub abbr_idx: ::core::ffi::c_uint,
    pub isstdcnt: ::core::ffi::c_uint,
    pub isgmtcnt: ::core::ffi::c_uint,
}
pub type ttinfo = _ttinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _tlinfo {
    pub trans: int64_t,
    pub offset: int32_t,
}
pub type tlinfo = _tlinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _tlocinfo {
    pub country_code: [::core::ffi::c_char; 3],
    pub latitude: ::core::ffi::c_double,
    pub longitude: ::core::ffi::c_double,
    pub comments: *mut ::core::ffi::c_char,
}
pub type tlocinfo = _tlocinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_posix_trans_info {
    pub type_0: ::core::ffi::c_int,
    pub c2rust_unnamed: C2RustUnnamed,
    pub hour: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub days: ::core::ffi::c_int,
    pub mwd: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub month: ::core::ffi::c_int,
    pub week: ::core::ffi::c_int,
    pub dow: ::core::ffi::c_int,
}
pub type timelib_posix_trans_info = _timelib_posix_trans_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_posix_str {
    pub std: *mut ::core::ffi::c_char,
    pub std_offset: timelib_sll,
    pub dst: *mut ::core::ffi::c_char,
    pub dst_offset: timelib_sll,
    pub dst_begin: *mut timelib_posix_trans_info,
    pub dst_end: *mut timelib_posix_trans_info,
    pub type_index_std_type: ::core::ffi::c_int,
    pub type_index_dst_type: ::core::ffi::c_int,
}
pub type timelib_posix_str = _timelib_posix_str;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_tzinfo {
    pub name: *mut ::core::ffi::c_char,
    pub _bit32: C2RustUnnamed_2,
    pub bit64: C2RustUnnamed_1,
    pub trans: *mut int64_t,
    pub trans_idx: *mut ::core::ffi::c_uchar,
    pub type_0: *mut ttinfo,
    pub timezone_abbr: *mut ::core::ffi::c_char,
    pub leap_times: *mut tlinfo,
    pub bc: ::core::ffi::c_uchar,
    pub location: tlocinfo,
    pub posix_string: *mut ::core::ffi::c_char,
    pub posix_info: *mut timelib_posix_str,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub ttisgmtcnt: uint64_t,
    pub ttisstdcnt: uint64_t,
    pub leapcnt: uint64_t,
    pub timecnt: uint64_t,
    pub typecnt: uint64_t,
    pub charcnt: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub ttisgmtcnt: uint32_t,
    pub ttisstdcnt: uint32_t,
    pub leapcnt: uint32_t,
    pub timecnt: uint32_t,
    pub typecnt: uint32_t,
    pub charcnt: uint32_t,
}
pub type timelib_tzinfo = _timelib_tzinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_rel_time {
    pub y: timelib_sll,
    pub m: timelib_sll,
    pub d: timelib_sll,
    pub h: timelib_sll,
    pub i: timelib_sll,
    pub s: timelib_sll,
    pub us: timelib_sll,
    pub weekday: ::core::ffi::c_int,
    pub weekday_behavior: ::core::ffi::c_int,
    pub first_last_day_of: ::core::ffi::c_int,
    pub invert: ::core::ffi::c_int,
    pub days: timelib_sll,
    pub special: C2RustUnnamed_3,
    pub have_weekday_relative: ::core::ffi::c_uint,
    pub have_special_relative: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub type_0: ::core::ffi::c_uint,
    pub amount: timelib_sll,
}
pub type timelib_rel_time = _timelib_rel_time;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_time {
    pub y: timelib_sll,
    pub m: timelib_sll,
    pub d: timelib_sll,
    pub h: timelib_sll,
    pub i: timelib_sll,
    pub s: timelib_sll,
    pub us: timelib_sll,
    pub z: ::core::ffi::c_int,
    pub tz_abbr: *mut ::core::ffi::c_char,
    pub tz_info: *mut timelib_tzinfo,
    pub dst: ::core::ffi::c_int,
    pub relative: timelib_rel_time,
    pub sse: timelib_sll,
    pub have_time: ::core::ffi::c_uint,
    pub have_date: ::core::ffi::c_uint,
    pub have_zone: ::core::ffi::c_uint,
    pub have_relative: ::core::ffi::c_uint,
    pub have_weeknr_day: ::core::ffi::c_uint,
    pub sse_uptodate: ::core::ffi::c_uint,
    pub tim_uptodate: ::core::ffi::c_uint,
    pub is_localtime: ::core::ffi::c_uint,
    pub zone_type: ::core::ffi::c_uint,
}
pub type timelib_time = _timelib_time;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_error_message {
    pub error_code: ::core::ffi::c_int,
    pub position: ::core::ffi::c_int,
    pub character: ::core::ffi::c_char,
    pub message: *mut ::core::ffi::c_char,
}
pub type timelib_error_message = _timelib_error_message;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_error_container {
    pub error_messages: *mut timelib_error_message,
    pub warning_messages: *mut timelib_error_message,
    pub error_count: ::core::ffi::c_int,
    pub warning_count: ::core::ffi::c_int,
}
pub type timelib_error_container = _timelib_error_container;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_tz_lookup_table {
    pub name: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_int,
    pub gmtoffset: ::core::ffi::c_float,
    pub full_tz_name: *const ::core::ffi::c_char,
}
pub type timelib_tz_lookup_table = _timelib_tz_lookup_table;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_tzdb_index_entry {
    pub id: *mut ::core::ffi::c_char,
    pub pos: ::core::ffi::c_uint,
}
pub type timelib_tzdb_index_entry = _timelib_tzdb_index_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_tzdb {
    pub version: *const ::core::ffi::c_char,
    pub index_size: ::core::ffi::c_int,
    pub index: *const timelib_tzdb_index_entry,
    pub data: *const ::core::ffi::c_uchar,
}
pub type timelib_tzdb = _timelib_tzdb;
pub type _timelib_format_specifier_code = ::core::ffi::c_uint;
pub const TIMELIB_FORMAT_YEAR_ISO: _timelib_format_specifier_code = 40;
pub const TIMELIB_FORMAT_YEAR_EXPANDED: _timelib_format_specifier_code = 39;
pub const TIMELIB_FORMAT_YEAR_FOUR_DIGIT: _timelib_format_specifier_code = 38;
pub const TIMELIB_FORMAT_YEAR_TWO_DIGIT: _timelib_format_specifier_code = 37;
pub const TIMELIB_FORMAT_WHITESPACE: _timelib_format_specifier_code = 36;
pub const TIMELIB_FORMAT_WEEK_OF_YEAR: _timelib_format_specifier_code = 35;
pub const TIMELIB_FORMAT_WEEK_OF_YEAR_ISO: _timelib_format_specifier_code = 34;
pub const TIMELIB_FORMAT_TIMEZONE_OFFSET_MINUTES: _timelib_format_specifier_code = 33;
pub const TIMELIB_FORMAT_TIMEZONE_OFFSET: _timelib_format_specifier_code = 32;
pub const TIMELIB_FORMAT_TEXTUAL_MONTH_FULL: _timelib_format_specifier_code = 31;
pub const TIMELIB_FORMAT_TEXTUAL_MONTH_3_LETTER: _timelib_format_specifier_code = 30;
pub const TIMELIB_FORMAT_TEXTUAL_DAY_FULL: _timelib_format_specifier_code = 29;
pub const TIMELIB_FORMAT_TEXTUAL_DAY_3_LETTER: _timelib_format_specifier_code = 28;
pub const TIMELIB_FORMAT_SKIP_TO_SEPARATOR: _timelib_format_specifier_code = 27;
pub const TIMELIB_FORMAT_SEPARATOR: _timelib_format_specifier_code = 26;
pub const TIMELIB_FORMAT_SECOND_TWO_DIGIT: _timelib_format_specifier_code = 25;
pub const TIMELIB_FORMAT_RESET_ALL_WHEN_NOT_SET: _timelib_format_specifier_code = 24;
pub const TIMELIB_FORMAT_RESET_ALL: _timelib_format_specifier_code = 23;
pub const TIMELIB_FORMAT_RANDOM_CHAR: _timelib_format_specifier_code = 22;
pub const TIMELIB_FORMAT_MONTH_TWO_DIGIT_PADDED: _timelib_format_specifier_code = 21;
pub const TIMELIB_FORMAT_MONTH_TWO_DIGIT: _timelib_format_specifier_code = 20;
pub const TIMELIB_FORMAT_MINUTE_TWO_DIGIT: _timelib_format_specifier_code = 19;
pub const TIMELIB_FORMAT_MILLISECOND_THREE_DIGIT: _timelib_format_specifier_code = 18;
pub const TIMELIB_FORMAT_MICROSECOND_SIX_DIGIT: _timelib_format_specifier_code = 17;
pub const TIMELIB_FORMAT_MERIDIAN: _timelib_format_specifier_code = 16;
pub const TIMELIB_FORMAT_LITERAL: _timelib_format_specifier_code = 15;
pub const TIMELIB_FORMAT_HOUR_TWO_DIGIT_24_MAX_PADDED: _timelib_format_specifier_code = 14;
pub const TIMELIB_FORMAT_HOUR_TWO_DIGIT_24_MAX: _timelib_format_specifier_code = 13;
pub const TIMELIB_FORMAT_HOUR_TWO_DIGIT_12_MAX_PADDED: _timelib_format_specifier_code = 12;
pub const TIMELIB_FORMAT_HOUR_TWO_DIGIT_12_MAX: _timelib_format_specifier_code = 11;
pub const TIMELIB_FORMAT_ESCAPE: _timelib_format_specifier_code = 10;
pub const TIMELIB_FORMAT_EPOCH_SECONDS: _timelib_format_specifier_code = 9;
pub const TIMELIB_FORMAT_END: _timelib_format_specifier_code = 8;
pub const TIMELIB_FORMAT_DAY_SUFFIX: _timelib_format_specifier_code = 7;
pub const TIMELIB_FORMAT_DAY_OF_YEAR: _timelib_format_specifier_code = 6;
pub const TIMELIB_FORMAT_DAY_OF_WEEK: _timelib_format_specifier_code = 5;
pub const TIMELIB_FORMAT_DAY_OF_WEEK_ISO: _timelib_format_specifier_code = 4;
pub const TIMELIB_FORMAT_DAY_TWO_DIGIT_PADDED: _timelib_format_specifier_code = 3;
pub const TIMELIB_FORMAT_DAY_TWO_DIGIT: _timelib_format_specifier_code = 2;
pub const TIMELIB_FORMAT_ANY_SEPARATOR: _timelib_format_specifier_code = 1;
pub const TIMELIB_FORMAT_ALLOW_EXTRA_CHARACTERS: _timelib_format_specifier_code = 0;
pub type timelib_format_specifier_code = _timelib_format_specifier_code;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_format_specifier {
    pub specifier: ::core::ffi::c_char,
    pub code: timelib_format_specifier_code,
}
pub type timelib_format_specifier = _timelib_format_specifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_format_config {
    pub format_map: *const timelib_format_specifier,
    pub prefix_char: ::core::ffi::c_char,
}
pub type timelib_format_config = _timelib_format_config;
pub type timelib_tz_get_wrapper = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        *const timelib_tzdb,
        *mut ::core::ffi::c_int,
    ) -> *mut timelib_tzinfo,
>;
pub type Scanner = _Scanner;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Scanner {
    pub fd: ::core::ffi::c_int,
    pub lim: *mut uchar,
    pub str_0: *mut uchar,
    pub ptr: *mut uchar,
    pub cur: *mut uchar,
    pub tok: *mut uchar,
    pub pos: *mut uchar,
    pub line: ::core::ffi::c_uint,
    pub len: ::core::ffi::c_uint,
    pub errors: *mut timelib_error_container,
    pub time: *mut timelib_time,
    pub tzdb: *const timelib_tzdb,
    pub scan_cursor: *mut uchar,
    pub scan_yych: uchar,
    pub scan_yyaccept: ::core::ffi::c_uint,
    pub scan_str: *mut ::core::ffi::c_char,
    pub scan_ptr: *const ::core::ffi::c_char,
}
pub type uchar = ::core::ffi::c_uchar;
pub const _ISspace: C2RustUnnamed_4 = 8192;
pub const _ISdigit: C2RustUnnamed_4 = 2048;
pub type timelib_lookup_table = _timelib_lookup_table;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_lookup_table {
    pub name: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_int,
    pub value: ::core::ffi::c_int,
}
pub type timelib_relunit = _timelib_relunit;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_relunit {
    pub name: *const ::core::ffi::c_char,
    pub unit: ::core::ffi::c_int,
    pub multiplier: ::core::ffi::c_int,
}
pub type C2RustUnnamed_4 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_4 = 8;
pub const _ISpunct: C2RustUnnamed_4 = 4;
pub const _IScntrl: C2RustUnnamed_4 = 2;
pub const _ISblank: C2RustUnnamed_4 = 1;
pub const _ISgraph: C2RustUnnamed_4 = 32768;
pub const _ISprint: C2RustUnnamed_4 = 16384;
pub const _ISxdigit: C2RustUnnamed_4 = 4096;
pub const _ISalpha: C2RustUnnamed_4 = 1024;
pub const _ISlower: C2RustUnnamed_4 = 512;
pub const _ISupper: C2RustUnnamed_4 = 256;
pub const TIMELIB_WARN_INVALID_TIME: ::core::ffi::c_int = 0x102 as ::core::ffi::c_int;
pub const TIMELIB_WARN_INVALID_DATE: ::core::ffi::c_int = 0x103 as ::core::ffi::c_int;
pub const TIMELIB_WARN_TRAILING_DATA: ::core::ffi::c_int = 0x11a as ::core::ffi::c_int;
pub const TIMELIB_ERR_TZID_NOT_FOUND: ::core::ffi::c_int = 0x202 as ::core::ffi::c_int;
pub const TIMELIB_ERR_EMPTY_STRING: ::core::ffi::c_int = 0x206 as ::core::ffi::c_int;
pub const TIMELIB_ERR_UNEXPECTED_DATA: ::core::ffi::c_int = 0x207 as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_TEXTUAL_DAY: ::core::ffi::c_int = 0x208 as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_TWO_DIGIT_DAY: ::core::ffi::c_int = 0x209 as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_THREE_DIGIT_DAY_OF_YEAR: ::core::ffi::c_int = 0x20a
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_TWO_DIGIT_MONTH: ::core::ffi::c_int = 0x20b
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_TEXTUAL_MONTH: ::core::ffi::c_int = 0x20c as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_TWO_DIGIT_YEAR: ::core::ffi::c_int = 0x20d
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_FOUR_DIGIT_YEAR: ::core::ffi::c_int = 0x20e
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_TWO_DIGIT_HOUR: ::core::ffi::c_int = 0x20f
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_HOUR_LARGER_THAN_12: ::core::ffi::c_int = 0x210
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_MERIDIAN_BEFORE_HOUR: ::core::ffi::c_int = 0x211
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_MERIDIAN: ::core::ffi::c_int = 0x212 as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_TWO_DIGIT_MINUTE: ::core::ffi::c_int = 0x213
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_TWO_DIGIT_SECOND: ::core::ffi::c_int = 0x214
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_SIX_DIGIT_MICROSECOND: ::core::ffi::c_int = 0x215
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_SEP_SYMBOL: ::core::ffi::c_int = 0x216 as ::core::ffi::c_int;
pub const TIMELIB_ERR_EXPECTED_ESCAPE_CHAR: ::core::ffi::c_int = 0x217
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_ESCAPED_CHAR: ::core::ffi::c_int = 0x218 as ::core::ffi::c_int;
pub const TIMELIB_ERR_WRONG_FORMAT_SEP: ::core::ffi::c_int = 0x219 as ::core::ffi::c_int;
pub const TIMELIB_ERR_TRAILING_DATA: ::core::ffi::c_int = 0x21a as ::core::ffi::c_int;
pub const TIMELIB_ERR_DATA_MISSING: ::core::ffi::c_int = 0x21b as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_THREE_DIGIT_MILLISECOND: ::core::ffi::c_int = 0x21c
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_FOUR_DIGIT_YEAR_ISO: ::core::ffi::c_int = 0x21d
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_TWO_DIGIT_WEEK: ::core::ffi::c_int = 0x21e
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_INVALID_WEEK: ::core::ffi::c_int = 0x21f as ::core::ffi::c_int;
pub const TIMELIB_ERR_NO_DAY_OF_WEEK: ::core::ffi::c_int = 0x220 as ::core::ffi::c_int;
pub const TIMELIB_ERR_INVALID_DAY_OF_WEEK: ::core::ffi::c_int = 0x221
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_INVALID_TZ_OFFSET: ::core::ffi::c_int = 0x223
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_FORMAT_LITERAL_MISMATCH: ::core::ffi::c_int = 0x224
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_MIX_ISO_WITH_NATURAL: ::core::ffi::c_int = 0x225
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_NUMBER_OUT_OF_RANGE: ::core::ffi::c_int = 0x226
    as ::core::ffi::c_int;
pub const TIMELIB_ZONETYPE_OFFSET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TIMELIB_OVERRIDE_TIME: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const TIMELIB_NO_CLONE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const TIMELIB_UNSET: ::core::ffi::c_int = -(9999999 as ::core::ffi::c_int);
pub const TIMELIB_SECOND: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TIMELIB_MINUTE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const TIMELIB_HOUR: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const TIMELIB_DAY: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const TIMELIB_MONTH: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const TIMELIB_YEAR: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const TIMELIB_WEEKDAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const TIMELIB_SPECIAL: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const TIMELIB_MICROSEC: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const TIMELIB_SPECIAL_WEEKDAY: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const EOI: ::core::ffi::c_int = 257 as ::core::ffi::c_int;
pub const TIMELIB_MAX_ERRORS: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
static mut timelib_timezone_lookup: [timelib_tz_lookup_table; 1128] = [
    _timelib_tz_lookup_table {
        name: b"acdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 37800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Adelaide\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 37800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Broken_Hill\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 37800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Darwin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 37800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/North\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 37800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/South\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 37800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Yancowinna\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 34200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Adelaide\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 34200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Broken_Hill\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 34200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Darwin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 34200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/North\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 34200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/South\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"acst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 34200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Yancowinna\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"addt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(7200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Goose_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"addt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(7200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Pangnirtung\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Halifax\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Barbados\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Blanc-Sablon\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Glace_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Goose_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Martinique\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Moncton\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Pangnirtung\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Thule\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Bermuda\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Atlantic\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Melbourne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/Macquarie\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/ACT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Brisbane\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Canberra\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Currie\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Hobart\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Lindeman\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/NSW\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Queensland\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Sydney\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Tasmania\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aedt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Victoria\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Melbourne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/Macquarie\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/ACT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Brisbane\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Canberra\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Currie\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Hobart\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/LHI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Lindeman\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Lord_Howe\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/NSW\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Queensland\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Sydney\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Tasmania\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"aest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Victoria\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ahdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ahst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ahst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Adak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ahst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Juneau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Metlakatla\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Sitka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yakutat\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Juneau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Metlakatla\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Sitka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yakutat\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"amt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(13840 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Asuncion\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"amt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 1172 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Amsterdam\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"amt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5692 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Athens\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"apt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Halifax\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"apt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Blanc-Sablon\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"apt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Glace_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"apt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Moncton\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"apt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Pangnirtung\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"apt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Puerto_Rico\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"apt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Atlantic\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"apt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Anguilla\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Antigua\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Aruba\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Barbados\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Blanc-Sablon\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Curacao\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dominica\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Glace_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Goose_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Grand_Turk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Grenada\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Guadeloupe\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Halifax\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kralendijk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Lower_Princes\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Marigot\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Martinique\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Miquelon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Moncton\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Montserrat\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Pangnirtung\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Port_of_Spain\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Puerto_Rico\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santo_Domingo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Barthelemy\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Kitts\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Lucia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Thomas\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Vincent\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Thule\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Tortola\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Virgin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Bermuda\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Atlantic\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Perth\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/West\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Perth\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/West\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Halifax\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Blanc-Sablon\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Glace_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Moncton\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Pangnirtung\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Puerto_Rico\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Atlantic\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"awt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/London\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Belfast\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Gibraltar\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Guernsey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Isle_of_Man\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Jersey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"GB\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Adak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14309 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Barbados\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 6264 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tiraspol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(17776 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Bogota\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10656 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Baghdad\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 24124 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Bangkok\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 24124 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Phnom_Penh\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 24124 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Vientiane\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 25632 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Jakarta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 6264 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Bucharest\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 6264 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Chisinau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/London\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/London\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(12756 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/La_Paz\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Adak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Belfast\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Guernsey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Isle_of_Man\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Jersey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"GB\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Belfast\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Dublin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Gibraltar\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Guernsey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Isle_of_Man\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Jersey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"GB\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 34200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Australia/Adelaide\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Juba\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Khartoum\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Khartoum\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Blantyre\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Bujumbura\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Gaborone\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Harare\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Juba\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Kigali\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Lubumbashi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Lusaka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Maputo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Windhoek\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Rankin_Inlet\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Resolute\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Chicago\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Shanghai\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Havana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atikokan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Bahia_Banderas\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Belize\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cambridge_Bay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cancun\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Chihuahua\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Coral_Harbour\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Costa_Rica\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/El_Salvador\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Wayne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Guatemala\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Knox\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Marengo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Petersburg\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Tell_City\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vevay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vincennes\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Winamac\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Iqaluit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Louisville\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Monticello\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Knox_IN\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Louisville\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Managua\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Matamoros\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Menominee\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Merida\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Mexico_City\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Monterrey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Beulah\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Center\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/New_Salem\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Ojinaga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Pangnirtung\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Rainy_River\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Rankin_Inlet\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Resolute\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Tegucigalpa\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Winnipeg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Central\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/General\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Chongqing\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Chungking\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Harbin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Macao\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Macau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Taipei\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"PRC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"ROC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cemt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Berlin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Berlin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kaliningrad\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Algiers\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Ceuta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Tripoli\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Tunis\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Arctic/Longyearbyen\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Jan_Mayen\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Amsterdam\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Andorra\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Athens\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Belgrade\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Bratislava\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Brussels\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Budapest\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Busingen\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Chisinau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Copenhagen\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Gibraltar\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kaliningrad\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kiev\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Lisbon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Ljubljana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Luxembourg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Madrid\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Malta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Minsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Monaco\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Oslo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Paris\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Podgorica\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Prague\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Riga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Rome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/San_Marino\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Sarajevo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Simferopol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Skopje\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Sofia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Stockholm\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tallinn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tirane\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tiraspol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Uzhgorod\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vaduz\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vatican\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vienna\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vilnius\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Warsaw\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zagreb\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zaporozhye\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zurich\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Berlin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kaliningrad\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Algiers\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Ceuta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Tripoli\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Tunis\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Arctic/Longyearbyen\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Jan_Mayen\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Amsterdam\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Andorra\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Athens\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Belgrade\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Bratislava\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Brussels\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Budapest\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Busingen\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Chisinau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Copenhagen\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Gibraltar\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kaliningrad\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kiev\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Lisbon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Ljubljana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Luxembourg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Madrid\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Malta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Minsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Monaco\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Oslo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Paris\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Podgorica\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Prague\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Riga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Rome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/San_Marino\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Sarajevo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Simferopol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Skopje\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Sofia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Stockholm\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tallinn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tirane\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tiraspol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Uzhgorod\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vaduz\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vatican\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vienna\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vilnius\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Warsaw\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zagreb\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zaporozhye\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zurich\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/Buenos_Aires\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/Catamarca\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/ComodRivadavia\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/Cordoba\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/Jujuy\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/La_Rioja\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/Mendoza\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/Rio_Gallegos\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/Salta\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/San_Juan\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/San_Luis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/Tucuman\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Argentina/Ushuaia\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Buenos_Aires\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Catamarca\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cordoba\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Jujuy\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Mendoza\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(15408 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Rosario\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(16060 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Caracas\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(16356 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/La_Paz\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(19176 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cayman\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(19176 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Panama\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 6900 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Chisinau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 6900 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tiraspol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Chicago\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atikokan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Coral_Harbour\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Wayne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Knox\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Marengo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Petersburg\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Tell_City\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vevay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vincennes\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Winamac\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Louisville\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Monticello\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Knox_IN\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Louisville\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Menominee\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Rainy_River\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Winnipeg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Central\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Chicago\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Havana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atikokan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Bahia_Banderas\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Belize\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cambridge_Bay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cancun\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Chihuahua\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Coral_Harbour\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Costa_Rica\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Detroit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/El_Salvador\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Wayne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Guatemala\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Hermosillo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Knox\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Marengo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Petersburg\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Tell_City\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vevay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vincennes\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Winamac\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Iqaluit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Louisville\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Monticello\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Knox_IN\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Louisville\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Managua\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Matamoros\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Mazatlan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Menominee\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Merida\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Mexico_City\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Monterrey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Beulah\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Center\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/New_Salem\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Ojinaga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Pangnirtung\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Rainy_River\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Rankin_Inlet\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Regina\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Resolute\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Swift_Current\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Tegucigalpa\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Thunder_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Winnipeg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Central\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Saskatchewan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/BajaSur\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/General\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Chongqing\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Chungking\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Harbin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Macao\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Macau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Shanghai\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Taipei\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"PRC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"ROC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Chicago\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atikokan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Coral_Harbour\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Wayne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Knox\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Marengo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Petersburg\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Tell_City\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vevay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vincennes\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Winamac\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Louisville\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Monticello\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Knox_IN\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Louisville\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Menominee\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Mexico_City\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Rainy_River\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Winnipeg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Central\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/General\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"chst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Guam\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"chst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Saipan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"dmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(1521 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Europe/Dublin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Addis_Ababa\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Khartoum\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Asmara\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Asmera\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Dar_es_Salaam\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Djibouti\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Juba\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Kampala\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Mogadishu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Nairobi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Indian/Antananarivo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Indian/Comoro\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Indian/Mayotte\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Iqaluit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/New_York\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cancun\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Detroit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Wayne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Grand_Turk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Marengo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Petersburg\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Tell_City\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vevay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vincennes\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Winamac\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Iqaluit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Jamaica\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Louisville\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Monticello\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Louisville\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Montreal\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nassau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nipigon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Pangnirtung\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Port-au-Prince\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santo_Domingo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Thunder_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Toronto\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Eastern\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Helsinki\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Cairo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Amman\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Beirut\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Damascus\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Famagusta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Gaza\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Hebron\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Istanbul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Nicosia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Athens\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Bucharest\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Chisinau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Istanbul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kaliningrad\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kiev\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Mariehamn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Minsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Nicosia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Riga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Simferopol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Sofia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tallinn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tiraspol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Uzhgorod\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vilnius\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Warsaw\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zaporozhye\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Helsinki\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Cairo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Tripoli\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Amman\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Beirut\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Damascus\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Famagusta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Gaza\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Hebron\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Istanbul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Nicosia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Athens\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Bucharest\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Chisinau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Istanbul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kaliningrad\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kiev\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Mariehamn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Minsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Nicosia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Riga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Simferopol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Sofia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tallinn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tiraspol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Uzhgorod\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vilnius\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Warsaw\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zaporozhye\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"emt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(26248 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Chile/EasterIsland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"emt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(26248 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Easter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ept\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/New_York\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ept\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Detroit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ept\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Iqaluit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ept\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Montreal\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ept\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nipigon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ept\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Thunder_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ept\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Toronto\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ept\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Eastern\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/New_York\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atikokan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cambridge_Bay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cancun\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cayman\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Chicago\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Coral_Harbour\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Detroit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Wayne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Grand_Turk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Knox\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Marengo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Petersburg\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Tell_City\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vevay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Vincennes\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indiana/Winamac\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Indianapolis\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Iqaluit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Jamaica\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Louisville\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Kentucky/Monticello\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Knox_IN\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Louisville\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Managua\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Menominee\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Merida\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Moncton\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Montreal\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nassau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nipigon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Panama\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Pangnirtung\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Port-au-Prince\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Rankin_Inlet\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Resolute\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santo_Domingo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Thunder_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Toronto\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Eastern\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ewt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/New_York\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ewt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Detroit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ewt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Iqaluit\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ewt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Montreal\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ewt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nipigon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ewt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Thunder_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ewt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Toronto\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ewt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Eastern\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ffmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14660 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Martinique\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"fmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(4056 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Madeira\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Guam\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Saipan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Abidjan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Accra\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Bamako\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Banjul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Bissau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Conakry\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Dakar\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Freetown\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Lome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Monrovia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Nouakchott\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Ouagadougou\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Sao_Tome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Timbuktu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"America/Danmarkshavn\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Reykjavik\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/St_Helena\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Etc/GMT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Etc/Greenwich\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Belfast\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Dublin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Gibraltar\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Guernsey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Isle_of_Man\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Jersey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/London\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"GB\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Bratislava\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Dublin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Prague\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Guam\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Saipan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(34200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Honolulu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Adak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(34200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Johnston\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hkst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Hong_Kong\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hkt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Hong_Kong\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hkt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 30600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Hong_Kong\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(19776 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Havana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(6872 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Azores\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 21200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Dacca\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 21200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Dhaka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5989 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Helsinki\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5989 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Mariehamn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(34200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Honolulu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(34200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Johnston\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Honolulu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(37800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Honolulu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Adak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Johnston\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(37800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Johnston\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(34200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Honolulu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(34200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Johnston\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"iddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Jerusalem\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"iddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Tel_Aviv\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"idt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Jerusalem\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"idt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Gaza\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"idt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Hebron\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"idt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Tel_Aviv\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"imt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 25025 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Irkutsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"imt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7016 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Istanbul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"imt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7016 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Istanbul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Jerusalem\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 19800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Calcutta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 19800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Kolkata\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 2079 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Dublin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Dublin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Dublin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Gaza\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Hebron\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Tel_Aviv\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Tokyo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 8440 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Jerusalem\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 8440 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Tel_Aviv\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Tokyo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Hong_Kong\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Manila\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Pyongyang\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Seoul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Taipei\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"ROC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"ROK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Seoul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 34200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Seoul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 34200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"ROK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"ROK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5736 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vilnius\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18430 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Grand_Turk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18430 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Jamaica\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7324 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kiev\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 30600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Seoul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Pyongyang\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Seoul\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 30600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Pyongyang\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 30600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"ROK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"kst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"ROK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"lst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 9394 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Riga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cambridge_Bay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yellowknife\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 16279 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Denver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Bahia_Banderas\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Boise\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cambridge_Bay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Chihuahua\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Edmonton\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Hermosillo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Inuvik\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Mazatlan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Beulah\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Center\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/New_Salem\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Ojinaga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Phoenix\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Regina\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Shiprock\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Swift_Current\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yellowknife\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Mountain\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Saskatchewan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/BajaSur\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"MET\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"met\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"MET\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 9017 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 9079 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(13491 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Montevideo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(20712 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Managua\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(2588 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Africa/Monrovia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(2670 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Africa/Monrovia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 17640 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Indian/Maldives\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 19172 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Colombo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 19270 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Calcutta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 19270 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Kolkata\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28656 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Makassar\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28656 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Ujung_Pandang\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 6600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Minsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Denver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Boise\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cambridge_Bay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Edmonton\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Beulah\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Center\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/New_Salem\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Regina\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Shiprock\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Swift_Current\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yellowknife\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Mountain\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mpt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Saskatchewan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Chisinau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kaliningrad\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kiev\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Minsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Riga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Simferopol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tallinn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tiraspol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Uzhgorod\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vilnius\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zaporozhye\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Chisinau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kaliningrad\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Kiev\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Minsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Riga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Simferopol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tallinn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tiraspol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Uzhgorod\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vilnius\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Zaporozhye\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Simferopol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Denver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Bahia_Banderas\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Boise\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cambridge_Bay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Chihuahua\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Creston\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson_Creek\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Edmonton\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Ensenada\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Nelson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Hermosillo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Inuvik\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Mazatlan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Mexico_City\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Beulah\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Center\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/New_Salem\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Ojinaga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Phoenix\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Regina\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santa_Isabel\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Shiprock\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Swift_Current\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Tijuana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yellowknife\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Mountain\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Saskatchewan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/BajaNorte\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/BajaSur\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/General\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 12679 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Denver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Boise\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Cambridge_Bay\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Edmonton\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Beulah\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/Center\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/North_Dakota/New_Salem\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Phoenix\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Regina\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Shiprock\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Swift_Current\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yellowknife\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Mountain\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Saskatchewan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(5400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Johns\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(5400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Newfoundland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ndt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9052 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Johns\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ndt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Johns\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ndt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Goose_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ndt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Newfoundland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ndt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9052 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Goose_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ndt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9052 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Newfoundland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"npt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Johns\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"npt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Adak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"npt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"npt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"npt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Goose_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"npt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Newfoundland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(12600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Johns\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(12652 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Johns\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 4772 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Amsterdam\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(12600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Goose_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(12600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Newfoundland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(12652 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Goose_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(12652 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Newfoundland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Adak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/St_Johns\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Adak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Atka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Goose_Bay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(9000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Newfoundland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 46800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Auckland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 46800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/McMurdo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 46800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/South_Pole\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 46800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"NZ\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 41400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Auckland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 41400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/McMurdo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 41400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/South_Pole\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 41400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"NZ\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 43200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Auckland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 43200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Auckland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 45000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Auckland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 43200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/McMurdo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 43200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/South_Pole\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 43200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"NZ\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 43200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/McMurdo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 43200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/South_Pole\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 43200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"NZ\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 45000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/McMurdo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 45000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Antarctica/South_Pole\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 45000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"NZ\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Inuvik\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Los_Angeles\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Boise\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson_Creek\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Ensenada\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Nelson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Juneau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Metlakatla\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santa_Isabel\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Sitka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Tijuana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Vancouver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Whitehorse\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Pacific\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Yukon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/BajaNorte\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Manila\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pkst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 21600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Karachi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pkt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 18000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Karachi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"plmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 25590 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Ho_Chi_Minh\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"plmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 25590 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Saigon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(13236 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Paramaribo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(13252 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Paramaribo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 13505 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Yekaterinburg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 26240 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Pontianak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 561 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Algiers\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 561 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Tunis\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 561 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Monaco\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 561 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Paris\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(17340 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Port-au-Prince\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Los_Angeles\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson_Creek\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Ensenada\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Nelson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Juneau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Metlakatla\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santa_Isabel\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Sitka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Tijuana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Vancouver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Pacific\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ppt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/BajaNorte\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Los_Angeles\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Bahia_Banderas\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Boise\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Creston\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson_Creek\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Ensenada\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Nelson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Hermosillo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Inuvik\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Juneau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Mazatlan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Metlakatla\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santa_Isabel\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Sitka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Tijuana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Vancouver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Whitehorse\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Pacific\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Yukon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/BajaNorte\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/BajaSur\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Manila\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Los_Angeles\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson_Creek\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Ensenada\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Fort_Nelson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Juneau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Metlakatla\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santa_Isabel\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Sitka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Tijuana\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Vancouver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Pacific\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pwt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Mexico/BajaNorte\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"qmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18840 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Guayaquil\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"rmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5794 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Riga\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"rmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 23087 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Rangoon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"rmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 23087 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Yangon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Johannesburg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Johannesburg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Johannesburg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Maseru\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Mbabane\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Windhoek\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Maseru\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Mbabane\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Maseru\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Mbabane\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Windhoek\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sdmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(16800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santo_Domingo\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sjmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(20173 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Costa_Rica\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"smt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(13884 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Stanley\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"smt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(16966 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Punta_Arenas\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"smt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(16966 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Santiago\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"smt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(16966 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Chile/Continental\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"smt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 24925 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Kuala_Lumpur\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"smt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 24925 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Singapore\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"smt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 8160 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Simferopol\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Samoa\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Midway\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"sst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Pago_Pago\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"tbmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10751 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Tbilisi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"tmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 12344 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Tehran\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"tmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5940 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Tallinn\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"uct\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Etc/UCT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"utc\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Etc/Universal\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"utc\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Etc/UTC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"utc\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Etc/Zulu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"utc\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"UTC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"utc\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"UTC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Windhoek\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Ndjamena\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Brazzaville\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Bangui\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Douala\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Kinshasa\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Lagos\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Libreville\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Luanda\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Malabo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Ndjamena\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Niamey\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Porto-Novo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Sao_Tome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Windhoek\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wemt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Lisbon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wemt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Madrid\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wemt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Monaco\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wemt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Paris\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Paris\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Luxembourg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Algiers\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Ceuta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Canary\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Faeroe\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Faroe\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Madeira\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Brussels\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Lisbon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Luxembourg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Madrid\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"west\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Monaco\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Paris\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Luxembourg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Algiers\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Africa/Ceuta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Azores\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Canary\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Faeroe\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Faroe\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Madeira\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Andorra\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Brussels\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Lisbon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Luxembourg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Madrid\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Monaco\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wib\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 25200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Jakarta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wib\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 25200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Pontianak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wita\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Makassar\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wita\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Pontianak\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wita\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Ujung_Pandang\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wit\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Asia/Jayapura\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5040 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Vilnius\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"wmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 5040 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"Europe/Warsaw\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Whitehorse\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yddt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Yukon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ydt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ydt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Juneau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ydt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Whitehorse\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ydt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yakutat\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ydt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Yukon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ypt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ypt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Whitehorse\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ypt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yakutat\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ypt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Yukon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Juneau\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Nome\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Sitka\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Whitehorse\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yakutat\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Yukon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ywt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Dawson\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ywt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Whitehorse\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ywt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"America/Yakutat\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ywt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: b"Canada/Yukon\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"a\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 3600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"b\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 7200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"c\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 10800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"d\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 14400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"e\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 18000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"f\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 21600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"g\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 25200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"h\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 28800 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"i\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 32400 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"k\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 36000 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"l\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 39600 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"m\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 43200 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"n\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(3600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"o\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(7200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"p\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(10800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"q\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(14400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"r\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(18000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"s\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(21600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"t\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(25200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"u\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(28800 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"v\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(32400 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"w\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(36000 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"x\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(39600 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"y\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: -(43200 as ::core::ffi::c_int) as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: b"z\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    _timelib_tz_lookup_table {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
static mut timelib_timezone_fallbackmap: [timelib_tz_lookup_table; 43] = [
    _timelib_tz_lookup_table {
        name: b"sst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(660 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Apia\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"hst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(600 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Honolulu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(540 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"akdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (-(480 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Anchorage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(480 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Los_Angeles\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (-(420 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Los_Angeles\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(420 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Denver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"mdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (-(360 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Denver\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(360 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Chicago\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (-(300 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Chicago\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(300 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/New_York\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"vet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(270 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Caracas\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"edt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (-(240 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/New_York\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(240 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Halifax\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"adt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (-(180 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Halifax\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"brt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(180 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Sao_Paulo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"brst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (-(120 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"America/Sao_Paulo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"azost\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (-(60 as ::core::ffi::c_int) * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Azores\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"azodt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (0 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Atlantic/Azores\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gmt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (0 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Europe/London\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"bst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (60 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Europe/London\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (60 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Europe/Paris\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (120 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Europe/Paris\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eet\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (120 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Europe/Helsinki\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"eest\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (180 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Europe/Helsinki\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msk\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (180 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"msd\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (240 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Europe/Moscow\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"gst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (240 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Dubai\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"pkt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (300 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Karachi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"ist\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (330 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Kolkata\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"npt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (345 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Katmandu\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"yekt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (360 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Yekaterinburg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"novst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (420 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Novosibirsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"krat\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (420 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Krasnoyarsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (480 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Shanghai\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"krast\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (480 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Krasnoyarsk\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"jst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (540 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Asia/Tokyo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (600 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Australia/Melbourne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"cst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (630 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Australia/Adelaide\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"est\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (660 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Australia/Melbourne\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzst\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: (720 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Auckland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: b"nzdt\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 1 as ::core::ffi::c_int,
        gmtoffset: (780 as ::core::ffi::c_int * 60 as ::core::ffi::c_int)
            as ::core::ffi::c_float,
        full_tz_name: b"Pacific/Auckland\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _timelib_tz_lookup_table {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
static mut timelib_timezone_utc: [timelib_tz_lookup_table; 1] = [
    _timelib_tz_lookup_table {
        name: b"utc\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        gmtoffset: 0 as ::core::ffi::c_int as ::core::ffi::c_float,
        full_tz_name: b"UTC\0" as *const u8 as *const ::core::ffi::c_char,
    },
];
static mut timelib_relunit_lookup: [timelib_relunit; 58] = [
    _timelib_relunit {
        name: b"ms\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1000 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"msec\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1000 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"msecs\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1000 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"millisecond\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1000 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"milliseconds\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1000 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"\xC2\xB5s\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"usec\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"usecs\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"\xC2\xB5sec\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"\xC2\xB5secs\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"microsecond\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"microseconds\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MICROSEC,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"sec\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_SECOND,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"secs\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_SECOND,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"second\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_SECOND,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"seconds\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_SECOND,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"min\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MINUTE,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"mins\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MINUTE,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"minute\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MINUTE,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"minutes\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MINUTE,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"hour\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_HOUR,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"hours\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_HOUR,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"day\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_DAY,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"days\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_DAY,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"week\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_DAY,
        multiplier: 7 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"weeks\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_DAY,
        multiplier: 7 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"fortnight\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_DAY,
        multiplier: 14 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"fortnights\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_DAY,
        multiplier: 14 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"forthnight\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_DAY,
        multiplier: 14 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"forthnights\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_DAY,
        multiplier: 14 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"month\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MONTH,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"months\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_MONTH,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"year\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_YEAR,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"years\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_YEAR,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"mondays\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"monday\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"mon\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 1 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"tuesdays\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 2 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"tuesday\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 2 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"tue\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 2 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"wednesdays\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 3 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"wednesday\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 3 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"wed\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 3 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"thursdays\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 4 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"thursday\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 4 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"thu\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 4 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"fridays\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 5 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"friday\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 5 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"fri\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 5 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"saturdays\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 6 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"saturday\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 6 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"sat\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 6 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"sundays\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 0 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"sunday\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 0 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"sun\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_WEEKDAY,
        multiplier: 0 as ::core::ffi::c_int,
    },
    _timelib_relunit {
        name: b"weekday\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_SPECIAL,
        multiplier: TIMELIB_SPECIAL_WEEKDAY,
    },
    _timelib_relunit {
        name: b"weekdays\0" as *const u8 as *const ::core::ffi::c_char,
        unit: TIMELIB_SPECIAL,
        multiplier: TIMELIB_SPECIAL_WEEKDAY,
    },
    _timelib_relunit {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        unit: 0 as ::core::ffi::c_int,
        multiplier: 0 as ::core::ffi::c_int,
    },
];
static mut timelib_month_lookup: [timelib_lookup_table; 38] = [
    _timelib_lookup_table {
        name: b"jan\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 1 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"feb\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 2 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"mar\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 3 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"apr\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 4 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"may\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 5 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"jun\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 6 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"jul\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 7 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"aug\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 8 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"sep\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 9 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"sept\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 9 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"oct\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 10 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"nov\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 11 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"dec\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 12 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"i\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 1 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"ii\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 2 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"iii\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 3 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"iv\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 4 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"v\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 5 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"vi\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 6 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"vii\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 7 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"viii\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 8 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"ix\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 9 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"x\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 10 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"xi\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 11 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"xii\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 12 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"january\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 1 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"february\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 2 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"march\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 3 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"april\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 4 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"may\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 5 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"june\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 6 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"july\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 7 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"august\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 8 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"september\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 9 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"october\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 10 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"november\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 11 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: b"december\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: 0 as ::core::ffi::c_int,
        value: 12 as ::core::ffi::c_int,
    },
    _timelib_lookup_table {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_int,
        value: 0 as ::core::ffi::c_int,
    },
];
unsafe extern "C" fn alloc_error_message(
    mut messages: *mut *mut timelib_error_message,
    mut count: *mut ::core::ffi::c_int,
) -> *mut timelib_error_message {
    let mut is_pow2: ::core::ffi::c_int = (*count & *count - 1 as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let mut current_block_1: u64;
    if php_zend_type_core::value_is_nonzero(is_pow2) {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 14916268686031723178;
    }
    match current_block_1 {
        792017965103506125 => {
            let mut alloc_size: size_t = (if *count != 0 {
                *count * 2 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) as size_t;
            *messages = _erealloc(
                *messages as *mut ::core::ffi::c_void,
                alloc_size
                    .wrapping_mul(
                        ::core::mem::size_of::<timelib_error_message>() as size_t,
                    ),
            ) as *mut timelib_error_message;
        }
        _ => {}
    }
    let fresh0 = *count;
    *count = *count + 1;
    return (*messages).offset(fresh0 as isize);
}
unsafe extern "C" fn add_warning(
    mut s: *mut Scanner,
    mut error_code: ::core::ffi::c_int,
    mut error: *const ::core::ffi::c_char,
) {
    let mut current_block_1: u64;
    if (*(*s).errors).warning_count >= TIMELIB_MAX_ERRORS {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 16668937799742929182;
    }
    match current_block_1 {
        16668937799742929182 => {}
        _ => return,
    }
    let mut message: *mut timelib_error_message = alloc_error_message(
        &raw mut (*(*s).errors).warning_messages,
        &raw mut (*(*s).errors).warning_count,
    );
    (*message).error_code = error_code;
    (*message).position = (if php_zend_type_core::ptr_is_present((*s).tok.is_null()) {
        (*s).tok.offset_from((*s).str_0) as ::core::ffi::c_long
    } else {
        0 as ::core::ffi::c_long
    }) as ::core::ffi::c_int;
    (*message).character = (if php_zend_type_core::ptr_is_present((*s).tok.is_null()) {
        *(*s).tok as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_char;
    (*message).message = _estrdup(error);
}
unsafe extern "C" fn add_error(
    mut s: *mut Scanner,
    mut error_code: ::core::ffi::c_int,
    mut error: *const ::core::ffi::c_char,
) {
    let mut current_block_1: u64;
    if (*(*s).errors).error_count >= TIMELIB_MAX_ERRORS {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 16668937799742929182;
    }
    match current_block_1 {
        16668937799742929182 => {}
        _ => return,
    }
    let mut message: *mut timelib_error_message = alloc_error_message(
        &raw mut (*(*s).errors).error_messages,
        &raw mut (*(*s).errors).error_count,
    );
    (*message).error_code = error_code;
    (*message).position = (if php_zend_type_core::ptr_is_present((*s).tok.is_null()) {
        (*s).tok.offset_from((*s).str_0) as ::core::ffi::c_long
    } else {
        0 as ::core::ffi::c_long
    }) as ::core::ffi::c_int;
    (*message).character = (if php_zend_type_core::ptr_is_present((*s).tok.is_null()) {
        *(*s).tok as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_char;
    (*message).message = _estrdup(error);
}
unsafe extern "C" fn add_pbf_warning(
    mut s: *mut Scanner,
    mut error_code: ::core::ffi::c_int,
    mut error: *const ::core::ffi::c_char,
    mut sptr: *const ::core::ffi::c_char,
    mut cptr: *const ::core::ffi::c_char,
) {
    let mut current_block_1: u64;
    if (*(*s).errors).warning_count >= TIMELIB_MAX_ERRORS {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 16668937799742929182;
    }
    match current_block_1 {
        16668937799742929182 => {}
        _ => return,
    }
    let mut message: *mut timelib_error_message = alloc_error_message(
        &raw mut (*(*s).errors).warning_messages,
        &raw mut (*(*s).errors).warning_count,
    );
    (*message).error_code = error_code;
    (*message).position = cptr.offset_from(sptr) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    (*message).character = *cptr;
    (*message).message = _estrdup(error);
}
unsafe extern "C" fn add_pbf_error(
    mut s: *mut Scanner,
    mut error_code: ::core::ffi::c_int,
    mut error: *const ::core::ffi::c_char,
    mut sptr: *const ::core::ffi::c_char,
    mut cptr: *const ::core::ffi::c_char,
) {
    let mut current_block_1: u64;
    if (*(*s).errors).error_count >= TIMELIB_MAX_ERRORS {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 16668937799742929182;
    }
    match current_block_1 {
        16668937799742929182 => {}
        _ => return,
    }
    let mut message: *mut timelib_error_message = alloc_error_message(
        &raw mut (*(*s).errors).error_messages,
        &raw mut (*(*s).errors).error_count,
    );
    (*message).error_code = error_code;
    (*message).position = cptr.offset_from(sptr) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    (*message).character = *cptr;
    (*message).message = _estrdup(error);
}
unsafe extern "C" fn timelib_meridian_with_check(
    mut ptr: *mut *const ::core::ffi::c_char,
    mut h: timelib_sll,
) -> timelib_sll {
    let mut retval: timelib_sll = 0 as timelib_sll;
    while **ptr as ::core::ffi::c_int != 0
        && strchr(
                b"AaPp\0" as *const u8 as *const ::core::ffi::c_char,
                **ptr as ::core::ffi::c_int,
            )
            .is_null()
    {
        *ptr = (*ptr).offset(1);
    }
    let mut current_block_4: u64;
    if **ptr == 0 {
        current_block_4 = 12675440807659640239;
    } else {
        current_block_4 = 715039052867723359;
    }
    match current_block_4 {
        715039052867723359 => {}
        _ => return TIMELIB_UNSET as timelib_sll,
    }
    let mut current_block_12: u64;
    if **ptr as ::core::ffi::c_int == 'a' as i32
        || **ptr as ::core::ffi::c_int == 'A' as i32
    {
        current_block_12 = 7095457783677275021;
    } else {
        current_block_12 = 15240798224410183470;
    }
    match current_block_12 {
        15240798224410183470 => {
            let mut current_block_11: u64;
            if h != 12 as timelib_sll {
                current_block_11 = 5720623009719927633;
            } else {
                current_block_11 = 2868539653012386629;
            }
            match current_block_11 {
                5720623009719927633 => {
                    retval = 12 as timelib_sll;
                }
                _ => {}
            }
        }
        _ => {
            let mut current_block_7: u64;
            if h == 12 as timelib_sll {
                current_block_7 = 11875828834189669668;
            } else {
                current_block_7 = 7815301370352969686;
            }
            match current_block_7 {
                11875828834189669668 => {
                    retval = -(12 as ::core::ffi::c_int) as timelib_sll;
                }
                _ => {}
            }
        }
    }
    *ptr = (*ptr).offset(1);
    let mut current_block_29: u64;
    if **ptr as ::core::ffi::c_int == '.' as i32 {
        current_block_29 = 1856101646708284338;
    } else {
        current_block_29 = 2979737022853876585;
    }
    match current_block_29 {
        2979737022853876585 => {
            let mut current_block_28: u64;
            if **ptr as ::core::ffi::c_int == 'm' as i32
                || **ptr as ::core::ffi::c_int == 'M' as i32
            {
                current_block_28 = 2838571290723028321;
            } else {
                current_block_28 = 13797916685926291137;
            }
            match current_block_28 {
                13797916685926291137 => return TIMELIB_UNSET as timelib_sll,
                _ => {
                    *ptr = (*ptr).offset(1);
                }
            }
        }
        _ => {
            *ptr = (*ptr).offset(1);
            let mut current_block_17: u64;
            if **ptr as ::core::ffi::c_int != 'm' as i32
                && **ptr as ::core::ffi::c_int != 'M' as i32
            {
                current_block_17 = 3512920355445576850;
            } else {
                current_block_17 = 7976072742316086414;
            }
            match current_block_17 {
                7976072742316086414 => {}
                _ => return TIMELIB_UNSET as timelib_sll,
            }
            *ptr = (*ptr).offset(1);
            let mut current_block_21: u64;
            if **ptr as ::core::ffi::c_int != '.' as i32 {
                current_block_21 = 7149356873433890176;
            } else {
                current_block_21 = 8457315219000651999;
            }
            match current_block_21 {
                8457315219000651999 => {}
                _ => return TIMELIB_UNSET as timelib_sll,
            }
            *ptr = (*ptr).offset(1);
        }
    }
    return retval;
}
unsafe extern "C" fn timelib_get_nr_ex(
    mut ptr: *mut *const ::core::ffi::c_char,
    mut max_length: ::core::ffi::c_int,
    mut scanned_length: *mut ::core::ffi::c_int,
) -> timelib_sll {
    let mut begin: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_nr: timelib_sll = TIMELIB_UNSET as timelib_sll;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while (**ptr as ::core::ffi::c_int) < '0' as i32
        || **ptr as ::core::ffi::c_int > '9' as i32
    {
        let mut current_block_1: u64;
        if **ptr as ::core::ffi::c_int == '\0' as i32 {
            current_block_1 = 14916268686031723178;
        } else {
            current_block_1 = 4644295000439058019;
        }
        match current_block_1 {
            4644295000439058019 => {}
            _ => return TIMELIB_UNSET as timelib_sll,
        }
        *ptr = (*ptr).offset(1);
    }
    begin = *ptr;
    while **ptr as ::core::ffi::c_int >= '0' as i32
        && **ptr as ::core::ffi::c_int <= '9' as i32 && len < max_length
    {
        *ptr = (*ptr).offset(1);
        len += 1;
    }
    end = *ptr;
    let mut current_block_13: u64;
    if php_zend_type_core::ptr_is_present(scanned_length.is_null()) {
        current_block_13 = 11650488183268122163;
    } else {
        current_block_13 = 1841672684692190573;
    }
    match current_block_13 {
        11650488183268122163 => {
            *scanned_length = end.offset_from(begin) as ::core::ffi::c_long
                as ::core::ffi::c_int;
        }
        _ => {}
    }
    str = _ecalloc(
        1 as size_t,
        (end.offset_from(begin) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
            as size_t,
    ) as *mut ::core::ffi::c_char;
    memcpy(
        str as *mut ::core::ffi::c_void,
        begin as *const ::core::ffi::c_void,
        end.offset_from(begin) as ::core::ffi::c_long as size_t,
    );
    tmp_nr = strtoll(
        str,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    ) as timelib_sll;
    _efree(str as *mut ::core::ffi::c_void);
    return tmp_nr;
}
unsafe extern "C" fn timelib_get_nr(
    mut ptr: *mut *const ::core::ffi::c_char,
    mut max_length: ::core::ffi::c_int,
) -> timelib_sll {
    return timelib_get_nr_ex(
        ptr,
        max_length,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
}
unsafe extern "C" fn timelib_skip_day_suffix(mut ptr: *mut *const ::core::ffi::c_char) {
    let mut current_block_1: u64;
    if *(*__ctype_b_loc())
        .offset(**ptr as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 16668937799742929182;
    }
    match current_block_1 {
        16668937799742929182 => {}
        _ => return,
    }
    let mut current_block_4: u64;
    if timelib_strncasecmp(
        *ptr,
        b"nd\0" as *const u8 as *const ::core::ffi::c_char,
        2 as size_t,
    ) == 0
        || timelib_strncasecmp(
            *ptr,
            b"rd\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        ) == 0
        || timelib_strncasecmp(
            *ptr,
            b"st\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        ) == 0
        || timelib_strncasecmp(
            *ptr,
            b"th\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        ) == 0
    {
        current_block_4 = 8258075665625361029;
    } else {
        current_block_4 = 4644295000439058019;
    }
    match current_block_4 {
        8258075665625361029 => {
            *ptr = (*ptr).offset(2 as ::core::ffi::c_int as isize);
        }
        _ => {}
    };
}
unsafe extern "C" fn timelib_get_signed_nr(
    mut s: *mut Scanner,
    mut ptr: *mut *const ::core::ffi::c_char,
    mut max_length: ::core::ffi::c_int,
) -> timelib_ull {
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut str_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_nr: timelib_sll = 0 as timelib_sll;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while ((**ptr as ::core::ffi::c_int) < '0' as i32
        || **ptr as ::core::ffi::c_int > '9' as i32)
        && **ptr as ::core::ffi::c_int != '+' as i32
        && **ptr as ::core::ffi::c_int != '-' as i32
    {
        let mut current_block_2: u64;
        if **ptr as ::core::ffi::c_int == '\0' as i32 {
            current_block_2 = 8258075665625361029;
        } else {
            current_block_2 = 17778012151635330486;
        }
        match current_block_2 {
            17778012151635330486 => {}
            _ => {
                add_error(
                    s,
                    TIMELIB_ERR_UNEXPECTED_DATA,
                    b"Found unexpected data\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return 0 as timelib_ull;
            }
        }
        *ptr = (*ptr).offset(1);
    }
    str = _ecalloc(1 as size_t, (max_length + 2 as ::core::ffi::c_int) as size_t)
        as *mut ::core::ffi::c_char;
    *str.offset(0 as ::core::ffi::c_int as isize) = '+' as i32 as ::core::ffi::c_char;
    str_ptr = str.offset(1 as ::core::ffi::c_int as isize);
    while **ptr as ::core::ffi::c_int == '+' as i32
        || **ptr as ::core::ffi::c_int == '-' as i32
    {
        let mut current_block_11: u64;
        if **ptr as ::core::ffi::c_int == '-' as i32 {
            current_block_11 = 3276175668257526147;
        } else {
            current_block_11 = 11650488183268122163;
        }
        match current_block_11 {
            3276175668257526147 => {
                *str.offset(0 as ::core::ffi::c_int as isize) = (if *str
                    .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '+' as i32
                {
                    '-' as i32
                } else {
                    '+' as i32
                }) as ::core::ffi::c_char;
            }
            _ => {}
        }
        *ptr = (*ptr).offset(1);
    }
    while (**ptr as ::core::ffi::c_int) < '0' as i32
        || **ptr as ::core::ffi::c_int > '9' as i32
    {
        let mut current_block_19: u64;
        if **ptr as ::core::ffi::c_int == '\0' as i32 {
            current_block_19 = 12599329904712511516;
        } else {
            current_block_19 = 7149356873433890176;
        }
        match current_block_19 {
            7149356873433890176 => {}
            _ => {
                _efree(str as *mut ::core::ffi::c_void);
                add_error(
                    s,
                    TIMELIB_ERR_UNEXPECTED_DATA,
                    b"Found unexpected data\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return 0 as timelib_ull;
            }
        }
        *ptr = (*ptr).offset(1);
    }
    while **ptr as ::core::ffi::c_int >= '0' as i32
        && **ptr as ::core::ffi::c_int <= '9' as i32 && len < max_length
    {
        *str_ptr = **ptr;
        *ptr = (*ptr).offset(1);
        str_ptr = str_ptr.offset(1);
        len += 1;
    }
    *__errno_location() = 0 as ::core::ffi::c_int;
    tmp_nr = strtoll(
        str,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    ) as timelib_sll;
    let mut current_block_35: u64;
    if *__errno_location() == ERANGE {
        current_block_35 = 2719512138335094285;
    } else {
        current_block_35 = 14818589718467733107;
    }
    match current_block_35 {
        14818589718467733107 => {}
        _ => {
            _efree(str as *mut ::core::ffi::c_void);
            add_error(
                s,
                TIMELIB_ERR_NUMBER_OUT_OF_RANGE,
                b"Number out of range\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as timelib_ull;
        }
    }
    _efree(str as *mut ::core::ffi::c_void);
    return tmp_nr as timelib_ull;
}
unsafe extern "C" fn timelib_lookup_month(
    mut ptr: *mut *const ::core::ffi::c_char,
) -> timelib_long {
    let mut word: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut begin: *const ::core::ffi::c_char = *ptr;
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut value: timelib_long = 0 as timelib_long;
    let mut tp: *const timelib_lookup_table = ::core::ptr::null::<
        timelib_lookup_table,
    >();
    while **ptr as ::core::ffi::c_int >= 'A' as i32
        && **ptr as ::core::ffi::c_int <= 'Z' as i32
        || **ptr as ::core::ffi::c_int >= 'a' as i32
            && **ptr as ::core::ffi::c_int <= 'z' as i32
    {
        *ptr = (*ptr).offset(1);
    }
    end = *ptr;
    word = _ecalloc(
        1 as size_t,
        (end.offset_from(begin) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
            as size_t,
    ) as *mut ::core::ffi::c_char;
    memcpy(
        word as *mut ::core::ffi::c_void,
        begin as *const ::core::ffi::c_void,
        end.offset_from(begin) as ::core::ffi::c_long as size_t,
    );
    tp = &raw const timelib_month_lookup as *const timelib_lookup_table;
    while php_zend_type_core::ptr_is_present((*tp).name.is_null()) {
        let mut current_block_8: u64;
        if timelib_strcasecmp(word, (*tp).name) == 0 as ::core::ffi::c_int {
            current_block_8 = 10886091980245723256;
        } else {
            current_block_8 = 1394248824506584008;
        }
        match current_block_8 {
            10886091980245723256 => {
                value = (*tp).value as timelib_long;
            }
            _ => {}
        }
        tp = tp.offset(1);
    }
    _efree(word as *mut ::core::ffi::c_void);
    return value;
}
unsafe extern "C" fn timelib_eat_spaces(mut ptr: *mut *const ::core::ffi::c_char) {
    let mut current_block_2: u64;
    loop {
        if **ptr as ::core::ffi::c_int == ' ' as i32
            || **ptr as ::core::ffi::c_int == '\t' as i32
        {
            current_block_2 = 10771263883588581193;
        } else {
            current_block_2 = 14916268686031723178;
        }
        match current_block_2 {
            10771263883588581193 => {
                *ptr = (*ptr).offset(1);
            }
            _ => {
                if *(*ptr).offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == -30i32
                    && *(*ptr).offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == -128i32
                    && *(*ptr).offset(2 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == -81i32
                {
                    current_block_2 = 12675440807659640239;
                } else {
                    current_block_2 = 735147466149431745;
                }
                match current_block_2 {
                    12675440807659640239 => {
                        *ptr = (*ptr).offset(3 as ::core::ffi::c_int as isize);
                    }
                    _ => {
                        if !(*(*ptr).offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == -62i32
                            && *(*ptr).offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int == -96i32)
                        {
                            break;
                        }
                        *ptr = (*ptr).offset(2 as ::core::ffi::c_int as isize);
                    }
                }
            }
        }
    };
}
unsafe extern "C" fn timelib_eat_until_separator(
    mut ptr: *mut *const ::core::ffi::c_char,
) {
    *ptr = (*ptr).offset(1);
    while strchr(
            b" \t.,:;/-0123456789\0" as *const u8 as *const ::core::ffi::c_char,
            **ptr as ::core::ffi::c_int,
        )
        .is_null()
    {
        *ptr = (*ptr).offset(1);
    }
}
unsafe extern "C" fn timelib_lookup_relunit(
    mut ptr: *mut *const ::core::ffi::c_char,
) -> *const timelib_relunit {
    let mut word: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut begin: *const ::core::ffi::c_char = *ptr;
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut tp: *const timelib_relunit = ::core::ptr::null::<timelib_relunit>();
    let mut value: *const timelib_relunit = ::core::ptr::null::<timelib_relunit>();
    while **ptr as ::core::ffi::c_int != '\0' as i32
        && **ptr as ::core::ffi::c_int != ' ' as i32
        && **ptr as ::core::ffi::c_int != ',' as i32
        && **ptr as ::core::ffi::c_int != '\t' as i32
        && **ptr as ::core::ffi::c_int != ';' as i32
        && **ptr as ::core::ffi::c_int != ':' as i32
        && **ptr as ::core::ffi::c_int != '/' as i32
        && **ptr as ::core::ffi::c_int != '.' as i32
        && **ptr as ::core::ffi::c_int != '-' as i32
        && **ptr as ::core::ffi::c_int != '(' as i32
        && **ptr as ::core::ffi::c_int != ')' as i32
    {
        *ptr = (*ptr).offset(1);
    }
    end = *ptr;
    word = _ecalloc(
        1 as size_t,
        (end.offset_from(begin) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
            as size_t,
    ) as *mut ::core::ffi::c_char;
    memcpy(
        word as *mut ::core::ffi::c_void,
        begin as *const ::core::ffi::c_void,
        end.offset_from(begin) as ::core::ffi::c_long as size_t,
    );
    let mut current_block_7: u64;
    tp = &raw const timelib_relunit_lookup as *const timelib_relunit;
    while php_zend_type_core::ptr_is_present((*tp).name.is_null()) {
        if timelib_strcasecmp(word, (*tp).name) == 0 as ::core::ffi::c_int {
            current_block_7 = 6937071982253665452;
        } else {
            current_block_7 = 15619007995458559411;
        }
        match current_block_7 {
            15619007995458559411 => {
                tp = tp.offset(1);
            }
            _ => {
                value = tp;
                break;
            }
        }
    }
    _efree(word as *mut ::core::ffi::c_void);
    return value;
}
unsafe extern "C" fn abbr_search(
    mut word: *const ::core::ffi::c_char,
    mut gmtoffset: timelib_long,
    mut isdst: ::core::ffi::c_int,
) -> *const timelib_tz_lookup_table {
    let mut first_found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tp: *const timelib_tz_lookup_table = ::core::ptr::null::<
        timelib_tz_lookup_table,
    >();
    let mut first_found_elem: *const timelib_tz_lookup_table = ::core::ptr::null::<
        timelib_tz_lookup_table,
    >();
    let mut fmp: *const timelib_tz_lookup_table = ::core::ptr::null::<
        timelib_tz_lookup_table,
    >();
    let mut current_block_1: u64;
    if timelib_strcasecmp(b"utc\0" as *const u8 as *const ::core::ffi::c_char, word)
        == 0 as ::core::ffi::c_int
        || timelib_strcasecmp(b"gmt\0" as *const u8 as *const ::core::ffi::c_char, word)
            == 0 as ::core::ffi::c_int
    {
        current_block_1 = 16668937799742929182;
    } else {
        current_block_1 = 14916268686031723178;
    }
    match current_block_1 {
        14916268686031723178 => {}
        _ => return &raw const timelib_timezone_utc as *const timelib_tz_lookup_table,
    }
    tp = &raw const timelib_timezone_lookup as *const timelib_tz_lookup_table;
    while php_zend_type_core::ptr_is_present((*tp).name.is_null()) {
        let mut current_block_14: u64;
        if timelib_strcasecmp(word, (*tp).name) == 0 as ::core::ffi::c_int {
            current_block_14 = 7095457783677275021;
        } else {
            current_block_14 = 13586036798005543211;
        }
        match current_block_14 {
            7095457783677275021 => {
                let mut current_block_9: u64;
                if php_zend_type_core::value_is_zero(first_found) {
                    current_block_9 = 6873731126896040597;
                } else {
                    current_block_9 = 11812396948646013369;
                }
                match current_block_9 {
                    6873731126896040597 => {
                        first_found = 1 as ::core::ffi::c_int;
                        first_found_elem = tp;
                        let mut current_block_7: u64;
                        if gmtoffset == -(1 as ::core::ffi::c_int) as timelib_long {
                            current_block_7 = 7815301370352969686;
                        } else {
                            current_block_7 = 13513818773234778473;
                        }
                        match current_block_7 {
                            13513818773234778473 => {}
                            _ => return tp,
                        }
                    }
                    _ => {}
                }
                let mut current_block_12: u64;
                if (*tp).gmtoffset == gmtoffset as ::core::ffi::c_float {
                    current_block_12 = 11650488183268122163;
                } else {
                    current_block_12 = 7651349459974463963;
                }
                match current_block_12 {
                    7651349459974463963 => {}
                    _ => return tp,
                }
            }
            _ => {}
        }
        tp = tp.offset(1);
    }
    let mut current_block_19: u64;
    if php_zend_type_core::value_is_nonzero(first_found) {
        current_block_19 = 7976072742316086414;
    } else {
        current_block_19 = 12039483399334584727;
    }
    match current_block_19 {
        12039483399334584727 => {}
        _ => return first_found_elem,
    }
    fmp = &raw const timelib_timezone_fallbackmap as *const timelib_tz_lookup_table;
    while php_zend_type_core::ptr_is_present((*fmp).name.is_null()) {
        let mut current_block_23: u64;
        if (*fmp).gmtoffset == gmtoffset as ::core::ffi::c_float
            && (*fmp).type_0 == isdst
        {
            current_block_23 = 2370887241019905314;
        } else {
            current_block_23 = 4808432441040389987;
        }
        match current_block_23 {
            4808432441040389987 => {}
            _ => return fmp,
        }
        fmp = fmp.offset(1);
    }
    return ::core::ptr::null::<timelib_tz_lookup_table>();
}
unsafe extern "C" fn timelib_parse_tz_minutes(
    mut ptr: *mut *const ::core::ffi::c_char,
    mut t: *mut timelib_time,
) -> timelib_long {
    let mut retval: timelib_long = TIMELIB_UNSET as timelib_long;
    let mut begin: *const ::core::ffi::c_char = *ptr;
    let mut current_block_1: u64;
    if **ptr as ::core::ffi::c_int != '+' as i32
        && **ptr as ::core::ffi::c_int != '-' as i32
    {
        current_block_1 = 11174649648027449784;
    } else {
        current_block_1 = 8258075665625361029;
    }
    match current_block_1 {
        8258075665625361029 => {}
        _ => return retval,
    }
    *ptr = (*ptr).offset(1);
    while *(*__ctype_b_loc())
        .offset(**ptr as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        *ptr = (*ptr).offset(1);
    }
    let mut current_block_17: u64;
    if *begin as ::core::ffi::c_int == '+' as i32 {
        current_block_17 = 15619007995458559411;
    } else {
        current_block_17 = 6483416627284290920;
    }
    match current_block_17 {
        6483416627284290920 => {
            let mut current_block_16: u64;
            if *begin as ::core::ffi::c_int == '-' as i32 {
                current_block_16 = 11812396948646013369;
            } else {
                current_block_16 = 12800627514080957624;
            }
            match current_block_16 {
                11812396948646013369 => {
                    (*t).is_localtime = 1 as ::core::ffi::c_uint;
                    (*t).zone_type = TIMELIB_ZONETYPE_OFFSET as ::core::ffi::c_uint;
                    (*t).dst = 0 as ::core::ffi::c_int;
                    retval = (-(1 as ::core::ffi::c_int)
                        * (strtol(
                            begin.offset(1 as ::core::ffi::c_int as isize),
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            10 as ::core::ffi::c_int,
                        ) * 60 as ::core::ffi::c_long) as ::core::ffi::c_int)
                        as timelib_long;
                }
                _ => {}
            }
        }
        _ => {
            (*t).is_localtime = 1 as ::core::ffi::c_uint;
            (*t).zone_type = TIMELIB_ZONETYPE_OFFSET as ::core::ffi::c_uint;
            (*t).dst = 0 as ::core::ffi::c_int;
            retval = (strtol(
                begin.offset(1 as ::core::ffi::c_int as isize),
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) * 60 as ::core::ffi::c_long) as ::core::ffi::c_int as timelib_long;
        }
    }
    return retval;
}
pub const YYMAXFILL: ::core::ffi::c_int = 36 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn timelib_strtotime(
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
    mut errors: *mut *mut timelib_error_container,
    mut tzdb: *const timelib_tzdb,
    mut tz_get_wrapper: timelib_tz_get_wrapper,
) -> *mut timelib_time {
    let mut in_0: Scanner = _Scanner {
        fd: 0,
        lim: ::core::ptr::null_mut::<uchar>(),
        str_0: ::core::ptr::null_mut::<uchar>(),
        ptr: ::core::ptr::null_mut::<uchar>(),
        cur: ::core::ptr::null_mut::<uchar>(),
        tok: ::core::ptr::null_mut::<uchar>(),
        pos: ::core::ptr::null_mut::<uchar>(),
        line: 0,
        len: 0,
        errors: ::core::ptr::null_mut::<timelib_error_container>(),
        time: ::core::ptr::null_mut::<timelib_time>(),
        tzdb: ::core::ptr::null::<timelib_tzdb>(),
        scan_cursor: ::core::ptr::null_mut::<uchar>(),
        scan_yych: 0,
        scan_yyaccept: 0,
        scan_str: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        scan_ptr: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut t: ::core::ffi::c_int = 0;
    let mut e: *const ::core::ffi::c_char = s
        .offset(len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    memset(
        &raw mut in_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<Scanner>() as size_t,
    );
    in_0.errors = (if 0 != 0 {
        if ::core::mem::size_of::<timelib_error_container>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<timelib_error_container>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<timelib_error_container>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<timelib_error_container>() as size_t)
    }) as *mut timelib_error_container;
    (*in_0.errors).warning_count = 0 as ::core::ffi::c_int;
    (*in_0.errors).warning_messages = ::core::ptr::null_mut::<timelib_error_message>();
    (*in_0.errors).error_count = 0 as ::core::ffi::c_int;
    (*in_0.errors).error_messages = ::core::ptr::null_mut::<timelib_error_message>();
    let mut current_block_12: u64;
    if php_zend_type_core::value_is_positive(len) {
        current_block_12 = 820271813250567934;
    } else {
        current_block_12 = 17965632435239708295;
    }
    match current_block_12 {
        820271813250567934 => {
            while *(*__ctype_b_loc())
                .offset(*s as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0 && s <= e
            {
                s = s.offset(1);
            }
            while *(*__ctype_b_loc())
                .offset(*e as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0 && e > s
            {
                e = e.offset(-1);
            }
        }
        _ => {}
    }
    let mut current_block_24: u64;
    if (e.offset_from(s) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long {
        current_block_24 = 7651349459974463963;
    } else {
        current_block_24 = 12124785117276362961;
    }
    match current_block_24 {
        12124785117276362961 => {}
        _ => {
            in_0.time = timelib_time_ctor();
            add_error(
                &raw mut in_0,
                TIMELIB_ERR_EMPTY_STRING,
                b"Empty string\0" as *const u8 as *const ::core::ffi::c_char,
            );
            let mut current_block_19: u64;
            if php_zend_type_core::ptr_is_present(errors.is_null()) {
                current_block_19 = 4166486009154926805;
            } else {
                current_block_19 = 3512920355445576850;
            }
            match current_block_19 {
                3512920355445576850 => {
                    timelib_error_container_dtor(in_0.errors);
                }
                _ => {
                    *errors = in_0.errors;
                }
            }
            (*in_0.time).z = TIMELIB_UNSET;
            (*in_0.time).dst = (*in_0.time).z;
            (*in_0.time).us = (*in_0.time).dst as timelib_sll;
            (*in_0.time).s = (*in_0.time).us;
            (*in_0.time).i = (*in_0.time).s;
            (*in_0.time).h = (*in_0.time).i;
            (*in_0.time).m = (*in_0.time).h;
            (*in_0.time).d = (*in_0.time).m;
            (*in_0.time).y = (*in_0.time).d;
            (*in_0.time).zone_type = 0 as ::core::ffi::c_uint;
            (*in_0.time).is_localtime = (*in_0.time).zone_type;
            return in_0.time;
        }
    }
    e = e.offset(1);
    in_0.str_0 = (if 0 != 0 {
        if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 8 as ::core::ffi::c_long
        {
            _emalloc_8()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 16 as ::core::ffi::c_long
        {
            _emalloc_16()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 24 as ::core::ffi::c_long
        {
            _emalloc_24()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 32 as ::core::ffi::c_long
        {
            _emalloc_32()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 40 as ::core::ffi::c_long
        {
            _emalloc_40()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 48 as ::core::ffi::c_long
        {
            _emalloc_48()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 56 as ::core::ffi::c_long
        {
            _emalloc_56()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 64 as ::core::ffi::c_long
        {
            _emalloc_64()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 80 as ::core::ffi::c_long
        {
            _emalloc_80()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 96 as ::core::ffi::c_long
        {
            _emalloc_96()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 112 as ::core::ffi::c_long
        {
            _emalloc_112()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 128 as ::core::ffi::c_long
        {
            _emalloc_128()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 160 as ::core::ffi::c_long
        {
            _emalloc_160()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 192 as ::core::ffi::c_long
        {
            _emalloc_192()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 224 as ::core::ffi::c_long
        {
            _emalloc_224()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 256 as ::core::ffi::c_long
        {
            _emalloc_256()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 320 as ::core::ffi::c_long
        {
            _emalloc_320()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 384 as ::core::ffi::c_long
        {
            _emalloc_384()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 448 as ::core::ffi::c_long
        {
            _emalloc_448()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 512 as ::core::ffi::c_long
        {
            _emalloc_512()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 640 as ::core::ffi::c_long
        {
            _emalloc_640()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 768 as ::core::ffi::c_long
        {
            _emalloc_768()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 896 as ::core::ffi::c_long
        {
            _emalloc_896()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 1024 as ::core::ffi::c_long
        {
            _emalloc_1024()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 1280 as ::core::ffi::c_long
        {
            _emalloc_1280()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 1536 as ::core::ffi::c_long
        {
            _emalloc_1536()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 1792 as ::core::ffi::c_long
        {
            _emalloc_1792()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 2048 as ::core::ffi::c_long
        {
            _emalloc_2048()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 2560 as ::core::ffi::c_long
        {
            _emalloc_2560()
        } else if e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long
            <= 3072 as ::core::ffi::c_long
        {
            _emalloc_3072()
        } else if (e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long)
            as size_t <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long)
                    as size_t,
            )
        } else {
            _emalloc_huge(
                (e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long)
                    as size_t,
            )
        }
    } else {
        _emalloc(
            (e.offset_from(s) as ::core::ffi::c_long + 36 as ::core::ffi::c_long)
                as size_t,
        )
    }) as *mut uchar;
    memset(
        in_0.str_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (e.offset_from(s) as ::core::ffi::c_long + YYMAXFILL as ::core::ffi::c_long)
            as size_t,
    );
    memcpy(
        in_0.str_0 as *mut ::core::ffi::c_void,
        s as *const ::core::ffi::c_void,
        e.offset_from(s) as ::core::ffi::c_long as size_t,
    );
    in_0.lim = in_0
        .str_0
        .offset(e.offset_from(s) as ::core::ffi::c_long as isize)
        .offset(YYMAXFILL as isize);
    in_0.cur = in_0.str_0;
    in_0.time = timelib_time_ctor();
    (*in_0.time).y = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).d = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).m = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).h = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).i = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).s = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).us = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).z = TIMELIB_UNSET;
    (*in_0.time).dst = TIMELIB_UNSET;
    in_0.tzdb = tzdb;
    (*in_0.time).is_localtime = 0 as ::core::ffi::c_uint;
    (*in_0.time).zone_type = 0 as ::core::ffi::c_uint;
    (*in_0.time).relative.days = TIMELIB_UNSET as timelib_sll;
    loop {
        t = timelib_scan(&raw mut in_0, tz_get_wrapper);
        if !(t != EOI) {
            break;
        }
    }
    let mut current_block_50: u64;
    if php_zend_type_core::value_is_nonzero((*in_0.time).have_time)
        && timelib_valid_time((*in_0.time).h, (*in_0.time).i, (*in_0.time).s) == 0
    {
        current_block_50 = 7333393191927787629;
    } else {
        current_block_50 = 6450636197030046351;
    }
    match current_block_50 {
        7333393191927787629 => {
            add_warning(
                &raw mut in_0,
                TIMELIB_WARN_INVALID_TIME,
                b"The parsed time was invalid\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        _ => {}
    }
    let mut current_block_53: u64;
    if php_zend_type_core::value_is_nonzero((*in_0.time).have_date)
        && timelib_valid_date((*in_0.time).y, (*in_0.time).m, (*in_0.time).d) == 0
    {
        current_block_53 = 8845338526596852646;
    } else {
        current_block_53 = 14072441030219150333;
    }
    match current_block_53 {
        8845338526596852646 => {
            add_warning(
                &raw mut in_0,
                TIMELIB_WARN_INVALID_DATE,
                b"The parsed date was invalid\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        _ => {}
    }
    _efree(in_0.str_0 as *mut ::core::ffi::c_void);
    let mut current_block_59: u64;
    if php_zend_type_core::ptr_is_present(errors.is_null()) {
        current_block_59 = 7226443171521532240;
    } else {
        current_block_59 = 3934796541983872331;
    }
    match current_block_59 {
        3934796541983872331 => {
            timelib_error_container_dtor(in_0.errors);
        }
        _ => {
            *errors = in_0.errors;
        }
    }
    return in_0.time;
}
unsafe extern "C" fn timelib_time_reset_fields(mut time: *mut timelib_time) {
    (*time).y = 1970 as timelib_sll;
    (*time).m = 1 as timelib_sll;
    (*time).d = 1 as timelib_sll;
    (*time).s = 0 as timelib_sll;
    (*time).i = (*time).s;
    (*time).h = (*time).i;
    (*time).us = 0 as timelib_sll;
    (*time).tz_info = ::core::ptr::null_mut::<timelib_tzinfo>();
}
unsafe extern "C" fn timelib_time_reset_unset_fields(mut time: *mut timelib_time) {
    let mut current_block_1: u64;
    if (*time).y == TIMELIB_UNSET as timelib_sll {
        current_block_1 = 9386390421034826751;
    } else {
        current_block_1 = 12237857397564741460;
    }
    match current_block_1 {
        9386390421034826751 => {
            (*time).y = 1970 as timelib_sll;
        }
        _ => {}
    }
    let mut current_block_3: u64;
    if (*time).m == TIMELIB_UNSET as timelib_sll {
        current_block_3 = 4988723283678924448;
    } else {
        current_block_3 = 12675440807659640239;
    }
    match current_block_3 {
        4988723283678924448 => {
            (*time).m = 1 as timelib_sll;
        }
        _ => {}
    }
    let mut current_block_5: u64;
    if (*time).d == TIMELIB_UNSET as timelib_sll {
        current_block_5 = 17778012151635330486;
    } else {
        current_block_5 = 7502529970979898288;
    }
    match current_block_5 {
        17778012151635330486 => {
            (*time).d = 1 as timelib_sll;
        }
        _ => {}
    }
    let mut current_block_7: u64;
    if (*time).h == TIMELIB_UNSET as timelib_sll {
        current_block_7 = 15427931788582360902;
    } else {
        current_block_7 = 6483416627284290920;
    }
    match current_block_7 {
        15427931788582360902 => {
            (*time).h = 0 as timelib_sll;
        }
        _ => {}
    }
    let mut current_block_9: u64;
    if (*time).i == TIMELIB_UNSET as timelib_sll {
        current_block_9 = 11006700562992250127;
    } else {
        current_block_9 = 10886091980245723256;
    }
    match current_block_9 {
        11006700562992250127 => {
            (*time).i = 0 as timelib_sll;
        }
        _ => {}
    }
    let mut current_block_11: u64;
    if (*time).s == TIMELIB_UNSET as timelib_sll {
        current_block_11 = 13513818773234778473;
    } else {
        current_block_11 = 1394248824506584008;
    }
    match current_block_11 {
        13513818773234778473 => {
            (*time).s = 0 as timelib_sll;
        }
        _ => {}
    }
    let mut current_block_13: u64;
    if (*time).us == TIMELIB_UNSET as timelib_sll {
        current_block_13 = 13109137661213826276;
    } else {
        current_block_13 = 17965632435239708295;
    }
    match current_block_13 {
        13109137661213826276 => {
            (*time).us = 0 as timelib_sll;
        }
        _ => {}
    };
}
static mut default_format_map: [timelib_format_specifier; 47] = [
    _timelib_format_specifier {
        specifier: '+' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_ALLOW_EXTRA_CHARACTERS,
    },
    _timelib_format_specifier {
        specifier: '#' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_ANY_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: 'j' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_DAY_TWO_DIGIT,
    },
    _timelib_format_specifier {
        specifier: 'd' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_DAY_TWO_DIGIT_PADDED,
    },
    _timelib_format_specifier {
        specifier: 'z' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_DAY_OF_YEAR,
    },
    _timelib_format_specifier {
        specifier: 'S' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_DAY_SUFFIX,
    },
    _timelib_format_specifier {
        specifier: 'U' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_EPOCH_SECONDS,
    },
    _timelib_format_specifier {
        specifier: '\\' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_ESCAPE,
    },
    _timelib_format_specifier {
        specifier: 'h' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_HOUR_TWO_DIGIT_12_MAX,
    },
    _timelib_format_specifier {
        specifier: 'g' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_HOUR_TWO_DIGIT_12_MAX_PADDED,
    },
    _timelib_format_specifier {
        specifier: 'H' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_HOUR_TWO_DIGIT_24_MAX,
    },
    _timelib_format_specifier {
        specifier: 'G' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_HOUR_TWO_DIGIT_24_MAX_PADDED,
    },
    _timelib_format_specifier {
        specifier: 'a' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_MERIDIAN,
    },
    _timelib_format_specifier {
        specifier: 'A' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_MERIDIAN,
    },
    _timelib_format_specifier {
        specifier: 'u' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_MICROSECOND_SIX_DIGIT,
    },
    _timelib_format_specifier {
        specifier: 'v' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_MILLISECOND_THREE_DIGIT,
    },
    _timelib_format_specifier {
        specifier: 'i' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_MINUTE_TWO_DIGIT,
    },
    _timelib_format_specifier {
        specifier: 'n' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_MONTH_TWO_DIGIT,
    },
    _timelib_format_specifier {
        specifier: 'm' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_MONTH_TWO_DIGIT_PADDED,
    },
    _timelib_format_specifier {
        specifier: '?' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_RANDOM_CHAR,
    },
    _timelib_format_specifier {
        specifier: '!' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_RESET_ALL,
    },
    _timelib_format_specifier {
        specifier: '|' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_RESET_ALL_WHEN_NOT_SET,
    },
    _timelib_format_specifier {
        specifier: 's' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SECOND_TWO_DIGIT,
    },
    _timelib_format_specifier {
        specifier: ';' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: ':' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: '/' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: '.' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: ',' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: '-' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: '(' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: ')' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: '*' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_SKIP_TO_SEPARATOR,
    },
    _timelib_format_specifier {
        specifier: 'D' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_TEXTUAL_DAY_3_LETTER,
    },
    _timelib_format_specifier {
        specifier: 'l' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_TEXTUAL_DAY_FULL,
    },
    _timelib_format_specifier {
        specifier: 'M' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_TEXTUAL_MONTH_3_LETTER,
    },
    _timelib_format_specifier {
        specifier: 'F' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_TEXTUAL_MONTH_FULL,
    },
    _timelib_format_specifier {
        specifier: 'e' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_TIMEZONE_OFFSET,
    },
    _timelib_format_specifier {
        specifier: 'P' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_TIMEZONE_OFFSET,
    },
    _timelib_format_specifier {
        specifier: 'p' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_TIMEZONE_OFFSET,
    },
    _timelib_format_specifier {
        specifier: 'T' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_TIMEZONE_OFFSET,
    },
    _timelib_format_specifier {
        specifier: 'O' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_TIMEZONE_OFFSET,
    },
    _timelib_format_specifier {
        specifier: ' ' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_WHITESPACE,
    },
    _timelib_format_specifier {
        specifier: 'y' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_YEAR_TWO_DIGIT,
    },
    _timelib_format_specifier {
        specifier: 'Y' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_YEAR_FOUR_DIGIT,
    },
    _timelib_format_specifier {
        specifier: 'x' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_YEAR_EXPANDED,
    },
    _timelib_format_specifier {
        specifier: 'X' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_YEAR_EXPANDED,
    },
    _timelib_format_specifier {
        specifier: '\0' as i32 as ::core::ffi::c_char,
        code: TIMELIB_FORMAT_END,
    },
];
static mut default_format_config: timelib_format_config = unsafe {
    _timelib_format_config {
        format_map: &raw const default_format_map as *const timelib_format_specifier,
        prefix_char: '\0' as i32 as ::core::ffi::c_char,
    }
};
unsafe extern "C" fn timelib_lookup_format(
    mut input: ::core::ffi::c_char,
    mut format_map: *const timelib_format_specifier,
) -> timelib_format_specifier_code {
    while php_zend_type_core::ptr_is_present(format_map.is_null())
        && (*format_map).specifier as ::core::ffi::c_int != '\0' as i32
    {
        let mut current_block_1: u64;
        if (*format_map).specifier as ::core::ffi::c_int == input as ::core::ffi::c_int {
            current_block_1 = 11174649648027449784;
        } else {
            current_block_1 = 8258075665625361029;
        }
        match current_block_1 {
            8258075665625361029 => {}
            _ => return (*format_map).code,
        }
        format_map = format_map.offset(1);
    }
    return TIMELIB_FORMAT_LITERAL;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_parse_from_format(
    mut format: *const ::core::ffi::c_char,
    mut string: *const ::core::ffi::c_char,
    mut len: size_t,
    mut errors: *mut *mut timelib_error_container,
    mut tzdb: *const timelib_tzdb,
    mut tz_get_wrapper: timelib_tz_get_wrapper,
) -> *mut timelib_time {
    return timelib_parse_from_format_with_map(
        format,
        string,
        len,
        errors,
        tzdb,
        tz_get_wrapper,
        &raw const default_format_config,
    );
}
#[no_mangle]
pub unsafe extern "C" fn timelib_parse_from_format_with_map(
    mut format: *const ::core::ffi::c_char,
    mut string: *const ::core::ffi::c_char,
    mut len: size_t,
    mut errors: *mut *mut timelib_error_container,
    mut tzdb: *const timelib_tzdb,
    mut tz_get_wrapper: timelib_tz_get_wrapper,
    mut format_config: *const timelib_format_config,
) -> *mut timelib_time {
    let mut fptr: *const ::core::ffi::c_char = format;
    let mut ptr: *const ::core::ffi::c_char = string;
    let mut begin: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut tmp: timelib_sll = 0;
    let mut in_0: Scanner = _Scanner {
        fd: 0,
        lim: ::core::ptr::null_mut::<uchar>(),
        str_0: ::core::ptr::null_mut::<uchar>(),
        ptr: ::core::ptr::null_mut::<uchar>(),
        cur: ::core::ptr::null_mut::<uchar>(),
        tok: ::core::ptr::null_mut::<uchar>(),
        pos: ::core::ptr::null_mut::<uchar>(),
        line: 0,
        len: 0,
        errors: ::core::ptr::null_mut::<timelib_error_container>(),
        time: ::core::ptr::null_mut::<timelib_time>(),
        tzdb: ::core::ptr::null::<timelib_tzdb>(),
        scan_cursor: ::core::ptr::null_mut::<uchar>(),
        scan_yych: 0,
        scan_yyaccept: 0,
        scan_str: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        scan_ptr: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut s: *mut Scanner = &raw mut in_0;
    let mut allow_extra: bool = false_0 != 0;
    let mut prefix_found: bool = false_0 != 0;
    let mut iso_year: ::core::ffi::c_int = TIMELIB_UNSET;
    let mut iso_week_of_year: ::core::ffi::c_int = TIMELIB_UNSET;
    let mut iso_day_of_week: ::core::ffi::c_int = TIMELIB_UNSET;
    let mut prefix_char: ::core::ffi::c_char = (*format_config).prefix_char;
    let mut format_map: *const timelib_format_specifier = (*format_config).format_map;
    memset(
        &raw mut in_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<Scanner>() as size_t,
    );
    in_0.errors = (if 0 != 0 {
        if ::core::mem::size_of::<timelib_error_container>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<timelib_error_container>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<timelib_error_container>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<timelib_error_container>() as size_t)
    }) as *mut timelib_error_container;
    (*in_0.errors).warning_count = 0 as ::core::ffi::c_int;
    (*in_0.errors).warning_messages = ::core::ptr::null_mut::<timelib_error_message>();
    (*in_0.errors).error_count = 0 as ::core::ffi::c_int;
    (*in_0.errors).error_messages = ::core::ptr::null_mut::<timelib_error_message>();
    in_0.time = timelib_time_ctor();
    (*in_0.time).y = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).d = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).m = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).h = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).i = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).s = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).us = TIMELIB_UNSET as timelib_sll;
    (*in_0.time).z = TIMELIB_UNSET;
    (*in_0.time).dst = TIMELIB_UNSET;
    in_0.tzdb = tzdb;
    (*in_0.time).is_localtime = 0 as ::core::ffi::c_uint;
    (*in_0.time).zone_type = 0 as ::core::ffi::c_uint;
    let mut current_block_192: u64;
    while php_zend_type_core::value_is_nonzero(*fptr as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int) {
        begin = ptr;
        if php_zend_type_core::value_is_nonzero(prefix_char) {
            current_block_192 = 5948590327928692120;
        } else {
            current_block_192 = 15345278821338558188;
        }
        match current_block_192 {
            5948590327928692120 => {
                if !prefix_found
                    && *fptr as ::core::ffi::c_int != prefix_char as ::core::ffi::c_int
                    || php_zend_type_core::value_is_nonzero(prefix_found as ::core::ffi::c_int)
                        && *fptr as ::core::ffi::c_int
                            == prefix_char as ::core::ffi::c_int
                {
                    current_block_192 = 2370887241019905314;
                } else {
                    current_block_192 = 11194104282611034094;
                }
                match current_block_192 {
                    2370887241019905314 => {
                        let mut current_block_21: u64;
                        if *fptr as ::core::ffi::c_int != *ptr as ::core::ffi::c_int {
                            current_block_21 = 7175849428784450219;
                        } else {
                            current_block_21 = 224731115979188411;
                        }
                        match current_block_21 {
                            7175849428784450219 => {
                                add_pbf_error(
                                    s,
                                    TIMELIB_ERR_FORMAT_LITERAL_MISMATCH,
                                    b"Format literal not found\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    string,
                                    begin,
                                );
                            }
                            _ => {}
                        }
                        ptr = ptr.offset(1);
                        fptr = fptr.offset(1);
                        prefix_found = false_0 != 0;
                        continue;
                    }
                    _ => {
                        if *fptr as ::core::ffi::c_int
                            == prefix_char as ::core::ffi::c_int
                        {
                            current_block_192 = 17478428563724192186;
                        } else {
                            current_block_192 = 7056779235015430508;
                        }
                        match current_block_192 {
                            7056779235015430508 => {
                                prefix_found = false_0 != 0;
                            }
                            _ => {
                                fptr = fptr.offset(1);
                                prefix_found = true_0 != 0;
                                continue;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        let mut current_block_190: u64;
        match timelib_lookup_format(*fptr, format_map) as ::core::ffi::c_uint {
            28 => {
                current_block_190 = 14359455889292382949;
            }
            29 => {
                current_block_190 = 8963160506364066119;
            }
            2 => {
                current_block_190 = 11807502950390451246;
            }
            3 => {
                current_block_190 = 11807502950390451246;
            }
            7 => {
                current_block_190 = 15284768218827541031;
            }
            6 => {
                current_block_190 = 11406598023360564284;
            }
            20 => {
                current_block_190 = 16383682169377114800;
            }
            21 => {
                current_block_190 = 16383682169377114800;
            }
            30 => {
                current_block_190 = 14893029325846850110;
            }
            31 => {
                current_block_190 = 14893029325846850110;
            }
            37 => {
                current_block_190 = 7189308829251266000;
            }
            38 => {
                current_block_190 = 2193174721315737989;
            }
            39 => {
                current_block_190 = 1072265517649210969;
            }
            11 => {
                current_block_190 = 15808980287808033147;
            }
            12 => {
                current_block_190 = 15808980287808033147;
            }
            14 => {
                current_block_190 = 13163161473706927566;
            }
            13 => {
                current_block_190 = 13163161473706927566;
            }
            16 => {
                current_block_190 = 295929002459636779;
            }
            19 => {
                current_block_190 = 1604201581803946138;
            }
            25 => {
                current_block_190 = 10357520176418200368;
            }
            17 => {
                current_block_190 = 4235089732467486934;
            }
            18 => {
                current_block_190 = 4976922244085895320;
            }
            36 => {
                current_block_190 = 8385374433355252207;
            }
            9 => {
                current_block_190 = 8793865687253687497;
            }
            1 => {
                current_block_190 = 13816545911726049173;
            }
            26 => {
                current_block_190 = 15949167493207362629;
            }
            23 => {
                current_block_190 = 10396310518376310313;
            }
            24 => {
                current_block_190 = 15472204612265328315;
            }
            22 => {
                current_block_190 = 11739029591585778775;
            }
            10 => {
                current_block_190 = 17863142863134626417;
            }
            27 => {
                current_block_190 = 15568969080397088662;
            }
            0 => {
                current_block_190 = 2711446258322330814;
            }
            40 => {
                current_block_190 = 14997731400786387440;
            }
            34 => {
                current_block_190 = 2923953000603784728;
            }
            4 => {
                current_block_190 = 13981320996386308458;
            }
            32 => {
                current_block_190 = 8190651249203672769;
            }
            33 => {
                current_block_190 = 9069180836263836988;
            }
            15 => {
                current_block_190 = 8846065971387886957;
            }
            _ => {
                current_block_190 = 8846065971387886957;
            }
        }
        match current_block_190 {
            8846065971387886957 => {
                let mut current_block_188: u64;
                if *fptr as ::core::ffi::c_int != *ptr as ::core::ffi::c_int {
                    current_block_188 = 13164310931121142693;
                } else {
                    current_block_188 = 15458408974065364242;
                }
                match current_block_188 {
                    13164310931121142693 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_WRONG_FORMAT_SEP,
                            b"The format separator does not match\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                ptr = ptr.offset(1);
                current_block_190 = 259606973132676092;
            }
            9069180836263836988 => {
                (*(*s).time).z = timelib_parse_tz_minutes(&raw mut ptr, (*s).time)
                    as ::core::ffi::c_int;
                if (*(*s).time).z == TIMELIB_UNSET {
                    current_block_190 = 6091595930016798176;
                } else {
                    current_block_190 = 13697927445285749320;
                }
                match current_block_190 {
                    13697927445285749320 => {
                        (*(*s).time).have_zone = 1 as ::core::ffi::c_uint;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_INVALID_TZ_OFFSET,
                            b"Invalid timezone offset in minutes\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            8190651249203672769 => {
                let mut tz_not_found: ::core::ffi::c_int = 0;
                (*(*s).time).z = timelib_parse_zone(
                    &raw mut ptr,
                    &raw mut (*(*s).time).dst,
                    (*s).time,
                    &raw mut tz_not_found,
                    (*s).tzdb,
                    tz_get_wrapper,
                ) as ::core::ffi::c_int;
                if php_zend_type_core::value_is_nonzero(tz_not_found) {
                    current_block_190 = 17809788131590720680;
                } else {
                    current_block_190 = 13434751124187322381;
                }
                match current_block_190 {
                    13434751124187322381 => {
                        (*(*s).time).have_zone = 1 as ::core::ffi::c_uint;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_TZID_NOT_FOUND,
                            b"The timezone could not be found in the database\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            13981320996386308458 => {
                iso_day_of_week = timelib_get_nr(&raw mut ptr, 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_int;
                if iso_day_of_week == TIMELIB_UNSET {
                    current_block_190 = 7142959534011586167;
                } else {
                    current_block_190 = 12227374774078719326;
                }
                match current_block_190 {
                    7142959534011586167 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_DAY_OF_WEEK,
                            b"A single digit day of week could not be found\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {
                        if iso_day_of_week < 1 as ::core::ffi::c_int
                            || iso_day_of_week > 7 as ::core::ffi::c_int
                        {
                            current_block_190 = 18340277188286182087;
                        } else {
                            current_block_190 = 17170253997621722914;
                        }
                        match current_block_190 {
                            17170253997621722914 => {
                                (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                            }
                            _ => {
                                add_pbf_error(
                                    s,
                                    TIMELIB_ERR_INVALID_DAY_OF_WEEK,
                                    b"Day of week must be between 1 and 7\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    string,
                                    begin,
                                );
                            }
                        }
                    }
                }
                current_block_190 = 259606973132676092;
            }
            2923953000603784728 => {
                iso_week_of_year = timelib_get_nr(&raw mut ptr, 2 as ::core::ffi::c_int)
                    as ::core::ffi::c_int;
                if iso_week_of_year == TIMELIB_UNSET {
                    current_block_190 = 3572425641708775291;
                } else {
                    current_block_190 = 12467039471581323981;
                }
                match current_block_190 {
                    3572425641708775291 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TWO_DIGIT_WEEK,
                            b"A two digit ISO week could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {
                        if iso_week_of_year < 1 as ::core::ffi::c_int
                            || iso_week_of_year > 53 as ::core::ffi::c_int
                        {
                            current_block_190 = 14244298717249035578;
                        } else {
                            current_block_190 = 27435697067414249;
                        }
                        match current_block_190 {
                            27435697067414249 => {
                                (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                            }
                            _ => {
                                add_pbf_error(
                                    s,
                                    TIMELIB_ERR_INVALID_WEEK,
                                    b"ISO Week must be between 1 and 53\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    string,
                                    begin,
                                );
                            }
                        }
                    }
                }
                current_block_190 = 259606973132676092;
            }
            14997731400786387440 => {
                iso_year = timelib_get_nr(&raw mut ptr, 4 as ::core::ffi::c_int)
                    as ::core::ffi::c_int;
                if iso_year == TIMELIB_UNSET {
                    current_block_190 = 8551376836414271792;
                } else {
                    current_block_190 = 11202235766349324107;
                }
                match current_block_190 {
                    11202235766349324107 => {
                        (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_FOUR_DIGIT_YEAR_ISO,
                            b"A four digit ISO year could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            17863142863134626417 => {
                if *fptr.offset(1 as ::core::ffi::c_int as isize) == 0 {
                    current_block_190 = 1528118224727817142;
                } else {
                    current_block_190 = 10720305954121010852;
                }
                match current_block_190 {
                    1528118224727817142 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_EXPECTED_ESCAPE_CHAR,
                            b"Escaped character expected\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {
                        fptr = fptr.offset(1);
                        if *ptr as ::core::ffi::c_int != *fptr as ::core::ffi::c_int {
                            current_block_190 = 12045739402850935335;
                        } else {
                            current_block_190 = 16512738885216853798;
                        }
                        match current_block_190 {
                            16512738885216853798 => {
                                ptr = ptr.offset(1);
                            }
                            _ => {
                                add_pbf_error(
                                    s,
                                    TIMELIB_ERR_NO_ESCAPED_CHAR,
                                    b"The escaped character could not be found\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    string,
                                    begin,
                                );
                            }
                        }
                    }
                }
                current_block_190 = 259606973132676092;
            }
            10396310518376310313 => {
                timelib_time_reset_fields((*s).time);
                current_block_190 = 259606973132676092;
            }
            15949167493207362629 => {
                if *ptr as ::core::ffi::c_int != *fptr as ::core::ffi::c_int {
                    current_block_190 = 145651165234646754;
                } else {
                    current_block_190 = 5920643169005956685;
                }
                match current_block_190 {
                    5920643169005956685 => {
                        ptr = ptr.offset(1);
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_SEP_SYMBOL,
                            b"The separation symbol could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            13816545911726049173 => {
                if timelib_lookup_format(*ptr, format_map) as ::core::ffi::c_uint
                    != TIMELIB_FORMAT_SEPARATOR as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    current_block_190 = 7621726606299503655;
                } else {
                    current_block_190 = 13161952823003036500;
                }
                match current_block_190 {
                    13161952823003036500 => {
                        ptr = ptr.offset(1);
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_SEP_SYMBOL,
                            b"The separation symbol ([;:/.,-]) could not be found\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            8793865687253687497 => {
                let mut current_block_149: u64;
                if strchr(
                        b"+-0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_149 = 4459663504651627985;
                } else {
                    current_block_149 = 8968043056769084000;
                }
                match current_block_149 {
                    4459663504651627985 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                tmp = timelib_get_signed_nr(s, &raw mut ptr, 24 as ::core::ffi::c_int)
                    as timelib_sll;
                (*(*s).time).have_zone = 1 as ::core::ffi::c_uint;
                (*(*s).time).sse = tmp;
                (*(*s).time).is_localtime = 1 as ::core::ffi::c_uint;
                (*(*s).time).zone_type = TIMELIB_ZONETYPE_OFFSET as ::core::ffi::c_uint;
                (*(*s).time).z = 0 as ::core::ffi::c_int;
                (*(*s).time).dst = 0 as ::core::ffi::c_int;
                timelib_update_from_sse((*s).time);
                current_block_190 = 259606973132676092;
            }
            4976922244085895320 => {
                let mut f_0: ::core::ffi::c_double = 0.;
                let mut tptr_0: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut current_block_141: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_141 = 14133002253412689704;
                } else {
                    current_block_141 = 658414293874898657;
                }
                match current_block_141 {
                    14133002253412689704 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                tptr_0 = ptr;
                f_0 = timelib_get_nr(&raw mut ptr, 3 as ::core::ffi::c_int)
                    as ::core::ffi::c_double;
                if f_0 == TIMELIB_UNSET as ::core::ffi::c_double
                    || (ptr.offset_from(tptr_0) as ::core::ffi::c_long)
                        < 1 as ::core::ffi::c_long
                {
                    current_block_190 = 6938158527927677584;
                } else {
                    current_block_190 = 14978853949656116236;
                }
                match current_block_190 {
                    14978853949656116236 => {
                        (*(*s).time).us = (f_0
                            * pow(
                                10 as ::core::ffi::c_int as ::core::ffi::c_double,
                                (3 as ::core::ffi::c_long
                                    - ptr.offset_from(tptr_0) as ::core::ffi::c_long)
                                    as ::core::ffi::c_double,
                            ) * 1000 as ::core::ffi::c_int as ::core::ffi::c_double)
                            as timelib_sll;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_THREE_DIGIT_MILLISECOND,
                            b"A three digit millisecond could not be found\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            4235089732467486934 => {
                let mut f: ::core::ffi::c_double = 0.;
                let mut tptr: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut current_block_134: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_134 = 7315983924538012637;
                } else {
                    current_block_134 = 9008220588464243015;
                }
                match current_block_134 {
                    7315983924538012637 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                tptr = ptr;
                f = timelib_get_nr(&raw mut ptr, 6 as ::core::ffi::c_int)
                    as ::core::ffi::c_double;
                if f == TIMELIB_UNSET as ::core::ffi::c_double
                    || (ptr.offset_from(tptr) as ::core::ffi::c_long)
                        < 1 as ::core::ffi::c_long
                {
                    current_block_190 = 1830138855519935310;
                } else {
                    current_block_190 = 11529749468180514315;
                }
                match current_block_190 {
                    11529749468180514315 => {
                        (*(*s).time).us = (f
                            * pow(
                                10 as ::core::ffi::c_int as ::core::ffi::c_double,
                                (6 as ::core::ffi::c_long
                                    - ptr.offset_from(tptr) as ::core::ffi::c_long)
                                    as ::core::ffi::c_double,
                            )) as timelib_sll;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_SIX_DIGIT_MICROSECOND,
                            b"A six digit microsecond could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            10357520176418200368 => {
                let mut length_1: ::core::ffi::c_int = 0;
                let mut sec: timelib_sll = 0;
                let mut current_block_126: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_126 = 17294538769010429813;
                } else {
                    current_block_126 = 7370318721998929769;
                }
                match current_block_126 {
                    17294538769010429813 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                sec = timelib_get_nr_ex(
                    &raw mut ptr,
                    2 as ::core::ffi::c_int,
                    &raw mut length_1,
                );
                if sec == TIMELIB_UNSET as timelib_sll
                    || length_1 != 2 as ::core::ffi::c_int
                {
                    current_block_190 = 16835199615365683821;
                } else {
                    current_block_190 = 5431927413890720344;
                }
                match current_block_190 {
                    16835199615365683821 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TWO_DIGIT_SECOND,
                            b"A two digit second could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {
                        (*(*s).time).have_time = 1 as ::core::ffi::c_uint;
                        (*(*s).time).s = sec;
                    }
                }
                current_block_190 = 259606973132676092;
            }
            1604201581803946138 => {
                let mut length_0: ::core::ffi::c_int = 0;
                let mut min: timelib_sll = 0;
                let mut current_block_118: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_118 = 10241167629170301496;
                } else {
                    current_block_118 = 16910810822589621899;
                }
                match current_block_118 {
                    10241167629170301496 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                min = timelib_get_nr_ex(
                    &raw mut ptr,
                    2 as ::core::ffi::c_int,
                    &raw mut length_0,
                );
                if min == TIMELIB_UNSET as timelib_sll
                    || length_0 != 2 as ::core::ffi::c_int
                {
                    current_block_190 = 7079180960716815705;
                } else {
                    current_block_190 = 13256895345714485905;
                }
                match current_block_190 {
                    7079180960716815705 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TWO_DIGIT_MINUTE,
                            b"A two digit minute could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {
                        (*(*s).time).have_time = 1 as ::core::ffi::c_uint;
                        (*(*s).time).i = min;
                    }
                }
                current_block_190 = 259606973132676092;
            }
            295929002459636779 => {
                let mut current_block_110: u64;
                if (*(*s).time).h == TIMELIB_UNSET as timelib_sll {
                    current_block_110 = 16375338222180917333;
                } else {
                    current_block_110 = 17623951255125923504;
                }
                match current_block_110 {
                    16375338222180917333 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_MERIDIAN_BEFORE_HOUR,
                            b"Meridian can only come after an hour has been found\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                tmp = timelib_meridian_with_check(&raw mut ptr, (*(*s).time).h);
                if tmp == TIMELIB_UNSET as timelib_sll {
                    current_block_190 = 1013506999122146761;
                } else {
                    current_block_190 = 13823707972521062695;
                }
                match current_block_190 {
                    1013506999122146761 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_MERIDIAN,
                            b"A meridian could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {
                        (*(*s).time).have_time = 1 as ::core::ffi::c_uint;
                        let mut current_block_115: u64;
                        if (*(*s).time).h != TIMELIB_UNSET as timelib_sll {
                            current_block_115 = 9508502311343125869;
                        } else {
                            current_block_115 = 11162283542402356847;
                        }
                        match current_block_115 {
                            9508502311343125869 => {
                                (*(*s).time).h += tmp;
                            }
                            _ => {}
                        }
                    }
                }
                current_block_190 = 259606973132676092;
            }
            13163161473706927566 => {
                let mut current_block_104: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_104 = 14483658890531361756;
                } else {
                    current_block_104 = 12065775993741208975;
                }
                match current_block_104 {
                    14483658890531361756 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                (*(*s).time).h = timelib_get_nr(&raw mut ptr, 2 as ::core::ffi::c_int);
                if (*(*s).time).h == TIMELIB_UNSET as timelib_sll {
                    current_block_190 = 5404178929002277151;
                } else {
                    current_block_190 = 2522825242109451841;
                }
                match current_block_190 {
                    2522825242109451841 => {
                        (*(*s).time).have_time = 1 as ::core::ffi::c_uint;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TWO_DIGIT_HOUR,
                            b"A two digit hour could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            15808980287808033147 => {
                let mut current_block_97: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_97 = 13824533195664196414;
                } else {
                    current_block_97 = 796174441944384681;
                }
                match current_block_97 {
                    13824533195664196414 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                (*(*s).time).h = timelib_get_nr(&raw mut ptr, 2 as ::core::ffi::c_int);
                if (*(*s).time).h == TIMELIB_UNSET as timelib_sll {
                    current_block_190 = 2705889988320590074;
                } else {
                    current_block_190 = 6950488995570599823;
                }
                match current_block_190 {
                    2705889988320590074 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TWO_DIGIT_HOUR,
                            b"A two digit hour could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {
                        if (*(*s).time).h > 12 as timelib_sll {
                            current_block_190 = 9521147444787763968;
                        } else {
                            current_block_190 = 2652804691515851435;
                        }
                        match current_block_190 {
                            2652804691515851435 => {
                                (*(*s).time).have_time = 1 as ::core::ffi::c_uint;
                            }
                            _ => {
                                add_pbf_error(
                                    s,
                                    TIMELIB_ERR_HOUR_LARGER_THAN_12,
                                    b"Hour cannot be higher than 12\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    string,
                                    begin,
                                );
                            }
                        }
                    }
                }
                current_block_190 = 259606973132676092;
            }
            1072265517649210969 => {
                let mut current_block_91: u64;
                if strchr(
                        b"+-0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_91 = 2616667235040759262;
                } else {
                    current_block_91 = 517042441694919077;
                }
                match current_block_91 {
                    2616667235040759262 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                (*(*s).time).y = timelib_get_signed_nr(
                    s,
                    &raw mut ptr,
                    19 as ::core::ffi::c_int,
                ) as timelib_sll;
                if (*(*s).time).y == TIMELIB_UNSET as timelib_sll {
                    current_block_190 = 7416055328783156979;
                } else {
                    current_block_190 = 8937240710477387595;
                }
                match current_block_190 {
                    8937240710477387595 => {
                        (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_FOUR_DIGIT_YEAR,
                            b"An expanded digit year could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            2193174721315737989 => {
                let mut current_block_85: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_85 = 8062065914618164218;
                } else {
                    current_block_85 = 8102658916883067714;
                }
                match current_block_85 {
                    8062065914618164218 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                (*(*s).time).y = timelib_get_nr(&raw mut ptr, 4 as ::core::ffi::c_int);
                if (*(*s).time).y == TIMELIB_UNSET as timelib_sll {
                    current_block_190 = 11869735117417356968;
                } else {
                    current_block_190 = 6471821049853688503;
                }
                match current_block_190 {
                    6471821049853688503 => {
                        (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_FOUR_DIGIT_YEAR,
                            b"A four digit year could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            7189308829251266000 => {
                let mut length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut current_block_68: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_68 = 7330218953828964527;
                } else {
                    current_block_68 = 7419121793134201633;
                }
                match current_block_68 {
                    7330218953828964527 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                (*(*s).time).y = timelib_get_nr_ex(
                    &raw mut ptr,
                    2 as ::core::ffi::c_int,
                    &raw mut length,
                );
                if (*(*s).time).y == TIMELIB_UNSET as timelib_sll {
                    current_block_190 = 2723324002591448311;
                } else {
                    current_block_190 = 8834769789432328951;
                }
                match current_block_190 {
                    2723324002591448311 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TWO_DIGIT_YEAR,
                            b"A two digit year could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {
                        (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                        let mut current_block_80: u64;
                        if (*(*s).time).y == TIMELIB_UNSET as timelib_sll
                            || length >= 4 as ::core::ffi::c_int
                        {
                            current_block_80 = 3879520548144599102;
                        } else {
                            current_block_80 = 11739054925370445424;
                        }
                        match current_block_80 {
                            11739054925370445424 => {
                                let mut current_block_79: u64;
                                if (*(*s).time).y < 100 as timelib_sll {
                                    current_block_79 = 5854763015135596753;
                                } else {
                                    current_block_79 = 6002151390280567665;
                                }
                                match current_block_79 {
                                    5854763015135596753 => {
                                        let mut current_block_77: u64;
                                        if (*(*s).time).y < 70 as timelib_sll {
                                            current_block_77 = 15514718523126015390;
                                        } else {
                                            current_block_77 = 479107131381816815;
                                        }
                                        match current_block_77 {
                                            479107131381816815 => {
                                                (*(*s).time).y += 1900 as timelib_sll;
                                            }
                                            _ => {
                                                (*(*s).time).y += 2000 as timelib_sll;
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                }
                current_block_190 = 259606973132676092;
            }
            14893029325846850110 => {
                tmp = timelib_lookup_month(&raw mut ptr) as timelib_sll;
                if php_zend_type_core::value_is_zero(tmp) {
                    current_block_190 = 5372832139739605200;
                } else {
                    current_block_190 = 13660591889533726445;
                }
                match current_block_190 {
                    5372832139739605200 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TEXTUAL_MONTH,
                            b"A textual month could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {
                        (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                        (*(*s).time).m = tmp;
                    }
                }
                current_block_190 = 259606973132676092;
            }
            16383682169377114800 => {
                let mut current_block_58: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_58 = 6528285054092551010;
                } else {
                    current_block_58 = 17728966195399430138;
                }
                match current_block_58 {
                    6528285054092551010 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                (*(*s).time).m = timelib_get_nr(&raw mut ptr, 2 as ::core::ffi::c_int);
                if (*(*s).time).m == TIMELIB_UNSET as timelib_sll {
                    current_block_190 = 9925100494328262799;
                } else {
                    current_block_190 = 5807581744382915773;
                }
                match current_block_190 {
                    5807581744382915773 => {
                        (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TWO_DIGIT_MONTH,
                            b"A two digit month could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            11406598023360564284 => {
                let mut current_block_44: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_44 = 16799951812150840583;
                } else {
                    current_block_44 = 6174974146017752131;
                }
                match current_block_44 {
                    16799951812150840583 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                let mut current_block_48: u64;
                if (*(*s).time).y == TIMELIB_UNSET as timelib_sll {
                    current_block_48 = 6476622998065200121;
                } else {
                    current_block_48 = 14945149239039849694;
                }
                match current_block_48 {
                    6476622998065200121 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_MERIDIAN_BEFORE_HOUR,
                            b"A 'day of year' can only come after a year has been found\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                tmp = timelib_get_nr(&raw mut ptr, 3 as ::core::ffi::c_int);
                if tmp == TIMELIB_UNSET as timelib_sll {
                    current_block_190 = 7990025728955927862;
                } else {
                    current_block_190 = 13321564401369230990;
                }
                match current_block_190 {
                    13321564401369230990 => {
                        let mut current_block_55: u64;
                        if (*(*s).time).y != TIMELIB_UNSET as timelib_sll {
                            current_block_55 = 17747245473264231573;
                        } else {
                            current_block_55 = 8545136480011357681;
                        }
                        match current_block_55 {
                            17747245473264231573 => {
                                (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                                (*(*s).time).m = 1 as timelib_sll;
                                (*(*s).time).d = tmp + 1 as timelib_sll;
                                timelib_do_normalize((*s).time);
                            }
                            _ => {}
                        }
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_THREE_DIGIT_DAY_OF_YEAR,
                            b"A three digit day-of-year could not be found\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            11807502950390451246 => {
                let mut current_block_37: u64;
                if strchr(
                        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
                        *ptr as ::core::ffi::c_int,
                    )
                    .is_null()
                {
                    current_block_37 = 6417057564578538666;
                } else {
                    current_block_37 = 7746103178988627676;
                }
                match current_block_37 {
                    6417057564578538666 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_UNEXPECTED_DATA,
                            b"Unexpected data found.\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                    _ => {}
                }
                (*(*s).time).d = timelib_get_nr(&raw mut ptr, 2 as ::core::ffi::c_int);
                if (*(*s).time).d == TIMELIB_UNSET as timelib_sll {
                    current_block_190 = 572715077006366937;
                } else {
                    current_block_190 = 15512526488502093901;
                }
                match current_block_190 {
                    15512526488502093901 => {
                        (*(*s).time).have_date = 1 as ::core::ffi::c_uint;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TWO_DIGIT_DAY,
                            b"A two digit day could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
                current_block_190 = 259606973132676092;
            }
            8963160506364066119 => {
                current_block_190 = 14359455889292382949;
            }
            15284768218827541031 => {
                timelib_skip_day_suffix(&raw mut ptr);
                current_block_190 = 259606973132676092;
            }
            8385374433355252207 => {
                timelib_eat_spaces(&raw mut ptr);
                current_block_190 = 259606973132676092;
            }
            15472204612265328315 => {
                timelib_time_reset_unset_fields((*s).time);
                current_block_190 = 259606973132676092;
            }
            11739029591585778775 => {
                ptr = ptr.offset(1);
                current_block_190 = 259606973132676092;
            }
            15568969080397088662 => {
                timelib_eat_until_separator(&raw mut ptr);
                current_block_190 = 259606973132676092;
            }
            2711446258322330814 => {
                allow_extra = true_0 != 0;
                current_block_190 = 259606973132676092;
            }
            _ => {}
        }
        match current_block_190 {
            14359455889292382949 => {
                let mut tmprel: *const timelib_relunit = ::core::ptr::null::<
                    timelib_relunit,
                >();
                tmprel = timelib_lookup_relunit(&raw mut ptr);
                if php_zend_type_core::ptr_is_absent(tmprel.is_null()) {
                    current_block_190 = 8693738493027456495;
                } else {
                    current_block_190 = 17788412896529399552;
                }
                match current_block_190 {
                    17788412896529399552 => {
                        (*in_0.time).have_relative = 1 as ::core::ffi::c_uint;
                        (*in_0.time).relative.have_weekday_relative = 1
                            as ::core::ffi::c_uint;
                        (*in_0.time).relative.weekday = (*tmprel).multiplier;
                        (*in_0.time).relative.weekday_behavior = 1 as ::core::ffi::c_int;
                    }
                    _ => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_NO_TEXTUAL_DAY,
                            b"A textual day could not be found\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            begin,
                        );
                    }
                }
            }
            _ => {}
        }
        fptr = fptr.offset(1);
    }
    let mut current_block_199: u64;
    if *ptr != 0 {
        current_block_199 = 444129604713740910;
    } else {
        current_block_199 = 10376002978872739088;
    }
    match current_block_199 {
        444129604713740910 => {
            let mut current_block_197: u64;
            if allow_extra {
                current_block_197 = 8198132709790508511;
            } else {
                current_block_197 = 3906822848181906220;
            }
            match current_block_197 {
                3906822848181906220 => {
                    add_pbf_error(
                        s,
                        TIMELIB_ERR_TRAILING_DATA,
                        b"Trailing data\0" as *const u8 as *const ::core::ffi::c_char,
                        string,
                        ptr,
                    );
                }
                _ => {
                    add_pbf_warning(
                        s,
                        TIMELIB_WARN_TRAILING_DATA,
                        b"Trailing data\0" as *const u8 as *const ::core::ffi::c_char,
                        string,
                        ptr,
                    );
                }
            }
        }
        _ => {}
    }
    let mut current_block_209: u64;
    if *fptr != 0 {
        current_block_209 = 12691661418490471423;
    } else {
        current_block_209 = 14800950693471784367;
    }
    match current_block_209 {
        12691661418490471423 => {
            let mut done: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while php_zend_type_core::value_is_nonzero(*fptr as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(done) {
                let mut current_block_204: u64;
                match timelib_lookup_format(*fptr, format_map) as ::core::ffi::c_uint {
                    23 => {
                        current_block_204 = 12563538558683737447;
                    }
                    24 => {
                        current_block_204 = 9260162449401709432;
                    }
                    0 => {
                        current_block_204 = 17342404680090366851;
                    }
                    _ => {
                        current_block_204 = 17360900828749698790;
                    }
                }
                match current_block_204 {
                    17360900828749698790 => {
                        add_pbf_error(
                            s,
                            TIMELIB_ERR_DATA_MISSING,
                            b"Not enough data available to satisfy format\0" as *const u8
                                as *const ::core::ffi::c_char,
                            string,
                            ptr,
                        );
                        done = 1 as ::core::ffi::c_int;
                    }
                    12563538558683737447 => {
                        timelib_time_reset_fields((*s).time);
                    }
                    9260162449401709432 => {
                        timelib_time_reset_unset_fields((*s).time);
                    }
                    _ => {}
                }
                fptr = fptr.offset(1);
            }
        }
        _ => {}
    }
    let mut current_block_223: u64;
    if (*(*s).time).h != TIMELIB_UNSET as timelib_sll
        || (*(*s).time).i != TIMELIB_UNSET as timelib_sll
        || (*(*s).time).s != TIMELIB_UNSET as timelib_sll
        || (*(*s).time).us != TIMELIB_UNSET as timelib_sll
    {
        current_block_223 = 14723351692138084861;
    } else {
        current_block_223 = 13475623910364476264;
    }
    match current_block_223 {
        14723351692138084861 => {
            let mut current_block_212: u64;
            if (*(*s).time).h == TIMELIB_UNSET as timelib_sll {
                current_block_212 = 4320962301225890772;
            } else {
                current_block_212 = 9453736210978095594;
            }
            match current_block_212 {
                4320962301225890772 => {
                    (*(*s).time).h = 0 as timelib_sll;
                }
                _ => {}
            }
            let mut current_block_215: u64;
            if (*(*s).time).i == TIMELIB_UNSET as timelib_sll {
                current_block_215 = 17034918949615525785;
            } else {
                current_block_215 = 10639370331222775323;
            }
            match current_block_215 {
                17034918949615525785 => {
                    (*(*s).time).i = 0 as timelib_sll;
                }
                _ => {}
            }
            let mut current_block_218: u64;
            if (*(*s).time).s == TIMELIB_UNSET as timelib_sll {
                current_block_218 = 16684018710601826155;
            } else {
                current_block_218 = 11721891865182793480;
            }
            match current_block_218 {
                16684018710601826155 => {
                    (*(*s).time).s = 0 as timelib_sll;
                }
                _ => {}
            }
            let mut current_block_221: u64;
            if (*(*s).time).us == TIMELIB_UNSET as timelib_sll {
                current_block_221 = 8709815954996658092;
            } else {
                current_block_221 = 18078460720374183796;
            }
            match current_block_221 {
                8709815954996658092 => {
                    (*(*s).time).us = 0 as timelib_sll;
                }
                _ => {}
            }
        }
        _ => {}
    }
    let mut current_block_226: u64;
    if (*(*s).time).y != TIMELIB_UNSET as timelib_sll
        && (iso_week_of_year != TIMELIB_UNSET || iso_year != TIMELIB_UNSET
            || iso_day_of_week != TIMELIB_UNSET)
    {
        current_block_226 = 2794870492977015345;
    } else {
        current_block_226 = 13714309095952152938;
    }
    match current_block_226 {
        2794870492977015345 => {
            add_pbf_error(
                s,
                TIMELIB_ERR_MIX_ISO_WITH_NATURAL,
                b"Mixing of ISO dates with natural dates is not allowed\0" as *const u8
                    as *const ::core::ffi::c_char,
                string,
                ptr,
            );
        }
        _ => {}
    }
    let mut current_block_229: u64;
    if iso_year != TIMELIB_UNSET
        && ((*(*s).time).y != TIMELIB_UNSET as timelib_sll
            || (*(*s).time).m != TIMELIB_UNSET as timelib_sll
            || (*(*s).time).d != TIMELIB_UNSET as timelib_sll)
    {
        current_block_229 = 4253140123906974056;
    } else {
        current_block_229 = 6070092595894568400;
    }
    match current_block_229 {
        4253140123906974056 => {
            add_pbf_error(
                s,
                TIMELIB_ERR_MIX_ISO_WITH_NATURAL,
                b"Mixing of ISO dates with natural dates is not allowed\0" as *const u8
                    as *const ::core::ffi::c_char,
                string,
                ptr,
            );
        }
        _ => {}
    }
    let mut current_block_241: u64;
    if iso_year != TIMELIB_UNSET {
        current_block_241 = 2606663910910355487;
    } else {
        current_block_241 = 4050268373526174;
    }
    match current_block_241 {
        4050268373526174 => {
            let mut current_block_240: u64;
            if iso_week_of_year != TIMELIB_UNSET || iso_day_of_week != TIMELIB_UNSET {
                current_block_240 = 10223170376184624358;
            } else {
                current_block_240 = 4001239642700071046;
            }
            match current_block_240 {
                10223170376184624358 => {
                    add_pbf_warning(
                        s,
                        TIMELIB_WARN_INVALID_DATE,
                        b"The parsed date was invalid\0" as *const u8
                            as *const ::core::ffi::c_char,
                        string,
                        ptr,
                    );
                }
                _ => {}
            }
        }
        _ => {
            let mut current_block_232: u64;
            if iso_week_of_year == TIMELIB_UNSET {
                current_block_232 = 3622819775406810216;
            } else {
                current_block_232 = 12364753662483254401;
            }
            match current_block_232 {
                3622819775406810216 => {
                    iso_week_of_year = 1 as ::core::ffi::c_int;
                }
                _ => {}
            }
            let mut current_block_235: u64;
            if iso_day_of_week == TIMELIB_UNSET {
                current_block_235 = 10995941774957397090;
            } else {
                current_block_235 = 14065265019409502504;
            }
            match current_block_235 {
                10995941774957397090 => {
                    iso_day_of_week = 1 as ::core::ffi::c_int;
                }
                _ => {}
            }
            timelib_date_from_isodate(
                iso_year as timelib_sll,
                iso_week_of_year as timelib_sll,
                iso_day_of_week as timelib_sll,
                &raw mut (*(*s).time).y,
                &raw mut (*(*s).time).m,
                &raw mut (*(*s).time).d,
            );
        }
    }
    let mut current_block_244: u64;
    if (*(*s).time).h != TIMELIB_UNSET as timelib_sll
        && (*(*s).time).i != TIMELIB_UNSET as timelib_sll
        && (*(*s).time).s != TIMELIB_UNSET as timelib_sll
        && timelib_valid_time((*(*s).time).h, (*(*s).time).i, (*(*s).time).s) == 0
    {
        current_block_244 = 10632679619850208969;
    } else {
        current_block_244 = 11475295656646479480;
    }
    match current_block_244 {
        10632679619850208969 => {
            add_pbf_warning(
                s,
                TIMELIB_WARN_INVALID_TIME,
                b"The parsed time was invalid\0" as *const u8
                    as *const ::core::ffi::c_char,
                string,
                ptr,
            );
        }
        _ => {}
    }
    let mut current_block_247: u64;
    if (*(*s).time).y != TIMELIB_UNSET as timelib_sll
        && (*(*s).time).m != TIMELIB_UNSET as timelib_sll
        && (*(*s).time).d != TIMELIB_UNSET as timelib_sll
        && timelib_valid_date((*(*s).time).y, (*(*s).time).m, (*(*s).time).d) == 0
    {
        current_block_247 = 5570191647560941737;
    } else {
        current_block_247 = 13493279574219925475;
    }
    match current_block_247 {
        5570191647560941737 => {
            add_pbf_warning(
                s,
                TIMELIB_WARN_INVALID_DATE,
                b"The parsed date was invalid\0" as *const u8
                    as *const ::core::ffi::c_char,
                string,
                ptr,
            );
        }
        _ => {}
    }
    let mut current_block_252: u64;
    if php_zend_type_core::ptr_is_present(errors.is_null()) {
        current_block_252 = 6660696667549920226;
    } else {
        current_block_252 = 15375688482130298215;
    }
    match current_block_252 {
        15375688482130298215 => {
            timelib_error_container_dtor(in_0.errors);
        }
        _ => {
            *errors = in_0.errors;
        }
    }
    return in_0.time;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_fill_holes(
    mut parsed: *mut timelib_time,
    mut now: *mut timelib_time,
    mut options: ::core::ffi::c_int,
) {
    let mut current_block_4: u64;
    if php_zend_type_core::flags_are_clear(options, TIMELIB_OVERRIDE_TIME) && php_zend_type_core::value_is_nonzero((*parsed).have_date)
        && php_zend_type_core::value_is_zero((*parsed).have_time)
    {
        current_block_4 = 18088007599891946824;
    } else {
        current_block_4 = 10680521327981672866;
    }
    match current_block_4 {
        18088007599891946824 => {
            (*parsed).h = 0 as timelib_sll;
            (*parsed).i = 0 as timelib_sll;
            (*parsed).s = 0 as timelib_sll;
            (*parsed).us = 0 as timelib_sll;
        }
        _ => {}
    }
    let mut current_block_11: u64;
    if (*parsed).y != TIMELIB_UNSET as timelib_sll
        || (*parsed).m != TIMELIB_UNSET as timelib_sll
        || (*parsed).d != TIMELIB_UNSET as timelib_sll
        || (*parsed).h != TIMELIB_UNSET as timelib_sll
        || (*parsed).i != TIMELIB_UNSET as timelib_sll
        || (*parsed).s != TIMELIB_UNSET as timelib_sll
    {
        current_block_11 = 715039052867723359;
    } else {
        current_block_11 = 735147466149431745;
    }
    match current_block_11 {
        735147466149431745 => {
            let mut current_block_9: u64;
            if (*parsed).us == TIMELIB_UNSET as timelib_sll {
                current_block_9 = 7815301370352969686;
            } else {
                current_block_9 = 17216689946888361452;
            }
            match current_block_9 {
                7815301370352969686 => {
                    (*parsed).us = if (*now).us != TIMELIB_UNSET as timelib_sll {
                        (*now).us
                    } else {
                        0 as timelib_sll
                    };
                }
                _ => {}
            }
        }
        _ => {
            let mut current_block_6: u64;
            if (*parsed).us == TIMELIB_UNSET as timelib_sll {
                current_block_6 = 7095457783677275021;
            } else {
                current_block_6 = 11875828834189669668;
            }
            match current_block_6 {
                7095457783677275021 => {
                    (*parsed).us = 0 as timelib_sll;
                }
                _ => {}
            }
        }
    }
    let mut current_block_13: u64;
    if (*parsed).y == TIMELIB_UNSET as timelib_sll {
        current_block_13 = 13109137661213826276;
    } else {
        current_block_13 = 17965632435239708295;
    }
    match current_block_13 {
        13109137661213826276 => {
            (*parsed).y = if (*now).y != TIMELIB_UNSET as timelib_sll {
                (*now).y
            } else {
                0 as timelib_sll
            };
        }
        _ => {}
    }
    let mut current_block_15: u64;
    if (*parsed).m == TIMELIB_UNSET as timelib_sll {
        current_block_15 = 7651349459974463963;
    } else {
        current_block_15 = 2979737022853876585;
    }
    match current_block_15 {
        7651349459974463963 => {
            (*parsed).m = if (*now).m != TIMELIB_UNSET as timelib_sll {
                (*now).m
            } else {
                0 as timelib_sll
            };
        }
        _ => {}
    }
    let mut current_block_17: u64;
    if (*parsed).d == TIMELIB_UNSET as timelib_sll {
        current_block_17 = 10599921512955367680;
    } else {
        current_block_17 = 12349973810996921269;
    }
    match current_block_17 {
        10599921512955367680 => {
            (*parsed).d = if (*now).d != TIMELIB_UNSET as timelib_sll {
                (*now).d
            } else {
                0 as timelib_sll
            };
        }
        _ => {}
    }
    let mut current_block_19: u64;
    if (*parsed).h == TIMELIB_UNSET as timelib_sll {
        current_block_19 = 7976072742316086414;
    } else {
        current_block_19 = 1054647088692577877;
    }
    match current_block_19 {
        7976072742316086414 => {
            (*parsed).h = if (*now).h != TIMELIB_UNSET as timelib_sll {
                (*now).h
            } else {
                0 as timelib_sll
            };
        }
        _ => {}
    }
    let mut current_block_21: u64;
    if (*parsed).i == TIMELIB_UNSET as timelib_sll {
        current_block_21 = 5143058163439228106;
    } else {
        current_block_21 = 17833034027772472439;
    }
    match current_block_21 {
        5143058163439228106 => {
            (*parsed).i = if (*now).i != TIMELIB_UNSET as timelib_sll {
                (*now).i
            } else {
                0 as timelib_sll
            };
        }
        _ => {}
    }
    let mut current_block_23: u64;
    if (*parsed).s == TIMELIB_UNSET as timelib_sll {
        current_block_23 = 5948590327928692120;
    } else {
        current_block_23 = 13242334135786603907;
    }
    match current_block_23 {
        5948590327928692120 => {
            (*parsed).s = if (*now).s != TIMELIB_UNSET as timelib_sll {
                (*now).s
            } else {
                0 as timelib_sll
            };
        }
        _ => {}
    }
    let mut current_block_33: u64;
    if php_zend_type_core::ptr_is_absent((*parsed).tz_info.is_null()) {
        current_block_33 = 13797916685926291137;
    } else {
        current_block_33 = 14818589718467733107;
    }
    match current_block_33 {
        13797916685926291137 => {
            (*parsed).tz_info = if php_zend_type_core::ptr_is_present((*now).tz_info.is_null()) {
                if php_zend_type_core::flags_are_clear(options, TIMELIB_NO_CLONE) {
                    timelib_tzinfo_clone((*now).tz_info)
                } else {
                    (*now).tz_info
                }
            } else {
                ::core::ptr::null_mut::<timelib_tzinfo>()
            };
            let mut current_block_26: u64;
            if (*parsed).z == TIMELIB_UNSET {
                current_block_26 = 5601891728916014340;
            } else {
                current_block_26 = 2668756484064249700;
            }
            match current_block_26 {
                5601891728916014340 => {
                    (*parsed).z = if (*now).z != TIMELIB_UNSET {
                        (*now).z
                    } else {
                        0 as ::core::ffi::c_int
                    };
                }
                _ => {}
            }
            let mut current_block_28: u64;
            if (*parsed).dst == TIMELIB_UNSET {
                current_block_28 = 1109700713171191020;
            } else {
                current_block_28 = 11298138898191919651;
            }
            match current_block_28 {
                1109700713171191020 => {
                    (*parsed).dst = if (*now).dst != TIMELIB_UNSET {
                        (*now).dst
                    } else {
                        0 as ::core::ffi::c_int
                    };
                }
                _ => {}
            }
            let mut current_block_31: u64;
            if php_zend_type_core::ptr_is_absent((*parsed).tz_abbr.is_null()) {
                current_block_31 = 13472856163611868459;
            } else {
                current_block_31 = 6669252993407410313;
            }
            match current_block_31 {
                13472856163611868459 => {
                    (*parsed).tz_abbr = if php_zend_type_core::ptr_is_present((*now).tz_abbr.is_null()) {
                        _estrdup((*now).tz_abbr)
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_char>()
                    };
                }
                _ => {}
            }
        }
        _ => {}
    }
    let mut current_block_37: u64;
    if (*parsed).zone_type == 0 as ::core::ffi::c_uint
        && (*now).zone_type != 0 as ::core::ffi::c_uint
    {
        current_block_37 = 15345278821338558188;
    } else {
        current_block_37 = 11932355480408055363;
    }
    match current_block_37 {
        15345278821338558188 => {
            (*parsed).zone_type = (*now).zone_type;
            (*parsed).is_localtime = 1 as ::core::ffi::c_uint;
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn timelib_timezone_id_from_abbr(
    mut abbr: *const ::core::ffi::c_char,
    mut gmtoffset: timelib_long,
    mut isdst: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    let mut tp: *const timelib_tz_lookup_table = ::core::ptr::null::<
        timelib_tz_lookup_table,
    >();
    tp = abbr_search(abbr, gmtoffset, isdst);
    let mut current_block_4: u64;
    if php_zend_type_core::ptr_is_present(tp.is_null()) {
        current_block_4 = 10771263883588581193;
    } else {
        current_block_4 = 16668937799742929182;
    }
    match current_block_4 {
        16668937799742929182 => return ::core::ptr::null::<::core::ffi::c_char>(),
        _ => return (*tp).full_tz_name,
    };
}
#[no_mangle]
pub unsafe extern "C" fn timelib_timezone_abbreviations_list() -> *const timelib_tz_lookup_table {
    return &raw const timelib_timezone_lookup as *const timelib_tz_lookup_table;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
