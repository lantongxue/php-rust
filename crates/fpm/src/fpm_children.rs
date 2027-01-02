use crate::fpm_conf::fpm_global_config;
use crate::fpm_worker_pool::fpm_worker_all_pools;
// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
use crate::fpm::fpm_globals;
use php_zend_helpers::core_api2::{zlog_ex};
use crate::fpm_cleanup::fpm_cleanup_add;
use php_zend_helpers::core_api::{ap_php_snprintf};
use php_zend_helpers::sys::{fcntl};
use php_zend_helpers::sys::{__errno_location, dup, fork, waitpid};
use php_zend_helpers::sys::{close, exit, free, getpid, malloc, memset};
use crate::fpm_events::fpm_event_fire;
use crate::fpm_events::fpm_event_set;
use crate::fpm_events::fpm_event_add;
use crate::fpm_events::fpm_event_del;
use crate::fpm_process_ctl::fpm_pctl;
use crate::fpm_process_ctl::fpm_pctl_can_spawn_children;
use crate::fpm_process_ctl::fpm_pctl_child_exited;
use crate::fpm_process_ctl::fpm_pctl_on_socket_accept;
use crate::fpm_signals::fpm_signal_names;
use crate::fpm_signals::fpm_signals_child_block;
use crate::fpm_signals::fpm_signals_unblock;
use crate::zlog::zlog_stream_close;
unsafe extern "C" {
    safe fn fpm_unix_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    safe fn fpm_stdio_prepare_pipes(child: *mut fpm_child_s) -> ::core::ffi::c_int;
    safe fn fpm_stdio_parent_use_pipes(child: *mut fpm_child_s) -> ::core::ffi::c_int;
    safe fn fpm_stdio_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    safe fn fpm_stdio_discard_pipes(child: *mut fpm_child_s) -> ::core::ffi::c_int;
    safe fn fpm_stdio_child_use_pipes(child: *mut fpm_child_s);
    safe fn fpm_status_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    safe fn fpm_signals_init_child() -> ::core::ffi::c_int;
    safe fn fpm_scoreboard_proc_free(child: *mut fpm_child_s);
    safe fn fpm_scoreboard_proc_alloc(child: *mut fpm_child_s) -> ::core::ffi::c_int;
    safe fn fpm_scoreboard_free(wp: *mut fpm_worker_pool_s);
    safe fn fpm_scoreboard_child_use(child: *mut fpm_child_s, pid: pid_t);
    safe fn fpm_php_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    safe fn fpm_log_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    safe fn fpm_env_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    safe fn fpm_clock_get(tv: *mut timeval) -> ::core::ffi::c_int;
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
pub type fpm_global_config_s = php_zend_layout::FpmGlobalConfigS;
pub type fpm_worker_pool_config_s = php_zend_layout::FpmWorkerPoolConfigS<key_value_s>;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const PM_STYLE_ONDEMAND: C2RustUnnamed = 3;
pub const PM_STYLE_DYNAMIC: C2RustUnnamed = 2;
pub const PM_STYLE_STATIC: C2RustUnnamed = 1;
pub type fpm_worker_pool_s = php_zend_layout::FpmWorkerPoolSV2<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_child_s, fpm_scoreboard_s, fpm_event_s>;
pub type fpm_event_s = php_zend_layout::FpmEventS<timeval>;
pub type fpm_scoreboard_s = php_zend_layout::FpmScoreboardS<C2RustUnnamed_1, atomic_t, time_t, fpm_scoreboard_proc_s>;
pub type fpm_scoreboard_proc_s = php_zend_layout::FpmScoreboardProcS<C2RustUnnamed_0, time_t, pid_t, fpm_request_stage_e, timeval, tms>;
pub type tms = php_zend_layout::Tms<clock_t>;
pub type fpm_request_stage_e = ::core::ffi::c_uint;
pub const FPM_REQUEST_FINISHED: fpm_request_stage_e = 6;
pub const FPM_REQUEST_END: fpm_request_stage_e = 5;
pub const FPM_REQUEST_EXECUTING: fpm_request_stage_e = 4;
pub const FPM_REQUEST_INFO: fpm_request_stage_e = 3;
pub const FPM_REQUEST_READING_HEADERS: fpm_request_stage_e = 2;
pub const FPM_REQUEST_ACCEPTING: fpm_request_stage_e = 1;
pub const FPM_REQUEST_CREATING: fpm_request_stage_e = 0;
pub type C2RustUnnamed_0 = php_zend_layout::C2rustunnamed0V5<atomic_t>;
pub type atomic_t = ::core::ffi::c_ulong;
pub type C2RustUnnamed_1 = php_zend_layout::C2rustunnamed1V5<atomic_t>;
pub type fpm_child_s = php_zend_layout::NominalFpmChild<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_scoreboard_s, zlog_stream_buffer>;
pub type zlog_stream = php_zend_layout::ZlogStreamV3<zlog_stream_buffer>;
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
pub type zlog_stream_buffer = php_zend_layout::ZlogStreamBuffer;
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
pub type zlog_bool = ::core::ffi::c_uchar;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_2 = 5;
pub const ZLOG_ERROR: C2RustUnnamed_2 = 4;
pub const ZLOG_WARNING: C2RustUnnamed_2 = 3;
pub const ZLOG_NOTICE: C2RustUnnamed_2 = 2;
pub const ZLOG_DEBUG: C2RustUnnamed_2 = 1;
pub const FPM_PCTL_ACTION_SET: C2RustUnnamed_4 = 0;
pub const FPM_PCTL_STATE_RELOADING: C2RustUnnamed_3 = 2;
pub const FPM_CLEANUP_ALL: C2RustUnnamed_5 = -1;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const FPM_PCTL_STATE_FINISHING: C2RustUnnamed_3 = 4;
pub const FPM_PCTL_STATE_TERMINATING: C2RustUnnamed_3 = 3;
pub const FPM_PCTL_STATE_NORMAL: C2RustUnnamed_3 = 1;
pub const FPM_PCTL_STATE_UNSPECIFIED: C2RustUnnamed_3 = 0;
pub type C2RustUnnamed_4 = ::core::ffi::c_uint;
pub const FPM_PCTL_ACTION_LAST_CHILD_EXITED: C2RustUnnamed_4 = 2;
pub const FPM_PCTL_ACTION_TIMEOUT: C2RustUnnamed_4 = 1;
pub type C2RustUnnamed_5 = ::core::ffi::c_int;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed_5 = 14;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed_5 = 8;
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed_5 = 4;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed_5 = 2;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed_5 = 1;
pub const FPM_EXIT_OK: ::core::ffi::c_int = EX_OK;
pub const FPM_EXIT_SOFTWARE: ::core::ffi::c_int = EX_SOFTWARE;
pub const FPM_EV_READ: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const FPM_EV_EDGE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
static last_faults: php_zend_helpers::SyncCell<*mut time_t> = php_zend_helpers::SyncCell::new(::core::ptr::null::<time_t>() as *mut time_t);
static fault: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(0);
fn fpm_children_cleanup(
    mut which: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    {
    php_zend_helpers::c_free(last_faults.get() as *mut ::core::ffi::c_void);
    }
}
fn fpm_child_alloc() -> *mut fpm_child_s {
    unsafe {
    let mut ret: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    ret = malloc(::core::mem::size_of::<fpm_child_s>() as size_t) as *mut fpm_child_s;
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    memset(
        ret as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<fpm_child_s>() as size_t,
    );
    (*ret).scoreboard_i = -(1 as ::core::ffi::c_int);
    return ret;
    }
}
fn fpm_child_free(mut child: *mut fpm_child_s) {
    {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(child).log_stream.is_null()) {
        zlog_stream_close(php_zend_helpers::ptr_mut_c(child).log_stream);
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(child).log_stream as *mut ::core::ffi::c_void);
    }
    php_zend_helpers::c_free(child as *mut ::core::ffi::c_void);
    }
}
fn fpm_postponed_child_free(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    unsafe {
    let mut child: *mut fpm_child_s = arg as *mut fpm_child_s;
    if (*child).fd_stdout != -(1 as ::core::ffi::c_int) {
        fpm_event_del(&raw mut (*child).ev_stdout);
        close((*child).fd_stdout);
    }
    if (*child).fd_stderr != -(1 as ::core::ffi::c_int) {
        fpm_event_del(&raw mut (*child).ev_stderr);
        close((*child).fd_stderr);
    }
    fpm_child_free(child);
    }
}
fn fpm_child_close(
    mut child: *mut fpm_child_s,
    mut in_event_loop: ::core::ffi::c_int,
) {
    unsafe {
    if (*child).fd_stdout != -(1 as ::core::ffi::c_int) {
        if php_zend_type_core::value_is_nonzero(in_event_loop) {
            (*child).postponed_free = true_0 != 0;
            fpm_event_fire(&raw mut (*child).ev_stdout);
        }
        if (*child).fd_stdout != -(1 as ::core::ffi::c_int) {
            if php_zend_type_core::value_is_nonzero(in_event_loop) {
                fpm_event_del(&raw mut (*child).ev_stdout);
            }
            close((*child).fd_stdout);
            (*child).fd_stdout = -(1 as ::core::ffi::c_int);
        }
    }
    if (*child).fd_stderr != -(1 as ::core::ffi::c_int) {
        if php_zend_type_core::value_is_nonzero(in_event_loop) {
            (*child).postponed_free = true_0 != 0;
            fpm_event_fire(&raw mut (*child).ev_stderr);
        }
        if (*child).fd_stderr != -(1 as ::core::ffi::c_int) {
            if php_zend_type_core::value_is_nonzero(in_event_loop) {
                fpm_event_del(&raw mut (*child).ev_stderr);
            }
            close((*child).fd_stderr);
            (*child).fd_stderr = -(1 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::value_is_nonzero(in_event_loop) && php_zend_type_core::value_is_nonzero((*child).postponed_free as ::core::ffi::c_int) {
        fpm_event_set(
            &raw mut (*child).ev_free,
            -(1 as ::core::ffi::c_int),
            0 as ::core::ffi::c_int,
            Some(
                fpm_postponed_child_free
                   ,
            ),
            child as *mut ::core::ffi::c_void,
        );
        fpm_event_add(&raw mut (*child).ev_free, 1000 as ::core::ffi::c_ulong);
    } else {
        fpm_child_free(child);
    };
    }
}
fn fpm_child_link(mut child: *mut fpm_child_s) {
    let mut wp: *mut fpm_worker_pool_s = php_zend_helpers::ptr_mut(child).wp;
    php_zend_helpers::ptr_mut(wp).running_children += 1;
    php_zend_helpers::ptr_mut(fpm_globals.as_ptr()).running_children += 1;
    php_zend_helpers::ptr_mut(child).next = php_zend_helpers::ptr_mut(wp).children;
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(child).next.is_null()) {
        php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(child).next).prev = child;
    }
    php_zend_helpers::ptr_mut(child).prev = ::core::ptr::null_mut::<fpm_child_s>();
    php_zend_helpers::ptr_mut(wp).children = child;
    }
fn fpm_child_unlink(mut child: *mut fpm_child_s) {
    php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(child).wp).running_children -= 1;
    php_zend_helpers::ptr_mut(fpm_globals.as_ptr()).running_children -= 1;
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(child).prev.is_null()) {
        php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(child).prev).next = php_zend_helpers::ptr_mut(child).next;
    } else {
        php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(child).wp).children = php_zend_helpers::ptr_mut(child).next;
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(child).next.is_null()) {
        php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(child).next).prev = php_zend_helpers::ptr_mut(child).prev;
    }
    }
pub fn fpm_child_find(mut pid: pid_t) -> *mut fpm_child_s {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    wp = fpm_worker_all_pools.get() as *mut _;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        child = php_zend_helpers::ptr_mut(wp).children;
        while php_zend_type_core::ptr_is_present(child.is_null()) {
            if php_zend_helpers::ptr_mut(child).pid == pid {
                break;
            }
            child = php_zend_helpers::ptr_mut(child).next;
        }
        if php_zend_type_core::ptr_is_present(child.is_null()) {
            break;
        }
        wp = php_zend_helpers::ptr_mut(wp).next;
    }
    if php_zend_type_core::ptr_is_absent(child.is_null()) {
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    return child;
    }
fn fpm_child_cloexec() -> ::core::ffi::c_int {
    unsafe {
    let mut attrs: ::core::ffi::c_int = fcntl((*fpm_globals.as_ptr()).listening_socket, F_GETFD);
    if 0 as ::core::ffi::c_int > attrs {
        zlog_ex(
            b"fpm_child_cloexec\0" as *const u8 as *const ::core::ffi::c_char,
            183 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to get attributes of listening socket, errno: %d\0" as *const u8
                as *const ::core::ffi::c_char,
            *__errno_location(),
        );
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int
        > fcntl((*fpm_globals.as_ptr()).listening_socket, F_SETFD, attrs | FD_CLOEXEC)
    {
        zlog_ex(
            b"fpm_child_cloexec\0" as *const u8 as *const ::core::ffi::c_char,
            189 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to change attribute of listening socket\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
    }
}
fn fpm_child_init(mut wp: *mut fpm_worker_pool_s) {
    unsafe {
    (*fpm_globals.as_ptr()).max_requests = (*(*wp).config).pm_max_requests;
    (*fpm_globals.as_ptr()).listening_socket = dup((*wp).listening_socket);
    if 0 as ::core::ffi::c_int > fpm_stdio_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_log_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_status_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_unix_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_signals_init_child()
        || 0 as ::core::ffi::c_int > fpm_env_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_php_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_child_cloexec()
    {
        zlog_ex(
            b"fpm_child_init\0" as *const u8 as *const ::core::ffi::c_char,
            210 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[pool %s] child failed to initialize\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).name,
        );
        exit(FPM_EXIT_SOFTWARE);
    }
    }
}
#[no_mangle]
pub extern "C" fn fpm_children_free(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    let mut next: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        next = php_zend_helpers::ptr_mut(child).next;
        fpm_child_close(child, 0 as ::core::ffi::c_int);
        child = next;
    }
    return 0 as ::core::ffi::c_int;
    }
pub fn fpm_children_bury() {
    unsafe {
    let mut status: ::core::ffi::c_int = 0;
    let mut pid: pid_t = 0;
    let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    loop {
        pid = waitpid(-(1 as __pid_t), &raw mut status, WNOHANG | WUNTRACED) as pid_t;
        if !(pid > 0 as ::core::ffi::c_int) {
            break;
        }
        let mut buf: [::core::ffi::c_char; 128] = [0; 128];
        let mut severity: ::core::ffi::c_int = ZLOG_NOTICE as ::core::ffi::c_int;
        let mut restart_child: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        child = fpm_child_find(pid);
        if status & 0x7f as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                b"with code %d\0" as *const u8 as *const ::core::ffi::c_char,
                (status & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int,
            );
            if php_zend_type_core::ptr_is_present(child.is_null()) && php_zend_type_core::value_is_nonzero((*child).idle_kill as ::core::ffi::c_int) {
                restart_child = 0 as ::core::ffi::c_int;
            }
            if (status & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int
                != FPM_EXIT_OK
            {
                severity = ZLOG_WARNING as ::core::ffi::c_int;
            }
        } else if ((status & 0x7f as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_schar as ::core::ffi::c_int >> 1 as ::core::ffi::c_int
            > 0 as ::core::ffi::c_int
        {
            let mut signame: *const ::core::ffi::c_char = fpm_signal_names[(status
                & 0x7f as ::core::ffi::c_int) as usize];
            let mut have_core: *const ::core::ffi::c_char = if status & __WCOREFLAG != 0
            {
                b" - core dumped\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            };
            if php_zend_type_core::ptr_is_absent(signame.is_null()) {
                signame = b"\0" as *const u8 as *const ::core::ffi::c_char;
            }
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                b"on signal %d (%s%s)\0" as *const u8 as *const ::core::ffi::c_char,
                status & 0x7f as ::core::ffi::c_int,
                signame,
                have_core,
            );
            if php_zend_type_core::ptr_is_present(child.is_null()) && php_zend_type_core::value_is_nonzero((*child).idle_kill as ::core::ffi::c_int)
                && status & 0x7f as ::core::ffi::c_int == SIGQUIT
            {
                restart_child = 0 as ::core::ffi::c_int;
            }
            if status & 0x7f as ::core::ffi::c_int != SIGQUIT {
                severity = ZLOG_WARNING as ::core::ffi::c_int;
            }
        } else if status & 0xff as ::core::ffi::c_int == 0x7f as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                283 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"child %d stopped for tracing\0" as *const u8
                    as *const ::core::ffi::c_char,
                pid,
            );
            if php_zend_type_core::ptr_is_present(child.is_null()) && (*child).tracer.is_some() {
                (*child).tracer.expect("non-null function pointer")(child);
            }
            continue;
        }
        if php_zend_type_core::ptr_is_present(child.is_null()) {
            let mut wp: *mut fpm_worker_pool_s = (*child).wp;
            let mut tv1: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut tv2: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            fpm_child_unlink(child);
            fpm_scoreboard_proc_free(child);
            fpm_clock_get(&raw mut tv1);
            tv2.tv_sec = tv1.tv_sec - (*child).started.tv_sec;
            tv2.tv_usec = tv1.tv_usec - (*child).started.tv_usec;
            if php_zend_type_core::value_is_negative(tv2.tv_usec) {
                tv2.tv_sec -= 1;
                tv2.tv_usec += 1000000 as __suseconds_t;
            }
            if php_zend_type_core::value_is_nonzero(restart_child) {
                if fpm_pctl_can_spawn_children() == 0 {
                    severity = ZLOG_DEBUG as ::core::ffi::c_int;
                }
                zlog_ex(
                    b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                    308 as ::core::ffi::c_int,
                    severity,
                    b"[pool %s] child %d exited %s after %ld.%06d seconds from start\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    pid,
                    &raw mut buf as *mut ::core::ffi::c_char,
                    tv2.tv_sec,
                    tv2.tv_usec as ::core::ffi::c_int,
                );
            } else {
                zlog_ex(
                    b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                    310 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"[pool %s] child %d has been killed by the process management after %ld.%06d seconds from start\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    pid,
                    tv2.tv_sec,
                    tv2.tv_usec as ::core::ffi::c_int,
                );
            }
            fpm_child_close(child, 1 as ::core::ffi::c_int);
            fpm_pctl_child_exited();
            if php_zend_type_core::ptr_is_present((*last_faults.as_ptr()).is_null())
                && (status & 0x7f as ::core::ffi::c_int == SIGSEGV
                    || status & 0x7f as ::core::ffi::c_int == SIGBUS)
            {
                let mut now: time_t = tv1.tv_sec as time_t;
                let mut restart_condition: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                let mut i: ::core::ffi::c_int = 0;
                let fresh0 = fault.get();
                fault.set(fault.get() + 1);
                *(*last_faults.as_ptr()).offset(fresh0 as isize) = now;
                if fault.get() == (*fpm_global_config.as_ptr()).emergency_restart_threshold {
                    fault.set(0 as ::core::ffi::c_int);
                }
                i = 0 as ::core::ffi::c_int;
                while i < (*fpm_global_config.as_ptr()).emergency_restart_threshold {
                    if now - *(*last_faults.as_ptr()).offset(i as isize)
                        > (*fpm_global_config.as_ptr()).emergency_restart_interval as time_t
                    {
                        restart_condition = 0 as ::core::ffi::c_int;
                        break;
                    } else {
                        i += 1;
                    }
                }
                if php_zend_type_core::value_is_nonzero(restart_condition) {
                    zlog_ex(
                        b"fpm_children_bury\0" as *const u8
                            as *const ::core::ffi::c_char,
                        337 as ::core::ffi::c_int,
                        ZLOG_WARNING as ::core::ffi::c_int,
                        b"failed processes threshold (%d in %d sec) is reached, initiating reload\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*fpm_global_config.as_ptr()).emergency_restart_threshold,
                        (*fpm_global_config.as_ptr()).emergency_restart_interval,
                    );
                    fpm_pctl(
                        FPM_PCTL_STATE_RELOADING as ::core::ffi::c_int,
                        FPM_PCTL_ACTION_SET as ::core::ffi::c_int,
                    );
                }
            }
            if !(php_zend_type_core::value_is_nonzero(restart_child)) {
                continue;
            }
            fpm_children_make(
                wp,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            if php_zend_type_core::value_is_nonzero((*fpm_globals.as_ptr()).is_child) {
                break;
            }
        } else if (*fpm_globals.as_ptr()).parent_pid == 1 as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                351 as ::core::ffi::c_int,
                ZLOG_DEBUG as ::core::ffi::c_int,
                b"unknown child (%d) exited %s - most likely an orphan process (master process is the init process)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                pid,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
        } else {
            zlog_ex(
                b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                353 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"unknown child (%d) exited %s - potentially a bug or pre exec child (e.g. s6-notifyoncheck)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                pid,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
        }
    };
    }
}
fn fpm_resources_prepare(
    mut wp: *mut fpm_worker_pool_s,
) -> *mut fpm_child_s {
    unsafe {
    let mut c: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    c = fpm_child_alloc();
    if php_zend_type_core::ptr_is_absent(c.is_null()) {
        zlog_ex(
            b"fpm_resources_prepare\0" as *const u8 as *const ::core::ffi::c_char,
            365 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[pool %s] unable to malloc new child\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).name,
        );
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    (*c).wp = wp;
    (*c).fd_stdout = -(1 as ::core::ffi::c_int);
    (*c).fd_stderr = -(1 as ::core::ffi::c_int);
    if 0 as ::core::ffi::c_int > fpm_stdio_prepare_pipes(c) {
        fpm_child_free(c);
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    if 0 as ::core::ffi::c_int > fpm_scoreboard_proc_alloc(c) {
        fpm_stdio_discard_pipes(c);
        fpm_child_free(c);
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    return c;
    }
}
fn fpm_resources_discard(mut child: *mut fpm_child_s) {
    {
    fpm_scoreboard_proc_free(child);
    fpm_stdio_discard_pipes(child);
    fpm_child_free(child);
    }
}
fn fpm_child_resources_use(mut child: *mut fpm_child_s) {
    unsafe {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    wp = fpm_worker_all_pools.get() as *mut _;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if !(wp == (*child).wp || wp == (*(*child).wp).shared) {
            fpm_scoreboard_free(wp);
        }
        wp = (*wp).next;
    }
    fpm_scoreboard_child_use(child, getpid() as pid_t);
    fpm_stdio_child_use_pipes(child);
    fpm_child_free(child);
    }
}
fn fpm_parent_resources_use(mut child: *mut fpm_child_s) {
    {
    fpm_stdio_parent_use_pipes(child);
    fpm_child_link(child);
    }
}
#[no_mangle]
pub extern "C" fn fpm_children_make(
    mut wp: *mut fpm_worker_pool_s,
    mut in_event_loop: ::core::ffi::c_int,
    mut nb_to_spawn: ::core::ffi::c_int,
    mut is_debug: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
    let mut pid: pid_t = 0;
    let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    let mut max: ::core::ffi::c_int = 0;
    static warned: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(0 as ::core::ffi::c_int);
    if (*(*wp).config).pm == PM_STYLE_DYNAMIC as ::core::ffi::c_int {
        if php_zend_type_core::value_is_zero(in_event_loop) {
            max = (*(*wp).config).pm_start_servers;
        } else {
            max = (*wp).running_children + nb_to_spawn;
        }
    } else if (*(*wp).config).pm == PM_STYLE_ONDEMAND as ::core::ffi::c_int {
        if php_zend_type_core::value_is_zero(in_event_loop) {
            max = 0 as ::core::ffi::c_int;
        } else {
            max = (*wp).running_children + nb_to_spawn;
        }
    } else {
        max = (*(*wp).config).pm_max_children;
    }
    while fpm_pctl_can_spawn_children() != 0 && (*wp).running_children < max
        && ((*fpm_global_config.as_ptr()).process_max < 1 as ::core::ffi::c_int
            || (*fpm_globals.as_ptr()).running_children < (*fpm_global_config.as_ptr()).process_max)
    {
        warned.set(0 as ::core::ffi::c_int);
        child = fpm_resources_prepare(wp);
        if php_zend_type_core::ptr_is_absent(child.is_null()) {
            return 2 as ::core::ffi::c_int;
        }
        zlog_ex(
            b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
            457 as ::core::ffi::c_int,
            ZLOG_DEBUG as ::core::ffi::c_int,
            b"blocking signals before child birth\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if 0 as ::core::ffi::c_int > fpm_signals_child_block() {
            zlog_ex(
                b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                459 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"child may miss signals\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        pid = fork() as pid_t;
        match pid {
            0 => {
                fpm_child_resources_use(child);
                (*fpm_globals.as_ptr()).is_child = 1 as ::core::ffi::c_int;
                fpm_child_init(wp);
                return 0 as ::core::ffi::c_int;
            }
            -1 => {
                zlog_ex(
                    b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                    473 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"unblocking signals\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_signals_unblock();
                zlog_ex(
                    b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                    475 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"fork() failed\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_resources_discard(child);
                return 2 as ::core::ffi::c_int;
            }
            _ => {
                zlog_ex(
                    b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                    481 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"unblocking signals, child born\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                fpm_signals_unblock();
                (*child).pid = pid;
                fpm_clock_get(&raw mut (*child).started);
                fpm_parent_resources_use(child);
                zlog_ex(
                    b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                    487 as ::core::ffi::c_int,
                    if php_zend_type_core::value_is_nonzero(is_debug) {
                        ZLOG_DEBUG as ::core::ffi::c_int
                    } else {
                        ZLOG_NOTICE as ::core::ffi::c_int
                    },
                    b"[pool %s] child %d started\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    pid,
                );
            }
        }
    }
    if php_zend_type_core::value_is_zero(warned.get()) && (*fpm_global_config.as_ptr()).process_max > 0 as ::core::ffi::c_int
        && (*fpm_globals.as_ptr()).running_children >= (*fpm_global_config.as_ptr()).process_max
    {
        if (*wp).running_children < max {
            warned.set(1 as ::core::ffi::c_int);
            zlog_ex(
                b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                495 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"The maximum number of processes has been reached. Please review your configuration and consider raising 'process.max'\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    return 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub extern "C" fn fpm_children_create_initial(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    unsafe {
    if (*(*wp).config).pm == PM_STYLE_ONDEMAND as ::core::ffi::c_int {
        (*wp).ondemand_event = malloc(::core::mem::size_of::<fpm_event_s>() as size_t)
            as *mut fpm_event_s as *mut fpm_event_s;
        if php_zend_type_core::ptr_is_absent((*wp).ondemand_event.is_null()) {
            zlog_ex(
                b"fpm_children_create_initial\0" as *const u8
                    as *const ::core::ffi::c_char,
                509 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[pool %s] unable to malloc the ondemand socket event\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
            return 1 as ::core::ffi::c_int;
        }
        memset(
            (*wp).ondemand_event as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<fpm_event_s>() as size_t,
        );
        fpm_event_set(
            (*wp).ondemand_event as *mut fpm_event_s,
            (*wp).listening_socket,
            FPM_EV_READ | FPM_EV_EDGE,
            Some(
                fpm_pctl_on_socket_accept
                   ,
            ),
            wp as *mut ::core::ffi::c_void,
        );
        (*wp).socket_event_set = 1 as ::core::ffi::c_int;
        fpm_event_add(
            (*wp).ondemand_event as *mut fpm_event_s,
            0 as ::core::ffi::c_ulong,
        );
        return 1 as ::core::ffi::c_int;
    }
    return fpm_children_make(
        wp,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    }
}
pub fn fpm_children_init_main() -> ::core::ffi::c_int {
    unsafe {
    if php_zend_type_core::value_is_nonzero((*fpm_global_config.as_ptr()).emergency_restart_threshold)
        && php_zend_type_core::value_is_nonzero((*fpm_global_config.as_ptr()).emergency_restart_interval)
    {
        last_faults.set(malloc(
            (::core::mem::size_of::<time_t>() as size_t)
                .wrapping_mul((*fpm_global_config.as_ptr()).emergency_restart_threshold as size_t),
        ) as *mut time_t);
        if php_zend_type_core::ptr_is_absent((*last_faults.as_ptr()).is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        memset(
            last_faults.get() as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<time_t>() as size_t)
                .wrapping_mul((*fpm_global_config.as_ptr()).emergency_restart_threshold as size_t),
        );
    }
    if 0 as ::core::ffi::c_int
        > fpm_cleanup_add(
            FPM_CLEANUP_ALL as ::core::ffi::c_int,
            Some(
                fpm_children_cleanup
                   ,
            ),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        )
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
    }
}
pub const F_GETFD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const WNOHANG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WUNTRACED: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const __WCOREFLAG: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const SIGSEGV: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const SIGQUIT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SIGBUS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const EX_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EX_SOFTWARE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
