// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn select(
        __nfds: ::core::ffi::c_int,
        __readfds: *mut fd_set,
        __writefds: *mut fd_set,
        __exceptfds: *mut fd_set,
        __timeout: *mut timeval,
    ) -> ::core::ffi::c_int;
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
    fn __errno_location() -> *mut ::core::ffi::c_int;
}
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
pub type __fd_mask = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fd_set {
    pub fds_bits: [__fd_mask; 16],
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __NFDBITS: ::core::ffi::c_int = 8 as ::core::ffi::c_int
    * ::core::mem::size_of::<__fd_mask>() as ::core::ffi::c_int;
pub const FD_SETSIZE: ::core::ffi::c_int = __FD_SETSIZE;
pub const __FD_SETSIZE: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
static mut select_module: fpm_event_module_s = unsafe {
    fpm_event_module_s {
        name: b"select\0" as *const u8 as *const ::core::ffi::c_char,
        support_edge_trigger: 0 as ::core::ffi::c_int,
        init: Some(
            fpm_event_select_init
                as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        clean: None,
        wait: Some(
            fpm_event_select_wait
                as unsafe extern "C" fn(
                    *mut fpm_event_queue_s,
                    ::core::ffi::c_ulong,
                ) -> ::core::ffi::c_int,
        ),
        add: Some(
            fpm_event_select_add
                as unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int,
        ),
        remove: Some(
            fpm_event_select_remove
                as unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int,
        ),
    }
};
static mut fds: fd_set = fd_set { fds_bits: [0; 16] };
#[no_mangle]
pub unsafe extern "C" fn fpm_event_select_module() -> *mut fpm_event_module_s {
    return &raw mut select_module;
}
unsafe extern "C" fn fpm_event_select_init(
    mut max: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut __i: ::core::ffi::c_uint = 0;
    let mut __arr: *mut fd_set = &raw mut fds;
    __i = 0 as ::core::ffi::c_uint;
    while (__i as usize)
        < (::core::mem::size_of::<fd_set>() as usize)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as usize)
    {
        (*__arr).fds_bits[__i as usize] = 0 as __fd_mask;
        __i = __i.wrapping_add(1);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_event_select_wait(
    mut queue: *mut fpm_event_queue_s,
    mut timeout: ::core::ffi::c_ulong,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut q: *mut fpm_event_queue_s = ::core::ptr::null_mut::<fpm_event_queue_s>();
    let mut current_fds: fd_set = fd_set { fds_bits: [0; 16] };
    let mut t: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    current_fds = fds;
    t.tv_sec = timeout.wrapping_div(1000 as ::core::ffi::c_ulong) as __time_t;
    t.tv_usec = timeout
        .wrapping_rem(1000 as ::core::ffi::c_ulong)
        .wrapping_mul(1000 as ::core::ffi::c_ulong) as __suseconds_t;
    ret = select(
        FD_SETSIZE,
        &raw mut current_fds,
        ::core::ptr::null_mut::<fd_set>(),
        ::core::ptr::null_mut::<fd_set>(),
        &raw mut t,
    );
    if ret == -(1 as ::core::ffi::c_int) {
        if *__errno_location() != EINTR {
            zlog_ex(
                b"fpm_event_select_wait\0" as *const u8 as *const ::core::ffi::c_char,
                101 as ::core::ffi::c_int,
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
            if php_zend_type_core::ptr_is_present((*q).ev.is_null()) {
                if current_fds.fds_bits[((*(*q).ev).fd / __NFDBITS) as usize]
                    & ((1 as ::core::ffi::c_ulong) << (*(*q).ev).fd % __NFDBITS)
                        as __fd_mask != 0 as __fd_mask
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
unsafe extern "C" fn fpm_event_select_add(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    if (*ev).fd >= FD_SETSIZE {
        zlog_ex(
            b"fpm_event_select_add\0" as *const u8 as *const ::core::ffi::c_char,
            141 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"select: not enough space in the select fd list (max = %d). Please consider using another event mechanism.\0"
                as *const u8 as *const ::core::ffi::c_char,
            1024 as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !(fds.fds_bits[((*ev).fd / __NFDBITS) as usize]
        & ((1 as ::core::ffi::c_ulong) << (*ev).fd % __NFDBITS) as __fd_mask
        != 0 as __fd_mask)
    {
        fds.fds_bits[((*ev).fd / __NFDBITS) as usize]
            |= ((1 as ::core::ffi::c_ulong) << (*ev).fd % __NFDBITS) as __fd_mask;
        (*ev).index = (*ev).fd;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_event_select_remove(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    if fds.fds_bits[((*ev).fd / __NFDBITS) as usize]
        & ((1 as ::core::ffi::c_ulong) << (*ev).fd % __NFDBITS) as __fd_mask
        != 0 as __fd_mask
    {
        fds.fds_bits[((*ev).fd / __NFDBITS) as usize]
            &= !(((1 as ::core::ffi::c_ulong) << (*ev).fd % __NFDBITS) as __fd_mask);
        (*ev).index = -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
