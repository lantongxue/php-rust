// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_event_s {
    pub fd: ::core::ffi::c_int,
    pub timeout: timeval,
    pub frequency: timeval,
    pub callback: Option<
        unsafe extern "C" fn(
            *mut fpm_event_s,
            ::core::ffi::c_short,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
    pub arg: *mut ::core::ffi::c_void,
    pub flags: ::core::ffi::c_int,
    pub index: ::core::ffi::c_int,
    pub which: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_event_queue_s {
    pub prev: *mut fpm_event_queue_s,
    pub next: *mut fpm_event_queue_s,
    pub ev: *mut fpm_event_s,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_event_module_s {
    pub name: *const ::core::ffi::c_char,
    pub support_edge_trigger: ::core::ffi::c_int,
    pub init: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub clean: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub wait: Option<
        unsafe extern "C" fn(
            *mut fpm_event_queue_s,
            ::core::ffi::c_ulong,
        ) -> ::core::ffi::c_int,
    >,
    pub add: Option<unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int>,
    pub remove: Option<unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int>,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn fpm_event_kqueue_module() -> *mut fpm_event_module_s {
    return ::core::ptr::null_mut::<fpm_event_module_s>();
}
