extern "C" {
    fn llabs(__x: ::core::ffi::c_longlong) -> ::core::ffi::c_longlong;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn timelib_update_ts(time: *mut timelib_time, tzi: *mut timelib_tzinfo);
    fn timelib_epoch_days_from_time(time: *mut timelib_time) -> timelib_sll;
    fn timelib_do_normalize(base: *mut timelib_time);
    fn timelib_do_rel_normalize(base: *mut timelib_time, rt: *mut timelib_rel_time);
    fn timelib_update_from_sse(tm: *mut timelib_time);
    fn timelib_set_timezone(t: *mut timelib_time, tz: *mut timelib_tzinfo);
    fn timelib_get_time_zone_offset_info(
        ts: timelib_sll,
        tz: *mut timelib_tzinfo,
        offset: *mut int32_t,
        transition_time: *mut timelib_sll,
        is_dst: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn timelib_same_timezone(one: *mut timelib_time, two: *mut timelib_time) -> ::core::ffi::c_int;
    fn timelib_rel_time_ctor() -> *mut timelib_rel_time;
    fn timelib_rel_time_dtor(t: *mut timelib_rel_time);
    fn timelib_rel_time_clone(tz: *mut timelib_rel_time) -> *mut timelib_rel_time;
    fn timelib_time_clone(orig: *mut timelib_time) -> *mut timelib_time;
    fn timelib_time_compare(t1: *mut timelib_time, t2: *mut timelib_time) -> ::core::ffi::c_int;
    fn timelib_hmsf_to_decimal_hour(
        hour: ::core::ffi::c_int,
        min: ::core::ffi::c_int,
        sec: ::core::ffi::c_int,
        us: ::core::ffi::c_int,
        h: *mut ::core::ffi::c_double,
    );
    fn timelib_hms_to_seconds(h: timelib_sll, m: timelib_sll, s: timelib_sll) -> timelib_sll;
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
pub const TIMELIB_ZONETYPE_ID: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SECS_PER_DAY: ::core::ffi::c_int = 86400 as ::core::ffi::c_int;
pub const SECS_PER_HOUR: ::core::ffi::c_int = 3600 as ::core::ffi::c_int;
unsafe extern "C" fn swap_times(
    mut one: *mut *mut timelib_time,
    mut two: *mut *mut timelib_time,
    mut rt: *mut timelib_rel_time,
) {
    let mut swp: *mut timelib_time = ::core::ptr::null_mut::<timelib_time>();
    swp = *two;
    *two = *one;
    *one = swp;
    (*rt).invert = 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn sort_old_to_new(
    mut one: *mut *mut timelib_time,
    mut two: *mut *mut timelib_time,
    mut rt: *mut timelib_rel_time,
) {
    if (**one).zone_type == TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint
        && (**two).zone_type == TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint
        && strcmp((*(**one).tz_info).name, (*(**two).tz_info).name) == 0 as ::core::ffi::c_int
    {
        if (**one).y > (**two).y
            || (**one).y == (**two).y && (**one).m > (**two).m
            || (**one).y == (**two).y && (**one).m == (**two).m && (**one).d > (**two).d
            || (**one).y == (**two).y
                && (**one).m == (**two).m
                && (**one).d == (**two).d
                && (**one).h > (**two).h
            || (**one).y == (**two).y
                && (**one).m == (**two).m
                && (**one).d == (**two).d
                && (**one).h == (**two).h
                && (**one).i > (**two).i
            || (**one).y == (**two).y
                && (**one).m == (**two).m
                && (**one).d == (**two).d
                && (**one).h == (**two).h
                && (**one).i == (**two).i
                && (**one).s > (**two).s
            || (**one).y == (**two).y
                && (**one).m == (**two).m
                && (**one).d == (**two).d
                && (**one).h == (**two).h
                && (**one).i == (**two).i
                && (**one).s == (**two).s
                && (**one).us > (**two).us
        {
            swap_times(one, two, rt);
        }
        return;
    }
    if (**one).sse > (**two).sse || (**one).sse == (**two).sse && (**one).us > (**two).us {
        swap_times(one, two, rt);
    }
}
unsafe extern "C" fn timelib_diff_with_tzid(
    mut one: *mut timelib_time,
    mut two: *mut timelib_time,
) -> *mut timelib_rel_time {
    let mut rt: *mut timelib_rel_time = ::core::ptr::null_mut::<timelib_rel_time>();
    let mut dst_corr: timelib_sll = 0 as timelib_sll;
    let mut dst_h_corr: timelib_sll = 0 as timelib_sll;
    let mut dst_m_corr: timelib_sll = 0 as timelib_sll;
    let mut trans_offset: int32_t = 0;
    let mut trans_transition_time: timelib_sll = 0;
    rt = timelib_rel_time_ctor();
    (*rt).invert = 0 as ::core::ffi::c_int;
    sort_old_to_new(&raw mut one, &raw mut two, rt);
    dst_corr = ((*two).z - (*one).z) as timelib_sll;
    dst_h_corr = dst_corr / 3600 as timelib_sll;
    dst_m_corr = dst_corr % 3600 as timelib_sll / 60 as timelib_sll;
    (*rt).y = (*two).y - (*one).y;
    (*rt).m = (*two).m - (*one).m;
    (*rt).d = (*two).d - (*one).d;
    (*rt).h = (*two).h - (*one).h;
    (*rt).i = (*two).i - (*one).i;
    (*rt).s = (*two).s - (*one).s;
    (*rt).us = (*two).us - (*one).us;
    (*rt).days = timelib_diff_days(one, two) as timelib_sll;
    if (*two).sse < (*one).sse {
        let mut flipped: timelib_sll = llabs(
            (*rt).i as ::core::ffi::c_longlong * 60 as ::core::ffi::c_longlong
                + (*rt).s as ::core::ffi::c_longlong
                - dst_corr as ::core::ffi::c_longlong,
        ) as timelib_sll;
        (*rt).h = flipped / SECS_PER_HOUR as timelib_sll;
        (*rt).i = (flipped - (*rt).h * SECS_PER_HOUR as timelib_sll) / 60 as timelib_sll;
        (*rt).s = flipped % 60 as timelib_sll;
        (*rt).invert = 1 as ::core::ffi::c_int - (*rt).invert;
    }
    timelib_do_rel_normalize(if php_zend_type_core::value_is_nonzero((*rt).invert) { one } else { two }, rt);
    if (*one).dst == 1 as ::core::ffi::c_int && (*two).dst == 0 as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_present((*two).tz_info.is_null()) {
            if (*two).sse - (*one).sse + dst_corr < SECS_PER_DAY as timelib_sll {
                (*rt).h -= dst_h_corr;
                (*rt).i -= dst_m_corr;
            }
        }
    } else if (*one).dst == 0 as ::core::ffi::c_int && (*two).dst == 1 as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_present((*two).tz_info.is_null()) {
            let mut success: ::core::ffi::c_int = timelib_get_time_zone_offset_info(
                (*two).sse,
                (*two).tz_info,
                &raw mut trans_offset,
                &raw mut trans_transition_time,
                ::core::ptr::null_mut::<::core::ffi::c_uint>(),
            );
            if php_zend_type_core::value_is_nonzero(success)
                && !((*one).sse + SECS_PER_DAY as timelib_sll > trans_transition_time
                    && (*one).sse + SECS_PER_DAY as timelib_sll <= trans_transition_time + dst_corr)
                && (*two).sse >= trans_transition_time
                && ((*two).sse - (*one).sse + dst_corr) % SECS_PER_DAY as timelib_sll
                    > (*two).sse - trans_transition_time
            {
                (*rt).h -= dst_h_corr;
                (*rt).i -= dst_m_corr;
            }
        }
    } else if (*two).sse - (*one).sse >= SECS_PER_DAY as timelib_sll {
        if timelib_get_time_zone_offset_info(
            (*two).sse - (*two).z as timelib_sll,
            (*two).tz_info,
            &raw mut trans_offset,
            &raw mut trans_transition_time,
            ::core::ptr::null_mut::<::core::ffi::c_uint>(),
        ) != 0
        {
            dst_corr = ((*one).z as int32_t - trans_offset) as timelib_sll;
            if (*two).sse >= trans_transition_time - dst_corr && (*two).sse < trans_transition_time
            {
                (*rt).d -= 1;
                (*rt).h = 24 as timelib_sll;
            }
        }
    }
    return rt;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_diff(
    mut one: *mut timelib_time,
    mut two: *mut timelib_time,
) -> *mut timelib_rel_time {
    let mut rt: *mut timelib_rel_time = ::core::ptr::null_mut::<timelib_rel_time>();
    if (*one).zone_type == TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint
        && (*two).zone_type == TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint
        && strcmp((*(*one).tz_info).name, (*(*two).tz_info).name) == 0 as ::core::ffi::c_int
    {
        return timelib_diff_with_tzid(one, two);
    }
    rt = timelib_rel_time_ctor();
    (*rt).invert = 0 as ::core::ffi::c_int;
    sort_old_to_new(&raw mut one, &raw mut two, rt);
    (*rt).y = (*two).y - (*one).y;
    (*rt).m = (*two).m - (*one).m;
    (*rt).d = (*two).d - (*one).d;
    (*rt).h = (*two).h - (*one).h;
    if (*one).zone_type != TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint {
        (*rt).h = (*rt).h + (*one).dst as timelib_sll;
    }
    if (*two).zone_type != TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint {
        (*rt).h = (*rt).h - (*two).dst as timelib_sll;
    }
    (*rt).i = (*two).i - (*one).i;
    (*rt).s = (*two).s - (*one).s - (*two).z as timelib_sll + (*one).z as timelib_sll;
    (*rt).us = (*two).us - (*one).us;
    (*rt).days = timelib_diff_days(one, two) as timelib_sll;
    timelib_do_rel_normalize(if php_zend_type_core::value_is_nonzero((*rt).invert) { one } else { two }, rt);
    return rt;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_diff_days(
    mut one: *mut timelib_time,
    mut two: *mut timelib_time,
) -> ::core::ffi::c_int {
    let mut days: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if timelib_same_timezone(one, two) != 0 {
        let mut earliest: *mut timelib_time = ::core::ptr::null_mut::<timelib_time>();
        let mut latest: *mut timelib_time = ::core::ptr::null_mut::<timelib_time>();
        let mut earliest_time: ::core::ffi::c_double = 0.;
        let mut latest_time: ::core::ffi::c_double = 0.;
        if timelib_time_compare(one, two) < 0 as ::core::ffi::c_int {
            earliest = one;
            latest = two;
        } else {
            earliest = two;
            latest = one;
        }
        timelib_hmsf_to_decimal_hour(
            (*earliest).h as ::core::ffi::c_int,
            (*earliest).i as ::core::ffi::c_int,
            (*earliest).s as ::core::ffi::c_int,
            (*earliest).us as ::core::ffi::c_int,
            &raw mut earliest_time,
        );
        timelib_hmsf_to_decimal_hour(
            (*latest).h as ::core::ffi::c_int,
            (*latest).i as ::core::ffi::c_int,
            (*latest).s as ::core::ffi::c_int,
            (*latest).us as ::core::ffi::c_int,
            &raw mut latest_time,
        );
        days = llabs(
            timelib_epoch_days_from_time(one) as ::core::ffi::c_longlong
                - timelib_epoch_days_from_time(two) as ::core::ffi::c_longlong,
        ) as ::core::ffi::c_int;
        if latest_time < earliest_time && days > 0 as ::core::ffi::c_int {
            days -= 1;
        }
    } else {
        days = fabs(
            floor(((*one).sse - (*two).sse) as ::core::ffi::c_double)
                / 86400 as ::core::ffi::c_int as ::core::ffi::c_double,
        ) as ::core::ffi::c_int;
    }
    return days;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_add(
    mut old_time: *mut timelib_time,
    mut interval: *mut timelib_rel_time,
) -> *mut timelib_time {
    let mut bias: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut t: *mut timelib_time = timelib_time_clone(old_time);
    if php_zend_type_core::value_is_nonzero((*interval).have_weekday_relative) || php_zend_type_core::value_is_nonzero((*interval).have_special_relative) {
        memcpy(
            &raw mut (*t).relative as *mut ::core::ffi::c_void,
            interval as *const ::core::ffi::c_void,
            ::core::mem::size_of::<timelib_rel_time>() as size_t,
        );
    } else {
        if php_zend_type_core::value_is_nonzero((*interval).invert) {
            bias = -(1 as ::core::ffi::c_int);
        }
        memset(
            &raw mut (*t).relative as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<timelib_rel_time>() as size_t,
        );
        (*t).relative.y = (*interval).y * bias as timelib_sll;
        (*t).relative.m = (*interval).m * bias as timelib_sll;
        (*t).relative.d = (*interval).d * bias as timelib_sll;
        (*t).relative.h = (*interval).h * bias as timelib_sll;
        (*t).relative.i = (*interval).i * bias as timelib_sll;
        (*t).relative.s = (*interval).s * bias as timelib_sll;
        (*t).relative.us = (*interval).us * bias as timelib_sll;
    }
    (*t).have_relative = 1 as ::core::ffi::c_uint;
    (*t).sse_uptodate = 0 as ::core::ffi::c_uint;
    timelib_update_ts(t, ::core::ptr::null_mut::<timelib_tzinfo>());
    timelib_update_from_sse(t);
    (*t).have_relative = 0 as ::core::ffi::c_uint;
    return t;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_sub(
    mut old_time: *mut timelib_time,
    mut interval: *mut timelib_rel_time,
) -> *mut timelib_time {
    let mut bias: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut t: *mut timelib_time = timelib_time_clone(old_time);
    if php_zend_type_core::value_is_nonzero((*interval).invert) {
        bias = -(1 as ::core::ffi::c_int);
    }
    memset(
        &raw mut (*t).relative as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<timelib_rel_time>() as size_t,
    );
    (*t).relative.y = 0 as timelib_sll - (*interval).y * bias as timelib_sll;
    (*t).relative.m = 0 as timelib_sll - (*interval).m * bias as timelib_sll;
    (*t).relative.d = 0 as timelib_sll - (*interval).d * bias as timelib_sll;
    (*t).relative.h = 0 as timelib_sll - (*interval).h * bias as timelib_sll;
    (*t).relative.i = 0 as timelib_sll - (*interval).i * bias as timelib_sll;
    (*t).relative.s = 0 as timelib_sll - (*interval).s * bias as timelib_sll;
    (*t).relative.us = 0 as timelib_sll - (*interval).us * bias as timelib_sll;
    (*t).have_relative = 1 as ::core::ffi::c_uint;
    (*t).sse_uptodate = 0 as ::core::ffi::c_uint;
    timelib_update_ts(t, ::core::ptr::null_mut::<timelib_tzinfo>());
    timelib_update_from_sse(t);
    (*t).have_relative = 0 as ::core::ffi::c_uint;
    return t;
}
unsafe extern "C" fn do_range_limit(
    mut start: timelib_sll,
    mut end: timelib_sll,
    mut adj: timelib_sll,
    mut a: *mut timelib_sll,
    mut b: *mut timelib_sll,
) {
    if *a < start {
        *b -= (start - *a - 1 as timelib_sll) / adj + 1 as timelib_sll;
        *a += adj * ((start - *a - 1 as timelib_sll) / adj + 1 as timelib_sll);
    }
    if *a >= end {
        *b += *a / adj;
        *a -= adj * (*a / adj);
    }
}
#[no_mangle]
pub unsafe extern "C" fn timelib_add_wall(
    mut old_time: *mut timelib_time,
    mut interval: *mut timelib_rel_time,
) -> *mut timelib_time {
    let mut bias: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut t: *mut timelib_time = timelib_time_clone(old_time);
    (*t).have_relative = 1 as ::core::ffi::c_uint;
    (*t).sse_uptodate = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::value_is_nonzero((*interval).have_weekday_relative) || php_zend_type_core::value_is_nonzero((*interval).have_special_relative) {
        memcpy(
            &raw mut (*t).relative as *mut ::core::ffi::c_void,
            interval as *const ::core::ffi::c_void,
            ::core::mem::size_of::<timelib_rel_time>() as size_t,
        );
        timelib_update_ts(t, ::core::ptr::null_mut::<timelib_tzinfo>());
        timelib_update_from_sse(t);
    } else {
        if php_zend_type_core::value_is_nonzero((*interval).invert) {
            bias = -(1 as ::core::ffi::c_int);
        }
        memset(
            &raw mut (*t).relative as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<timelib_rel_time>() as size_t,
        );
        (*t).relative.y = (*interval).y * bias as timelib_sll;
        (*t).relative.m = (*interval).m * bias as timelib_sll;
        (*t).relative.d = (*interval).d * bias as timelib_sll;
        if php_zend_type_core::value_is_nonzero((*t).relative.y) || php_zend_type_core::value_is_nonzero((*t).relative.m) || php_zend_type_core::value_is_nonzero((*t).relative.d) {
            timelib_update_ts(t, ::core::ptr::null_mut::<timelib_tzinfo>());
        }
        if php_zend_type_core::value_is_zero((*interval).us) {
            (*t).sse += bias as timelib_sll
                * timelib_hms_to_seconds((*interval).h, (*interval).i, (*interval).s);
            timelib_update_from_sse(t);
        } else {
            let mut temp_interval: *mut timelib_rel_time = timelib_rel_time_clone(interval);
            do_range_limit(
                0 as timelib_sll,
                1000000 as timelib_sll,
                1000000 as timelib_sll,
                &raw mut (*temp_interval).us,
                &raw mut (*temp_interval).s,
            );
            (*t).sse += bias as timelib_sll
                * timelib_hms_to_seconds(
                    (*temp_interval).h,
                    (*temp_interval).i,
                    (*temp_interval).s,
                );
            timelib_update_from_sse(t);
            (*t).us += (*temp_interval).us * bias as timelib_sll;
            timelib_do_normalize(t);
            timelib_update_ts(t, ::core::ptr::null_mut::<timelib_tzinfo>());
            timelib_rel_time_dtor(temp_interval);
        }
        timelib_do_normalize(t);
    }
    if (*t).zone_type == TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint {
        timelib_set_timezone(t, (*t).tz_info);
    }
    (*t).have_relative = 0 as ::core::ffi::c_uint;
    return t;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_sub_wall(
    mut old_time: *mut timelib_time,
    mut interval: *mut timelib_rel_time,
) -> *mut timelib_time {
    let mut bias: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut t: *mut timelib_time = timelib_time_clone(old_time);
    (*t).have_relative = 1 as ::core::ffi::c_uint;
    (*t).sse_uptodate = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::value_is_nonzero((*interval).have_weekday_relative) || php_zend_type_core::value_is_nonzero((*interval).have_special_relative) {
        memcpy(
            &raw mut (*t).relative as *mut ::core::ffi::c_void,
            interval as *const ::core::ffi::c_void,
            ::core::mem::size_of::<timelib_rel_time>() as size_t,
        );
        timelib_update_ts(t, ::core::ptr::null_mut::<timelib_tzinfo>());
        timelib_update_from_sse(t);
    } else {
        if php_zend_type_core::value_is_nonzero((*interval).invert) {
            bias = -(1 as ::core::ffi::c_int);
        }
        memset(
            &raw mut (*t).relative as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<timelib_rel_time>() as size_t,
        );
        (*t).relative.y = 0 as timelib_sll - (*interval).y * bias as timelib_sll;
        (*t).relative.m = 0 as timelib_sll - (*interval).m * bias as timelib_sll;
        (*t).relative.d = 0 as timelib_sll - (*interval).d * bias as timelib_sll;
        if php_zend_type_core::value_is_nonzero((*t).relative.y) || php_zend_type_core::value_is_nonzero((*t).relative.m) || php_zend_type_core::value_is_nonzero((*t).relative.d) {
            timelib_update_ts(t, ::core::ptr::null_mut::<timelib_tzinfo>());
        }
        if php_zend_type_core::value_is_zero((*interval).us) {
            (*t).sse -= bias as timelib_sll
                * timelib_hms_to_seconds((*interval).h, (*interval).i, (*interval).s);
            timelib_update_from_sse(t);
        } else {
            let mut temp_interval: *mut timelib_rel_time = timelib_rel_time_clone(interval);
            do_range_limit(
                0 as timelib_sll,
                1000000 as timelib_sll,
                1000000 as timelib_sll,
                &raw mut (*temp_interval).us,
                &raw mut (*temp_interval).s,
            );
            (*t).sse -= bias as timelib_sll
                * timelib_hms_to_seconds(
                    (*temp_interval).h,
                    (*temp_interval).i,
                    (*temp_interval).s,
                );
            timelib_update_from_sse(t);
            (*t).us -= (*temp_interval).us * bias as timelib_sll;
            timelib_do_normalize(t);
            timelib_update_ts(t, ::core::ptr::null_mut::<timelib_tzinfo>());
            timelib_rel_time_dtor(temp_interval);
        }
        timelib_do_normalize(t);
    }
    if (*t).zone_type == TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint {
        timelib_set_timezone(t, (*t).tz_info);
    }
    (*t).have_relative = 0 as ::core::ffi::c_uint;
    return t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
