// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn fpm_event_fire(ev: *mut fpm_event_s);
    fn getpid() -> __pid_t;
    static mut fpm_globals: fpm_globals_s;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn poll(
        __fds: *mut pollfd,
        __nfds: nfds_t,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
}
pub type size_t = usize;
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
pub type nfds_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pollfd {
    pub fd: ::core::ffi::c_int,
    pub events: ::core::ffi::c_short,
    pub revents: ::core::ffi::c_short,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
static mut poll_module: fpm_event_module_s = unsafe {
    fpm_event_module_s {
        name: b"poll\0" as *const u8 as *const ::core::ffi::c_char,
        support_edge_trigger: 0 as ::core::ffi::c_int,
        init: Some(
            fpm_event_poll_init
                as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        clean: Some(
            fpm_event_poll_clean as unsafe extern "C" fn() -> ::core::ffi::c_int,
        ),
        wait: Some(
            fpm_event_poll_wait
                as unsafe extern "C" fn(
                    *mut fpm_event_queue_s,
                    ::core::ffi::c_ulong,
                ) -> ::core::ffi::c_int,
        ),
        add: Some(
            fpm_event_poll_add
                as unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int,
        ),
        remove: Some(
            fpm_event_poll_remove
                as unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int,
        ),
    }
};
static mut pollfds: *mut pollfd = ::core::ptr::null::<pollfd>() as *mut pollfd;
static mut active_pollfds: *mut pollfd = ::core::ptr::null::<pollfd>() as *mut pollfd;
static mut npollfds: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut next_free_slot: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn fpm_event_poll_module() -> *mut fpm_event_module_s {
    return &raw mut poll_module;
}
unsafe extern "C" fn fpm_event_poll_init(
    mut max: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    if max < 1 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    pollfds = malloc(
        (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(max as size_t),
    ) as *mut pollfd;
    if php_zend_type_core::ptr_is_absent(pollfds.is_null()) {
        zlog_ex(
            b"fpm_event_poll_init\0" as *const u8 as *const ::core::ffi::c_char,
            78 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"poll: unable to allocate %d events\0" as *const u8
                as *const ::core::ffi::c_char,
            max,
        );
        return -(1 as ::core::ffi::c_int);
    }
    memset(
        pollfds as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(max as size_t),
    );
    i = 0 as ::core::ffi::c_int;
    while i < max {
        (*pollfds.offset(i as isize)).fd = -(1 as ::core::ffi::c_int);
        i += 1;
    }
    active_pollfds = malloc(
        (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(max as size_t),
    ) as *mut pollfd;
    if php_zend_type_core::ptr_is_absent(active_pollfds.is_null()) {
        free(pollfds as *mut ::core::ffi::c_void);
        zlog_ex(
            b"fpm_event_poll_init\0" as *const u8 as *const ::core::ffi::c_char,
            92 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"poll: unable to allocate %d events\0" as *const u8
                as *const ::core::ffi::c_char,
            max,
        );
        return -(1 as ::core::ffi::c_int);
    }
    memset(
        active_pollfds as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(max as size_t),
    );
    npollfds = max;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_event_poll_clean() -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(pollfds.is_null()) {
        free(pollfds as *mut ::core::ffi::c_void);
        pollfds = ::core::ptr::null_mut::<pollfd>();
    }
    if php_zend_type_core::ptr_is_present(active_pollfds.is_null()) {
        free(active_pollfds as *mut ::core::ffi::c_void);
        active_pollfds = ::core::ptr::null_mut::<pollfd>();
    }
    npollfds = 0 as ::core::ffi::c_int;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_event_poll_wait(
    mut queue: *mut fpm_event_queue_s,
    mut timeout: ::core::ffi::c_ulong,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut q: *mut fpm_event_queue_s = ::core::ptr::null_mut::<fpm_event_queue_s>();
    if npollfds > 0 as ::core::ffi::c_int {
        memcpy(
            active_pollfds as *mut ::core::ffi::c_void,
            pollfds as *const ::core::ffi::c_void,
            (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(npollfds as size_t),
        );
    }
    ret = poll(active_pollfds, npollfds as nfds_t, timeout as ::core::ffi::c_int);
    if ret == -(1 as ::core::ffi::c_int) {
        if *__errno_location() != EINTR {
            zlog_ex(
                b"fpm_event_poll_wait\0" as *const u8 as *const ::core::ffi::c_char,
                142 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"poll() returns %d\0" as *const u8 as *const ::core::ffi::c_char,
                *__errno_location(),
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if ret > 0 as ::core::ffi::c_int {
        q = queue;
        while php_zend_type_core::ptr_is_present(q.is_null()) {
            if php_zend_type_core::ptr_is_present((*q).ev.is_null()) && (*(*q).ev).index >= 0 as ::core::ffi::c_int
                && (*(*q).ev).index < npollfds
                && (*(*q).ev).fd
                    == (*active_pollfds.offset((*(*q).ev).index as isize)).fd
            {
                if (*active_pollfds.offset((*(*q).ev).index as isize)).revents
                    as ::core::ffi::c_int & POLLIN != 0
                {
                    fpm_event_fire((*q).ev);
                    if fpm_globals.parent_pid != getpid() {
                        return -(2 as ::core::ffi::c_int);
                    }
                }
            }
            q = (*q).next;
        }
    }
    return ret;
}
unsafe extern "C" fn fpm_event_poll_add(mut ev: *mut fpm_event_s) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    if (*pollfds.offset(next_free_slot as isize)).fd == -(1 as ::core::ffi::c_int) {
        (*pollfds.offset(next_free_slot as isize)).fd = (*ev).fd;
        (*pollfds.offset(next_free_slot as isize)).events = POLLIN
            as ::core::ffi::c_short;
        let fresh0 = next_free_slot;
        next_free_slot = next_free_slot + 1;
        (*ev).index = fresh0;
        if next_free_slot >= npollfds {
            next_free_slot = 0 as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < npollfds {
        if (*pollfds.offset(i as isize)).fd != -(1 as ::core::ffi::c_int) {
            i += 1;
        } else {
            (*pollfds.offset(i as isize)).fd = (*ev).fd;
            (*pollfds.offset(i as isize)).events = POLLIN as ::core::ffi::c_short;
            let fresh1 = next_free_slot;
            next_free_slot = next_free_slot + 1;
            (*ev).index = fresh1;
            if next_free_slot >= npollfds {
                next_free_slot = 0 as ::core::ffi::c_int;
            }
            return 0 as ::core::ffi::c_int;
        }
    }
    zlog_ex(
        b"fpm_event_poll_add\0" as *const u8 as *const ::core::ffi::c_char,
        216 as ::core::ffi::c_int,
        ZLOG_ERROR as ::core::ffi::c_int,
        b"poll: not enough space to add event (fd=%d)\0" as *const u8
            as *const ::core::ffi::c_char,
        (*ev).fd,
    );
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn fpm_event_poll_remove(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    if (*ev).index >= 0 as ::core::ffi::c_int && (*ev).index < npollfds
        && (*pollfds.offset((*ev).index as isize)).fd == (*ev).fd
    {
        next_free_slot = (*ev).index;
        (*pollfds.offset((*ev).index as isize)).fd = -(1 as ::core::ffi::c_int);
        (*pollfds.offset((*ev).index as isize)).events = 0 as ::core::ffi::c_short;
        (*ev).index = -(1 as ::core::ffi::c_int);
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < npollfds {
        if (*pollfds.offset(i as isize)).fd != (*ev).fd {
            i += 1;
        } else {
            next_free_slot = i;
            (*pollfds.offset(i as isize)).fd = -(1 as ::core::ffi::c_int);
            (*pollfds.offset(i as isize)).events = 0 as ::core::ffi::c_short;
            (*ev).index = -(1 as ::core::ffi::c_int);
            return 0 as ::core::ffi::c_int;
        }
    }
    zlog_ex(
        b"fpm_event_poll_remove\0" as *const u8 as *const ::core::ffi::c_char,
        264 as ::core::ffi::c_int,
        ZLOG_ERROR as ::core::ffi::c_int,
        b"poll: unable to remove event: not found (fd=%d, index=%d)\0" as *const u8
            as *const ::core::ffi::c_char,
        (*ev).fd,
        (*ev).index,
    );
    return -(1 as ::core::ffi::c_int);
}
