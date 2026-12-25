extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn timelib_get_time_zone_info(
        ts: timelib_sll,
        tz: *mut timelib_tzinfo,
    ) -> *mut timelib_time_offset;
    fn timelib_get_time_zone_offset_info(
        ts: timelib_sll,
        tz: *mut timelib_tzinfo,
        offset: *mut int32_t,
        transition_time: *mut timelib_sll,
        is_dst: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn timelib_time_offset_dtor(t: *mut timelib_time_offset);
    fn timelib_time_tz_abbr_update(tm: *mut timelib_time, tz_abbr: *const ::core::ffi::c_char);
}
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
pub struct _timelib_abbr_info {
    pub utc_offset: timelib_sll,
    pub abbr: *mut ::core::ffi::c_char,
    pub dst: ::core::ffi::c_int,
}
pub type timelib_abbr_info = _timelib_abbr_info;
pub const TIMELIB_ZONETYPE_OFFSET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TIMELIB_ZONETYPE_ABBR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const TIMELIB_ZONETYPE_ID: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SECS_PER_DAY: ::core::ffi::c_int = 86400 as ::core::ffi::c_int;
pub const DAYS_PER_YEAR: ::core::ffi::c_int = 365 as ::core::ffi::c_int;
pub const DAYS_PER_ERA: ::core::ffi::c_int = 146097 as ::core::ffi::c_int;
pub const YEARS_PER_ERA: ::core::ffi::c_int = 400 as ::core::ffi::c_int;
pub const HINNANT_EPOCH_SHIFT: ::core::ffi::c_int = 719468 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn timelib_date_from_epoch_days(
    mut epoch_days: timelib_sll,
    mut y: *mut timelib_sll,
    mut m: *mut timelib_sll,
    mut d: *mut timelib_sll,
) {
    let mut days: timelib_sll = 0;
    let mut era: timelib_sll = 0;
    let mut day_of_era: timelib_ull = 0;
    let mut year_of_era: timelib_ull = 0;
    let mut day_of_year: timelib_ull = 0;
    let mut month_portion: timelib_ull = 0;
    days = epoch_days + HINNANT_EPOCH_SHIFT as timelib_sll;
    era = (if php_zend_type_core::value_is_nonnegative(days) {
        days
    } else {
        days - DAYS_PER_ERA as timelib_sll + 1 as timelib_sll
    }) / DAYS_PER_ERA as timelib_sll;
    day_of_era = (days - era * DAYS_PER_ERA as timelib_sll) as timelib_ull;
    year_of_era = day_of_era
        .wrapping_sub(day_of_era.wrapping_div(1460 as timelib_ull))
        .wrapping_add(day_of_era.wrapping_div(36524 as timelib_ull))
        .wrapping_sub(day_of_era.wrapping_div(146096 as timelib_ull))
        .wrapping_div(DAYS_PER_YEAR as timelib_ull);
    *y = year_of_era.wrapping_add((era * YEARS_PER_ERA as timelib_sll) as timelib_ull)
        as timelib_sll;
    day_of_year = day_of_era.wrapping_sub(
        (DAYS_PER_YEAR as timelib_ull)
            .wrapping_mul(year_of_era)
            .wrapping_add(year_of_era.wrapping_div(4 as timelib_ull))
            .wrapping_sub(year_of_era.wrapping_div(100 as timelib_ull)),
    );
    month_portion = (5 as timelib_ull)
        .wrapping_mul(day_of_year)
        .wrapping_add(2 as timelib_ull)
        .wrapping_div(153 as timelib_ull);
    *d = day_of_year
        .wrapping_sub(
            (153 as timelib_ull)
                .wrapping_mul(month_portion)
                .wrapping_add(2 as timelib_ull)
                .wrapping_div(5 as timelib_ull),
        )
        .wrapping_add(1 as timelib_ull) as timelib_sll;
    *m = month_portion.wrapping_add(
        (if month_portion < 10 as timelib_ull {
            3 as ::core::ffi::c_int
        } else {
            -(9 as ::core::ffi::c_int)
        }) as timelib_ull,
    ) as timelib_sll;
    *y += (*m <= 2 as timelib_sll) as ::core::ffi::c_int as timelib_sll;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_unixtime2date(
    mut ts: timelib_sll,
    mut y: *mut timelib_sll,
    mut m: *mut timelib_sll,
    mut d: *mut timelib_sll,
) {
    let mut epoch_days: timelib_sll = 0;
    let mut t: timelib_sll = 0;
    epoch_days = ts / SECS_PER_DAY as timelib_sll;
    t = ts % SECS_PER_DAY as timelib_sll;
    epoch_days += (if php_zend_type_core::value_is_negative(t) {
        -(1 as ::core::ffi::c_int)
    } else {
        0 as ::core::ffi::c_int
    }) as timelib_sll;
    timelib_date_from_epoch_days(epoch_days, y, m, d);
}
#[no_mangle]
pub unsafe extern "C" fn timelib_unixtime2gmt(mut tm: *mut timelib_time, mut ts: timelib_sll) {
    let mut remainder: timelib_sll = 0;
    let mut hours: timelib_sll = 0;
    let mut minutes: timelib_sll = 0;
    let mut seconds: timelib_sll = 0;
    timelib_unixtime2date(ts, &raw mut (*tm).y, &raw mut (*tm).m, &raw mut (*tm).d);
    remainder = ts % SECS_PER_DAY as timelib_sll;
    remainder +=
        ((php_zend_type_core::value_is_negative(remainder)) as ::core::ffi::c_int * SECS_PER_DAY) as timelib_sll;
    hours = remainder / 3600 as timelib_sll;
    minutes = (remainder - hours * 3600 as timelib_sll) / 60 as timelib_sll;
    seconds = remainder % 60 as timelib_sll;
    (*tm).h = hours;
    (*tm).i = minutes;
    (*tm).s = seconds;
    (*tm).z = 0 as ::core::ffi::c_int;
    (*tm).dst = 0 as ::core::ffi::c_int;
    (*tm).sse = ts;
    (*tm).sse_uptodate = 1 as ::core::ffi::c_uint;
    (*tm).tim_uptodate = 1 as ::core::ffi::c_uint;
    (*tm).is_localtime = 0 as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_update_from_sse(mut tm: *mut timelib_time) {
    let mut sse: timelib_sll = 0;
    let mut z: ::core::ffi::c_int = (*tm).z;
    let mut dst: ::core::ffi::c_int = (*tm).dst;
    sse = (*tm).sse;
    match (*tm).zone_type {
        2 | 1 => {
            timelib_unixtime2gmt(
                tm,
                (*tm).sse
                    + (*tm).z as timelib_sll
                    + ((*tm).dst * 3600 as ::core::ffi::c_int) as timelib_sll,
            );
        }
        3 => {
            let mut offset: int32_t = 0 as int32_t;
            timelib_get_time_zone_offset_info(
                (*tm).sse,
                (*tm).tz_info,
                &raw mut offset,
                ::core::ptr::null_mut::<timelib_sll>(),
                ::core::ptr::null_mut::<::core::ffi::c_uint>(),
            );
            timelib_unixtime2gmt(tm, (*tm).sse + offset as timelib_sll);
        }
        _ => {
            timelib_unixtime2gmt(tm, (*tm).sse);
        }
    }
    (*tm).sse = sse;
    (*tm).is_localtime = 1 as ::core::ffi::c_uint;
    (*tm).have_zone = 1 as ::core::ffi::c_uint;
    (*tm).z = z;
    (*tm).dst = dst;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_unixtime2local(mut tm: *mut timelib_time, mut ts: timelib_sll) {
    let mut gmt_offset: *mut timelib_time_offset = ::core::ptr::null_mut::<timelib_time_offset>();
    let mut tz: *mut timelib_tzinfo = (*tm).tz_info;
    match (*tm).zone_type {
        2 | 1 => {
            let mut z: ::core::ffi::c_int = (*tm).z;
            let mut dst: ::core::ffi::c_int = (*tm).dst;
            timelib_unixtime2gmt(
                tm,
                ts + (*tm).z as timelib_sll
                    + ((*tm).dst * 3600 as ::core::ffi::c_int) as timelib_sll,
            );
            (*tm).sse = ts;
            (*tm).z = z;
            (*tm).dst = dst;
        }
        3 => {
            gmt_offset = timelib_get_time_zone_info(ts, tz);
            timelib_unixtime2gmt(tm, ts + (*gmt_offset).offset as timelib_sll);
            (*tm).sse = ts;
            (*tm).dst = (*gmt_offset).is_dst as ::core::ffi::c_int;
            (*tm).z = (*gmt_offset).offset as ::core::ffi::c_int;
            (*tm).tz_info = tz;
            timelib_time_tz_abbr_update(tm, (*gmt_offset).abbr);
            timelib_time_offset_dtor(gmt_offset);
        }
        _ => {
            (*tm).is_localtime = 0 as ::core::ffi::c_uint;
            (*tm).have_zone = 0 as ::core::ffi::c_uint;
            return;
        }
    }
    (*tm).is_localtime = 1 as ::core::ffi::c_uint;
    (*tm).have_zone = 1 as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_set_timezone_from_offset(
    mut t: *mut timelib_time,
    mut utc_offset: timelib_sll,
) {
    if php_zend_type_core::ptr_is_present((*t).tz_abbr.is_null()) {
        _efree((*t).tz_abbr as *mut ::core::ffi::c_void);
    }
    (*t).tz_abbr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*t).z = utc_offset as ::core::ffi::c_int;
    (*t).have_zone = 1 as ::core::ffi::c_uint;
    (*t).zone_type = TIMELIB_ZONETYPE_OFFSET as ::core::ffi::c_uint;
    (*t).dst = 0 as ::core::ffi::c_int;
    (*t).tz_info = ::core::ptr::null_mut::<timelib_tzinfo>();
}
#[no_mangle]
pub unsafe extern "C" fn timelib_set_timezone_from_abbr(
    mut t: *mut timelib_time,
    mut abbr_info: timelib_abbr_info,
) {
    if php_zend_type_core::ptr_is_present((*t).tz_abbr.is_null()) {
        _efree((*t).tz_abbr as *mut ::core::ffi::c_void);
    }
    (*t).tz_abbr = _estrdup(abbr_info.abbr);
    (*t).z = abbr_info.utc_offset as ::core::ffi::c_int;
    (*t).have_zone = 1 as ::core::ffi::c_uint;
    (*t).zone_type = TIMELIB_ZONETYPE_ABBR as ::core::ffi::c_uint;
    (*t).dst = abbr_info.dst;
    (*t).tz_info = ::core::ptr::null_mut::<timelib_tzinfo>();
}
#[no_mangle]
pub unsafe extern "C" fn timelib_set_timezone(
    mut t: *mut timelib_time,
    mut tz: *mut timelib_tzinfo,
) {
    let mut gmt_offset: *mut timelib_time_offset = ::core::ptr::null_mut::<timelib_time_offset>();
    gmt_offset = timelib_get_time_zone_info((*t).sse, tz);
    (*t).z = (*gmt_offset).offset as ::core::ffi::c_int;
    (*t).dst = (*gmt_offset).is_dst as ::core::ffi::c_int;
    (*t).tz_info = tz;
    if php_zend_type_core::ptr_is_present((*t).tz_abbr.is_null()) {
        _efree((*t).tz_abbr as *mut ::core::ffi::c_void);
    }
    (*t).tz_abbr = _estrdup((*gmt_offset).abbr);
    timelib_time_offset_dtor(gmt_offset);
    (*t).have_zone = 1 as ::core::ffi::c_uint;
    (*t).zone_type = TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_apply_localtime(
    mut t: *mut timelib_time,
    mut localtime: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(localtime) {
        if php_zend_type_core::ptr_is_absent((*t).tz_info.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        timelib_unixtime2local(t, (*t).sse);
    } else {
        timelib_unixtime2gmt(t, (*t).sse);
    }
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
