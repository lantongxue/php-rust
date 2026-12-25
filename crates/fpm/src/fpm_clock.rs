// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn gettimeofday(
        __tv: *mut timeval,
        __tz: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn clock_gettime(__clock_id: clockid_t, __tp: *mut timespec) -> ::core::ffi::c_int;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
}
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __clockid_t = ::core::ffi::c_int;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type clockid_t = __clockid_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub const ZLOG_ERROR: C2RustUnnamed = 4;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed = 5;
pub const ZLOG_WARNING: C2RustUnnamed = 3;
pub const ZLOG_NOTICE: C2RustUnnamed = 2;
pub const ZLOG_DEBUG: C2RustUnnamed = 1;
pub const CLOCK_MONOTONIC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
static mut monotonic_works: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn fpm_clock_init() -> ::core::ffi::c_int {
    let mut ts: timespec = timespec { tv_sec: 0, tv_nsec: 0 };
    monotonic_works = 0 as ::core::ffi::c_int;
    if 0 as ::core::ffi::c_int == clock_gettime(CLOCK_MONOTONIC, &raw mut ts) {
        monotonic_works = 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_clock_get(mut tv: *mut timeval) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(monotonic_works) {
        let mut ts: timespec = timespec { tv_sec: 0, tv_nsec: 0 };
        if 0 as ::core::ffi::c_int > clock_gettime(CLOCK_MONOTONIC, &raw mut ts) {
            zlog_ex(
                b"fpm_clock_get\0" as *const u8 as *const ::core::ffi::c_char,
                37 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"clock_gettime() failed\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        (*tv).tv_sec = ts.tv_sec;
        (*tv).tv_usec = (ts.tv_nsec / 1000 as __syscall_slong_t) as __suseconds_t;
        return 0 as ::core::ffi::c_int;
    }
    return gettimeofday(tv, ::core::ptr::null_mut::<::core::ffi::c_void>());
}
