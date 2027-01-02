
use php_zend_core::zend_signal::zend_signal_globals;
use php_zend_core::zend_signal::zend_signal_handler_unblock;
use php_zend_helpers::core_api::{php_error_docref};
unsafe extern "C" {
    fn pthread_mutex_init(
        __mutex: *mut pthread_mutex_t,
        __mutexattr: *const pthread_mutexattr_t,
    ) -> ::core::ffi::c_int;
    fn pthread_mutex_destroy(__mutex: *mut pthread_mutex_t) -> ::core::ffi::c_int;
    fn pthread_mutex_lock(__mutex: *mut pthread_mutex_t) -> ::core::ffi::c_int;
    fn pthread_mutex_unlock(__mutex: *mut pthread_mutex_t) -> ::core::ffi::c_int;
    fn pthread_mutexattr_init(__attr: *mut pthread_mutexattr_t) -> ::core::ffi::c_int;
    fn pthread_mutexattr_destroy(__attr: *mut pthread_mutexattr_t) -> ::core::ffi::c_int;
    fn pthread_mutexattr_setpshared(
        __attr: *mut pthread_mutexattr_t,
        __pshared: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
pub type __uint32_t = u32;
pub type __uid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
pub type __pthread_list_t = __pthread_internal_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __pthread_mutex_s {
    pub __lock: ::core::ffi::c_int,
    pub __count: ::core::ffi::c_uint,
    pub __owner: ::core::ffi::c_int,
    pub __nusers: ::core::ffi::c_uint,
    pub __kind: ::core::ffi::c_int,
    pub __spins: ::core::ffi::c_short,
    pub __elision: ::core::ffi::c_short,
    pub __list: __pthread_list_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_mutexattr_t {
    pub __size: [::core::ffi::c_char; 4],
    pub __align: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_mutex_t {
    pub __data: __pthread_mutex_s,
    pub __size: [::core::ffi::c_char; 40],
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

pub type apc_mutex_t = pthread_mutex_t;
static apc_mutex_ready: php_zend_helpers::SyncCell<zend_bool> = php_zend_helpers::SyncCell::new(false);
static apc_mutex_attr: php_zend_helpers::SyncCell<pthread_mutexattr_t> = php_zend_helpers::SyncCell::new(pthread_mutexattr_t {
    __size: [0; 4],
});
pub fn apc_mutex_init() -> zend_bool {
    unsafe {
    if apc_mutex_ready.get() {
        return true;
    }
    apc_mutex_ready.set(true);
    if pthread_mutexattr_init(apc_mutex_attr.as_ptr()) != SUCCESS as ::core::ffi::c_int {
        return false;
    }
    if pthread_mutexattr_setpshared(
        apc_mutex_attr.as_ptr(),
        PTHREAD_PROCESS_SHARED as ::core::ffi::c_int,
    ) != SUCCESS as ::core::ffi::c_int
    {
        return false;
    }
    return true;
    }
}
pub fn apc_mutex_cleanup() {
    unsafe {
    if !apc_mutex_ready.get() {
        return;
    }
    apc_mutex_ready.set(false);
    pthread_mutexattr_destroy(apc_mutex_attr.as_ptr());
    }
}
#[no_mangle]
pub extern "C" fn apc_mutex_create(mut lock: *mut apc_mutex_t) -> zend_bool {
    unsafe {
    pthread_mutex_init(lock as *mut pthread_mutex_t, apc_mutex_attr.as_ptr());
    return true;
    }
}
#[no_mangle]
pub extern "C" fn apc_mutex_lock(mut lock: *mut apc_mutex_t) -> zend_bool {
    unsafe {
    (*zend_signal_globals.as_ptr()).depth += 1;
    if pthread_mutex_lock(lock as *mut pthread_mutex_t) == 0 as ::core::ffi::c_int {
        return true;
    }
    let fresh0 = (*zend_signal_globals.as_ptr()).depth;
    (*zend_signal_globals.as_ptr()).depth = (*zend_signal_globals.as_ptr()).depth - 1;
    if fresh0 == (*zend_signal_globals.as_ptr()).blocked {
        zend_signal_handler_unblock();
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Failed to acquire lock\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return false;
    }
}
#[no_mangle]
pub extern "C" fn apc_mutex_unlock(mut lock: *mut apc_mutex_t) -> zend_bool {
    unsafe {
    pthread_mutex_unlock(lock as *mut pthread_mutex_t);
    let fresh1 = (*zend_signal_globals.as_ptr()).depth;
    (*zend_signal_globals.as_ptr()).depth = (*zend_signal_globals.as_ptr()).depth - 1;
    if fresh1 == (*zend_signal_globals.as_ptr()).blocked {
        zend_signal_handler_unblock();
    }
    return true;
    }
}

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
