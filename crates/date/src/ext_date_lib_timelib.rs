extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn timelib_update_ts(time: *mut timelib_time, tzi: *mut timelib_tzinfo);
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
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
pub struct _timelib_time_offset {
    pub offset: int32_t,
    pub leap_secs: ::core::ffi::c_uint,
    pub is_dst: ::core::ffi::c_uint,
    pub abbr: *mut ::core::ffi::c_char,
    pub transition_time: timelib_sll,
}
pub type timelib_time_offset = _timelib_time_offset;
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
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const TIMELIB_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const TIMELIB_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const TIMELIB_ZONETYPE_OFFSET: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const TIMELIB_ZONETYPE_ABBR: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
pub const TIMELIB_ZONETYPE_ID: ::core::ffi::c_uint = 3 as ::core::ffi::c_uint;
pub const TIMELIB_SPECIAL_WEEKDAY: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const TIMELIB_SPECIAL_DAY_OF_WEEK_IN_MONTH: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
pub const TIMELIB_SPECIAL_LAST_DAY_OF_WEEK_IN_MONTH: ::core::ffi::c_uint = 3 as ::core::ffi::c_uint;
pub const MINS_PER_HOUR: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const SECS_PER_HOUR: ::core::ffi::c_int = 3600 as ::core::ffi::c_int;
#[no_mangle]
pub static mut timelib_error_messages: [*const ::core::ffi::c_char; 10] = [
    b"No error\0" as *const u8 as *const ::core::ffi::c_char,
    b"Cannot allocate buffer for parsing\0" as *const u8 as *const ::core::ffi::c_char,
    b"Corrupt tzfile: The transitions in the file don't always increase\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Corrupt tzfile: The expected 64-bit preamble is missing\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Corrupt tzfile: No abbreviation could be found for a transition\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The version used in this timezone identifier is unsupported\0" as *const u8
        as *const ::core::ffi::c_char,
    b"No timezone with this name could be found\0" as *const u8 as *const ::core::ffi::c_char,
    b"A 'slim' timezone file has been detected\0" as *const u8 as *const ::core::ffi::c_char,
    b"The embedded POSIX string is not valid\0" as *const u8 as *const ::core::ffi::c_char,
    b"The embedded POSIX string is empty\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub unsafe extern "C" fn timelib_get_error_message(
    mut error_code: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    let mut entries: ::core::ffi::c_int =
        (::core::mem::size_of::<[*const ::core::ffi::c_char; 10]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_int;
    if error_code >= 0 as ::core::ffi::c_int && error_code < entries {
        return timelib_error_messages[error_code as usize];
    }
    return b"Unknown error code\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_time_ctor() -> *mut timelib_time {
    let mut t: *mut timelib_time = ::core::ptr::null_mut::<timelib_time>();
    t = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<timelib_time>() as size_t,
    ) as *mut timelib_time;
    return t;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_time_dtor(mut t: *mut timelib_time) {
    if php_zend_type_core::ptr_is_present((*t).tz_abbr.is_null()) {
        _efree((*t).tz_abbr as *mut ::core::ffi::c_void);
        (*t).tz_abbr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(t.is_null()) {
        _efree(t as *mut ::core::ffi::c_void);
        t = ::core::ptr::null_mut::<timelib_time>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn timelib_time_compare(
    mut t1: *mut timelib_time,
    mut t2: *mut timelib_time,
) -> ::core::ffi::c_int {
    if (*t1).sse == (*t2).sse {
        if (*t1).us == (*t2).us {
            return 0 as ::core::ffi::c_int;
        }
        return if (*t1).us < (*t2).us {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        };
    }
    return if (*t1).sse < (*t2).sse {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn timelib_time_clone(mut orig: *mut timelib_time) -> *mut timelib_time {
    let mut tmp: *mut timelib_time = timelib_time_ctor();
    memcpy(
        tmp as *mut ::core::ffi::c_void,
        orig as *const ::core::ffi::c_void,
        ::core::mem::size_of::<timelib_time>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*orig).tz_abbr.is_null()) {
        (*tmp).tz_abbr = _estrdup((*orig).tz_abbr);
    }
    if php_zend_type_core::ptr_is_present((*orig).tz_info.is_null()) {
        (*tmp).tz_info = (*orig).tz_info;
    }
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_rel_time_ctor() -> *mut timelib_rel_time {
    let mut t: *mut timelib_rel_time = ::core::ptr::null_mut::<timelib_rel_time>();
    t = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<timelib_rel_time>() as size_t,
    ) as *mut timelib_rel_time;
    return t;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_rel_time_dtor(mut t: *mut timelib_rel_time) {
    if php_zend_type_core::ptr_is_present(t.is_null()) {
        _efree(t as *mut ::core::ffi::c_void);
        t = ::core::ptr::null_mut::<timelib_rel_time>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn timelib_rel_time_clone(
    mut rel: *mut timelib_rel_time,
) -> *mut timelib_rel_time {
    let mut tmp: *mut timelib_rel_time = timelib_rel_time_ctor();
    memcpy(
        tmp as *mut ::core::ffi::c_void,
        rel as *const ::core::ffi::c_void,
        ::core::mem::size_of::<timelib_rel_time>() as size_t,
    );
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_time_tz_abbr_update(
    mut tm: *mut timelib_time,
    mut tz_abbr: *const ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut tz_abbr_len: size_t = strlen(tz_abbr);
    if php_zend_type_core::ptr_is_present((*tm).tz_abbr.is_null()) {
        _efree((*tm).tz_abbr as *mut ::core::ffi::c_void);
        (*tm).tz_abbr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*tm).tz_abbr = _estrdup(tz_abbr);
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < tz_abbr_len {
        *(*tm).tz_abbr.offset(i as isize) = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int =
                        *tz_abbr.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int;
                    __res =
                        (if __c < -(128 as ::core::ffi::c_int) || __c > 255 as ::core::ffi::c_int {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                } else {
                    __res =
                        toupper(*tz_abbr.offset(i as isize) as ::core::ffi::c_uchar
                            as ::core::ffi::c_int);
                }
            } else {
                __res = *(*__ctype_toupper_loc())
                    .offset(*tz_abbr.offset(i as isize) as ::core::ffi::c_uchar
                        as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int;
            }
            __res
        }) as ::core::ffi::c_char;
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn timelib_time_offset_ctor() -> *mut timelib_time_offset {
    let mut t: *mut timelib_time_offset = ::core::ptr::null_mut::<timelib_time_offset>();
    t = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<timelib_time_offset>() as size_t,
    ) as *mut timelib_time_offset;
    return t;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_time_offset_dtor(mut t: *mut timelib_time_offset) {
    if php_zend_type_core::ptr_is_present((*t).abbr.is_null()) {
        _efree((*t).abbr as *mut ::core::ffi::c_void);
        (*t).abbr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(t.is_null()) {
        _efree(t as *mut ::core::ffi::c_void);
        t = ::core::ptr::null_mut::<timelib_time_offset>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn timelib_get_tz_abbr_ptr(
    mut t: *mut timelib_time,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::value_is_zero((*t).sse_uptodate) {
        timelib_update_ts(t, ::core::ptr::null_mut::<timelib_tzinfo>());
    }
    return (*t).tz_abbr;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_error_container_dtor(mut errors: *mut timelib_error_container) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*errors).warning_count {
        _efree(
            (*(*errors).warning_messages.offset(i as isize)).message as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    _efree((*errors).warning_messages as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_int;
    while i < (*errors).error_count {
        _efree((*(*errors).error_messages.offset(i as isize)).message as *mut ::core::ffi::c_void);
        i += 1;
    }
    _efree((*errors).error_messages as *mut ::core::ffi::c_void);
    _efree(errors as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn timelib_date_to_int(
    mut d: *mut timelib_time,
    mut error: *mut ::core::ffi::c_int,
) -> timelib_long {
    let mut ts: timelib_sll = 0;
    ts = (*d).sse;
    if ts < TIMELIB_LONG_MIN as timelib_sll || ts > TIMELIB_LONG_MAX as timelib_sll {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            *error = 1 as ::core::ffi::c_int;
        }
        return 0 as timelib_long;
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = 0 as ::core::ffi::c_int;
    }
    return (*d).sse as timelib_long;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_decimal_hour_to_hms(
    mut h: ::core::ffi::c_double,
    mut hour: *mut ::core::ffi::c_int,
    mut min: *mut ::core::ffi::c_int,
    mut sec: *mut ::core::ffi::c_int,
) {
    let mut swap: bool = false_0 != 0;
    let mut seconds: ::core::ffi::c_int = 0;
    if h < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        swap = true_0 != 0;
        h = fabs(h);
    }
    *hour = floor(h) as ::core::ffi::c_int;
    seconds = floor(
        (h - *hour as ::core::ffi::c_double) * 3600 as ::core::ffi::c_int as ::core::ffi::c_double,
    ) as ::core::ffi::c_int;
    *min = seconds / 60 as ::core::ffi::c_int;
    *sec = seconds % 60 as ::core::ffi::c_int;
    if swap {
        *hour = 0 as ::core::ffi::c_int - *hour;
    }
}
#[no_mangle]
pub unsafe extern "C" fn timelib_hms_to_decimal_hour(
    mut hour: ::core::ffi::c_int,
    mut min: ::core::ffi::c_int,
    mut sec: ::core::ffi::c_int,
    mut h: *mut ::core::ffi::c_double,
) {
    if hour >= 0 as ::core::ffi::c_int {
        *h = hour as ::core::ffi::c_double
            + min as ::core::ffi::c_double / 60 as ::core::ffi::c_int as ::core::ffi::c_double
            + sec as ::core::ffi::c_double / 3600 as ::core::ffi::c_int as ::core::ffi::c_double;
    } else {
        *h = hour as ::core::ffi::c_double
            - min as ::core::ffi::c_double / 60 as ::core::ffi::c_int as ::core::ffi::c_double
            - sec as ::core::ffi::c_double / 3600 as ::core::ffi::c_int as ::core::ffi::c_double;
    };
}
#[no_mangle]
pub unsafe extern "C" fn timelib_hmsf_to_decimal_hour(
    mut hour: ::core::ffi::c_int,
    mut min: ::core::ffi::c_int,
    mut sec: ::core::ffi::c_int,
    mut us: ::core::ffi::c_int,
    mut h: *mut ::core::ffi::c_double,
) {
    if hour >= 0 as ::core::ffi::c_int {
        *h = hour as ::core::ffi::c_double
            + min as ::core::ffi::c_double / MINS_PER_HOUR as ::core::ffi::c_double
            + sec as ::core::ffi::c_double / SECS_PER_HOUR as ::core::ffi::c_double
            + us as ::core::ffi::c_double
                / 3600000000 as ::core::ffi::c_longlong as ::core::ffi::c_double;
    } else {
        *h = hour as ::core::ffi::c_double
            - min as ::core::ffi::c_double / MINS_PER_HOUR as ::core::ffi::c_double
            - sec as ::core::ffi::c_double / SECS_PER_HOUR as ::core::ffi::c_double
            - us as ::core::ffi::c_double
                / 3600000000 as ::core::ffi::c_longlong as ::core::ffi::c_double;
    };
}
#[no_mangle]
pub unsafe extern "C" fn timelib_hms_to_seconds(
    mut h: timelib_sll,
    mut m: timelib_sll,
    mut s: timelib_sll,
) -> timelib_sll {
    return h * SECS_PER_HOUR as timelib_sll + m * 60 as timelib_sll + s;
}
static mut timelib_tolower_map: [::core::ffi::c_uchar; 256] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
#[no_mangle]
pub unsafe extern "C" fn timelib_strcasecmp(
    mut s1: *const ::core::ffi::c_char,
    mut s2: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    let mut len1: size_t = strlen(s1);
    let mut len2: size_t = strlen(s2);
    let mut c1: ::core::ffi::c_int = 0;
    let mut c2: ::core::ffi::c_int = 0;
    if s1 == s2 {
        return 0 as ::core::ffi::c_int;
    }
    len = if len1 < len2 { len1 } else { len2 };
    loop {
        let fresh0 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh0)) {
            break;
        }
        let fresh1 = s1;
        s1 = s1.offset(1);
        c1 = timelib_tolower_map[*(fresh1 as *mut ::core::ffi::c_uchar) as usize]
            as ::core::ffi::c_int;
        let fresh2 = s2;
        s2 = s2.offset(1);
        c2 = timelib_tolower_map[*(fresh2 as *mut ::core::ffi::c_uchar) as usize]
            as ::core::ffi::c_int;
        if c1 != c2 {
            return c1 - c2;
        }
    }
    return len1.wrapping_sub(len2) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_strncasecmp(
    mut s1: *const ::core::ffi::c_char,
    mut s2: *const ::core::ffi::c_char,
    mut length: size_t,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    let mut len1: size_t = strlen(s1);
    let mut len2: size_t = strlen(s2);
    let mut c1: ::core::ffi::c_int = 0;
    let mut c2: ::core::ffi::c_int = 0;
    if s1 == s2 {
        return 0 as ::core::ffi::c_int;
    }
    len = if length < (if len1 < len2 { len1 } else { len2 }) {
        length
    } else if len1 < len2 {
        len1
    } else {
        len2
    };
    loop {
        let fresh3 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh3)) {
            break;
        }
        let fresh4 = s1;
        s1 = s1.offset(1);
        c1 = timelib_tolower_map[*(fresh4 as *mut ::core::ffi::c_uchar) as usize]
            as ::core::ffi::c_int;
        let fresh5 = s2;
        s2 = s2.offset(1);
        c2 = timelib_tolower_map[*(fresh5 as *mut ::core::ffi::c_uchar) as usize]
            as ::core::ffi::c_int;
        if c1 != c2 {
            return c1 - c2;
        }
    }
    return (if length < len1 { length } else { len1 })
        .wrapping_sub((if length < len2 { length } else { len2 }))
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_dump_date(
    mut d: *mut timelib_time,
    mut options: ::core::ffi::c_int,
) {
    if options & 2 as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
        printf(
            b"TYPE: %d \0" as *const u8 as *const ::core::ffi::c_char,
            (*d).zone_type,
        );
    }
    printf(
        b"TS: %lld | %s%04lld-%02lld-%02lld %02lld:%02lld:%02lld\0" as *const u8
            as *const ::core::ffi::c_char,
        (*d).sse,
        if php_zend_type_core::value_is_negative((*d).y) {
            b"-\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if php_zend_type_core::value_is_negative((*d).y) {
            (*d).y * -(1 as ::core::ffi::c_int) as timelib_sll
        } else {
            (*d).y
        },
        (*d).m,
        (*d).d,
        (*d).h,
        (*d).i,
        (*d).s,
    );
    if php_zend_type_core::value_is_positive((*d).us) {
        printf(
            b" 0.%06lld\0" as *const u8 as *const ::core::ffi::c_char,
            (*d).us,
        );
    }
    if php_zend_type_core::value_is_nonzero((*d).is_localtime) {
        match (*d).zone_type {
            1 => {
                printf(
                    b" GMT %05d%s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*d).z,
                    if (*d).dst == 1 as ::core::ffi::c_int {
                        b" (DST)\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
            3 => {
                if php_zend_type_core::ptr_is_present((*d).tz_abbr.is_null()) {
                    printf(
                        b" %s\0" as *const u8 as *const ::core::ffi::c_char,
                        (*d).tz_abbr,
                    );
                }
                if php_zend_type_core::ptr_is_present((*d).tz_info.is_null()) {
                    printf(
                        b" %s\0" as *const u8 as *const ::core::ffi::c_char,
                        (*(*d).tz_info).name,
                    );
                }
            }
            2 => {
                printf(
                    b" %s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*d).tz_abbr,
                );
                printf(
                    b" %05d%s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*d).z,
                    if (*d).dst == 1 as ::core::ffi::c_int {
                        b" (DST)\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
            _ => {}
        }
    }
    if options & 1 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        if php_zend_type_core::value_is_nonzero((*d).have_relative) {
            printf(
                b"%3lldY %3lldM %3lldD / %3lldH %3lldM %3lldS\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*d).relative.y,
                (*d).relative.m,
                (*d).relative.d,
                (*d).relative.h,
                (*d).relative.i,
                (*d).relative.s,
            );
            if php_zend_type_core::value_is_nonzero((*d).relative.us) {
                printf(
                    b" 0.%06lld\0" as *const u8 as *const ::core::ffi::c_char,
                    (*d).relative.us,
                );
            }
            if (*d).relative.first_last_day_of != 0 as ::core::ffi::c_int {
                match (*d).relative.first_last_day_of {
                    1 => {
                        printf(b" / first day of\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    2 => {
                        printf(b" / last day of\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    _ => {}
                }
            }
            if php_zend_type_core::value_is_nonzero((*d).relative.have_weekday_relative) {
                printf(
                    b" / %d.%d\0" as *const u8 as *const ::core::ffi::c_char,
                    (*d).relative.weekday,
                    (*d).relative.weekday_behavior,
                );
            }
            if php_zend_type_core::value_is_nonzero((*d).relative.have_special_relative) {
                match (*d).relative.special.type_0 {
                    1 => {
                        printf(
                            b" / %lld weekday\0" as *const u8 as *const ::core::ffi::c_char,
                            (*d).relative.special.amount,
                        );
                    }
                    2 => {
                        printf(b" / x y of z month\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    3 => {
                        printf(
                            b" / last y of z month\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    _ => {}
                }
            }
        }
    }
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn timelib_dump_rel_time(mut d: *mut timelib_rel_time) {
    printf(
        b"%3lldY %3lldM %3lldD / %3lldH %3lldM %3lldS (days: %lld)%s\0" as *const u8
            as *const ::core::ffi::c_char,
        (*d).y,
        (*d).m,
        (*d).d,
        (*d).h,
        (*d).i,
        (*d).s,
        (*d).days,
        if php_zend_type_core::value_is_nonzero((*d).invert) {
            b" inverted\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    if (*d).first_last_day_of != 0 as ::core::ffi::c_int {
        match (*d).first_last_day_of {
            1 => {
                printf(b" / first day of\0" as *const u8 as *const ::core::ffi::c_char);
            }
            2 => {
                printf(b" / last day of\0" as *const u8 as *const ::core::ffi::c_char);
            }
            _ => {}
        }
    }
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
