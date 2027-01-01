// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
use crate::fpm::fpm_globals;
use php_zend_helpers::core_api2::{zlog_ex};
use crate::fpm_events::fpm_event_fire;
use php_zend_helpers::sys::{__errno_location, select};
use php_zend_helpers::sys::{getpid};

pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type pid_t = __pid_t;
pub type timeval = php_zend_layout::Timeval;
pub type __fd_mask = ::core::ffi::c_long;
pub type fd_set = php_zend_layout::FdSet<__fd_mask>;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __NFDBITS: ::core::ffi::c_int = 8 as ::core::ffi::c_int
    * ::core::mem::size_of::<__fd_mask>() as ::core::ffi::c_int;
pub const FD_SETSIZE: ::core::ffi::c_int = __FD_SETSIZE;
pub const __FD_SETSIZE: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
static select_module: php_zend_helpers::SyncCell<fpm_event_module_s> = php_zend_helpers::SyncCell::new({
    fpm_event_module_s {
        name: b"select\0" as *const u8 as *const ::core::ffi::c_char,
        support_edge_trigger: 0 as ::core::ffi::c_int,
        init: Some(
            fpm_event_select_init
               ,
        ),
        clean: None,
        wait: Some(
            fpm_event_select_wait
               ,
        ),
        add: Some(
            fpm_event_select_add
               ,
        ),
        remove: Some(
            fpm_event_select_remove
               ,
        ),
    }
});
static fds: php_zend_helpers::SyncCell<fd_set> = php_zend_helpers::SyncCell::new(fd_set { fds_bits: [0; 16] });
pub fn fpm_event_select_module() -> *mut fpm_event_module_s {
    return select_module.as_ptr();
}
fn fpm_event_select_init(
    mut max: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut __i: ::core::ffi::c_uint = 0;
    let mut __arr: *mut fd_set = fds.as_ptr();
    __i = 0 as ::core::ffi::c_uint;
    while (__i as usize)
        < (::core::mem::size_of::<fd_set>() as usize)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as usize)
    {
        php_zend_helpers::ptr_mut(__arr).fds_bits[__i as usize] = 0 as __fd_mask;
        __i = __i.wrapping_add(1);
    }
    return 0 as ::core::ffi::c_int;
    }
fn fpm_event_select_wait(
    mut queue: *mut fpm_event_queue_s,
    mut timeout: ::core::ffi::c_ulong,
) -> ::core::ffi::c_int {
    unsafe {
    let mut ret: ::core::ffi::c_int = 0;
    let mut q: *mut fpm_event_queue_s = ::core::ptr::null_mut::<fpm_event_queue_s>();
    let mut current_fds: fd_set = fd_set { fds_bits: [0; 16] };
    let mut t: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    current_fds = fds.get();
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
                    if (*fpm_globals.as_ptr()).parent_pid != getpid() {
                        return -(2 as ::core::ffi::c_int);
                    }
                }
            }
            q = (*q).next;
        }
    }
    return ret;
    }
}
fn fpm_event_select_add(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    unsafe {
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
    if !((*fds.as_ptr()).fds_bits[((*ev).fd / __NFDBITS) as usize]
        & ((1 as ::core::ffi::c_ulong) << (*ev).fd % __NFDBITS) as __fd_mask
        != 0 as __fd_mask)
    {
        (*fds.as_ptr()).fds_bits[((*ev).fd / __NFDBITS) as usize]
            |= ((1 as ::core::ffi::c_ulong) << (*ev).fd % __NFDBITS) as __fd_mask;
        (*ev).index = (*ev).fd;
    }
    return 0 as ::core::ffi::c_int;
    }
}
fn fpm_event_select_remove(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    if php_zend_helpers::ptr_mut(fds.as_ptr()).fds_bits[(php_zend_helpers::ptr_mut(ev).fd / __NFDBITS) as usize]
        & ((1 as ::core::ffi::c_ulong) << php_zend_helpers::ptr_mut(ev).fd % __NFDBITS) as __fd_mask
        != 0 as __fd_mask
    {
        php_zend_helpers::ptr_mut(fds.as_ptr()).fds_bits[(php_zend_helpers::ptr_mut(ev).fd / __NFDBITS) as usize]
            &= !(((1 as ::core::ffi::c_ulong) << php_zend_helpers::ptr_mut(ev).fd % __NFDBITS) as __fd_mask);
        php_zend_helpers::ptr_mut(ev).index = -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
    }
