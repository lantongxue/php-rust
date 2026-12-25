// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn fpm_event_fire(ev: *mut fpm_event_s);
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn getpid() -> __pid_t;
    static mut fpm_globals: fpm_globals_s;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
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
    fn __errno_location() -> *mut ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type pid_t = __pid_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_globals_s {
    pub parent_pid: pid_t,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub config: *mut ::core::ffi::c_char,
    pub prefix: *mut ::core::ffi::c_char,
    pub pid: *mut ::core::ffi::c_char,
    pub running_children: ::core::ffi::c_int,
    pub error_log_fd: ::core::ffi::c_int,
    pub log_level: ::core::ffi::c_int,
    pub listening_socket: ::core::ffi::c_int,
    pub max_requests: ::core::ffi::c_int,
    pub is_child: ::core::ffi::c_int,
    pub test_successful: ::core::ffi::c_int,
    pub heartbeat: ::core::ffi::c_int,
    pub run_as_root: ::core::ffi::c_int,
    pub force_stderr: ::core::ffi::c_int,
    pub send_config_pipe: [::core::ffi::c_int; 2],
}
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed = 5;
pub const ZLOG_ERROR: C2RustUnnamed = 4;
pub const ZLOG_WARNING: C2RustUnnamed = 3;
pub const ZLOG_NOTICE: C2RustUnnamed = 2;
pub const ZLOG_DEBUG: C2RustUnnamed = 1;
pub type EPOLL_EVENTS = ::core::ffi::c_uint;
pub const EPOLLET: EPOLL_EVENTS = 2147483648;
pub const EPOLLONESHOT: EPOLL_EVENTS = 1073741824;
pub const EPOLLWAKEUP: EPOLL_EVENTS = 536870912;
pub const EPOLLEXCLUSIVE: EPOLL_EVENTS = 268435456;
pub const EPOLLRDHUP: EPOLL_EVENTS = 8192;
pub const EPOLLHUP: EPOLL_EVENTS = 16;
pub const EPOLLERR: EPOLL_EVENTS = 8;
pub const EPOLLMSG: EPOLL_EVENTS = 1024;
pub const EPOLLWRBAND: EPOLL_EVENTS = 512;
pub const EPOLLWRNORM: EPOLL_EVENTS = 256;
pub const EPOLLRDBAND: EPOLL_EVENTS = 128;
pub const EPOLLRDNORM: EPOLL_EVENTS = 64;
pub const EPOLLOUT: EPOLL_EVENTS = 4;
pub const EPOLLPRI: EPOLL_EVENTS = 2;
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
static mut epoll_module: fpm_event_module_s = unsafe {
    fpm_event_module_s {
        name: b"epoll\0" as *const u8 as *const ::core::ffi::c_char,
        support_edge_trigger: 1 as ::core::ffi::c_int,
        init: Some(
            fpm_event_epoll_init
                as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        clean: Some(
            fpm_event_epoll_clean as unsafe extern "C" fn() -> ::core::ffi::c_int,
        ),
        wait: Some(
            fpm_event_epoll_wait
                as unsafe extern "C" fn(
                    *mut fpm_event_queue_s,
                    ::core::ffi::c_ulong,
                ) -> ::core::ffi::c_int,
        ),
        add: Some(
            fpm_event_epoll_add
                as unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int,
        ),
        remove: Some(
            fpm_event_epoll_remove
                as unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int,
        ),
    }
};
static mut epollfds: *mut epoll_event = ::core::ptr::null::<epoll_event>()
    as *mut epoll_event;
static mut nepollfds: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut epollfd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub unsafe extern "C" fn fpm_event_epoll_module() -> *mut fpm_event_module_s {
    return &raw mut epoll_module;
}
unsafe extern "C" fn fpm_event_epoll_init(
    mut max: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if max < 1 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    epollfd = epoll_create(max + 1 as ::core::ffi::c_int);
    if epollfd < 0 as ::core::ffi::c_int {
        zlog_ex(
            b"fpm_event_epoll_init\0" as *const u8 as *const ::core::ffi::c_char,
            72 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"epoll: unable to initialize\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    epollfds = malloc(
        (::core::mem::size_of::<epoll_event>() as size_t).wrapping_mul(max as size_t),
    ) as *mut epoll_event;
    if php_zend_type_core::ptr_is_absent(epollfds.is_null()) {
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
        epollfds as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<epoll_event>() as size_t).wrapping_mul(max as size_t),
    );
    nepollfds = max;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_event_epoll_clean() -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(epollfds.is_null()) {
        free(epollfds as *mut ::core::ffi::c_void);
        epollfds = ::core::ptr::null_mut::<epoll_event>();
    }
    if epollfd != -(1 as ::core::ffi::c_int) {
        close(epollfd);
        epollfd = -(1 as ::core::ffi::c_int);
    }
    nepollfds = 0 as ::core::ffi::c_int;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_event_epoll_wait(
    mut queue: *mut fpm_event_queue_s,
    mut timeout: ::core::ffi::c_ulong,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    memset(
        epollfds as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<epoll_event>() as size_t)
            .wrapping_mul(nepollfds as size_t),
    );
    ret = epoll_wait(epollfd, epollfds, nepollfds, timeout as ::core::ffi::c_int);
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
        if !(*epollfds.offset(i as isize)).data.ptr.is_null() {
            fpm_event_fire((*epollfds.offset(i as isize)).data.ptr as *mut fpm_event_s);
            if fpm_globals.parent_pid != getpid() {
                return -(2 as ::core::ffi::c_int);
            }
        }
        i += 1;
    }
    return ret;
}
unsafe extern "C" fn fpm_event_epoll_add(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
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
    if epoll_ctl(epollfd, EPOLL_CTL_ADD, (*ev).fd, &raw mut e)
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
unsafe extern "C" fn fpm_event_epoll_remove(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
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
    if epoll_ctl(epollfd, EPOLL_CTL_DEL, (*ev).fd, &raw mut e)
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
