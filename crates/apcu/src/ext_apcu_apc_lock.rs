extern "C" {
    static mut zend_signal_globals: zend_signal_globals_t;
    fn zend_signal_handler_unblock();
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn pthread_rwlock_init(
        __rwlock: *mut pthread_rwlock_t,
        __attr: *const pthread_rwlockattr_t,
    ) -> ::core::ffi::c_int;
    fn pthread_rwlock_destroy(__rwlock: *mut pthread_rwlock_t) -> ::core::ffi::c_int;
    fn pthread_rwlock_rdlock(__rwlock: *mut pthread_rwlock_t) -> ::core::ffi::c_int;
    fn pthread_rwlock_wrlock(__rwlock: *mut pthread_rwlock_t) -> ::core::ffi::c_int;
    fn pthread_rwlock_unlock(__rwlock: *mut pthread_rwlock_t) -> ::core::ffi::c_int;
    fn pthread_rwlockattr_init(__attr: *mut pthread_rwlockattr_t) -> ::core::ffi::c_int;
    fn pthread_rwlockattr_destroy(
        __attr: *mut pthread_rwlockattr_t,
    ) -> ::core::ffi::c_int;
    fn pthread_rwlockattr_setpshared(
        __attr: *mut pthread_rwlockattr_t,
        __pshared: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
pub type __uint32_t = u32;
pub type __uid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __pthread_rwlock_arch_t {
    pub __readers: ::core::ffi::c_uint,
    pub __writers: ::core::ffi::c_uint,
    pub __wrphase_futex: ::core::ffi::c_uint,
    pub __writers_futex: ::core::ffi::c_uint,
    pub __pad3: ::core::ffi::c_uint,
    pub __pad4: ::core::ffi::c_uint,
    pub __cur_writer: ::core::ffi::c_int,
    pub __shared: ::core::ffi::c_int,
    pub __rwelision: ::core::ffi::c_schar,
    pub __pad1: [::core::ffi::c_uchar; 7],
    pub __pad2: ::core::ffi::c_ulong,
    pub __flags: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_rwlock_t {
    pub __data: __pthread_rwlock_arch_t,
    pub __size: [::core::ffi::c_char; 56],
    pub __align: ::core::ffi::c_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_rwlockattr_t {
    pub __size: [::core::ffi::c_char; 8],
    pub __align: ::core::ffi::c_long,
}
pub type __sigval_t = sigval;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
}
pub type C2RustUnnamed = ::core::ffi::c_int;
pub const FAILURE: C2RustUnnamed = -1;
pub const SUCCESS: C2RustUnnamed = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_9,
    pub _timer: C2RustUnnamed_8,
    pub _rt: C2RustUnnamed_7,
    pub _sigchld: C2RustUnnamed_6,
    pub _sigfault: C2RustUnnamed_3,
    pub _sigpoll: C2RustUnnamed_2,
    pub _sigsys: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub _addr_bnd: C2RustUnnamed_5,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_5 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_6 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_signal_entry_t {
    pub flags: ::core::ffi::c_int,
    pub handler: *mut ::core::ffi::c_void,
}
pub type zend_signal_entry_t = _zend_signal_entry_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_signal_t {
    pub signo: ::core::ffi::c_int,
    pub siginfo: *mut siginfo_t,
    pub context: *mut ::core::ffi::c_void,
}
pub type zend_signal_t = _zend_signal_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_signal_queue_t {
    pub zend_signal: zend_signal_t,
    pub next: *mut _zend_signal_queue_t,
}
pub type zend_signal_queue_t = _zend_signal_queue_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_signal_globals_t {
    pub depth: ::core::ffi::c_int,
    pub blocked: ::core::ffi::c_int,
    pub running: ::core::ffi::c_int,
    pub active: ::core::ffi::c_int,
    pub check: bool,
    pub reset: bool,
    pub handlers: [zend_signal_entry_t; 65],
    pub pstorage: [zend_signal_queue_t; 64],
    pub phead: *mut zend_signal_queue_t,
    pub ptail: *mut zend_signal_queue_t,
    pub pavail: *mut zend_signal_queue_t,
}
pub type zend_signal_globals_t = _zend_signal_globals_t;
pub type zend_bool = bool;
pub type C2RustUnnamed_10 = ::core::ffi::c_uint;
pub const PTHREAD_PROCESS_SHARED: C2RustUnnamed_10 = 1;
pub const PTHREAD_PROCESS_PRIVATE: C2RustUnnamed_10 = 0;
pub type apc_lock_t = pthread_rwlock_t;
static mut apc_lock_ready: zend_bool = 0 as ::core::ffi::c_int != 0;
static mut apc_lock_attr: pthread_rwlockattr_t = pthread_rwlockattr_t {
    __size: [0; 8],
};
#[no_mangle]
pub unsafe extern "C" fn apc_lock_init() -> zend_bool {
    if apc_lock_ready {
        return 1 as ::core::ffi::c_int != 0;
    }
    apc_lock_ready = 1 as ::core::ffi::c_int != 0;
    if pthread_rwlockattr_init(&raw mut apc_lock_attr) != SUCCESS as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int != 0;
    }
    if pthread_rwlockattr_setpshared(
        &raw mut apc_lock_attr,
        PTHREAD_PROCESS_SHARED as ::core::ffi::c_int,
    ) != SUCCESS as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn apc_lock_cleanup() {
    if !apc_lock_ready {
        return;
    }
    apc_lock_ready = 0 as ::core::ffi::c_int != 0;
    pthread_rwlockattr_destroy(&raw mut apc_lock_attr);
}
#[no_mangle]
pub unsafe extern "C" fn apc_lock_create(mut lock: *mut apc_lock_t) -> zend_bool {
    return pthread_rwlock_init(lock as *mut pthread_rwlock_t, &raw mut apc_lock_attr)
        == SUCCESS as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn apc_lock_rlock_impl(mut lock: *mut apc_lock_t) -> zend_bool {
    return pthread_rwlock_rdlock(lock as *mut pthread_rwlock_t)
        == 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn apc_lock_wlock_impl(mut lock: *mut apc_lock_t) -> zend_bool {
    return pthread_rwlock_wrlock(lock as *mut pthread_rwlock_t)
        == 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn apc_lock_wunlock(mut lock: *mut apc_lock_t) -> zend_bool {
    pthread_rwlock_unlock(lock as *mut pthread_rwlock_t);
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn apc_lock_runlock(mut lock: *mut apc_lock_t) -> zend_bool {
    pthread_rwlock_unlock(lock as *mut pthread_rwlock_t);
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn apc_lock_destroy(mut lock: *mut apc_lock_t) {
    pthread_rwlock_destroy(lock as *mut pthread_rwlock_t);
}
#[no_mangle]
pub unsafe extern "C" fn apc_lock_wlock(mut lock: *mut apc_lock_t) -> zend_bool {
    zend_signal_globals.depth += 1;
    if apc_lock_wlock_impl(lock) {
        return 1 as ::core::ffi::c_int != 0;
    }
    let fresh1 = zend_signal_globals.depth;
    zend_signal_globals.depth = zend_signal_globals.depth - 1;
    if fresh1 == zend_signal_globals.blocked {
        zend_signal_handler_unblock();
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Failed to acquire write lock\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn apc_lock_rlock(mut lock: *mut apc_lock_t) -> zend_bool {
    zend_signal_globals.depth += 1;
    if apc_lock_rlock_impl(lock) {
        return 1 as ::core::ffi::c_int != 0;
    }
    let fresh0 = zend_signal_globals.depth;
    zend_signal_globals.depth = zend_signal_globals.depth - 1;
    if fresh0 == zend_signal_globals.blocked {
        zend_signal_handler_unblock();
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Failed to acquire read lock\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return 0 as ::core::ffi::c_int != 0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
