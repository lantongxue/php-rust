// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type timeval = php_zend_layout::Timeval;
pub type fpm_event_s = php_zend_layout::FpmEventS<timeval>;
pub type fpm_event_queue_s = php_zend_layout::FpmEventQueueS<fpm_event_s>;
pub type fpm_event_module_s = php_zend_layout::FpmEventModuleS<fpm_event_queue_s, fpm_event_s>;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn fpm_event_kqueue_module() -> *mut fpm_event_module_s {
    return ::core::ptr::null_mut::<fpm_event_module_s>();
}
