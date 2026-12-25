extern "C" {
    fn time(__timer: *mut time_t) -> time_t;
    static mut apcu_globals: zend_apcu_globals;
    fn sapi_get_request_time() -> ::core::ffi::c_double;
}
pub type __int64_t = i64;
pub type __time_t = ::core::ffi::c_long;
pub type time_t = __time_t;
pub type zend_apcu_globals = _zend_apcu_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_apcu_globals {
    pub enabled: zend_bool,
    pub shm_size: zend_long,
    pub entries_hint: zend_long,
    pub gc_ttl: zend_long,
    pub ttl: zend_long,
    pub expunge_threshold: ::core::ffi::c_double,
    pub mmap_file_mask: *mut ::core::ffi::c_char,
    pub mmap_hugepage_size: zend_long,
    pub initialized: zend_bool,
    pub enable_cli: zend_bool,
    pub slam_defense: zend_bool,
    pub preload_path: *mut ::core::ffi::c_char,
    pub coredump_unmap: zend_bool,
    pub use_request_time: zend_bool,
    pub request_time: time_t,
    pub serializer_name: *mut ::core::ffi::c_char,
    pub entry_level: ::core::ffi::c_uint,
}
pub type zend_bool = bool;
pub type zend_long = int64_t;
pub type int64_t = __int64_t;
#[no_mangle]
pub unsafe extern "C" fn apc_time() -> time_t {
    if apcu_globals.use_request_time {
        if php_zend_type_core::value_is_zero(apcu_globals.request_time) {
            apcu_globals.request_time = sapi_get_request_time() as time_t;
        }
        return apcu_globals.request_time;
    } else {
        return time(::core::ptr::null_mut::<time_t>())
    };
}
