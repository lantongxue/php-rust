// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
use crate::fpm::fpm_globals;
use php_zend_helpers::core_api2::{zlog_ex};
use crate::fpm_events::fpm_event_fire;
use php_zend_helpers::sys::{__errno_location};
use php_zend_helpers::sys::{close, free, getpid, malloc, memset};
unsafe extern "C" {
    fn epoll_create(__size: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn epoll_ctl(
        __epfd: ::core::ffi::c_int,
        __op: ::core::ffi::c_int,
        __fd: ::core::ffi::c_int,
        __event: *mut epoll_event,
    ) -> ::core::ffi::c_int;
    fn epoll_wait(
        __epfd: ::core::ffi::c_int,
        __events: *mut epoll_event,
        __maxevents: ::core::ffi::c_int,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type pid_t = __pid_t;
pub type timeval = php_zend_layout::Timeval;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type fpm_event_s = php_zend_layout::FpmEventS<timeval>;
pub type fpm_event_queue_s = php_zend_layout::FpmEventQueueS<fpm_event_s>;
pub type fpm_event_module_s = php_zend_layout::FpmEventModuleS<fpm_event_queue_s, fpm_event_s>;
pub type fpm_globals_s = php_zend_layout::FpmGlobalsS<pid_t>;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed = 5;
pub const ZLOG_ERROR: C2RustUnnamed = 4;
pub const ZLOG_WARNING: C2RustUnnamed = 3;
pub const ZLOG_NOTICE: C2RustUnnamed = 2;
pub const ZLOG_DEBUG: C2RustUnnamed = 1;
pub type EPOLL_EVENTS = ::core::ffi::c_uint;
pub const EPOLLET: EPOLL_EVENTS = 2147483648;













pub const EPOLLIN: EPOLL_EVENTS = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub union epoll_data {
    pub ptr: *mut ::core::ffi::c_void,
    pub fd: ::core::ffi::c_int,
    pub u32_0: uint32_t,
    pub u64_0: uint64_t,
}
pub type epoll_data_t = epoll_data;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct epoll_event {
    pub events: uint32_t,
    pub data: epoll_data_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const FPM_EV_EDGE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const EPOLL_CTL_ADD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EPOLL_CTL_DEL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
static epoll_module: php_zend_helpers::SyncCell<fpm_event_module_s> = php_zend_helpers::SyncCell::new({
    fpm_event_module_s {
        name: b"epoll\0" as *const u8 as *const ::core::ffi::c_char,
        support_edge_trigger: 1 as ::core::ffi::c_int,
        init: Some(
            fpm_event_epoll_init
               ,
        ),
        clean: Some(
            fpm_event_epoll_clean,
        ),
        wait: Some(
            fpm_event_epoll_wait
               ,
        ),
        add: Some(
            fpm_event_epoll_add
               ,
        ),
        remove: Some(
            fpm_event_epoll_remove
               ,
        ),
    }
});
static epollfds: php_zend_helpers::SyncCell<*mut epoll_event> = php_zend_helpers::SyncCell::new(::core::ptr::null::<epoll_event>()
    as *mut epoll_event);
static nepollfds: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(0 as ::core::ffi::c_int);
static epollfd: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(-(1 as ::core::ffi::c_int));
pub fn fpm_event_epoll_module() -> *mut fpm_event_module_s {
    return epoll_module.as_ptr();
}
fn fpm_event_epoll_init(
    mut max: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
    if max < 1 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    epollfd.set(epoll_create(max + 1 as ::core::ffi::c_int));
    if epollfd.get() < 0 as ::core::ffi::c_int {
        zlog_ex(
            b"fpm_event_epoll_init\0" as *const u8 as *const ::core::ffi::c_char,
            72 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"epoll: unable to initialize\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    epollfds.set(malloc(
        (::core::mem::size_of::<epoll_event>() as size_t).wrapping_mul(max as size_t),
    ) as *mut epoll_event);
    if php_zend_type_core::ptr_is_absent((*epollfds.as_ptr()).is_null()) {
        zlog_ex(
            b"fpm_event_epoll_init\0" as *const u8 as *const ::core::ffi::c_char,
            79 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"epoll: unable to allocate %d events\0" as *const u8
                as *const ::core::ffi::c_char,
            max,
        );
        return -(1 as ::core::ffi::c_int);
    }
    memset(
        epollfds.get() as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<epoll_event>() as size_t).wrapping_mul(max as size_t),
    );
    nepollfds.set(max);
    return 0 as ::core::ffi::c_int;
    }
}
fn fpm_event_epoll_clean() -> ::core::ffi::c_int {
    {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(epollfds.as_ptr()).is_null()) {
        php_zend_helpers::c_free(epollfds.get() as *mut ::core::ffi::c_void);
        epollfds.set(::core::ptr::null_mut::<epoll_event>());
    }
    if epollfd.get() != -(1 as ::core::ffi::c_int) {
        php_zend_helpers::c_close(epollfd.get());
        epollfd.set(-(1 as ::core::ffi::c_int));
    }
    nepollfds.set(0 as ::core::ffi::c_int);
    return 0 as ::core::ffi::c_int;
    }
}
fn fpm_event_epoll_wait(
    mut queue: *mut fpm_event_queue_s,
    mut timeout: ::core::ffi::c_ulong,
) -> ::core::ffi::c_int {
    unsafe {
    let mut ret: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    memset(
        epollfds.get() as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<epoll_event>() as size_t)
            .wrapping_mul(nepollfds.get() as size_t),
    );
    ret = epoll_wait(epollfd.get(), epollfds.get(), nepollfds.get(), timeout as ::core::ffi::c_int);
    if ret == -(1 as ::core::ffi::c_int) {
        if *__errno_location() != EINTR {
            zlog_ex(
                b"fpm_event_epoll_wait\0" as *const u8 as *const ::core::ffi::c_char,
                127 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"epoll_wait() returns %d\0" as *const u8 as *const ::core::ffi::c_char,
                *__errno_location(),
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < ret {
        if !(*(*epollfds.as_ptr()).offset(i as isize)).data.ptr.is_null() {
            fpm_event_fire((*(*epollfds.as_ptr()).offset(i as isize)).data.ptr as *mut fpm_event_s);
            if (*fpm_globals.as_ptr()).parent_pid != getpid() {
                return -(2 as ::core::ffi::c_int);
            }
        }
        i += 1;
    }
    return ret;
    }
}
fn fpm_event_epoll_add(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    unsafe {
    let mut e: epoll_event = epoll_event {
        events: 0,
        data: epoll_data {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
    };
    e.events = EPOLLIN as ::core::ffi::c_int as uint32_t;
    e.data.fd = (*ev).fd;
    e.data.ptr = ev as *mut ::core::ffi::c_void;
    if php_zend_type_core::flags_any_set((*ev).flags, FPM_EV_EDGE) {
        e.events = e.events | EPOLLET as ::core::ffi::c_uint as uint32_t;
    }
    if epoll_ctl(epollfd.get(), EPOLL_CTL_ADD, (*ev).fd, &raw mut e)
        == -(1 as ::core::ffi::c_int)
    {
        zlog_ex(
            b"fpm_event_epoll_add\0" as *const u8 as *const ::core::ffi::c_char,
            175 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"epoll: unable to add fd %d\0" as *const u8 as *const ::core::ffi::c_char,
            (*ev).fd,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*ev).index = (*ev).fd;
    return 0 as ::core::ffi::c_int;
    }
}
fn fpm_event_epoll_remove(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    unsafe {
    let mut e: epoll_event = epoll_event {
        events: 0,
        data: epoll_data {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
    };
    e.events = EPOLLIN as ::core::ffi::c_int as uint32_t;
    e.data.fd = (*ev).fd;
    e.data.ptr = ev as *mut ::core::ffi::c_void;
    if php_zend_type_core::flags_any_set((*ev).flags, FPM_EV_EDGE) {
        e.events = e.events | EPOLLET as ::core::ffi::c_uint as uint32_t;
    }
    if epoll_ctl(epollfd.get(), EPOLL_CTL_DEL, (*ev).fd, &raw mut e)
        == -(1 as ::core::ffi::c_int)
    {
        zlog_ex(
            b"fpm_event_epoll_remove\0" as *const u8 as *const ::core::ffi::c_char,
            203 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"epoll: unable to remove fd %d\0" as *const u8
                as *const ::core::ffi::c_char,
            (*ev).fd,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*ev).index = -(1 as ::core::ffi::c_int);
    return 0 as ::core::ffi::c_int;
    }
}
