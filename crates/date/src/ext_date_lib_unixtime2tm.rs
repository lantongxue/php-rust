use crate::ext_date_lib_parse_tz::timelib_get_time_zone_info;
use php_zend_core::zend_alloc::_efree;
use php_zend_core::zend_alloc::_estrdup;
use crate::ext_date_lib_parse_tz::timelib_get_time_zone_offset_info;

use crate::ext_date_lib_timelib::timelib_time_offset_dtor;
use crate::ext_date_lib_timelib::timelib_time_tz_abbr_update;
unsafe extern "C" {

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
pub type _ttinfo = php_zend_layout::Ttinfo;
pub type ttinfo = _ttinfo;
pub type _tlinfo = php_zend_layout::Tlinfo;
pub type tlinfo = _tlinfo;
pub type _tlocinfo = php_zend_layout::Tlocinfo;
pub type tlocinfo = _tlocinfo;
pub type _timelib_posix_trans_info = php_zend_layout::TimelibPosixTransInfo<C2RustUnnamed>;
pub type C2RustUnnamed = php_zend_layout::C2rustunnamedV2<C2RustUnnamed_0>;
pub type C2RustUnnamed_0 = php_zend_layout::C2rustunnamed0V3;
pub type timelib_posix_trans_info = _timelib_posix_trans_info;
pub type _timelib_posix_str = php_zend_layout::TimelibPosixStr<timelib_sll, timelib_posix_trans_info>;
pub type timelib_posix_str = _timelib_posix_str;
pub type _timelib_tzinfo = php_zend_layout::TimelibTzinfo<C2RustUnnamed_2, C2RustUnnamed_1, ttinfo, tlinfo, tlocinfo, timelib_posix_str>;
pub type C2RustUnnamed_1 = php_zend_layout::C2rustunnamed1;
pub type C2RustUnnamed_2 = php_zend_layout::C2rustunnamed2;
pub type timelib_tzinfo = _timelib_tzinfo;
pub type _timelib_rel_time = php_zend_layout::TimelibRelTime<C2RustUnnamed_3, timelib_sll>;
pub type C2RustUnnamed_3 = php_zend_layout::C2rustunnamed3<timelib_sll>;
pub type timelib_rel_time = _timelib_rel_time;
pub type _timelib_time_offset = php_zend_layout::TimelibTimeOffset<timelib_sll>;
pub type timelib_time_offset = _timelib_time_offset;
pub type _timelib_time = php_zend_layout::TimelibTime<timelib_sll, timelib_tzinfo, timelib_rel_time>;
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
pub fn timelib_date_from_epoch_days(
    mut epoch_days: timelib_sll,
    mut y: *mut timelib_sll,
    mut m: *mut timelib_sll,
    mut d: *mut timelib_sll,
) {
    unsafe {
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
}
pub fn timelib_unixtime2date(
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
pub extern "C" fn timelib_unixtime2gmt(mut tm: *mut timelib_time, mut ts: timelib_sll) {
    unsafe {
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
}
#[no_mangle]
pub extern "C" fn timelib_update_from_sse(mut tm: *mut timelib_time) {
    {
    let mut sse: timelib_sll = 0;
    let mut z: ::core::ffi::c_int = php_zend_helpers::ptr_mut_c(tm).z;
    let mut dst: ::core::ffi::c_int = php_zend_helpers::ptr_mut_c(tm).dst;
    sse = php_zend_helpers::ptr_mut_c(tm).sse;
    match php_zend_helpers::ptr_mut_c(tm).zone_type {
        2 | 1 => {
            timelib_unixtime2gmt(
                tm,
                php_zend_helpers::ptr_mut_c(tm).sse
                    + php_zend_helpers::ptr_mut_c(tm).z as timelib_sll
                    + (php_zend_helpers::ptr_mut_c(tm).dst * 3600 as ::core::ffi::c_int) as timelib_sll,
            );
        }
        3 => {
            let mut offset: int32_t = 0 as int32_t;
            timelib_get_time_zone_offset_info(
                php_zend_helpers::ptr_mut_c(tm).sse,
                php_zend_helpers::ptr_mut_c(tm).tz_info,
                &raw mut offset,
                ::core::ptr::null_mut::<timelib_sll>(),
                ::core::ptr::null_mut::<::core::ffi::c_uint>(),
            );
            timelib_unixtime2gmt(tm, php_zend_helpers::ptr_mut_c(tm).sse + offset as timelib_sll);
        }
        _ => {
            timelib_unixtime2gmt(tm, php_zend_helpers::ptr_mut_c(tm).sse);
        }
    }
    php_zend_helpers::ptr_mut_c(tm).sse = sse;
    php_zend_helpers::ptr_mut_c(tm).is_localtime = 1 as ::core::ffi::c_uint;
    php_zend_helpers::ptr_mut_c(tm).have_zone = 1 as ::core::ffi::c_uint;
    php_zend_helpers::ptr_mut_c(tm).z = z;
    php_zend_helpers::ptr_mut_c(tm).dst = dst;
    }
}
#[no_mangle]
pub extern "C" fn timelib_unixtime2local(mut tm: *mut timelib_time, mut ts: timelib_sll) {
    {
    let mut gmt_offset: *mut timelib_time_offset = ::core::ptr::null_mut::<timelib_time_offset>();
    let mut tz: *mut timelib_tzinfo = php_zend_helpers::ptr_mut_c(tm).tz_info;
    match php_zend_helpers::ptr_mut_c(tm).zone_type {
        2 | 1 => {
            let mut z: ::core::ffi::c_int = php_zend_helpers::ptr_mut_c(tm).z;
            let mut dst: ::core::ffi::c_int = php_zend_helpers::ptr_mut_c(tm).dst;
            timelib_unixtime2gmt(
                tm,
                ts + php_zend_helpers::ptr_mut_c(tm).z as timelib_sll
                    + (php_zend_helpers::ptr_mut_c(tm).dst * 3600 as ::core::ffi::c_int) as timelib_sll,
            );
            php_zend_helpers::ptr_mut_c(tm).sse = ts;
            php_zend_helpers::ptr_mut_c(tm).z = z;
            php_zend_helpers::ptr_mut_c(tm).dst = dst;
        }
        3 => {
            gmt_offset = timelib_get_time_zone_info(ts, tz);
            timelib_unixtime2gmt(tm, ts + php_zend_helpers::ptr_mut_c(gmt_offset).offset as timelib_sll);
            php_zend_helpers::ptr_mut_c(tm).sse = ts;
            php_zend_helpers::ptr_mut_c(tm).dst = php_zend_helpers::ptr_mut_c(gmt_offset).is_dst as ::core::ffi::c_int;
            php_zend_helpers::ptr_mut_c(tm).z = php_zend_helpers::ptr_mut_c(gmt_offset).offset as ::core::ffi::c_int;
            php_zend_helpers::ptr_mut_c(tm).tz_info = tz;
            timelib_time_tz_abbr_update(tm, php_zend_helpers::ptr_mut_c(gmt_offset).abbr);
            timelib_time_offset_dtor(gmt_offset);
        }
        _ => {
            php_zend_helpers::ptr_mut_c(tm).is_localtime = 0 as ::core::ffi::c_uint;
            php_zend_helpers::ptr_mut_c(tm).have_zone = 0 as ::core::ffi::c_uint;
            return;
        }
    }
    php_zend_helpers::ptr_mut_c(tm).is_localtime = 1 as ::core::ffi::c_uint;
    php_zend_helpers::ptr_mut_c(tm).have_zone = 1 as ::core::ffi::c_uint;
    }
}
#[no_mangle]
pub extern "C" fn timelib_set_timezone_from_offset(
    mut t: *mut timelib_time,
    mut utc_offset: timelib_sll,
) {
    {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(t).tz_abbr.is_null()) {
        _efree(php_zend_helpers::ptr_mut_c(t).tz_abbr as *mut ::core::ffi::c_void);
    }
    php_zend_helpers::ptr_mut_c(t).tz_abbr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    php_zend_helpers::ptr_mut_c(t).z = utc_offset as ::core::ffi::c_int;
    php_zend_helpers::ptr_mut_c(t).have_zone = 1 as ::core::ffi::c_uint;
    php_zend_helpers::ptr_mut_c(t).zone_type = TIMELIB_ZONETYPE_OFFSET as ::core::ffi::c_uint;
    php_zend_helpers::ptr_mut_c(t).dst = 0 as ::core::ffi::c_int;
    php_zend_helpers::ptr_mut_c(t).tz_info = ::core::ptr::null_mut::<timelib_tzinfo>();
    }
}
#[no_mangle]
pub extern "C" fn timelib_set_timezone_from_abbr(
    mut t: *mut timelib_time,
    mut abbr_info: timelib_abbr_info,
) {
    {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(t).tz_abbr.is_null()) {
        _efree(php_zend_helpers::ptr_mut_c(t).tz_abbr as *mut ::core::ffi::c_void);
    }
    php_zend_helpers::ptr_mut_c(t).tz_abbr = _estrdup(abbr_info.abbr);
    php_zend_helpers::ptr_mut_c(t).z = abbr_info.utc_offset as ::core::ffi::c_int;
    php_zend_helpers::ptr_mut_c(t).have_zone = 1 as ::core::ffi::c_uint;
    php_zend_helpers::ptr_mut_c(t).zone_type = TIMELIB_ZONETYPE_ABBR as ::core::ffi::c_uint;
    php_zend_helpers::ptr_mut_c(t).dst = abbr_info.dst;
    php_zend_helpers::ptr_mut_c(t).tz_info = ::core::ptr::null_mut::<timelib_tzinfo>();
    }
}
#[no_mangle]
pub extern "C" fn timelib_set_timezone(
    mut t: *mut timelib_time,
    mut tz: *mut timelib_tzinfo,
) {
    {
    let mut gmt_offset: *mut timelib_time_offset = ::core::ptr::null_mut::<timelib_time_offset>();
    gmt_offset = timelib_get_time_zone_info(php_zend_helpers::ptr_mut_c(t).sse, tz);
    php_zend_helpers::ptr_mut_c(t).z = php_zend_helpers::ptr_mut_c(gmt_offset).offset as ::core::ffi::c_int;
    php_zend_helpers::ptr_mut_c(t).dst = php_zend_helpers::ptr_mut_c(gmt_offset).is_dst as ::core::ffi::c_int;
    php_zend_helpers::ptr_mut_c(t).tz_info = tz;
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(t).tz_abbr.is_null()) {
        _efree(php_zend_helpers::ptr_mut_c(t).tz_abbr as *mut ::core::ffi::c_void);
    }
    php_zend_helpers::ptr_mut_c(t).tz_abbr = _estrdup(php_zend_helpers::ptr_mut_c(gmt_offset).abbr);
    timelib_time_offset_dtor(gmt_offset);
    php_zend_helpers::ptr_mut_c(t).have_zone = 1 as ::core::ffi::c_uint;
    php_zend_helpers::ptr_mut_c(t).zone_type = TIMELIB_ZONETYPE_ID as ::core::ffi::c_uint;
    }
}

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
