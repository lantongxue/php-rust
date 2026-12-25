extern "C" {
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn timelib_rel_time_ctor() -> *mut timelib_rel_time;
    fn timelib_rel_time_dtor(t: *mut timelib_rel_time);
    fn timelib_time_ctor() -> *mut timelib_time;
    fn timelib_time_dtor(t: *mut timelib_time);
    fn timelib_error_container_dtor(errors: *mut timelib_error_container);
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
    pub begin: *mut timelib_time,
    pub end: *mut timelib_time,
    pub period: *mut timelib_rel_time,
    pub recurrences: ::core::ffi::c_int,
    pub have_period: ::core::ffi::c_int,
    pub have_recurrences: ::core::ffi::c_int,
    pub have_date: ::core::ffi::c_int,
    pub have_begin_date: ::core::ffi::c_int,
    pub have_end_date: ::core::ffi::c_int,
}
pub type uchar = ::core::ffi::c_uchar;
pub const _ISspace: C2RustUnnamed_4 = 8192;
pub type C2RustUnnamed_4 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_4 = 8;
pub const _ISpunct: C2RustUnnamed_4 = 4;
pub const _IScntrl: C2RustUnnamed_4 = 2;
pub const _ISblank: C2RustUnnamed_4 = 1;
pub const _ISgraph: C2RustUnnamed_4 = 32768;
pub const _ISprint: C2RustUnnamed_4 = 16384;
pub const _ISxdigit: C2RustUnnamed_4 = 4096;
pub const _ISdigit: C2RustUnnamed_4 = 2048;
pub const _ISalpha: C2RustUnnamed_4 = 1024;
pub const _ISlower: C2RustUnnamed_4 = 512;
pub const _ISupper: C2RustUnnamed_4 = 256;
pub const TIMELIB_ZONETYPE_OFFSET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TIMELIB_UNSET: ::core::ffi::c_int = -(9999999 as ::core::ffi::c_int);
pub const EOI: ::core::ffi::c_int = 257 as ::core::ffi::c_int;
pub const TIMELIB_PERIOD: ::core::ffi::c_int = 260 as ::core::ffi::c_int;
pub const TIMELIB_ISO_DATE: ::core::ffi::c_int = 261 as ::core::ffi::c_int;
pub const TIMELIB_MAX_ERRORS: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
unsafe extern "C" fn add_error(mut s: *mut Scanner, mut error: *const ::core::ffi::c_char) {
    if (*(*s).errors).error_count >= TIMELIB_MAX_ERRORS {
        return;
    }
    (*(*s).errors).error_count += 1;
    (*(*s).errors).error_messages = _erealloc(
        (*(*s).errors).error_messages as *mut ::core::ffi::c_void,
        ((*(*s).errors).error_count as size_t)
            .wrapping_mul(::core::mem::size_of::<timelib_error_message>() as size_t),
    ) as *mut timelib_error_message;
    (*(*(*s).errors)
        .error_messages
        .offset(((*(*s).errors).error_count - 1 as ::core::ffi::c_int) as isize))
    .position = (if php_zend_type_core::ptr_is_present((*s).tok.is_null()) {
        (*s).tok.offset_from((*s).str_0) as ::core::ffi::c_long
    } else {
        0 as ::core::ffi::c_long
    }) as ::core::ffi::c_int;
    (*(*(*s).errors)
        .error_messages
        .offset(((*(*s).errors).error_count - 1 as ::core::ffi::c_int) as isize))
    .character = (if php_zend_type_core::ptr_is_present((*s).tok.is_null()) {
        *(*s).tok as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_char;
    let ref mut fresh0 = (*(*(*s).errors)
        .error_messages
        .offset(((*(*s).errors).error_count - 1 as ::core::ffi::c_int) as isize))
    .message;
    *fresh0 = _estrdup(error);
}
unsafe extern "C" fn timelib_string(mut s: *mut Scanner) -> *mut ::core::ffi::c_char {
    let mut tmp: *mut ::core::ffi::c_char = _ecalloc(
        1 as size_t,
        ((*s).cur.offset_from((*s).tok) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
            as size_t,
    ) as *mut ::core::ffi::c_char;
    memcpy(
        tmp as *mut ::core::ffi::c_void,
        (*s).tok as *const ::core::ffi::c_void,
        (*s).cur.offset_from((*s).tok) as ::core::ffi::c_long as size_t,
    );
    return tmp;
}
unsafe extern "C" fn timelib_get_nr(
    mut ptr: *mut *const ::core::ffi::c_char,
    mut max_length: ::core::ffi::c_int,
) -> timelib_sll {
    let mut begin: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp_nr: timelib_sll = TIMELIB_UNSET as timelib_sll;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while (**ptr as ::core::ffi::c_int) < '0' as i32 || **ptr as ::core::ffi::c_int > '9' as i32 {
        if **ptr as ::core::ffi::c_int == '\0' as i32 {
            return TIMELIB_UNSET as timelib_sll;
        }
        *ptr = (*ptr).offset(1);
    }
    begin = *ptr;
    while **ptr as ::core::ffi::c_int >= '0' as i32
        && **ptr as ::core::ffi::c_int <= '9' as i32
        && len < max_length
    {
        *ptr = (*ptr).offset(1);
        len += 1;
    }
    end = *ptr;
    str = _ecalloc(
        1 as size_t,
        (end.offset_from(begin) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as size_t,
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
unsafe extern "C" fn timelib_get_unsigned_nr(
    mut ptr: *mut *const ::core::ffi::c_char,
    mut max_length: ::core::ffi::c_int,
) -> timelib_ull {
    let mut dir: timelib_ull = 1 as timelib_ull;
    while ((**ptr as ::core::ffi::c_int) < '0' as i32 || **ptr as ::core::ffi::c_int > '9' as i32)
        && **ptr as ::core::ffi::c_int != '+' as i32
        && **ptr as ::core::ffi::c_int != '-' as i32
    {
        if **ptr as ::core::ffi::c_int == '\0' as i32 {
            return TIMELIB_UNSET as timelib_ull;
        }
        *ptr = (*ptr).offset(1);
    }
    while **ptr as ::core::ffi::c_int == '+' as i32 || **ptr as ::core::ffi::c_int == '-' as i32 {
        if **ptr as ::core::ffi::c_int == '-' as i32 {
            dir = dir.wrapping_mul(-(1 as ::core::ffi::c_int) as timelib_ull);
        }
        *ptr = (*ptr).offset(1);
    }
    return dir.wrapping_mul(timelib_get_nr(ptr, max_length) as timelib_ull);
}
unsafe extern "C" fn scan(mut s: *mut Scanner) -> ::core::ffi::c_int {
    let mut yych: uchar = 0;
    let mut yyaccept: ::core::ffi::c_uint = 0;
    static mut yybm: [::core::ffi::c_uchar; 256] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    let mut current_block: u64;
    let mut cursor: *mut uchar = (*s).cur;
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    '_std: loop {
        (*s).tok = cursor;
        (*s).len = 0 as ::core::ffi::c_uint;
        yych = 0;
        yyaccept = 0 as ::core::ffi::c_uint;
        if ((*s).lim.offset_from(cursor) as ::core::ffi::c_long) < 20 as ::core::ffi::c_long {
            return EOI;
        }
        yych = *cursor;
        if yych as ::core::ffi::c_int <= ',' as i32 {
            if yych as ::core::ffi::c_int <= '\n' as i32 {
                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                    current_block = 2719512138335094285;
                } else if yych as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int {
                    current_block = 16924917904204750491;
                } else if yych as ::core::ffi::c_int <= '\t' as i32 {
                    current_block = 11913429853522160501;
                } else {
                    current_block = 2719512138335094285;
                }
                match current_block {
                    16924917904204750491 => {}
                    11913429853522160501 => {}
                    _ => {
                        cursor = cursor.offset(1);
                        (*s).pos = cursor;
                        (*s).line = (*s).line.wrapping_add(1);
                        continue;
                    }
                }
            } else if yych as ::core::ffi::c_int == ' ' as i32 {
                current_block = 11913429853522160501;
            } else if yych as ::core::ffi::c_int <= '+' as i32 {
                current_block = 16924917904204750491;
            } else {
                current_block = 11913429853522160501;
            }
        } else {
            if yych as ::core::ffi::c_int <= 'O' as i32 {
                if yych as ::core::ffi::c_int <= '-' as i32 {
                    current_block = 16924917904204750491;
                } else if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 11913429853522160501;
                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    cursor = cursor.offset(1);
                    (*s).ptr = cursor;
                    yych = *(*s).ptr;
                    if yych as ::core::ffi::c_int <= '/' as i32 {
                        current_block = 11459959175219260272;
                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                        cursor = cursor.offset(1);
                        yych = *cursor;
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            current_block = 6002151390280567665;
                        } else if yych as ::core::ffi::c_int <= '9' as i32 {
                            cursor = cursor.offset(1);
                            yych = *cursor;
                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                current_block = 6002151390280567665;
                            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                cursor = cursor.offset(1);
                                yych = *cursor;
                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                    if yych as ::core::ffi::c_int == '-' as i32 {
                                        cursor = cursor.offset(1);
                                        yych = *cursor;
                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                            current_block = 6002151390280567665;
                                        } else {
                                            if yych as ::core::ffi::c_int <= '0' as i32 {
                                                cursor = cursor.offset(1);
                                                yych = *cursor;
                                                if yych as ::core::ffi::c_int <= '0' as i32 {
                                                    current_block = 6002151390280567665;
                                                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    current_block = 3697244933591009400;
                                                } else {
                                                    current_block = 6002151390280567665;
                                                }
                                            } else if yych as ::core::ffi::c_int <= '1' as i32 {
                                                cursor = cursor.offset(1);
                                                yych = *cursor;
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 6002151390280567665;
                                                } else if yych as ::core::ffi::c_int <= '2' as i32 {
                                                    current_block = 3697244933591009400;
                                                } else {
                                                    current_block = 6002151390280567665;
                                                }
                                            } else {
                                                current_block = 6002151390280567665;
                                            }
                                            match current_block {
                                                6002151390280567665 => {}
                                                _ => {
                                                    cursor = cursor.offset(1);
                                                    yych = *cursor;
                                                    if yych as ::core::ffi::c_int == '-' as i32 {
                                                        cursor = cursor.offset(1);
                                                        yych = *cursor;
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 6002151390280567665;
                                                        } else {
                                                            if yych as ::core::ffi::c_int
                                                                <= '0' as i32
                                                            {
                                                                cursor = cursor.offset(1);
                                                                yych = *cursor;
                                                                if yych as ::core::ffi::c_int
                                                                    <= '0' as i32
                                                                {
                                                                    current_block =
                                                                        6002151390280567665;
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= '9' as i32
                                                                {
                                                                    current_block =
                                                                        8285446922220654407;
                                                                } else {
                                                                    current_block =
                                                                        6002151390280567665;
                                                                }
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '2' as i32
                                                            {
                                                                cursor = cursor.offset(1);
                                                                yych = *cursor;
                                                                if yych as ::core::ffi::c_int
                                                                    <= '/' as i32
                                                                {
                                                                    current_block =
                                                                        6002151390280567665;
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= '9' as i32
                                                                {
                                                                    current_block =
                                                                        8285446922220654407;
                                                                } else {
                                                                    current_block =
                                                                        6002151390280567665;
                                                                }
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '3' as i32
                                                            {
                                                                cursor = cursor.offset(1);
                                                                yych = *cursor;
                                                                if yych as ::core::ffi::c_int
                                                                    <= '/' as i32
                                                                {
                                                                    current_block =
                                                                        6002151390280567665;
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= '1' as i32
                                                                {
                                                                    current_block =
                                                                        8285446922220654407;
                                                                } else {
                                                                    current_block =
                                                                        6002151390280567665;
                                                                }
                                                            } else {
                                                                current_block = 6002151390280567665;
                                                            }
                                                            match current_block {
                                                                6002151390280567665 => {}
                                                                _ => {
                                                                    cursor = cursor.offset(1);
                                                                    yych = *cursor;
                                                                    if yych as ::core::ffi::c_int
                                                                        == 'T' as i32
                                                                    {
                                                                        cursor = cursor.offset(1);
                                                                        yych = *cursor;
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            <= '/' as i32
                                                                        {
                                                                            current_block =
                                                                                6002151390280567665;
                                                                        } else {
                                                                            if yych as ::core::ffi::c_int <= '1' as i32 {
                                                                                cursor = cursor.offset(1);
                                                                                yych = *cursor;
                                                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                    current_block = 6002151390280567665;
                                                                                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                                                    current_block = 11384774165255229092;
                                                                                } else {
                                                                                    current_block = 6002151390280567665;
                                                                                }
                                                                            } else if yych as ::core::ffi::c_int <= '2' as i32 {
                                                                                cursor = cursor.offset(1);
                                                                                yych = *cursor;
                                                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                    current_block = 6002151390280567665;
                                                                                } else if yych as ::core::ffi::c_int <= '4' as i32 {
                                                                                    current_block = 11384774165255229092;
                                                                                } else {
                                                                                    current_block = 6002151390280567665;
                                                                                }
                                                                            } else {
                                                                                current_block = 6002151390280567665;
                                                                            }
                                                                            match current_block {
                                                                                6002151390280567665 => {}
                                                                                _ => {
                                                                                    cursor = cursor.offset(1);
                                                                                    yych = *cursor;
                                                                                    if yych as ::core::ffi::c_int == ':' as i32 {
                                                                                        cursor = cursor.offset(1);
                                                                                        yych = *cursor;
                                                                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                            current_block = 6002151390280567665;
                                                                                        } else if yych as ::core::ffi::c_int <= '5' as i32 {
                                                                                            cursor = cursor.offset(1);
                                                                                            yych = *cursor;
                                                                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                current_block = 6002151390280567665;
                                                                                            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                                                                cursor = cursor.offset(1);
                                                                                                yych = *cursor;
                                                                                                if yych as ::core::ffi::c_int == ':' as i32 {
                                                                                                    current_block = 14121298445551721049;
                                                                                                } else {
                                                                                                    current_block = 6002151390280567665;
                                                                                                }
                                                                                            } else {
                                                                                                current_block = 6002151390280567665;
                                                                                            }
                                                                                        } else {
                                                                                            current_block = 6002151390280567665;
                                                                                        }
                                                                                    } else {
                                                                                        current_block = 6002151390280567665;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        current_block = 6002151390280567665;
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        current_block = 6002151390280567665;
                                    }
                                } else {
                                    if yych as ::core::ffi::c_int <= '0' as i32 {
                                        cursor = cursor.offset(1);
                                        yych = *cursor;
                                        if yych as ::core::ffi::c_int <= '0' as i32 {
                                            current_block = 6002151390280567665;
                                        } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                            current_block = 7222994007488039054;
                                        } else {
                                            current_block = 6002151390280567665;
                                        }
                                    } else if yych as ::core::ffi::c_int <= '1' as i32 {
                                        cursor = cursor.offset(1);
                                        yych = *cursor;
                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                            current_block = 6002151390280567665;
                                        } else if yych as ::core::ffi::c_int <= '2' as i32 {
                                            current_block = 7222994007488039054;
                                        } else {
                                            current_block = 6002151390280567665;
                                        }
                                    } else {
                                        current_block = 6002151390280567665;
                                    }
                                    match current_block {
                                        6002151390280567665 => {}
                                        _ => {
                                            cursor = cursor.offset(1);
                                            yych = *cursor;
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                current_block = 6002151390280567665;
                                            } else {
                                                if yych as ::core::ffi::c_int <= '0' as i32 {
                                                    cursor = cursor.offset(1);
                                                    yych = *cursor;
                                                    if yych as ::core::ffi::c_int <= '0' as i32 {
                                                        current_block = 6002151390280567665;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '9' as i32
                                                    {
                                                        current_block = 15140777596333492270;
                                                    } else {
                                                        current_block = 6002151390280567665;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= '2' as i32 {
                                                    cursor = cursor.offset(1);
                                                    yych = *cursor;
                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                        current_block = 6002151390280567665;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '9' as i32
                                                    {
                                                        current_block = 15140777596333492270;
                                                    } else {
                                                        current_block = 6002151390280567665;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= '3' as i32 {
                                                    cursor = cursor.offset(1);
                                                    yych = *cursor;
                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                        current_block = 6002151390280567665;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '1' as i32
                                                    {
                                                        current_block = 15140777596333492270;
                                                    } else {
                                                        current_block = 6002151390280567665;
                                                    }
                                                } else {
                                                    current_block = 6002151390280567665;
                                                }
                                                match current_block {
                                                    6002151390280567665 => {}
                                                    _ => {
                                                        cursor = cursor.offset(1);
                                                        yych = *cursor;
                                                        if yych as ::core::ffi::c_int == 'T' as i32
                                                        {
                                                            cursor = cursor.offset(1);
                                                            yych = *cursor;
                                                            if yych as ::core::ffi::c_int
                                                                <= '/' as i32
                                                            {
                                                                current_block = 6002151390280567665;
                                                            } else {
                                                                if yych as ::core::ffi::c_int
                                                                    <= '1' as i32
                                                                {
                                                                    cursor = cursor.offset(1);
                                                                    yych = *cursor;
                                                                    if yych as ::core::ffi::c_int
                                                                        <= '/' as i32
                                                                    {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                    } else if yych
                                                                        as ::core::ffi::c_int
                                                                        <= '9' as i32
                                                                    {
                                                                        current_block =
                                                                            7634464660090343188;
                                                                    } else {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                    }
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= '2' as i32
                                                                {
                                                                    cursor = cursor.offset(1);
                                                                    yych = *cursor;
                                                                    if yych as ::core::ffi::c_int
                                                                        <= '/' as i32
                                                                    {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                    } else if yych
                                                                        as ::core::ffi::c_int
                                                                        <= '4' as i32
                                                                    {
                                                                        current_block =
                                                                            7634464660090343188;
                                                                    } else {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                    }
                                                                } else {
                                                                    current_block =
                                                                        6002151390280567665;
                                                                }
                                                                match current_block {
                                                                    6002151390280567665 => {}
                                                                    _ => {
                                                                        cursor = cursor.offset(1);
                                                                        yych = *cursor;
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            <= '/' as i32
                                                                        {
                                                                            current_block =
                                                                                6002151390280567665;
                                                                        } else if yych
                                                                            as ::core::ffi::c_int
                                                                            <= '5' as i32
                                                                        {
                                                                            cursor =
                                                                                cursor.offset(1);
                                                                            yych = *cursor;
                                                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                current_block = 6002151390280567665;
                                                                            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                                                current_block = 14121298445551721049;
                                                                            } else {
                                                                                current_block = 6002151390280567665;
                                                                            }
                                                                        } else {
                                                                            current_block =
                                                                                6002151390280567665;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            current_block = 6002151390280567665;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                match current_block {
                                    6002151390280567665 => {}
                                    _ => {
                                        cursor = cursor.offset(1);
                                        yych = *cursor;
                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                            current_block = 6002151390280567665;
                                        } else if yych as ::core::ffi::c_int <= '5' as i32 {
                                            cursor = cursor.offset(1);
                                            yych = *cursor;
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                current_block = 6002151390280567665;
                                            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                cursor = cursor.offset(1);
                                                yych = *cursor;
                                                if yych as ::core::ffi::c_int == 'Z' as i32 {
                                                    cursor = cursor.offset(1);
                                                    let mut current: *mut timelib_time =
                                                        ::core::ptr::null_mut::<timelib_time>();
                                                    if php_zend_type_core::value_is_nonzero((*s).have_date) || php_zend_type_core::value_is_nonzero((*s).have_period)
                                                    {
                                                        current = (*s).end;
                                                        (*s).have_end_date =
                                                            1 as ::core::ffi::c_int;
                                                    } else {
                                                        current = (*s).begin;
                                                        (*s).have_begin_date =
                                                            1 as ::core::ffi::c_int;
                                                    }
                                                    (*s).cur = cursor;
                                                    str = timelib_string(s);
                                                    ptr = str;
                                                    (*current).y = timelib_get_nr(
                                                        &raw mut ptr,
                                                        4 as ::core::ffi::c_int,
                                                    );
                                                    (*current).m = timelib_get_nr(
                                                        &raw mut ptr,
                                                        2 as ::core::ffi::c_int,
                                                    );
                                                    (*current).d = timelib_get_nr(
                                                        &raw mut ptr,
                                                        2 as ::core::ffi::c_int,
                                                    );
                                                    (*current).h = timelib_get_nr(
                                                        &raw mut ptr,
                                                        2 as ::core::ffi::c_int,
                                                    );
                                                    (*current).i = timelib_get_nr(
                                                        &raw mut ptr,
                                                        2 as ::core::ffi::c_int,
                                                    );
                                                    (*current).s = timelib_get_nr(
                                                        &raw mut ptr,
                                                        2 as ::core::ffi::c_int,
                                                    );
                                                    (*s).have_date = 1 as ::core::ffi::c_int;
                                                    _efree(str as *mut ::core::ffi::c_void);
                                                    return TIMELIB_ISO_DATE;
                                                } else {
                                                    current_block = 6002151390280567665;
                                                }
                                            } else {
                                                current_block = 6002151390280567665;
                                            }
                                        } else {
                                            current_block = 6002151390280567665;
                                        }
                                    }
                                }
                            } else {
                                current_block = 6002151390280567665;
                            }
                        } else {
                            current_block = 6002151390280567665;
                        }
                    } else {
                        current_block = 11459959175219260272;
                    }
                } else {
                    current_block = 16924917904204750491;
                }
            } else if yych as ::core::ffi::c_int <= 'P' as i32 {
                yyaccept = 1 as ::core::ffi::c_uint;
                cursor = cursor.offset(1);
                (*s).ptr = cursor;
                yych = *(*s).ptr;
                if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 11626999923138678822;
                    break;
                }
                if yych as ::core::ffi::c_int <= '9' as i32 {
                    cursor = cursor.offset(1);
                    yych = *cursor;
                    if yych as ::core::ffi::c_int <= 'L' as i32 {
                        if yych as ::core::ffi::c_int <= '9' as i32 {
                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                current_block = 6002151390280567665;
                            } else {
                                cursor = cursor.offset(1);
                                yych = *cursor;
                                if yych as ::core::ffi::c_int <= 'L' as i32 {
                                    if yych as ::core::ffi::c_int <= '9' as i32 {
                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                            current_block = 6002151390280567665;
                                        } else {
                                            cursor = cursor.offset(1);
                                            yych = *cursor;
                                            if yych as ::core::ffi::c_int <= 'L' as i32 {
                                                if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                        current_block = 6002151390280567665;
                                                    } else {
                                                        cursor = cursor.offset(1);
                                                        yych = *cursor;
                                                        if yych as ::core::ffi::c_int == '-' as i32
                                                        {
                                                            cursor = cursor.offset(1);
                                                            yych = *cursor;
                                                            if yych as ::core::ffi::c_int
                                                                <= '/' as i32
                                                            {
                                                                current_block = 6002151390280567665;
                                                            } else {
                                                                if yych as ::core::ffi::c_int
                                                                    <= '0' as i32
                                                                {
                                                                    cursor = cursor.offset(1);
                                                                    yych = *cursor;
                                                                    if yych as ::core::ffi::c_int
                                                                        <= '/' as i32
                                                                    {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                    } else if yych
                                                                        as ::core::ffi::c_int
                                                                        <= '9' as i32
                                                                    {
                                                                        current_block =
                                                                            12639565642609815763;
                                                                    } else {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                    }
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= '1' as i32
                                                                {
                                                                    cursor = cursor.offset(1);
                                                                    yych = *cursor;
                                                                    if yych as ::core::ffi::c_int
                                                                        <= '/' as i32
                                                                    {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                    } else if yych
                                                                        as ::core::ffi::c_int
                                                                        <= '2' as i32
                                                                    {
                                                                        current_block =
                                                                            12639565642609815763;
                                                                    } else {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                    }
                                                                } else {
                                                                    current_block =
                                                                        6002151390280567665;
                                                                }
                                                                match current_block {
                                                                    6002151390280567665 => {}
                                                                    _ => {
                                                                        cursor = cursor.offset(1);
                                                                        yych = *cursor;
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            == '-' as i32
                                                                        {
                                                                            cursor =
                                                                                cursor.offset(1);
                                                                            yych = *cursor;
                                                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                current_block = 6002151390280567665;
                                                                            } else {
                                                                                if yych as ::core::ffi::c_int <= '2' as i32 {
                                                                                    cursor = cursor.offset(1);
                                                                                    yych = *cursor;
                                                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                        current_block = 6002151390280567665;
                                                                                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                                                        current_block = 7840998185605118132;
                                                                                    } else {
                                                                                        current_block = 6002151390280567665;
                                                                                    }
                                                                                } else if yych as ::core::ffi::c_int <= '3' as i32 {
                                                                                    cursor = cursor.offset(1);
                                                                                    yych = *cursor;
                                                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                        current_block = 6002151390280567665;
                                                                                    } else if yych as ::core::ffi::c_int <= '1' as i32 {
                                                                                        current_block = 7840998185605118132;
                                                                                    } else {
                                                                                        current_block = 6002151390280567665;
                                                                                    }
                                                                                } else {
                                                                                    current_block = 6002151390280567665;
                                                                                }
                                                                                match current_block {
                                                                                    6002151390280567665 => {}
                                                                                    _ => {
                                                                                        cursor = cursor.offset(1);
                                                                                        yych = *cursor;
                                                                                        if yych as ::core::ffi::c_int == 'T' as i32 {
                                                                                            cursor = cursor.offset(1);
                                                                                            yych = *cursor;
                                                                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                current_block = 6002151390280567665;
                                                                                            } else {
                                                                                                if yych as ::core::ffi::c_int <= '1' as i32 {
                                                                                                    cursor = cursor.offset(1);
                                                                                                    yych = *cursor;
                                                                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                        current_block = 6002151390280567665;
                                                                                                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                                                                        current_block = 408850261943811310;
                                                                                                    } else {
                                                                                                        current_block = 6002151390280567665;
                                                                                                    }
                                                                                                } else if yych as ::core::ffi::c_int <= '2' as i32 {
                                                                                                    cursor = cursor.offset(1);
                                                                                                    yych = *cursor;
                                                                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                        current_block = 6002151390280567665;
                                                                                                    } else if yych as ::core::ffi::c_int <= '4' as i32 {
                                                                                                        current_block = 408850261943811310;
                                                                                                    } else {
                                                                                                        current_block = 6002151390280567665;
                                                                                                    }
                                                                                                } else {
                                                                                                    current_block = 6002151390280567665;
                                                                                                }
                                                                                                match current_block {
                                                                                                    6002151390280567665 => {}
                                                                                                    _ => {
                                                                                                        cursor = cursor.offset(1);
                                                                                                        yych = *cursor;
                                                                                                        if yych as ::core::ffi::c_int == ':' as i32 {
                                                                                                            cursor = cursor.offset(1);
                                                                                                            yych = *cursor;
                                                                                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                                current_block = 6002151390280567665;
                                                                                                            } else if yych as ::core::ffi::c_int <= '5' as i32 {
                                                                                                                cursor = cursor.offset(1);
                                                                                                                yych = *cursor;
                                                                                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                                    current_block = 6002151390280567665;
                                                                                                                } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                                                                                                    current_block = 6002151390280567665;
                                                                                                                } else {
                                                                                                                    cursor = cursor.offset(1);
                                                                                                                    yych = *cursor;
                                                                                                                    if yych as ::core::ffi::c_int != ':' as i32 {
                                                                                                                        current_block = 6002151390280567665;
                                                                                                                    } else {
                                                                                                                        cursor = cursor.offset(1);
                                                                                                                        yych = *cursor;
                                                                                                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                                            current_block = 6002151390280567665;
                                                                                                                        } else if yych as ::core::ffi::c_int >= '6' as i32 {
                                                                                                                            current_block = 6002151390280567665;
                                                                                                                        } else {
                                                                                                                            cursor = cursor.offset(1);
                                                                                                                            yych = *cursor;
                                                                                                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                                                current_block = 6002151390280567665;
                                                                                                                            } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                                                                                                                current_block = 6002151390280567665;
                                                                                                                            } else {
                                                                                                                                cursor = cursor.offset(1);
                                                                                                                                (*s).cur = cursor;
                                                                                                                                str = timelib_string(s);
                                                                                                                                ptr = str;
                                                                                                                                (*(*s).period).y = timelib_get_unsigned_nr(
                                                                                                                                    &raw mut ptr,
                                                                                                                                    4 as ::core::ffi::c_int,
                                                                                                                                ) as timelib_sll;
                                                                                                                                ptr = ptr.offset(1);
                                                                                                                                (*(*s).period).m = timelib_get_unsigned_nr(
                                                                                                                                    &raw mut ptr,
                                                                                                                                    2 as ::core::ffi::c_int,
                                                                                                                                ) as timelib_sll;
                                                                                                                                ptr = ptr.offset(1);
                                                                                                                                (*(*s).period).d = timelib_get_unsigned_nr(
                                                                                                                                    &raw mut ptr,
                                                                                                                                    2 as ::core::ffi::c_int,
                                                                                                                                ) as timelib_sll;
                                                                                                                                ptr = ptr.offset(1);
                                                                                                                                (*(*s).period).h = timelib_get_unsigned_nr(
                                                                                                                                    &raw mut ptr,
                                                                                                                                    2 as ::core::ffi::c_int,
                                                                                                                                ) as timelib_sll;
                                                                                                                                ptr = ptr.offset(1);
                                                                                                                                (*(*s).period).i = timelib_get_unsigned_nr(
                                                                                                                                    &raw mut ptr,
                                                                                                                                    2 as ::core::ffi::c_int,
                                                                                                                                ) as timelib_sll;
                                                                                                                                ptr = ptr.offset(1);
                                                                                                                                (*(*s).period).s = timelib_get_unsigned_nr(
                                                                                                                                    &raw mut ptr,
                                                                                                                                    2 as ::core::ffi::c_int,
                                                                                                                                ) as timelib_sll;
                                                                                                                                (*s).have_period = 1 as ::core::ffi::c_int;
                                                                                                                                _efree(str as *mut ::core::ffi::c_void);
                                                                                                                                return TIMELIB_PERIOD;
                                                                                                                            }
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                            } else {
                                                                                                                current_block = 6002151390280567665;
                                                                                                            }
                                                                                                        } else {
                                                                                                            current_block = 6002151390280567665;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        } else {
                                                                                            current_block = 6002151390280567665;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        } else {
                                                                            current_block =
                                                                                6002151390280567665;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            loop {
                                                                if yych as ::core::ffi::c_int
                                                                    <= 'L' as i32
                                                                {
                                                                    if yych as ::core::ffi::c_int
                                                                        <= '9' as i32
                                                                    {
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            <= '/' as i32
                                                                        {
                                                                            current_block =
                                                                                6002151390280567665;
                                                                            break;
                                                                        }
                                                                        cursor = cursor.offset(1);
                                                                        if ((*s).lim.offset_from(cursor) as ::core::ffi::c_long)
                                                                            < 3 as ::core::ffi::c_long
                                                                        {
                                                                            return EOI;
                                                                        }
                                                                        yych = *cursor;
                                                                    } else if yych
                                                                        as ::core::ffi::c_int
                                                                        == 'D' as i32
                                                                    {
                                                                        current_block =
                                                                            7923086311623215889;
                                                                        break;
                                                                    } else {
                                                                        current_block =
                                                                            6002151390280567665;
                                                                        break;
                                                                    }
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= 'W' as i32
                                                                {
                                                                    current_block =
                                                                        12544326035781039657;
                                                                    break;
                                                                } else {
                                                                    current_block =
                                                                        101934567394844214;
                                                                    break;
                                                                }
                                                            }
                                                            match current_block {
                                                                6002151390280567665 => {}
                                                                7923086311623215889 => {}
                                                                _ => match current_block {
                                                                    101934567394844214 => {
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            == 'Y' as i32
                                                                        {
                                                                            current_block =
                                                                                9354678635443812511;
                                                                        } else {
                                                                            current_block =
                                                                                6002151390280567665;
                                                                        }
                                                                    }
                                                                    _ => {
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            <= 'M' as i32
                                                                        {
                                                                            current_block = 14579489411542934868;
                                                                        } else if yych
                                                                            as ::core::ffi::c_int
                                                                            <= 'V' as i32
                                                                        {
                                                                            current_block =
                                                                                6002151390280567665;
                                                                        } else {
                                                                            current_block = 15614898248724990345;
                                                                        }
                                                                    }
                                                                },
                                                            }
                                                        }
                                                    }
                                                } else if yych as ::core::ffi::c_int == 'D' as i32 {
                                                    current_block = 7923086311623215889;
                                                } else {
                                                    current_block = 6002151390280567665;
                                                }
                                            } else if yych as ::core::ffi::c_int <= 'W' as i32 {
                                                if yych as ::core::ffi::c_int <= 'M' as i32 {
                                                    current_block = 14579489411542934868;
                                                } else if yych as ::core::ffi::c_int <= 'V' as i32 {
                                                    current_block = 6002151390280567665;
                                                } else {
                                                    current_block = 15614898248724990345;
                                                }
                                            } else if yych as ::core::ffi::c_int == 'Y' as i32 {
                                                current_block = 9354678635443812511;
                                            } else {
                                                current_block = 6002151390280567665;
                                            }
                                        }
                                    } else if yych as ::core::ffi::c_int != 'D' as i32 {
                                        current_block = 6002151390280567665;
                                    } else {
                                        current_block = 7923086311623215889;
                                    }
                                } else if yych as ::core::ffi::c_int <= 'W' as i32 {
                                    if yych as ::core::ffi::c_int <= 'M' as i32 {
                                        current_block = 14579489411542934868;
                                    } else if yych as ::core::ffi::c_int <= 'V' as i32 {
                                        current_block = 6002151390280567665;
                                    } else {
                                        current_block = 15614898248724990345;
                                    }
                                } else if yych as ::core::ffi::c_int == 'Y' as i32 {
                                    current_block = 9354678635443812511;
                                } else {
                                    current_block = 6002151390280567665;
                                }
                            }
                        } else if yych as ::core::ffi::c_int == 'D' as i32 {
                            current_block = 7923086311623215889;
                        } else {
                            current_block = 6002151390280567665;
                        }
                    } else if yych as ::core::ffi::c_int <= 'W' as i32 {
                        if yych as ::core::ffi::c_int <= 'M' as i32 {
                            current_block = 14579489411542934868;
                        } else if yych as ::core::ffi::c_int <= 'V' as i32 {
                            current_block = 6002151390280567665;
                        } else {
                            current_block = 15614898248724990345;
                        }
                    } else if yych as ::core::ffi::c_int == 'Y' as i32 {
                        current_block = 9354678635443812511;
                    } else {
                        current_block = 6002151390280567665;
                    }
                    match current_block {
                        6002151390280567665 => {}
                        _ => {
                            match current_block {
                                9354678635443812511 => {
                                    yyaccept = 1 as ::core::ffi::c_uint;
                                    cursor = cursor.offset(1);
                                    (*s).ptr = cursor;
                                    yych = *(*s).ptr;
                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                        current_block = 11626999923138678822;
                                        break;
                                    }
                                    if yych as ::core::ffi::c_int <= '9' as i32 {
                                        loop {
                                            cursor = cursor.offset(1);
                                            if ((*s).lim.offset_from(cursor) as ::core::ffi::c_long)
                                                < 3 as ::core::ffi::c_long
                                            {
                                                return EOI;
                                            }
                                            yych = *cursor;
                                            if yych as ::core::ffi::c_int <= 'D' as i32 {
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 6002151390280567665;
                                                    break;
                                                }
                                                if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    continue;
                                                }
                                                if yych as ::core::ffi::c_int <= 'C' as i32 {
                                                    current_block = 6002151390280567665;
                                                    break;
                                                } else {
                                                    current_block = 7923086311623215889;
                                                    break;
                                                }
                                            } else if yych as ::core::ffi::c_int <= 'M' as i32 {
                                                current_block = 17419946814775977432;
                                                break;
                                            } else {
                                                current_block = 3906822848181906220;
                                                break;
                                            }
                                        }
                                        match current_block {
                                            6002151390280567665 => {}
                                            7923086311623215889 => {}
                                            _ => match current_block {
                                                3906822848181906220 => {
                                                    if yych as ::core::ffi::c_int == 'W' as i32 {
                                                        current_block = 15614898248724990345;
                                                    } else {
                                                        current_block = 6002151390280567665;
                                                    }
                                                }
                                                _ => {
                                                    if yych as ::core::ffi::c_int <= 'L' as i32 {
                                                        current_block = 6002151390280567665;
                                                    } else {
                                                        current_block = 14579489411542934868;
                                                    }
                                                }
                                            },
                                        }
                                    } else {
                                        if !(yych as ::core::ffi::c_int == 'T' as i32) {
                                            current_block = 11626999923138678822;
                                            break;
                                        }
                                        current_block = 1934991416718554651;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                1934991416718554651 => {}
                                6002151390280567665 => {}
                                _ => {
                                    match current_block {
                                        14579489411542934868 => {
                                            yyaccept = 1 as ::core::ffi::c_uint;
                                            cursor = cursor.offset(1);
                                            (*s).ptr = cursor;
                                            yych = *(*s).ptr;
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                current_block = 11626999923138678822;
                                                break;
                                            }
                                            if yych as ::core::ffi::c_int <= '9' as i32 {
                                                loop {
                                                    cursor = cursor.offset(1);
                                                    if ((*s).lim.offset_from(cursor)
                                                        as ::core::ffi::c_long)
                                                        < 3 as ::core::ffi::c_long
                                                    {
                                                        return EOI;
                                                    }
                                                    yych = *cursor;
                                                    if yych as ::core::ffi::c_int <= 'C' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 6002151390280567665;
                                                            break;
                                                        }
                                                        if !(yych as ::core::ffi::c_int
                                                            <= '9' as i32)
                                                        {
                                                            current_block = 6002151390280567665;
                                                            break;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'D' as i32
                                                    {
                                                        current_block = 7923086311623215889;
                                                        break;
                                                    } else {
                                                        current_block = 10882604075759663216;
                                                        break;
                                                    }
                                                }
                                                match current_block {
                                                    6002151390280567665 => {}
                                                    7923086311623215889 => {}
                                                    _ => {
                                                        if yych as ::core::ffi::c_int == 'W' as i32
                                                        {
                                                            current_block = 15614898248724990345;
                                                        } else {
                                                            current_block = 6002151390280567665;
                                                        }
                                                    }
                                                }
                                            } else {
                                                if !(yych as ::core::ffi::c_int == 'T' as i32) {
                                                    current_block = 11626999923138678822;
                                                    break;
                                                }
                                                current_block = 1934991416718554651;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        1934991416718554651 => {}
                                        6002151390280567665 => {}
                                        _ => {
                                            match current_block {
                                                15614898248724990345 => {
                                                    yyaccept = 1 as ::core::ffi::c_uint;
                                                    cursor = cursor.offset(1);
                                                    (*s).ptr = cursor;
                                                    yych = *(*s).ptr;
                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                        current_block = 11626999923138678822;
                                                        break;
                                                    }
                                                    if yych as ::core::ffi::c_int <= '9' as i32 {
                                                        loop {
                                                            cursor = cursor.offset(1);
                                                            if ((*s).lim.offset_from(cursor)
                                                                as ::core::ffi::c_long)
                                                                < 3 as ::core::ffi::c_long
                                                            {
                                                                return EOI;
                                                            }
                                                            yych = *cursor;
                                                            if yych as ::core::ffi::c_int
                                                                <= '/' as i32
                                                            {
                                                                current_block = 6002151390280567665;
                                                                break;
                                                            }
                                                            if yych as ::core::ffi::c_int
                                                                <= '9' as i32
                                                            {
                                                                continue;
                                                            }
                                                            if yych as ::core::ffi::c_int
                                                                == 'D' as i32
                                                            {
                                                                current_block = 7923086311623215889;
                                                                break;
                                                            } else {
                                                                current_block = 6002151390280567665;
                                                                break;
                                                            }
                                                        }
                                                    } else {
                                                        if !(yych as ::core::ffi::c_int
                                                            == 'T' as i32)
                                                        {
                                                            current_block = 11626999923138678822;
                                                            break;
                                                        }
                                                        current_block = 1934991416718554651;
                                                    }
                                                }
                                                _ => {}
                                            }
                                            match current_block {
                                                1934991416718554651 => {}
                                                6002151390280567665 => {}
                                                _ => {
                                                    cursor = cursor.offset(1);
                                                    yych = *cursor;
                                                    if !(yych as ::core::ffi::c_int == 'T' as i32) {
                                                        current_block = 11626999923138678822;
                                                        break;
                                                    }
                                                    current_block = 1934991416718554651;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    if !(yych as ::core::ffi::c_int == 'T' as i32) {
                        current_block = 11626999923138678822;
                        break;
                    }
                    current_block = 1934991416718554651;
                }
                match current_block {
                    6002151390280567665 => {}
                    _ => {
                        yyaccept = 1 as ::core::ffi::c_uint;
                        cursor = cursor.offset(1);
                        (*s).ptr = cursor;
                        yych = *(*s).ptr;
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            current_block = 11626999923138678822;
                            break;
                        }
                        if !(yych as ::core::ffi::c_int <= '9' as i32) {
                            current_block = 11626999923138678822;
                            break;
                        }
                        loop {
                            cursor = cursor.offset(1);
                            if ((*s).lim.offset_from(cursor) as ::core::ffi::c_long)
                                < 2 as ::core::ffi::c_long
                            {
                                return EOI;
                            }
                            yych = *cursor;
                            if yych as ::core::ffi::c_int <= 'H' as i32 {
                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                    current_block = 6002151390280567665;
                                    break;
                                }
                                if yych as ::core::ffi::c_int <= '9' as i32 {
                                    continue;
                                }
                                if yych as ::core::ffi::c_int <= 'G' as i32 {
                                    current_block = 6002151390280567665;
                                    break;
                                } else {
                                    current_block = 15702072702780764553;
                                    break;
                                }
                            } else if yych as ::core::ffi::c_int <= 'M' as i32 {
                                current_block = 3640574680223420878;
                                break;
                            } else {
                                current_block = 2089914658669629659;
                                break;
                            }
                        }
                        match current_block {
                            6002151390280567665 => {}
                            _ => {
                                match current_block {
                                    3640574680223420878 => {
                                        if yych as ::core::ffi::c_int <= 'L' as i32 {
                                            current_block = 6002151390280567665;
                                        } else {
                                            current_block = 1084855983439208499;
                                        }
                                    }
                                    2089914658669629659 => {
                                        if yych as ::core::ffi::c_int == 'S' as i32 {
                                            current_block = 11364608634565542496;
                                            break;
                                        }
                                        current_block = 6002151390280567665;
                                    }
                                    _ => {
                                        yyaccept = 1 as ::core::ffi::c_uint;
                                        cursor = cursor.offset(1);
                                        (*s).ptr = cursor;
                                        yych = *(*s).ptr;
                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                            current_block = 11626999923138678822;
                                            break;
                                        }
                                        if !(yych as ::core::ffi::c_int <= '9' as i32) {
                                            current_block = 11626999923138678822;
                                            break;
                                        }
                                        loop {
                                            cursor = cursor.offset(1);
                                            if ((*s).lim.offset_from(cursor) as ::core::ffi::c_long)
                                                < 2 as ::core::ffi::c_long
                                            {
                                                return EOI;
                                            }
                                            yych = *cursor;
                                            if yych as ::core::ffi::c_int <= 'L' as i32 {
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 6002151390280567665;
                                                    break;
                                                }
                                                if !(yych as ::core::ffi::c_int <= '9' as i32) {
                                                    current_block = 6002151390280567665;
                                                    break;
                                                }
                                            } else if yych as ::core::ffi::c_int <= 'M' as i32 {
                                                current_block = 1084855983439208499;
                                                break;
                                            } else {
                                                current_block = 4343369574582499465;
                                                break;
                                            }
                                        }
                                        match current_block {
                                            6002151390280567665 => {}
                                            1084855983439208499 => {}
                                            _ => {
                                                if yych as ::core::ffi::c_int == 'S' as i32 {
                                                    current_block = 11364608634565542496;
                                                    break;
                                                }
                                                current_block = 6002151390280567665;
                                            }
                                        }
                                    }
                                }
                                match current_block {
                                    6002151390280567665 => {}
                                    _ => {
                                        yyaccept = 1 as ::core::ffi::c_uint;
                                        cursor = cursor.offset(1);
                                        (*s).ptr = cursor;
                                        yych = *(*s).ptr;
                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                            current_block = 11626999923138678822;
                                            break;
                                        }
                                        if !(yych as ::core::ffi::c_int <= '9' as i32) {
                                            current_block = 11626999923138678822;
                                            break;
                                        }
                                        loop {
                                            cursor = cursor.offset(1);
                                            if (*s).lim <= cursor {
                                                return EOI;
                                            }
                                            yych = *cursor;
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                break;
                                            }
                                            if yych as ::core::ffi::c_int <= '9' as i32 {
                                                continue;
                                            }
                                            if yych as ::core::ffi::c_int == 'S' as i32 {
                                                current_block = 11364608634565542496;
                                                break '_std;
                                            } else {
                                                break;
                                            }
                                        }
                                        current_block = 6002151390280567665;
                                    }
                                }
                            }
                        }
                    }
                }
            } else if yych as ::core::ffi::c_int == 'R' as i32 {
                cursor = cursor.offset(1);
                yych = *cursor;
                if yybm[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int
                    & 128 as ::core::ffi::c_int
                    != 0
                {
                    current_block = 2793352396589381719;
                    break;
                }
                current_block = 11459959175219260272;
            } else {
                current_block = 16924917904204750491;
            }
            match current_block {
                16924917904204750491 => {}
                11459959175219260272 => {}
                11913429853522160501 => {}
                _ => {
                    cursor = (*s).ptr;
                    if !(yyaccept == 0 as ::core::ffi::c_uint) {
                        current_block = 11626999923138678822;
                        break;
                    }
                    current_block = 11459959175219260272;
                }
            }
        }
        match current_block {
            16924917904204750491 => {
                cursor = cursor.offset(1);
            }
            11913429853522160501 => {
                cursor = cursor.offset(1);
                continue;
            }
            _ => {}
        }
        add_error(
            s,
            b"Unexpected character\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    match current_block {
        2793352396589381719 => {
            loop {
                cursor = cursor.offset(1);
                if (*s).lim <= cursor {
                    return EOI;
                }
                yych = *cursor;
                if !(yybm[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int
                    & 128 as ::core::ffi::c_int
                    != 0)
                {
                    break;
                }
            }
            (*s).cur = cursor;
            str = timelib_string(s);
            ptr = str;
            ptr = ptr.offset(1);
            (*s).recurrences = timelib_get_unsigned_nr(&raw mut ptr, 9 as ::core::ffi::c_int)
                as ::core::ffi::c_int;
            _efree(str as *mut ::core::ffi::c_void);
            (*s).have_recurrences = 1 as ::core::ffi::c_int;
            return TIMELIB_PERIOD;
        }
        11364608634565542496 => {
            cursor = cursor.offset(1);
        }
        _ => {}
    }
    let mut nr: timelib_sll = 0;
    let mut in_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    (*s).cur = cursor;
    str = timelib_string(s);
    ptr = str;
    ptr = ptr.offset(1);
    loop {
        if *ptr as ::core::ffi::c_int == 'T' as i32 {
            in_time = 1 as ::core::ffi::c_int;
            ptr = ptr.offset(1);
        }
        if *ptr as ::core::ffi::c_int == '\0' as i32 {
            add_error(
                s,
                b"Missing expected time part\0" as *const u8 as *const ::core::ffi::c_char,
            );
            break;
        } else {
            nr = timelib_get_unsigned_nr(&raw mut ptr, 12 as ::core::ffi::c_int) as timelib_sll;
            match *ptr as ::core::ffi::c_int {
                89 => {
                    (*(*s).period).y = nr;
                }
                87 => {
                    (*(*s).period).d += nr * 7 as timelib_sll;
                }
                68 => {
                    (*(*s).period).d += nr;
                }
                72 => {
                    (*(*s).period).h = nr;
                }
                83 => {
                    (*(*s).period).s = nr;
                }
                77 => {
                    if php_zend_type_core::value_is_nonzero(in_time) {
                        (*(*s).period).i = nr;
                    } else {
                        (*(*s).period).m = nr;
                    }
                }
                _ => {
                    add_error(
                        s,
                        b"Undefined period specifier\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            ptr = ptr.offset(1);
            if !((*(*s).errors).error_count == 0 && php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int)) {
                break;
            }
        }
    }
    (*s).have_period = 1 as ::core::ffi::c_int;
    _efree(str as *mut ::core::ffi::c_void);
    return TIMELIB_PERIOD;
}
pub const YYMAXFILL: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn timelib_strtointerval(
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
    mut begin: *mut *mut timelib_time,
    mut end: *mut *mut timelib_time,
    mut period: *mut *mut timelib_rel_time,
    mut recurrences: *mut ::core::ffi::c_int,
    mut errors: *mut *mut timelib_error_container,
) {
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
        begin: ::core::ptr::null_mut::<timelib_time>(),
        end: ::core::ptr::null_mut::<timelib_time>(),
        period: ::core::ptr::null_mut::<timelib_rel_time>(),
        recurrences: 0,
        have_period: 0,
        have_recurrences: 0,
        have_date: 0,
        have_begin_date: 0,
        have_end_date: 0,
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
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<timelib_error_container>() as usize <= 3072 as usize {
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
    if php_zend_type_core::value_is_positive(len) {
        while *(*__ctype_b_loc()).offset(*s as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
            && s < e
        {
            s = s.offset(1);
        }
        while *(*__ctype_b_loc()).offset(*e as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
            && e > s
        {
            e = e.offset(-1);
        }
    }
    if (e.offset_from(s) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long {
        add_error(
            &raw mut in_0,
            b"Empty string\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(errors.is_null()) {
            *errors = in_0.errors;
        } else {
            timelib_error_container_dtor(in_0.errors);
        }
        return;
    }
    e = e.offset(1);
    in_0.str_0 = (if 0 != 0 {
        if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 8 as ::core::ffi::c_long
        {
            _emalloc_8()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 16 as ::core::ffi::c_long
        {
            _emalloc_16()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 24 as ::core::ffi::c_long
        {
            _emalloc_24()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 32 as ::core::ffi::c_long
        {
            _emalloc_32()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 40 as ::core::ffi::c_long
        {
            _emalloc_40()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 48 as ::core::ffi::c_long
        {
            _emalloc_48()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 56 as ::core::ffi::c_long
        {
            _emalloc_56()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 64 as ::core::ffi::c_long
        {
            _emalloc_64()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 80 as ::core::ffi::c_long
        {
            _emalloc_80()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 96 as ::core::ffi::c_long
        {
            _emalloc_96()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 112 as ::core::ffi::c_long
        {
            _emalloc_112()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 128 as ::core::ffi::c_long
        {
            _emalloc_128()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 160 as ::core::ffi::c_long
        {
            _emalloc_160()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 192 as ::core::ffi::c_long
        {
            _emalloc_192()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 224 as ::core::ffi::c_long
        {
            _emalloc_224()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 256 as ::core::ffi::c_long
        {
            _emalloc_256()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 320 as ::core::ffi::c_long
        {
            _emalloc_320()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 384 as ::core::ffi::c_long
        {
            _emalloc_384()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 448 as ::core::ffi::c_long
        {
            _emalloc_448()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 512 as ::core::ffi::c_long
        {
            _emalloc_512()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 640 as ::core::ffi::c_long
        {
            _emalloc_640()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 768 as ::core::ffi::c_long
        {
            _emalloc_768()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 896 as ::core::ffi::c_long
        {
            _emalloc_896()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 1024 as ::core::ffi::c_long
        {
            _emalloc_1024()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 1280 as ::core::ffi::c_long
        {
            _emalloc_1280()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 1536 as ::core::ffi::c_long
        {
            _emalloc_1536()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 1792 as ::core::ffi::c_long
        {
            _emalloc_1792()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 2048 as ::core::ffi::c_long
        {
            _emalloc_2048()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 2560 as ::core::ffi::c_long
        {
            _emalloc_2560()
        } else if e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long
            <= 3072 as ::core::ffi::c_long
        {
            _emalloc_3072()
        } else if (e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long) as size_t
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long) as size_t,
            )
        } else {
            _emalloc_huge(
                (e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long) as size_t,
            )
        }
    } else {
        _emalloc((e.offset_from(s) as ::core::ffi::c_long + 20 as ::core::ffi::c_long) as size_t)
    }) as *mut uchar;
    memset(
        in_0.str_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (e.offset_from(s) as ::core::ffi::c_long + YYMAXFILL as ::core::ffi::c_long) as size_t,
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
    in_0.begin = timelib_time_ctor();
    (*in_0.begin).y = TIMELIB_UNSET as timelib_sll;
    (*in_0.begin).d = TIMELIB_UNSET as timelib_sll;
    (*in_0.begin).m = TIMELIB_UNSET as timelib_sll;
    (*in_0.begin).h = TIMELIB_UNSET as timelib_sll;
    (*in_0.begin).i = TIMELIB_UNSET as timelib_sll;
    (*in_0.begin).s = TIMELIB_UNSET as timelib_sll;
    (*in_0.begin).us = 0 as timelib_sll;
    (*in_0.begin).z = 0 as ::core::ffi::c_int;
    (*in_0.begin).dst = 0 as ::core::ffi::c_int;
    (*in_0.begin).is_localtime = 0 as ::core::ffi::c_uint;
    (*in_0.begin).zone_type = TIMELIB_ZONETYPE_OFFSET as ::core::ffi::c_uint;
    in_0.end = timelib_time_ctor();
    (*in_0.end).y = TIMELIB_UNSET as timelib_sll;
    (*in_0.end).d = TIMELIB_UNSET as timelib_sll;
    (*in_0.end).m = TIMELIB_UNSET as timelib_sll;
    (*in_0.end).h = TIMELIB_UNSET as timelib_sll;
    (*in_0.end).i = TIMELIB_UNSET as timelib_sll;
    (*in_0.end).s = TIMELIB_UNSET as timelib_sll;
    (*in_0.end).us = 0 as timelib_sll;
    (*in_0.end).z = 0 as ::core::ffi::c_int;
    (*in_0.end).dst = 0 as ::core::ffi::c_int;
    (*in_0.end).is_localtime = 0 as ::core::ffi::c_uint;
    (*in_0.end).zone_type = TIMELIB_ZONETYPE_OFFSET as ::core::ffi::c_uint;
    in_0.period = timelib_rel_time_ctor();
    (*in_0.period).y = 0 as timelib_sll;
    (*in_0.period).d = 0 as timelib_sll;
    (*in_0.period).m = 0 as timelib_sll;
    (*in_0.period).h = 0 as timelib_sll;
    (*in_0.period).i = 0 as timelib_sll;
    (*in_0.period).s = 0 as timelib_sll;
    (*in_0.period).weekday = 0 as ::core::ffi::c_int;
    (*in_0.period).weekday_behavior = 0 as ::core::ffi::c_int;
    (*in_0.period).first_last_day_of = 0 as ::core::ffi::c_int;
    (*in_0.period).days = TIMELIB_UNSET as timelib_sll;
    in_0.recurrences = 1 as ::core::ffi::c_int;
    loop {
        t = scan(&raw mut in_0);
        if !(t != EOI) {
            break;
        }
    }
    _efree(in_0.str_0 as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(errors.is_null()) {
        *errors = in_0.errors;
    } else {
        timelib_error_container_dtor(in_0.errors);
    }
    if php_zend_type_core::value_is_nonzero(in_0.have_begin_date) {
        *begin = in_0.begin;
    } else {
        timelib_time_dtor(in_0.begin);
    }
    if php_zend_type_core::value_is_nonzero(in_0.have_end_date) {
        *end = in_0.end;
    } else {
        timelib_time_dtor(in_0.end);
    }
    if php_zend_type_core::value_is_nonzero(in_0.have_period) {
        *period = in_0.period;
    } else {
        timelib_rel_time_dtor(in_0.period);
    }
    if php_zend_type_core::value_is_nonzero(in_0.have_recurrences) {
        *recurrences = in_0.recurrences;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
