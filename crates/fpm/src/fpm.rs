// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
use crate::fpm_worker_pool::fpm_worker_all_pools;
use php_zend_helpers::core_api2::{zlog_ex};
use crate::fpm_children::fpm_children_init_main;
use php_zend_helpers::sys::{strdup};
use crate::fpm_cleanup::fpm_cleanups_run;
use crate::fpm_conf::fpm_conf_write_pid;
use crate::fpm_events::fpm_event_loop;
use crate::fpm_php::fpm_php_init_main;
use crate::fpm_process_ctl::fpm_pctl;
use crate::fpm_process_ctl::fpm_pctl_init_main;
use crate::fpm_signals::fpm_signals_init_main;
use crate::fpm_sockets::fpm_sockets_init_main;
use crate::fpm_stdio::fpm_stdio_init_main;
use crate::fpm_stdio::fpm_stdio_init_final;
use crate::fpm_worker_pool::fpm_worker_pool_init_main;
unsafe extern "C" {
    safe fn fpm_unix_init_main() -> ::core::ffi::c_int;
    safe fn fpm_scoreboard_init_main() -> ::core::ffi::c_int;
    safe fn fpm_event_init_main() -> ::core::ffi::c_int;
    safe fn fpm_env_init_main() -> ::core::ffi::c_int;
    safe fn fpm_conf_init_main(
        test_conf: ::core::ffi::c_int,
        force_daemon: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    safe fn fpm_children_create_initial(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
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
pub type fpm_init_return_status = ::core::ffi::c_uint;
pub const FPM_INIT_EXIT_OK: fpm_init_return_status = 2;
pub const FPM_INIT_CONTINUE: fpm_init_return_status = 1;
pub const FPM_INIT_ERROR: fpm_init_return_status = 0;
pub type fpm_globals_s = php_zend_layout::FpmGlobalsS<pid_t>;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed_2 = 1;
pub const FPM_PCTL_ACTION_SET: C2RustUnnamed_4 = 0;
pub const FPM_PCTL_STATE_TERMINATING: C2RustUnnamed_3 = 3;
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
pub type fpm_worker_pool_config_s = php_zend_layout::FpmWorkerPoolConfigS<key_value_s>;
pub type key_value_s = php_zend_layout::KeyValueS;
pub const ZLOG_NOTICE: C2RustUnnamed_1 = 2;
pub const ZLOG_ERROR: C2RustUnnamed_1 = 4;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_1 = 5;
pub const ZLOG_WARNING: C2RustUnnamed_1 = 3;
pub const ZLOG_DEBUG: C2RustUnnamed_1 = 1;
pub type C2RustUnnamed_2 = ::core::ffi::c_int;
pub const FPM_CLEANUP_ALL: C2RustUnnamed_2 = -1;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed_2 = 14;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed_2 = 8;
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed_2 = 4;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed_2 = 2;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const FPM_PCTL_STATE_FINISHING: C2RustUnnamed_3 = 4;
pub const FPM_PCTL_STATE_RELOADING: C2RustUnnamed_3 = 2;
pub const FPM_PCTL_STATE_NORMAL: C2RustUnnamed_3 = 1;
pub const FPM_PCTL_STATE_UNSPECIFIED: C2RustUnnamed_3 = 0;
pub type C2RustUnnamed_4 = ::core::ffi::c_uint;
pub const FPM_PCTL_ACTION_LAST_CHILD_EXITED: C2RustUnnamed_4 = 2;
pub const FPM_PCTL_ACTION_TIMEOUT: C2RustUnnamed_4 = 1;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub static fpm_globals: php_zend_helpers::SyncCell<fpm_globals_s> = php_zend_helpers::SyncCell::new(fpm_globals_s {
    parent_pid: 0 as pid_t,
    argc: 0 as ::core::ffi::c_int,
    argv: ::core::ptr::null::<*mut ::core::ffi::c_char>()
        as *mut *mut ::core::ffi::c_char,
    config: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    prefix: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    pid: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    running_children: 0 as ::core::ffi::c_int,
    error_log_fd: 0 as ::core::ffi::c_int,
    log_level: 0 as ::core::ffi::c_int,
    listening_socket: 0 as ::core::ffi::c_int,
    max_requests: 0 as ::core::ffi::c_int,
    is_child: 0 as ::core::ffi::c_int,
    test_successful: 0 as ::core::ffi::c_int,
    heartbeat: 0 as ::core::ffi::c_int,
    run_as_root: 0 as ::core::ffi::c_int,
    force_stderr: 0 as ::core::ffi::c_int,
    send_config_pipe: [0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int],
});
pub fn fpm_init(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
    mut config: *mut ::core::ffi::c_char,
    mut prefix: *mut ::core::ffi::c_char,
    mut pid: *mut ::core::ffi::c_char,
    mut test_conf: ::core::ffi::c_int,
    mut run_as_root: ::core::ffi::c_int,
    mut force_daemon: ::core::ffi::c_int,
    mut force_stderr: ::core::ffi::c_int,
) -> fpm_init_return_status {
    unsafe {
    (*fpm_globals.as_ptr()).argc = argc;
    (*fpm_globals.as_ptr()).argv = argv;
    if php_zend_type_core::ptr_is_present(config.is_null()) && php_zend_type_core::value_is_nonzero(*config as ::core::ffi::c_int) {
        (*fpm_globals.as_ptr()).config = strdup(config);
    }
    (*fpm_globals.as_ptr()).prefix = prefix;
    (*fpm_globals.as_ptr()).pid = pid;
    (*fpm_globals.as_ptr()).run_as_root = run_as_root;
    (*fpm_globals.as_ptr()).force_stderr = force_stderr;
    if 0 as ::core::ffi::c_int > fpm_php_init_main()
        || 0 as ::core::ffi::c_int > fpm_stdio_init_main()
        || 0 as ::core::ffi::c_int > fpm_conf_init_main(test_conf, force_daemon)
        || 0 as ::core::ffi::c_int > fpm_unix_init_main()
        || 0 as ::core::ffi::c_int > fpm_scoreboard_init_main()
        || 0 as ::core::ffi::c_int > fpm_pctl_init_main()
        || 0 as ::core::ffi::c_int > fpm_env_init_main()
        || 0 as ::core::ffi::c_int > fpm_signals_init_main()
        || 0 as ::core::ffi::c_int > fpm_children_init_main()
        || 0 as ::core::ffi::c_int > fpm_sockets_init_main()
        || 0 as ::core::ffi::c_int > fpm_worker_pool_init_main()
        || 0 as ::core::ffi::c_int > fpm_event_init_main()
    {
        if php_zend_type_core::value_is_nonzero((*fpm_globals.as_ptr()).test_successful) {
            return FPM_INIT_EXIT_OK
        } else {
            zlog_ex(
                b"fpm_init\0" as *const u8 as *const ::core::ffi::c_char,
                72 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"FPM initialization failed\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return FPM_INIT_ERROR;
        }
    }
    if 0 as ::core::ffi::c_int > fpm_conf_write_pid() {
        zlog_ex(
            b"fpm_init\0" as *const u8 as *const ::core::ffi::c_char,
            78 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"FPM initialization failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FPM_INIT_ERROR;
    }
    fpm_stdio_init_final();
    zlog_ex(
        b"fpm_init\0" as *const u8 as *const ::core::ffi::c_char,
        83 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"fpm is running, pid %d\0" as *const u8 as *const ::core::ffi::c_char,
        (*fpm_globals.as_ptr()).parent_pid,
    );
    return FPM_INIT_CONTINUE;
    }
}
#[no_mangle]
pub extern "C" fn fpm_run(
    mut max_requests: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
    let mut current_block: u64;
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    wp = fpm_worker_all_pools.get();
    loop {
        if php_zend_type_core::ptr_is_absent(wp.is_null()) {
            current_block = 14523784380283086299;
            break;
        }
        let mut is_parent: ::core::ffi::c_int = 0;
        is_parent = fpm_children_create_initial(wp);
        if php_zend_type_core::value_is_zero(is_parent) {
            current_block = 789600385044027694;
            break;
        }
        if is_parent == 2 as ::core::ffi::c_int {
            fpm_pctl(
                FPM_PCTL_STATE_TERMINATING as ::core::ffi::c_int,
                FPM_PCTL_ACTION_SET as ::core::ffi::c_int,
            );
            fpm_event_loop(1 as ::core::ffi::c_int);
        }
        wp = (*wp).next;
    }
    match current_block {
        14523784380283086299 => {
            fpm_event_loop(0 as ::core::ffi::c_int);
        }
        _ => {}
    }
    fpm_cleanups_run(FPM_CLEANUP_CHILD as ::core::ffi::c_int);
    *max_requests = (*fpm_globals.as_ptr()).max_requests;
    return (*fpm_globals.as_ptr()).listening_socket;
    }
}
