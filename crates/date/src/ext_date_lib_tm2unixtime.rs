extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn timelib_day_of_week(y: timelib_sll, m: timelib_sll, d: timelib_sll) -> timelib_sll;
    fn timelib_set_timezone(t: *mut timelib_time, tz: *mut timelib_tzinfo);
    fn timelib_get_time_zone_offset_info(
        ts: timelib_sll,
        tz: *mut timelib_tzinfo,
        offset: *mut int32_t,
        transition_time: *mut timelib_sll,
        is_dst: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn timelib_hms_to_seconds(h: timelib_sll, m: timelib_sll, s: timelib_sll) -> timelib_sll;
    fn timelib_date_from_epoch_days(
        epoch_days: timelib_sll,
        y: *mut timelib_sll,
        m: *mut timelib_sll,
        d: *mut timelib_sll,
    );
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
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const TIMELIB_ZONETYPE_OFFSET: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const TIMELIB_ZONETYPE_ABBR: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
pub const TIMELIB_ZONETYPE_ID: ::core::ffi::c_uint = 3 as ::core::ffi::c_uint;
pub const TIMELIB_UNSET: ::core::ffi::c_int = -(9999999 as ::core::ffi::c_int);
pub const TIMELIB_SPECIAL_WEEKDAY: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const TIMELIB_SPECIAL_DAY_OF_WEEK_IN_MONTH: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
pub const TIMELIB_SPECIAL_LAST_DAY_OF_WEEK_IN_MONTH: ::core::ffi::c_uint = 3 as ::core::ffi::c_uint;
pub const TIMELIB_SPECIAL_FIRST_DAY_OF_MONTH: ::core::ffi::c_int = 1;
pub const TIMELIB_SPECIAL_LAST_DAY_OF_MONTH: ::core::ffi::c_int = 2;
pub const SECS_PER_DAY: ::core::ffi::c_int = 86400 as ::core::ffi::c_int;
pub const SECS_PER_HOUR: ::core::ffi::c_int = 3600 as ::core::ffi::c_int;
pub const DAYS_PER_YEAR: ::core::ffi::c_int = 365 as ::core::ffi::c_int;
pub const DAYS_PER_ERA: ::core::ffi::c_int = 146097 as ::core::ffi::c_int;
pub const YEARS_PER_ERA: ::core::ffi::c_int = 400 as ::core::ffi::c_int;
pub const HINNANT_EPOCH_SHIFT: ::core::ffi::c_int = 719468 as ::core::ffi::c_int;
static mut days_in_month_leap: [::core::ffi::c_int; 13] = [
    31 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    29 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
];
static mut days_in_month: [::core::ffi::c_int; 13] = [
    31 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    28 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
];
unsafe extern "C" fn do_range_limit(
    mut start: timelib_sll,
    mut end: timelib_sll,
    mut adj: timelib_sll,
    mut a: *mut timelib_sll,
    mut b: *mut timelib_sll,
) {
    if *a < start {
        let mut a_plus_1: timelib_sll = *a + 1 as timelib_sll;
        *b -= (start - a_plus_1) / adj + 1 as timelib_sll;
        *a += adj * ((start - a_plus_1) / adj);
        *a += adj;
    }
    if *a >= end {
        *b += *a / adj;
        *a -= adj * (*a / adj);
    }
}
unsafe extern "C" fn inc_month(mut y: *mut timelib_sll, mut m: *mut timelib_sll) {
    *m += 1;
    if *m > 12 as timelib_sll {
        *m -= 12 as timelib_sll;
        *y += 1;
    }
}
unsafe extern "C" fn dec_month(mut y: *mut timelib_sll, mut m: *mut timelib_sll) {
    *m -= 1;
    if *m < 1 as timelib_sll {
        *m += 12 as timelib_sll;
        *y -= 1;
    }
}
unsafe extern "C" fn do_range_limit_days_relative(
    mut base_y: *mut timelib_sll,
    mut base_m: *mut timelib_sll,
    mut y: *mut timelib_sll,
    mut m: *mut timelib_sll,
    mut d: *mut timelib_sll,
    mut invert: timelib_sll,
) {
    let mut leapyear: timelib_sll = 0;
    let mut month: timelib_sll = 0;
    let mut year: timelib_sll = 0;
    let mut days: timelib_sll = 0;
    do_range_limit(
        1 as timelib_sll,
        13 as timelib_sll,
        12 as timelib_sll,
        base_m,
        base_y,
    );
    year = *base_y;
    month = *base_m;
    if php_zend_type_core::value_is_zero(invert) {
        while *d < 0 as timelib_sll {
            dec_month(&raw mut year, &raw mut month);
            leapyear = (year % 4 as timelib_sll == 0 as timelib_sll
                && (year % 100 as timelib_sll != 0 as timelib_sll
                    || year % 400 as timelib_sll == 0 as timelib_sll))
                as ::core::ffi::c_int as timelib_sll;
            days = (if php_zend_type_core::value_is_nonzero(leapyear) {
                days_in_month_leap[month as usize]
            } else {
                days_in_month[month as usize]
            }) as timelib_sll;
            *d += days;
            *m -= 1;
        }
    } else {
        while *d < 0 as timelib_sll {
            leapyear = (year % 4 as timelib_sll == 0 as timelib_sll
                && (year % 100 as timelib_sll != 0 as timelib_sll
                    || year % 400 as timelib_sll == 0 as timelib_sll))
                as ::core::ffi::c_int as timelib_sll;
            days = (if php_zend_type_core::value_is_nonzero(leapyear) {
                days_in_month_leap[month as usize]
            } else {
                days_in_month[month as usize]
            }) as timelib_sll;
            *d += days;
            *m -= 1;
            inc_month(&raw mut year, &raw mut month);
        }
    };
}
unsafe extern "C" fn do_range_limit_days(
    mut y: *mut timelib_sll,
    mut m: *mut timelib_sll,
    mut d: *mut timelib_sll,
) -> ::core::ffi::c_int {
    let mut leapyear: timelib_sll = 0;
    let mut previous_month: timelib_sll = 0;
    let mut previous_year: timelib_sll = 0;
    let mut days_in_previous_month: timelib_sll = 0;
    let mut retval: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut days_per_month_current_year: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    if *d >= DAYS_PER_ERA as timelib_sll || *d <= -DAYS_PER_ERA as timelib_sll {
        *y += YEARS_PER_ERA as timelib_sll * (*d / DAYS_PER_ERA as timelib_sll);
        *d -= DAYS_PER_ERA as timelib_sll * (*d / DAYS_PER_ERA as timelib_sll);
    }
    do_range_limit(1 as timelib_sll, 13 as timelib_sll, 12 as timelib_sll, m, y);
    leapyear = (*y % 4 as timelib_sll == 0 as timelib_sll
        && (*y % 100 as timelib_sll != 0 as timelib_sll
            || *y % 400 as timelib_sll == 0 as timelib_sll)) as ::core::ffi::c_int
        as timelib_sll;
    days_per_month_current_year = if php_zend_type_core::value_is_nonzero(leapyear) {
        &raw mut days_in_month_leap as *mut ::core::ffi::c_int
    } else {
        &raw mut days_in_month as *mut ::core::ffi::c_int
    };
    while *d <= 0 as timelib_sll && *m > 0 as timelib_sll {
        previous_month = *m - 1 as timelib_sll;
        if previous_month < 1 as timelib_sll {
            previous_month += 12 as timelib_sll;
            previous_year = *y - 1 as timelib_sll;
        } else {
            previous_year = *y;
        }
        leapyear = (previous_year % 4 as timelib_sll == 0 as timelib_sll
            && (previous_year % 100 as timelib_sll != 0 as timelib_sll
                || previous_year % 400 as timelib_sll == 0 as timelib_sll))
            as ::core::ffi::c_int as timelib_sll;
        days_in_previous_month = (if php_zend_type_core::value_is_nonzero(leapyear) {
            days_in_month_leap[previous_month as usize]
        } else {
            days_in_month[previous_month as usize]
        }) as timelib_sll;
        *d += days_in_previous_month;
        *m -= 1;
        retval = 1 as ::core::ffi::c_int;
    }
    while *d > 0 as timelib_sll
        && *m <= 12 as timelib_sll
        && *d > *days_per_month_current_year.offset(*m as isize) as timelib_sll
    {
        *d -= *days_per_month_current_year.offset(*m as isize) as timelib_sll;
        *m += 1;
        retval = 1 as ::core::ffi::c_int;
    }
    return retval;
}
unsafe extern "C" fn do_adjust_for_weekday(mut time: *mut timelib_time) {
    let mut current_dow: timelib_sll = 0;
    let mut difference: timelib_sll = 0;
    current_dow = timelib_day_of_week((*time).y, (*time).m, (*time).d);
    if (*time).relative.weekday_behavior == 2 as ::core::ffi::c_int {
        if php_zend_type_core::value_is_zero(current_dow) && (*time).relative.weekday != 0 as ::core::ffi::c_int {
            (*time).relative.weekday -= 7 as ::core::ffi::c_int;
        }
        if (*time).relative.weekday == 0 as ::core::ffi::c_int && php_zend_type_core::value_is_nonzero(current_dow) {
            (*time).relative.weekday = 7 as ::core::ffi::c_int;
        }
        (*time).d -= current_dow;
        (*time).d += (*time).relative.weekday as timelib_sll;
        return;
    }
    difference = (*time).relative.weekday as timelib_sll - current_dow;
    if php_zend_type_core::value_is_negative((*time).relative.d) && php_zend_type_core::value_is_negative(difference)
        || php_zend_type_core::value_is_nonnegative((*time).relative.d)
            && difference <= -(*time).relative.weekday_behavior as timelib_sll
    {
        difference += 7 as timelib_sll;
    }
    if (*time).relative.weekday >= 0 as ::core::ffi::c_int {
        (*time).d += difference;
    } else {
        (*time).d -=
            7 as timelib_sll - (abs((*time).relative.weekday) as timelib_sll - current_dow);
    }
    (*time).relative.have_weekday_relative = 0 as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_do_rel_normalize(
    mut base: *mut timelib_time,
    mut rt: *mut timelib_rel_time,
) {
    do_range_limit(
        0 as timelib_sll,
        1000000 as timelib_sll,
        1000000 as timelib_sll,
        &raw mut (*rt).us,
        &raw mut (*rt).s,
    );
    do_range_limit(
        0 as timelib_sll,
        60 as timelib_sll,
        60 as timelib_sll,
        &raw mut (*rt).s,
        &raw mut (*rt).i,
    );
    do_range_limit(
        0 as timelib_sll,
        60 as timelib_sll,
        60 as timelib_sll,
        &raw mut (*rt).i,
        &raw mut (*rt).h,
    );
    do_range_limit(
        0 as timelib_sll,
        24 as timelib_sll,
        24 as timelib_sll,
        &raw mut (*rt).h,
        &raw mut (*rt).d,
    );
    do_range_limit(
        0 as timelib_sll,
        12 as timelib_sll,
        12 as timelib_sll,
        &raw mut (*rt).m,
        &raw mut (*rt).y,
    );
    do_range_limit_days_relative(
        &raw mut (*base).y,
        &raw mut (*base).m,
        &raw mut (*rt).y,
        &raw mut (*rt).m,
        &raw mut (*rt).d,
        (*rt).invert as timelib_sll,
    );
    do_range_limit(
        0 as timelib_sll,
        12 as timelib_sll,
        12 as timelib_sll,
        &raw mut (*rt).m,
        &raw mut (*rt).y,
    );
}
#[no_mangle]
pub unsafe extern "C" fn timelib_do_normalize(mut time: *mut timelib_time) {
    if (*time).us != TIMELIB_UNSET as timelib_sll {
        do_range_limit(
            0 as timelib_sll,
            1000000 as timelib_sll,
            1000000 as timelib_sll,
            &raw mut (*time).us,
            &raw mut (*time).s,
        );
    }
    if (*time).s != TIMELIB_UNSET as timelib_sll {
        do_range_limit(
            0 as timelib_sll,
            60 as timelib_sll,
            60 as timelib_sll,
            &raw mut (*time).s,
            &raw mut (*time).i,
        );
    }
    if (*time).s != TIMELIB_UNSET as timelib_sll {
        do_range_limit(
            0 as timelib_sll,
            60 as timelib_sll,
            60 as timelib_sll,
            &raw mut (*time).i,
            &raw mut (*time).h,
        );
    }
    if (*time).s != TIMELIB_UNSET as timelib_sll {
        do_range_limit(
            0 as timelib_sll,
            24 as timelib_sll,
            24 as timelib_sll,
            &raw mut (*time).h,
            &raw mut (*time).d,
        );
    }
    do_range_limit(
        1 as timelib_sll,
        13 as timelib_sll,
        12 as timelib_sll,
        &raw mut (*time).m,
        &raw mut (*time).y,
    );
    if (*time).y == 1970 as timelib_sll && php_zend_type_core::value_is_one((*time).m) {
        timelib_date_from_epoch_days(
            (*time).d - 1 as timelib_sll,
            &raw mut (*time).y,
            &raw mut (*time).m,
            &raw mut (*time).d,
        );
        return;
    }
    while do_range_limit_days(&raw mut (*time).y, &raw mut (*time).m, &raw mut (*time).d) != 0 {}
    do_range_limit(
        1 as timelib_sll,
        13 as timelib_sll,
        12 as timelib_sll,
        &raw mut (*time).m,
        &raw mut (*time).y,
    );
}
unsafe extern "C" fn do_adjust_relative(mut time: *mut timelib_time) {
    if php_zend_type_core::value_is_nonzero((*time).relative.have_weekday_relative) {
        do_adjust_for_weekday(time);
    }
    timelib_do_normalize(time);
    if php_zend_type_core::value_is_nonzero((*time).have_relative) {
        (*time).us += (*time).relative.us;
        (*time).s += (*time).relative.s;
        (*time).i += (*time).relative.i;
        (*time).h += (*time).relative.h;
        (*time).d += (*time).relative.d;
        (*time).m += (*time).relative.m;
        (*time).y += (*time).relative.y;
    }
    match (*time).relative.first_last_day_of {
        TIMELIB_SPECIAL_FIRST_DAY_OF_MONTH => {
            (*time).d = 1 as timelib_sll;
        }
        TIMELIB_SPECIAL_LAST_DAY_OF_MONTH => {
            (*time).d = 0 as timelib_sll;
            (*time).m += 1;
        }
        _ => {}
    }
    timelib_do_normalize(time);
}
unsafe extern "C" fn do_adjust_special_weekday(mut time: *mut timelib_time) {
    let mut count: timelib_sll = 0;
    let mut dow: timelib_sll = 0;
    let mut rem: timelib_sll = 0;
    count = (*time).relative.special.amount;
    dow = timelib_day_of_week((*time).y, (*time).m, (*time).d);
    (*time).d += count / 5 as timelib_sll * 7 as timelib_sll;
    rem = count % 5 as timelib_sll;
    if php_zend_type_core::value_is_positive(count) {
        if php_zend_type_core::value_is_zero(rem) {
            if php_zend_type_core::value_is_zero(dow) {
                (*time).d -= 2 as timelib_sll;
            } else if dow == 6 as timelib_sll {
                (*time).d -= 1 as timelib_sll;
            }
        } else if dow == 6 as timelib_sll {
            (*time).d += 1 as timelib_sll;
        } else if dow + rem > 5 as timelib_sll {
            (*time).d += 2 as timelib_sll;
        }
    } else if php_zend_type_core::value_is_zero(rem) {
        if dow == 6 as timelib_sll {
            (*time).d += 2 as timelib_sll;
        } else if php_zend_type_core::value_is_zero(dow) {
            (*time).d += 1 as timelib_sll;
        }
    } else if php_zend_type_core::value_is_zero(dow) {
        (*time).d -= 1 as timelib_sll;
    } else if dow + rem < 1 as timelib_sll {
        (*time).d -= 2 as timelib_sll;
    }
    (*time).d += rem;
}
unsafe extern "C" fn do_adjust_special(mut time: *mut timelib_time) {
    if php_zend_type_core::value_is_nonzero((*time).relative.have_special_relative) {
        match (*time).relative.special.type_0 {
            1 => {
                do_adjust_special_weekday(time);
            }
            _ => {}
        }
    }
    timelib_do_normalize(time);
    memset(
        &raw mut (*time).relative.special as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<C2RustUnnamed_3>() as size_t,
    );
}
unsafe extern "C" fn do_adjust_special_early(mut time: *mut timelib_time) {
    if php_zend_type_core::value_is_nonzero((*time).relative.have_special_relative) {
        match (*time).relative.special.type_0 {
            2 => {
                (*time).d = 1 as timelib_sll;
                (*time).m += (*time).relative.m;
                (*time).relative.m = 0 as timelib_sll;
            }
            3 => {
                (*time).d = 1 as timelib_sll;
                (*time).m += (*time).relative.m + 1 as timelib_sll;
                (*time).relative.m = 0 as timelib_sll;
            }
            _ => {}
        }
    }
    match (*time).relative.first_last_day_of {
        TIMELIB_SPECIAL_FIRST_DAY_OF_MONTH => {
            (*time).d = 1 as timelib_sll;
        }
        TIMELIB_SPECIAL_LAST_DAY_OF_MONTH => {
            (*time).d = 0 as timelib_sll;
            (*time).m += 1;
        }
        _ => {}
    }
    timelib_do_normalize(time);
}
unsafe extern "C" fn do_adjust_timezone(mut tz: *mut timelib_time, mut tzi: *mut timelib_tzinfo) {
    match (*tz).zone_type {
        1 => {
            (*tz).is_localtime = 1 as ::core::ffi::c_uint;
            (*tz).sse += -(*tz).z as timelib_sll;
            return;
        }
        2 => {
            (*tz).is_localtime = 1 as ::core::ffi::c_uint;
            (*tz).sse += (-(*tz).z - (*tz).dst * SECS_PER_HOUR) as timelib_sll;
            return;
        }
        3 => {
            tzi = (*tz).tz_info;
        }
        _ => {}
    }
    let mut current_offset: int32_t = 0 as int32_t;
    let mut current_transition_time: timelib_sll = 0 as timelib_sll;
    let mut current_is_dst: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut after_offset: int32_t = 0 as int32_t;
    let mut after_transition_time: timelib_sll = 0 as timelib_sll;
    let mut adjustment: timelib_sll = 0;
    let mut in_transition: ::core::ffi::c_int = 0;
    let mut actual_offset: int32_t = 0;
    let mut actual_transition_time: timelib_sll = 0;
    if php_zend_type_core::ptr_is_absent(tzi.is_null()) {
        return;
    }
    timelib_get_time_zone_offset_info(
        (*tz).sse,
        tzi,
        &raw mut current_offset,
        &raw mut current_transition_time,
        &raw mut current_is_dst,
    );
    timelib_get_time_zone_offset_info(
        (*tz).sse - current_offset as timelib_sll,
        tzi,
        &raw mut after_offset,
        &raw mut after_transition_time,
        ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    );
    actual_offset = after_offset;
    actual_transition_time = after_transition_time;
    if current_offset == after_offset && php_zend_type_core::value_is_nonzero((*tz).have_zone) {
        if php_zend_type_core::value_is_nonnegative(current_offset) && php_zend_type_core::value_is_nonzero((*tz).dst) && php_zend_type_core::value_is_zero(current_is_dst) {
            let mut earlier_offset: int32_t = 0;
            let mut earlier_transition_time: timelib_sll = 0;
            timelib_get_time_zone_offset_info(
                (*tz).sse - current_offset as timelib_sll - 7200 as timelib_sll,
                tzi,
                &raw mut earlier_offset,
                &raw mut earlier_transition_time,
                ::core::ptr::null_mut::<::core::ffi::c_uint>(),
            );
            if earlier_offset != after_offset
                && ((*tz).sse - earlier_offset as timelib_sll) < after_transition_time
            {
                actual_offset = earlier_offset;
                actual_transition_time = earlier_transition_time;
            }
        } else if php_zend_type_core::value_is_nonpositive(current_offset) && php_zend_type_core::value_is_nonzero(current_is_dst) && php_zend_type_core::value_is_zero((*tz).dst) {
            let mut later_offset: int32_t = 0;
            let mut later_transition_time: timelib_sll = 0;
            timelib_get_time_zone_offset_info(
                (*tz).sse - current_offset as timelib_sll + 7200 as timelib_sll,
                tzi,
                &raw mut later_offset,
                &raw mut later_transition_time,
                ::core::ptr::null_mut::<::core::ffi::c_uint>(),
            );
            if later_offset != after_offset
                && (*tz).sse - later_offset as timelib_sll >= later_transition_time
            {
                actual_offset = later_offset;
                actual_transition_time = later_transition_time;
            }
        }
    }
    (*tz).is_localtime = 1 as ::core::ffi::c_uint;
    in_transition = (actual_transition_time != INT64_MIN as timelib_sll
        && (*tz).sse - actual_offset as timelib_sll
            >= actual_transition_time + (current_offset - actual_offset) as timelib_sll
        && ((*tz).sse - actual_offset as timelib_sll) < actual_transition_time)
        as ::core::ffi::c_int;
    if current_offset != actual_offset && php_zend_type_core::value_is_zero(in_transition) {
        adjustment = -actual_offset as timelib_sll;
    } else {
        adjustment = -current_offset as timelib_sll;
    }
    (*tz).sse += adjustment;
    timelib_set_timezone(tz, tzi);
}
#[no_mangle]
pub unsafe extern "C" fn timelib_epoch_days_from_time(mut time: *mut timelib_time) -> timelib_sll {
    let mut y: timelib_sll = (*time).y;
    let mut era: timelib_sll = 0;
    let mut year_of_era: timelib_sll = 0;
    let mut day_of_year: timelib_sll = 0;
    let mut day_of_era: timelib_sll = 0;
    y -= ((*time).m <= 2 as timelib_sll) as ::core::ffi::c_int as timelib_sll;
    era = (if php_zend_type_core::value_is_nonnegative(y) {
        y
    } else {
        y - 399 as timelib_sll
    }) / YEARS_PER_ERA as timelib_sll;
    year_of_era = y - era * YEARS_PER_ERA as timelib_sll;
    day_of_year = (153 as timelib_sll
        * ((*time).m
            + (if (*time).m > 2 as timelib_sll {
                -(3 as ::core::ffi::c_int)
            } else {
                9 as ::core::ffi::c_int
            }) as timelib_sll)
        + 2 as timelib_sll)
        / 5 as timelib_sll
        + (*time).d
        - 1 as timelib_sll;
    day_of_era = year_of_era * DAYS_PER_YEAR as timelib_sll + year_of_era / 4 as timelib_sll
        - year_of_era / 100 as timelib_sll
        + day_of_year;
    return era * DAYS_PER_ERA as timelib_sll + day_of_era - HINNANT_EPOCH_SHIFT as timelib_sll;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_update_ts(
    mut time: *mut timelib_time,
    mut tzi: *mut timelib_tzinfo,
) {
    do_adjust_special_early(time);
    do_adjust_relative(time);
    do_adjust_special(time);
    (*time).sse = timelib_hms_to_seconds((*time).h, (*time).i, (*time).s);
    (*time).sse += timelib_epoch_days_from_time(time)
        * (SECS_PER_DAY / 2 as ::core::ffi::c_int) as timelib_sll;
    (*time).sse += timelib_epoch_days_from_time(time)
        * (SECS_PER_DAY / 2 as ::core::ffi::c_int) as timelib_sll;
    do_adjust_timezone(time, tzi);
    (*time).sse_uptodate = 1 as ::core::ffi::c_uint;
    (*time).relative.first_last_day_of = 0 as ::core::ffi::c_int;
    (*time).relative.have_special_relative =
        (*time).relative.first_last_day_of as ::core::ffi::c_uint;
    (*time).relative.have_weekday_relative = (*time).relative.have_special_relative;
    (*time).have_relative = (*time).relative.have_weekday_relative;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
