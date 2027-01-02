// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
use crate::fpm::fpm_globals;
use php_zend_helpers::core_api2::{zlog_ex};
use crate::fpm_events::fpm_event_fire;
use php_zend_helpers::sys::{poll};
use php_zend_helpers::sys::{__errno_location};
use php_zend_helpers::sys::{free, getpid, malloc, memcpy, memset};

pub type size_t = usize;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type pid_t = __pid_t;
pub type timeval = php_zend_layout::Timeval;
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
pub type nfds_t = ::core::ffi::c_ulong;
pub type pollfd = php_zend_layout::Pollfd;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
static poll_module: php_zend_helpers::SyncCell<fpm_event_module_s> = php_zend_helpers::SyncCell::new({
    fpm_event_module_s {
        name: b"poll\0" as *const u8 as *const ::core::ffi::c_char,
        support_edge_trigger: 0 as ::core::ffi::c_int,
        init: Some(
            fpm_event_poll_init
               ,
        ),
        clean: Some(
            fpm_event_poll_clean,
        ),
        wait: Some(
            fpm_event_poll_wait
               ,
        ),
        add: Some(
            fpm_event_poll_add
               ,
        ),
        remove: Some(
            fpm_event_poll_remove
               ,
        ),
    }
});
static pollfds: php_zend_helpers::SyncCell<*mut pollfd> = php_zend_helpers::SyncCell::new(::core::ptr::null::<pollfd>() as *mut pollfd);
static active_pollfds: php_zend_helpers::SyncCell<*mut pollfd> = php_zend_helpers::SyncCell::new(::core::ptr::null::<pollfd>() as *mut pollfd);
static npollfds: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(0 as ::core::ffi::c_int);
static next_free_slot: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(0 as ::core::ffi::c_int);
pub fn fpm_event_poll_module() -> *mut fpm_event_module_s {
    return poll_module.as_ptr();
}
fn fpm_event_poll_init(
    mut max: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
    let mut i: ::core::ffi::c_int = 0;
    if max < 1 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    pollfds.set(malloc(
        (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(max as size_t),
    ) as *mut pollfd);
    if php_zend_type_core::ptr_is_absent((*pollfds.as_ptr()).is_null()) {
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
        pollfds.get() as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(max as size_t),
    );
    i = 0 as ::core::ffi::c_int;
    while i < max {
        (*(*pollfds.as_ptr()).offset(i as isize)).fd = -(1 as ::core::ffi::c_int);
        i += 1;
    }
    active_pollfds.set(malloc(
        (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(max as size_t),
    ) as *mut pollfd);
    if php_zend_type_core::ptr_is_absent((*active_pollfds.as_ptr()).is_null()) {
        free(pollfds.get() as *mut ::core::ffi::c_void);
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
        active_pollfds.get() as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(max as size_t),
    );
    npollfds.set(max);
    return 0 as ::core::ffi::c_int;
    }
}
fn fpm_event_poll_clean() -> ::core::ffi::c_int {
    {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(pollfds.as_ptr()).is_null()) {
        php_zend_helpers::c_free(pollfds.get() as *mut ::core::ffi::c_void);
        pollfds.set(::core::ptr::null_mut::<pollfd>());
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(active_pollfds.as_ptr()).is_null()) {
        php_zend_helpers::c_free(active_pollfds.get() as *mut ::core::ffi::c_void);
        active_pollfds.set(::core::ptr::null_mut::<pollfd>());
    }
    npollfds.set(0 as ::core::ffi::c_int);
    return 0 as ::core::ffi::c_int;
    }
}
fn fpm_event_poll_wait(
    mut queue: *mut fpm_event_queue_s,
    mut timeout: ::core::ffi::c_ulong,
) -> ::core::ffi::c_int {
    unsafe {
    let mut ret: ::core::ffi::c_int = 0;
    let mut q: *mut fpm_event_queue_s = ::core::ptr::null_mut::<fpm_event_queue_s>();
    if npollfds.get() > 0 as ::core::ffi::c_int {
        memcpy(
            active_pollfds.get() as *mut ::core::ffi::c_void,
            pollfds.get() as *const ::core::ffi::c_void,
            (::core::mem::size_of::<pollfd>() as size_t).wrapping_mul(npollfds.get() as size_t),
        );
    }
    ret = poll(active_pollfds.get(), npollfds.get() as nfds_t, timeout as ::core::ffi::c_int);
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
                && (*(*q).ev).index < npollfds.get()
                && (*(*q).ev).fd
                    == (*(*active_pollfds.as_ptr()).offset((*(*q).ev).index as isize)).fd
            {
                if (*(*active_pollfds.as_ptr()).offset((*(*q).ev).index as isize)).revents
                    as ::core::ffi::c_int & POLLIN != 0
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
fn fpm_event_poll_add(mut ev: *mut fpm_event_s) -> ::core::ffi::c_int {
    unsafe {
    let mut i: ::core::ffi::c_int = 0;
    if (*(*pollfds.as_ptr()).offset(next_free_slot.get() as isize)).fd == -(1 as ::core::ffi::c_int) {
        (*(*pollfds.as_ptr()).offset(next_free_slot.get() as isize)).fd = (*ev).fd;
        (*(*pollfds.as_ptr()).offset(next_free_slot.get() as isize)).events = POLLIN
            as ::core::ffi::c_short;
        let fresh0 = next_free_slot.get();
        next_free_slot.set(next_free_slot.get() + 1);
        (*ev).index = fresh0;
        if next_free_slot.get() >= npollfds.get() {
            next_free_slot.set(0 as ::core::ffi::c_int);
        }
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < npollfds.get() {
        if (*(*pollfds.as_ptr()).offset(i as isize)).fd != -(1 as ::core::ffi::c_int) {
            i += 1;
        } else {
            (*(*pollfds.as_ptr()).offset(i as isize)).fd = (*ev).fd;
            (*(*pollfds.as_ptr()).offset(i as isize)).events = POLLIN as ::core::ffi::c_short;
            let fresh1 = next_free_slot.get();
            next_free_slot.set(next_free_slot.get() + 1);
            (*ev).index = fresh1;
            if next_free_slot.get() >= npollfds.get() {
                next_free_slot.set(0 as ::core::ffi::c_int);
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
}
fn fpm_event_poll_remove(
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    unsafe {
    let mut i: ::core::ffi::c_int = 0;
    if (*ev).index >= 0 as ::core::ffi::c_int && (*ev).index < npollfds.get()
        && (*(*pollfds.as_ptr()).offset((*ev).index as isize)).fd == (*ev).fd
    {
        next_free_slot.set((*ev).index);
        (*(*pollfds.as_ptr()).offset((*ev).index as isize)).fd = -(1 as ::core::ffi::c_int);
        (*(*pollfds.as_ptr()).offset((*ev).index as isize)).events = 0 as ::core::ffi::c_short;
        (*ev).index = -(1 as ::core::ffi::c_int);
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < npollfds.get() {
        if (*(*pollfds.as_ptr()).offset(i as isize)).fd != (*ev).fd {
            i += 1;
        } else {
            next_free_slot.set(i);
            (*(*pollfds.as_ptr()).offset(i as isize)).fd = -(1 as ::core::ffi::c_int);
            (*(*pollfds.as_ptr()).offset(i as isize)).events = 0 as ::core::ffi::c_short;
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
}
