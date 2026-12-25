extern "C" {
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn mktime(__tp: *mut tm) -> time_t;
    fn ctime_r(
        __timer: *const time_t,
        __buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
pub type __int64_t = i64;
pub type __time_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
}
pub type cdf_timestamp_t = int64_t;
#[used]
static mut rcsid: [::core::ffi::c_char; 64] = unsafe {
    ::core::mem::transmute::<
        [u8; 64],
        [::core::ffi::c_char; 64],
    >(*b"@(#)$File: cdf_time.c,v 1.25 2024/11/25 21:24:59 christos Exp $\0")
};
static mut mdays: [::core::ffi::c_int; 12] = [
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
unsafe extern "C" fn cdf_getdays(mut year: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut days: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut y: ::core::ffi::c_int = 0;
    y = CDF_BASE_YEAR;
    while y < year {
        days
            += (y % 4 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                && (y % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int
                    || y % 400 as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
                as ::core::ffi::c_int + 365 as ::core::ffi::c_int;
        y += 1;
    }
    return days;
}
unsafe extern "C" fn cdf_getday(
    mut year: ::core::ffi::c_int,
    mut days: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut m: size_t = 0;
    m = 0 as size_t;
    while m
        < (::core::mem::size_of::<[::core::ffi::c_int; 12]>() as usize)
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
    {
        let mut sub: ::core::ffi::c_int = mdays[m as usize]
            + (php_zend_type_core::value_is_one(m)
                && (year % 4 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                    && (year % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int
                        || year % 400 as ::core::ffi::c_int == 0 as ::core::ffi::c_int)))
                as ::core::ffi::c_int;
        if days < sub {
            return days;
        }
        days -= sub;
        m = m.wrapping_add(1);
    }
    return days;
}
unsafe extern "C" fn cdf_getmonth(
    mut year: ::core::ffi::c_int,
    mut days: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut m: size_t = 0;
    m = 0 as size_t;
    while m
        < (::core::mem::size_of::<[::core::ffi::c_int; 12]>() as usize)
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
    {
        days -= mdays[m as usize];
        if php_zend_type_core::value_is_one(m)
            && (year % 4 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                && (year % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int
                    || year % 400 as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
        {
            days -= 1;
        }
        if days <= 0 as ::core::ffi::c_int {
            return m as ::core::ffi::c_int;
        }
        m = m.wrapping_add(1);
    }
    return m as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_timestamp_to_timespec(
    mut ts: *mut timespec,
    mut t: cdf_timestamp_t,
) -> ::core::ffi::c_int {
    let mut tm: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    static mut UTC: [::core::ffi::c_char; 4] = unsafe {
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"UTC\0")
    };
    let mut rdays: ::core::ffi::c_int = 0;
    (*ts).tv_nsec = (t % CDF_TIME_PREC as cdf_timestamp_t * 100 as cdf_timestamp_t)
        as __syscall_slong_t;
    t /= CDF_TIME_PREC as cdf_timestamp_t;
    tm.tm_sec = (t % 60 as cdf_timestamp_t) as ::core::ffi::c_int;
    t /= 60 as cdf_timestamp_t;
    tm.tm_min = (t % 60 as cdf_timestamp_t) as ::core::ffi::c_int;
    t /= 60 as cdf_timestamp_t;
    tm.tm_hour = (t % 24 as cdf_timestamp_t) as ::core::ffi::c_int;
    t /= 24 as cdf_timestamp_t;
    tm.tm_year = (1601 as cdf_timestamp_t + t / 365 as cdf_timestamp_t)
        as ::core::ffi::c_int;
    rdays = cdf_getdays(tm.tm_year);
    t -= (rdays - 1 as ::core::ffi::c_int) as cdf_timestamp_t;
    tm.tm_mday = cdf_getday(tm.tm_year, t as ::core::ffi::c_int);
    tm.tm_mon = cdf_getmonth(tm.tm_year, t as ::core::ffi::c_int);
    tm.tm_wday = 0 as ::core::ffi::c_int;
    tm.tm_yday = 0 as ::core::ffi::c_int;
    tm.tm_isdst = 0 as ::core::ffi::c_int;
    tm.tm_gmtoff = 0 as ::core::ffi::c_long;
    tm.tm_zone = &raw mut UTC as *mut ::core::ffi::c_char;
    tm.tm_year -= 1900 as ::core::ffi::c_int;
    (*ts).tv_sec = mktime(&raw mut tm) as __time_t;
    if (*ts).tv_sec == -(1 as ::core::ffi::c_int) as __time_t {
        *__errno_location() = EINVAL;
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_timespec_to_timestamp(
    mut t: *mut cdf_timestamp_t,
    mut ts: *const timespec,
) -> ::core::ffi::c_int {
    &raw mut t;
    &raw mut ts;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_ctime(
    mut sec: *const time_t,
    mut buf: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut ptr: *mut ::core::ffi::c_char = if *sec
        > (if ::core::mem::size_of::<time_t>() as usize > 4 as usize {
            0x3afff487cf as ::core::ffi::c_ulonglong
        } else {
            0x7fffffff as ::core::ffi::c_ulonglong
        }) as time_t
    {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    } else {
        ctime_r(sec, buf)
    };
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        return buf;
    }
    ap_php_snprintf(
        buf,
        26 as size_t,
        b"*Bad* %#16.16llx\n\0" as *const u8 as *const ::core::ffi::c_char,
        *sec as ::core::ffi::c_longlong,
    );
    return buf;
}
pub const CDF_BASE_YEAR: ::core::ffi::c_int = 1601 as ::core::ffi::c_int;
pub const CDF_TIME_PREC: ::core::ffi::c_int = 10000000 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
