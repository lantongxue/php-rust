
use php_zend_core::zend_signal::zend_signal_globals;
use php_zend_core::zend_signal::zend_signal_handler_unblock;
use php_zend_helpers::core_api::{php_error_docref};
unsafe extern "C" {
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
pub type __pthread_rwlock_arch_t = php_zend_layout::PthreadRwlockArch;
pub type pthread_rwlock_t = php_zend_layout::PthreadRwlock<__pthread_rwlock_arch_t>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_rwlockattr_t {
    pub __size: [::core::ffi::c_char; 8],
    pub __align: ::core::ffi::c_long,
}
pub type __sigval_t = sigval;
pub type sigval = php_zend_layout::Sigval;
pub type C2RustUnnamed = ::core::ffi::c_int;
pub const FAILURE: C2RustUnnamed = -1;
pub const SUCCESS: C2RustUnnamed = 0;
pub type siginfo_t = php_zend_layout::Siginfo<C2RustUnnamed_0>;
pub type C2RustUnnamed_0 = php_zend_layout::C2rustunnamed0V8<C2RustUnnamed_9, C2RustUnnamed_8, C2RustUnnamed_7, C2RustUnnamed_6, C2RustUnnamed_3, C2RustUnnamed_2, C2RustUnnamed_1>;
pub type C2RustUnnamed_1 = php_zend_layout::C2rustunnamed1V8;
pub type C2RustUnnamed_2 = php_zend_layout::C2rustunnamed2V5;
pub type C2RustUnnamed_3 = php_zend_layout::C2rustunnamed3V4<C2RustUnnamed_4>;
pub type C2RustUnnamed_4 = php_zend_layout::C2rustunnamed4V3<C2RustUnnamed_5, __uint32_t>;
pub type C2RustUnnamed_5 = php_zend_layout::C2rustunnamed5V3;
pub type C2RustUnnamed_6 = php_zend_layout::C2rustunnamed6V3<__pid_t, __uid_t, __clock_t>;
pub type C2RustUnnamed_7 = php_zend_layout::C2rustunnamed7V3<__pid_t, __uid_t, __sigval_t>;
pub type C2RustUnnamed_8 = php_zend_layout::C2rustunnamed8V3<__sigval_t>;
pub type C2RustUnnamed_9 = php_zend_layout::C2rustunnamed9V2<__pid_t, __uid_t>;
pub type _zend_signal_entry_t = php_zend_layout::ZendSignalEntry;
pub type zend_signal_entry_t = _zend_signal_entry_t;
pub type _zend_signal_t = php_zend_layout::ZendSignal<siginfo_t>;
pub type zend_signal_t = _zend_signal_t;
pub type _zend_signal_queue_t = php_zend_layout::ZendSignalQueue<zend_signal_t>;
pub type zend_signal_queue_t = _zend_signal_queue_t;
pub type _zend_signal_globals_t = php_zend_layout::ZendSignalGlobals<zend_signal_entry_t, zend_signal_queue_t>;
pub type zend_signal_globals_t = _zend_signal_globals_t;
pub type zend_bool = bool;
pub type C2RustUnnamed_10 = ::core::ffi::c_uint;
pub const PTHREAD_PROCESS_SHARED: C2RustUnnamed_10 = 1;

pub type apc_lock_t = pthread_rwlock_t;
static apc_lock_ready: php_zend_helpers::SyncCell<zend_bool> = php_zend_helpers::SyncCell::new(false);
static apc_lock_attr: php_zend_helpers::SyncCell<pthread_rwlockattr_t> = php_zend_helpers::SyncCell::new(pthread_rwlockattr_t {
    __size: [0; 8],
});
pub fn apc_lock_init() -> zend_bool {
    unsafe {
    if apc_lock_ready.get() {
        return true;
    }
    apc_lock_ready.set(true);
    if pthread_rwlockattr_init(apc_lock_attr.as_ptr()) != SUCCESS as ::core::ffi::c_int {
        return false;
    }
    if pthread_rwlockattr_setpshared(
        apc_lock_attr.as_ptr(),
        PTHREAD_PROCESS_SHARED as ::core::ffi::c_int,
    ) != SUCCESS as ::core::ffi::c_int
    {
        return false;
    }
    return true;
    }
}
pub fn apc_lock_cleanup() {
    unsafe {
    if !apc_lock_ready.get() {
        return;
    }
    apc_lock_ready.set(false);
    pthread_rwlockattr_destroy(apc_lock_attr.as_ptr());
    }
}
pub fn apc_lock_create(mut lock: *mut apc_lock_t) -> zend_bool {
    unsafe {
    return pthread_rwlock_init(lock as *mut pthread_rwlock_t, apc_lock_attr.as_ptr())
        == SUCCESS as ::core::ffi::c_int;
    }
}
#[inline]
fn apc_lock_rlock_impl(mut lock: *mut apc_lock_t) -> zend_bool {
    unsafe {
    return pthread_rwlock_rdlock(lock as *mut pthread_rwlock_t)
        == 0 as ::core::ffi::c_int;
    }
}
#[inline]
fn apc_lock_wlock_impl(mut lock: *mut apc_lock_t) -> zend_bool {
    unsafe {
    return pthread_rwlock_wrlock(lock as *mut pthread_rwlock_t)
        == 0 as ::core::ffi::c_int;
    }
}
pub fn apc_lock_wunlock(mut lock: *mut apc_lock_t) -> zend_bool {
    {
    php_zend_helpers::c_pthread_rwlock_unlock(lock as *mut pthread_rwlock_t);
    return true;
    }
}
pub fn apc_lock_runlock(mut lock: *mut apc_lock_t) -> zend_bool {
    {
    php_zend_helpers::c_pthread_rwlock_unlock(lock as *mut pthread_rwlock_t);
    return true;
    }
}

pub fn apc_lock_wlock(mut lock: *mut apc_lock_t) -> zend_bool {
    {
    php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).depth += 1;
    if apc_lock_wlock_impl(lock) {
        return true;
    }
    let fresh1 = php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).depth;
    php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).depth = php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).depth - 1;
    if fresh1 == php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).blocked {
        zend_signal_handler_unblock();
    }
    php_zend_helpers::c_php_error_docref0(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Failed to acquire write lock\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return false;
    }
}
pub fn apc_lock_rlock(mut lock: *mut apc_lock_t) -> zend_bool {
    {
    php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).depth += 1;
    if apc_lock_rlock_impl(lock) {
        return true;
    }
    let fresh0 = php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).depth;
    php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).depth = php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).depth - 1;
    if fresh0 == php_zend_helpers::ptr_mut_c(zend_signal_globals.as_ptr()).blocked {
        zend_signal_handler_unblock();
    }
    php_zend_helpers::c_php_error_docref0(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Failed to acquire read lock\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return false;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
