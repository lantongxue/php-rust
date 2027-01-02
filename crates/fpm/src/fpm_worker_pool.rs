// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
use crate::fpm::fpm_globals;
use crate::fpm_cleanup::fpm_cleanup_add;
use php_zend_helpers::sys::{free, getpid, malloc, memset};
unsafe extern "C" {
    safe fn fpm_worker_pool_config_free(
        wpc: *mut fpm_worker_pool_config_s,
    ) -> ::core::ffi::c_int;
    safe fn fpm_unix_free_socket_permissions(
        wp: *mut fpm_worker_pool_s,
    ) -> ::core::ffi::c_int;
    safe fn fpm_scoreboard_free(wp: *mut fpm_worker_pool_s);
    safe fn fpm_children_free(child: *mut fpm_child_s) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type clock_t = __clock_t;
pub type time_t = __time_t;
pub type timeval = php_zend_layout::Timeval;
pub type fpm_globals_s = php_zend_layout::FpmGlobalsS<pid_t>;
pub type key_value_s = php_zend_layout::KeyValueS;
pub type fpm_worker_pool_config_s = php_zend_layout::FpmWorkerPoolConfigS<key_value_s>;
pub type fpm_worker_pool_s = php_zend_layout::FpmWorkerPoolSV2<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_child_s, fpm_scoreboard_s, fpm_event_s>;
pub type fpm_event_s = php_zend_layout::FpmEventS<timeval>;
pub type fpm_scoreboard_s = php_zend_layout::FpmScoreboardS<C2RustUnnamed_0, atomic_t, time_t, fpm_scoreboard_proc_s>;
pub type fpm_scoreboard_proc_s = php_zend_layout::FpmScoreboardProcS<C2RustUnnamed, time_t, pid_t, fpm_request_stage_e, timeval, tms>;
pub type tms = php_zend_layout::Tms<clock_t>;
pub type fpm_request_stage_e = ::core::ffi::c_uint;
pub const FPM_REQUEST_FINISHED: fpm_request_stage_e = 6;
pub const FPM_REQUEST_END: fpm_request_stage_e = 5;
pub const FPM_REQUEST_EXECUTING: fpm_request_stage_e = 4;
pub const FPM_REQUEST_INFO: fpm_request_stage_e = 3;
pub const FPM_REQUEST_READING_HEADERS: fpm_request_stage_e = 2;
pub const FPM_REQUEST_ACCEPTING: fpm_request_stage_e = 1;
pub const FPM_REQUEST_CREATING: fpm_request_stage_e = 0;
pub type C2RustUnnamed = php_zend_layout::C2rustunnamedV4<atomic_t>;
pub type atomic_t = ::core::ffi::c_ulong;
pub type C2RustUnnamed_0 = php_zend_layout::C2rustunnamed0V5<atomic_t>;
pub type fpm_child_s = php_zend_layout::NominalFpmChild<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_scoreboard_s, zlog_stream_buffer>;
pub type zlog_stream = php_zend_layout::ZlogStreamV3<zlog_stream_buffer>;
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
pub type zlog_stream_buffer = php_zend_layout::ZlogStreamBuffer;
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed_1 = 1;
pub const FPM_CLEANUP_ALL: C2RustUnnamed_1 = -1;
pub type C2RustUnnamed_1 = ::core::ffi::c_int;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed_1 = 14;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed_1 = 8;
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed_1 = 4;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed_1 = 2;
pub static fpm_worker_all_pools: php_zend_helpers::SyncCell<*mut fpm_worker_pool_s> = php_zend_helpers::SyncCell::new(::core::ptr::null::<
    fpm_worker_pool_s,
>() as *mut fpm_worker_pool_s);
pub fn fpm_worker_pool_free_limit_extensions(
    mut limit_extensions: *mut *mut ::core::ffi::c_char,
) {
    unsafe {
    let mut ext: *mut *mut ::core::ffi::c_char = limit_extensions;
    while php_zend_type_core::ptr_is_present((*ext).is_null()) {
        free(*ext as *mut ::core::ffi::c_void);
        ext = ext.offset(1);
    }
    free(limit_extensions as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub extern "C" fn fpm_worker_pool_free(mut wp: *mut fpm_worker_pool_s) {
    {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(wp).config.is_null()) {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(wp).config as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(wp).user.is_null()) {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(wp).user as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(wp).set_user.is_null()) {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(wp).set_user as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(wp).home.is_null()) {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(wp).home as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(wp).limit_extensions.is_null()) {
        fpm_worker_pool_free_limit_extensions(php_zend_helpers::ptr_mut_c(wp).limit_extensions);
    }
    fpm_unix_free_socket_permissions(wp);
    php_zend_helpers::c_free(wp as *mut ::core::ffi::c_void);
    }
}
fn fpm_worker_pool_cleanup(
    mut which: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    unsafe {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut wp_next: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<
        fpm_worker_pool_s,
    >();
    wp = fpm_worker_all_pools.get();
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        wp_next = (*wp).next;
        fpm_worker_pool_config_free((*wp).config);
        fpm_children_free((*wp).children);
        if php_zend_type_core::flags_are_clear(which, FPM_CLEANUP_CHILD as ::core::ffi::c_int)
            && (*fpm_globals.as_ptr()).parent_pid == getpid()
        {
            fpm_scoreboard_free(wp);
        }
        fpm_worker_pool_free(wp);
        wp = wp_next;
    }
    fpm_worker_all_pools.set(::core::ptr::null_mut::<fpm_worker_pool_s>());
    }
}
#[no_mangle]
pub extern "C" fn fpm_worker_pool_alloc() -> *mut fpm_worker_pool_s {
    unsafe {
    let mut ret: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    ret = malloc(::core::mem::size_of::<fpm_worker_pool_s>() as size_t)
        as *mut fpm_worker_pool_s;
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        return ::core::ptr::null_mut::<fpm_worker_pool_s>();
    }
    memset(
        ret as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<fpm_worker_pool_s>() as size_t,
    );
    (*ret).idle_spawn_rate = 1 as ::core::ffi::c_int;
    (*ret).log_fd = -(1 as ::core::ffi::c_int);
    return ret;
    }
}
pub fn fpm_worker_pool_init_main() -> ::core::ffi::c_int {
    if 0 as ::core::ffi::c_int
        > fpm_cleanup_add(
            FPM_CLEANUP_ALL as ::core::ffi::c_int,
            Some(
                fpm_worker_pool_cleanup
                   ,
            ),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        )
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
    }
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
