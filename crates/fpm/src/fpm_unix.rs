// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct fpm_event_s {
    _private: [u8; 0],
}
#[repr(C)]
pub struct fpm_scoreboard_s {
    _private: [u8; 0],
}
#[repr(C)]
pub struct fpm_child_s {
    _private: [u8; 0],
}
extern "C" {
    fn strtoul(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulong;
    fn select(
        __nfds: ::core::ffi::c_int,
        __readfds: *mut fd_set,
        __writefds: *mut fd_set,
        __exceptfds: *mut fd_set,
        __timeout: *mut timeval,
    ) -> ::core::ffi::c_int;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strspn(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn strtoumax(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> uintmax_t;
    fn setrlimit(
        __resource: __rlimit_resource_t,
        __rlimits: *const rlimit,
    ) -> ::core::ffi::c_int;
    fn setpriority(
        __which: __priority_which_t,
        __who: id_t,
        __prio: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn pipe(__pipedes: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn chown(
        __file: *const ::core::ffi::c_char,
        __owner: __uid_t,
        __group: __gid_t,
    ) -> ::core::ffi::c_int;
    fn chdir(__path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn getpid() -> __pid_t;
    fn setsid() -> __pid_t;
    fn getuid() -> __uid_t;
    fn geteuid() -> __uid_t;
    fn setuid(__uid: __uid_t) -> ::core::ffi::c_int;
    fn setgid(__gid: __gid_t) -> ::core::ffi::c_int;
    fn fork() -> __pid_t;
    fn chroot(__path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn getpagesize() -> ::core::ffi::c_int;
    fn getpwuid(__uid: __uid_t) -> *mut passwd;
    fn getpwnam(__name: *const ::core::ffi::c_char) -> *mut passwd;
    fn getgrnam(__name: *const ::core::ffi::c_char) -> *mut group;
    fn initgroups(
        __user: *const ::core::ffi::c_char,
        __group: __gid_t,
    ) -> ::core::ffi::c_int;
    fn prctl(__option: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    static mut fpm_globals: fpm_globals_s;
    fn fpm_cleanups_run(type_0: ::core::ffi::c_int);
    static mut fpm_global_config: fpm_global_config_s;
    fn fpm_clock_init() -> ::core::ffi::c_int;
    static mut fpm_worker_all_pools: *mut fpm_worker_pool_s;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
}
pub type size_t = usize;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __rlim_t = ::core::ffi::c_ulong;
pub type __id_t = ::core::ffi::c_uint;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type id_t = __id_t;
pub type ssize_t = isize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub type __fd_mask = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fd_set {
    pub fds_bits: [__fd_mask; 16],
}
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_un {
    pub sun_family: sa_family_t,
    pub sun_path: [::core::ffi::c_char; 108],
}
pub type uintmax_t = u64;
pub type __rlimit_resource = ::core::ffi::c_uint;
pub const __RLIM_NLIMITS: __rlimit_resource = 16;
pub const __RLIMIT_NLIMITS: __rlimit_resource = 16;
pub const __RLIMIT_RTTIME: __rlimit_resource = 15;
pub const __RLIMIT_RTPRIO: __rlimit_resource = 14;
pub const __RLIMIT_NICE: __rlimit_resource = 13;
pub const __RLIMIT_MSGQUEUE: __rlimit_resource = 12;
pub const __RLIMIT_SIGPENDING: __rlimit_resource = 11;
pub const __RLIMIT_LOCKS: __rlimit_resource = 10;
pub const __RLIMIT_MEMLOCK: __rlimit_resource = 8;
pub const __RLIMIT_NPROC: __rlimit_resource = 6;
pub const RLIMIT_AS: __rlimit_resource = 9;
pub const __RLIMIT_OFILE: __rlimit_resource = 7;
pub const RLIMIT_NOFILE: __rlimit_resource = 7;
pub const __RLIMIT_RSS: __rlimit_resource = 5;
pub const RLIMIT_CORE: __rlimit_resource = 4;
pub const RLIMIT_STACK: __rlimit_resource = 3;
pub const RLIMIT_DATA: __rlimit_resource = 2;
pub const RLIMIT_FSIZE: __rlimit_resource = 1;
pub const RLIMIT_CPU: __rlimit_resource = 0;
pub type rlim_t = __rlim_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rlimit {
    pub rlim_cur: rlim_t,
    pub rlim_max: rlim_t,
}
pub type __priority_which = ::core::ffi::c_uint;
pub const PRIO_USER: __priority_which = 2;
pub const PRIO_PGRP: __priority_which = 1;
pub const PRIO_PROCESS: __priority_which = 0;
pub type __rlimit_resource_t = __rlimit_resource;
pub type __priority_which_t = __priority_which;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct passwd {
    pub pw_name: *mut ::core::ffi::c_char,
    pub pw_passwd: *mut ::core::ffi::c_char,
    pub pw_uid: __uid_t,
    pub pw_gid: __gid_t,
    pub pw_gecos: *mut ::core::ffi::c_char,
    pub pw_dir: *mut ::core::ffi::c_char,
    pub pw_shell: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct group {
    pub gr_name: *mut ::core::ffi::c_char,
    pub gr_passwd: *mut ::core::ffi::c_char,
    pub gr_gid: __gid_t,
    pub gr_mem: *mut *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_globals_s {
    pub parent_pid: pid_t,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub config: *mut ::core::ffi::c_char,
    pub prefix: *mut ::core::ffi::c_char,
    pub pid: *mut ::core::ffi::c_char,
    pub running_children: ::core::ffi::c_int,
    pub error_log_fd: ::core::ffi::c_int,
    pub log_level: ::core::ffi::c_int,
    pub listening_socket: ::core::ffi::c_int,
    pub max_requests: ::core::ffi::c_int,
    pub is_child: ::core::ffi::c_int,
    pub test_successful: ::core::ffi::c_int,
    pub heartbeat: ::core::ffi::c_int,
    pub run_as_root: ::core::ffi::c_int,
    pub force_stderr: ::core::ffi::c_int,
    pub send_config_pipe: [::core::ffi::c_int; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct key_value_s {
    pub next: *mut key_value_s,
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_global_config_s {
    pub pid_file: *mut ::core::ffi::c_char,
    pub error_log: *mut ::core::ffi::c_char,
    pub syslog_ident: *mut ::core::ffi::c_char,
    pub syslog_facility: ::core::ffi::c_int,
    pub log_level: ::core::ffi::c_int,
    pub log_limit: ::core::ffi::c_int,
    pub log_buffering: ::core::ffi::c_int,
    pub emergency_restart_threshold: ::core::ffi::c_int,
    pub emergency_restart_interval: ::core::ffi::c_int,
    pub process_control_timeout: ::core::ffi::c_int,
    pub process_max: ::core::ffi::c_int,
    pub process_priority: ::core::ffi::c_int,
    pub daemonize: ::core::ffi::c_int,
    pub rlimit_files: ::core::ffi::c_int,
    pub rlimit_core: ::core::ffi::c_int,
    pub events_mechanism: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_worker_pool_config_s {
    pub name: *mut ::core::ffi::c_char,
    pub prefix: *mut ::core::ffi::c_char,
    pub user: *mut ::core::ffi::c_char,
    pub group: *mut ::core::ffi::c_char,
    pub listen_address: *mut ::core::ffi::c_char,
    pub listen_backlog: ::core::ffi::c_int,
    pub listen_owner: *mut ::core::ffi::c_char,
    pub listen_group: *mut ::core::ffi::c_char,
    pub listen_mode: *mut ::core::ffi::c_char,
    pub listen_allowed_clients: *mut ::core::ffi::c_char,
    pub process_priority: ::core::ffi::c_int,
    pub process_dumpable: ::core::ffi::c_int,
    pub pm: ::core::ffi::c_int,
    pub pm_max_children: ::core::ffi::c_int,
    pub pm_start_servers: ::core::ffi::c_int,
    pub pm_min_spare_servers: ::core::ffi::c_int,
    pub pm_max_spare_servers: ::core::ffi::c_int,
    pub pm_max_spawn_rate: ::core::ffi::c_int,
    pub pm_process_idle_timeout: ::core::ffi::c_int,
    pub pm_max_requests: ::core::ffi::c_int,
    pub pm_status_path: *mut ::core::ffi::c_char,
    pub pm_status_listen: *mut ::core::ffi::c_char,
    pub ping_path: *mut ::core::ffi::c_char,
    pub ping_response: *mut ::core::ffi::c_char,
    pub access_log: *mut ::core::ffi::c_char,
    pub access_format: *mut ::core::ffi::c_char,
    pub access_suppress_paths: *mut key_value_s,
    pub slowlog: *mut ::core::ffi::c_char,
    pub request_slowlog_timeout: ::core::ffi::c_int,
    pub request_slowlog_trace_depth: ::core::ffi::c_int,
    pub request_terminate_timeout: ::core::ffi::c_int,
    pub request_terminate_timeout_track_finished: ::core::ffi::c_int,
    pub rlimit_files: ::core::ffi::c_int,
    pub rlimit_core: ::core::ffi::c_int,
    pub chroot: *mut ::core::ffi::c_char,
    pub chdir: *mut ::core::ffi::c_char,
    pub catch_workers_output: ::core::ffi::c_int,
    pub decorate_workers_output: ::core::ffi::c_int,
    pub clear_env: ::core::ffi::c_int,
    pub security_limit_extensions: *mut ::core::ffi::c_char,
    pub env: *mut key_value_s,
    pub php_admin_values: *mut key_value_s,
    pub php_values: *mut key_value_s,
}
pub type C2RustUnnamed = ::core::ffi::c_int;
pub const FPM_CLEANUP_ALL: C2RustUnnamed = -1;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed = 14;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed = 8;
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed = 4;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed = 2;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_worker_pool_s {
    pub next: *mut fpm_worker_pool_s,
    pub shared: *mut fpm_worker_pool_s,
    pub config: *mut fpm_worker_pool_config_s,
    pub user: *mut ::core::ffi::c_char,
    pub home: *mut ::core::ffi::c_char,
    pub listen_address_domain: fpm_address_domain,
    pub listening_socket: ::core::ffi::c_int,
    pub set_uid: uid_t,
    pub set_gid: gid_t,
    pub set_user: *mut ::core::ffi::c_char,
    pub socket_uid: uid_t,
    pub socket_gid: gid_t,
    pub socket_mode: ::core::ffi::c_int,
    pub children: *mut fpm_child_s,
    pub running_children: ::core::ffi::c_int,
    pub idle_spawn_rate: ::core::ffi::c_int,
    pub warn_max_children: ::core::ffi::c_int,
    pub scoreboard: *mut fpm_scoreboard_s,
    pub log_fd: ::core::ffi::c_int,
    pub limit_extensions: *mut *mut ::core::ffi::c_char,
    pub ondemand_event: *mut fpm_event_s,
    pub socket_event_set: ::core::ffi::c_int,
}
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
pub const ZLOG_ERROR: C2RustUnnamed_0 = 4;
pub const ZLOG_WARNING: C2RustUnnamed_0 = 3;
pub const ZLOG_NOTICE: C2RustUnnamed_0 = 2;
pub const ZLOG_DEBUG: C2RustUnnamed_0 = 1;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_0 = 5;
pub const __NFDBITS: ::core::ffi::c_int = 8 as ::core::ffi::c_int
    * ::core::mem::size_of::<__fd_mask>() as ::core::ffi::c_int;
pub const RLIM_INFINITY: __rlim_t = -(1 as ::core::ffi::c_int) as __rlim_t;
pub const PR_SET_DUMPABLE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const FPM_EXIT_OK: ::core::ffi::c_int = EX_OK;
pub const FPM_EXIT_SOFTWARE: ::core::ffi::c_int = EX_SOFTWARE;
#[no_mangle]
pub static mut fpm_pagesize: size_t = 0;
#[inline]
unsafe extern "C" fn fpm_unix_is_id(mut name: *const ::core::ffi::c_char) -> bool {
    return strlen(name)
        == strspn(name, b"0123456789\0" as *const u8 as *const ::core::ffi::c_char)
            as size_t;
}
unsafe extern "C" fn fpm_unix_parse_uid(
    mut wp: *mut fpm_worker_pool_s,
    mut name: *const ::core::ffi::c_char,
    mut uid: *mut uid_t,
) -> bool {
    let mut sentinel: uintmax_t = -(1 as ::core::ffi::c_int) as uid_t as uintmax_t;
    let mut max: uintmax_t = if -(1 as ::core::ffi::c_int) as uid_t
        > 0 as ::core::ffi::c_int as uid_t
    {
        -(1 as ::core::ffi::c_int) as uid_t as uintmax_t
    } else {
        ((1 as uintmax_t)
            << (::core::mem::size_of::<uid_t>() as usize)
                .wrapping_mul(CHAR_BIT as usize)
                .wrapping_sub(1 as usize))
            .wrapping_sub(1 as uintmax_t)
    };
    *__errno_location() = 0 as ::core::ffi::c_int;
    let mut value: uintmax_t = strtoumax(
        name,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    );
    if *__errno_location() == ERANGE || value > max || value == sentinel {
        zlog_ex(
            b"fpm_unix_parse_uid\0" as *const u8 as *const ::core::ffi::c_char,
            69 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[pool %s] user ID '%s' is out of range\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).name,
            name,
        );
        return false_0 != 0;
    }
    *uid = value as uid_t;
    return true_0 != 0;
}
unsafe extern "C" fn fpm_unix_parse_gid(
    mut wp: *mut fpm_worker_pool_s,
    mut name: *const ::core::ffi::c_char,
    mut gid: *mut gid_t,
) -> bool {
    let mut sentinel: uintmax_t = -(1 as ::core::ffi::c_int) as gid_t as uintmax_t;
    let mut max: uintmax_t = if -(1 as ::core::ffi::c_int) as gid_t
        > 0 as ::core::ffi::c_int as gid_t
    {
        -(1 as ::core::ffi::c_int) as gid_t as uintmax_t
    } else {
        ((1 as uintmax_t)
            << (::core::mem::size_of::<gid_t>() as usize)
                .wrapping_mul(CHAR_BIT as usize)
                .wrapping_sub(1 as usize))
            .wrapping_sub(1 as uintmax_t)
    };
    *__errno_location() = 0 as ::core::ffi::c_int;
    let mut value: uintmax_t = strtoumax(
        name,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    );
    if *__errno_location() == ERANGE || value > max || value == sentinel {
        zlog_ex(
            b"fpm_unix_parse_gid\0" as *const u8 as *const ::core::ffi::c_char,
            87 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[pool %s] group ID '%s' is out of range\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).name,
            name,
        );
        return false_0 != 0;
    }
    *gid = value as gid_t;
    return true_0 != 0;
}
unsafe extern "C" fn fpm_unix_get_passwd(
    mut wp: *mut fpm_worker_pool_s,
    mut name: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
) -> *mut passwd {
    let mut pwd: *mut passwd = getpwnam(name);
    if php_zend_type_core::ptr_is_absent(pwd.is_null()) {
        zlog_ex(
            b"fpm_unix_get_passwd\0" as *const u8 as *const ::core::ffi::c_char,
            99 as ::core::ffi::c_int,
            flags,
            b"[pool %s] cannot get uid for user '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).name,
            name,
        );
        return ::core::ptr::null_mut::<passwd>();
    }
    return pwd;
}
#[inline]
unsafe extern "C" fn fpm_unix_check_listen_address(
    mut wp: *mut fpm_worker_pool_s,
    mut address: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
) -> bool {
    if (*wp).listen_address_domain as ::core::ffi::c_uint
        != FPM_AF_UNIX as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return true_0 != 0;
    }
    let mut test_socket: sockaddr_un = sockaddr_un {
        sun_family: 0,
        sun_path: [0; 108],
    };
    let mut address_length: size_t = strlen(address);
    let mut socket_length: size_t = ::core::mem::size_of::<[::core::ffi::c_char; 108]>()
        as size_t;
    if address_length < socket_length {
        return true_0 != 0;
    }
    zlog_ex(
        b"fpm_unix_check_listen_address\0" as *const u8 as *const ::core::ffi::c_char,
        128 as ::core::ffi::c_int,
        flags,
        b"[pool %s] cannot bind to UNIX socket '%s' as path is too long (found length: %zu, maximal length: %zu)\0"
            as *const u8 as *const ::core::ffi::c_char,
        (*(*wp).config).name,
        address,
        address_length,
        socket_length,
    );
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn fpm_unix_check_passwd(
    mut wp: *mut fpm_worker_pool_s,
    mut name: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
) -> bool {
    if php_zend_type_core::ptr_is_absent(name.is_null()) || *name == 0 {
        return true_0 != 0;
    }
    if fpm_unix_is_id(name) {
        let mut uid: uid_t = 0;
        return fpm_unix_parse_uid(wp, name, &raw mut uid);
    }
    return !fpm_unix_get_passwd(wp, name, flags).is_null();
}
unsafe extern "C" fn fpm_unix_get_group(
    mut wp: *mut fpm_worker_pool_s,
    mut name: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
) -> *mut group {
    let mut group: *mut group = getgrnam(name);
    if php_zend_type_core::ptr_is_absent(group.is_null()) {
        zlog_ex(
            b"fpm_unix_get_group\0" as *const u8 as *const ::core::ffi::c_char,
            149 as ::core::ffi::c_int,
            flags,
            b"[pool %s] cannot get gid for group '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).name,
            name,
        );
        return ::core::ptr::null_mut::<group>();
    }
    return group;
}
#[inline]
unsafe extern "C" fn fpm_unix_check_group(
    mut wp: *mut fpm_worker_pool_s,
    mut name: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
) -> bool {
    if php_zend_type_core::ptr_is_absent(name.is_null()) || *name == 0 {
        return true_0 != 0;
    }
    if fpm_unix_is_id(name) {
        let mut gid: gid_t = 0;
        return fpm_unix_parse_gid(wp, name, &raw mut gid);
    }
    return !fpm_unix_get_group(wp, name, flags).is_null();
}
#[no_mangle]
pub unsafe extern "C" fn fpm_unix_test_config(mut wp: *mut fpm_worker_pool_s) -> bool {
    let mut config: *mut fpm_worker_pool_config_s = (*wp).config;
    return fpm_unix_check_passwd(wp, (*config).user, ZLOG_ERROR as ::core::ffi::c_int)
        as ::core::ffi::c_int != 0
        && fpm_unix_check_group(wp, (*config).group, ZLOG_ERROR as ::core::ffi::c_int)
            as ::core::ffi::c_int != 0
        && fpm_unix_check_listen_address(
            wp,
            (*config).listen_address,
            ZLOG_ERROR as ::core::ffi::c_int | ZLOG_HAVE_ERRNO,
        ) as ::core::ffi::c_int != 0
        && fpm_unix_check_passwd(
            wp,
            (*config).listen_owner,
            ZLOG_ERROR as ::core::ffi::c_int | ZLOG_HAVE_ERRNO,
        ) as ::core::ffi::c_int != 0
        && fpm_unix_check_group(
            wp,
            (*config).listen_group,
            ZLOG_ERROR as ::core::ffi::c_int | ZLOG_HAVE_ERRNO,
        ) as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_unix_resolve_socket_permissions(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    let mut c: *mut fpm_worker_pool_config_s = (*wp).config;
    (*wp).socket_uid = -(1 as ::core::ffi::c_int) as uid_t;
    (*wp).socket_gid = -(1 as ::core::ffi::c_int) as gid_t;
    (*wp).socket_mode = 0o660 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(c.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*c).listen_mode.is_null()) && *(*c).listen_mode as ::core::ffi::c_int != 0 {
        (*wp).socket_mode = strtoul(
            (*c).listen_mode,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            8 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*c).listen_owner.is_null()) && *(*c).listen_owner as ::core::ffi::c_int != 0 {
        if fpm_unix_is_id((*c).listen_owner) {
            if !fpm_unix_parse_uid(wp, (*c).listen_owner, &raw mut (*wp).socket_uid) {
                return -(1 as ::core::ffi::c_int);
            }
        } else {
            let mut pwd: *mut passwd = ::core::ptr::null_mut::<passwd>();
            pwd = fpm_unix_get_passwd(
                wp,
                (*c).listen_owner,
                ZLOG_ERROR as ::core::ffi::c_int | ZLOG_HAVE_ERRNO,
            );
            if php_zend_type_core::ptr_is_absent(pwd.is_null()) {
                return -(1 as ::core::ffi::c_int);
            }
            (*wp).socket_uid = (*pwd).pw_uid as uid_t;
            (*wp).socket_gid = (*pwd).pw_gid as gid_t;
        }
    }
    if php_zend_type_core::ptr_is_present((*c).listen_group.is_null()) && *(*c).listen_group as ::core::ffi::c_int != 0 {
        if fpm_unix_is_id((*c).listen_group) {
            if !fpm_unix_parse_gid(wp, (*c).listen_group, &raw mut (*wp).socket_gid) {
                return -(1 as ::core::ffi::c_int);
            }
        } else {
            let mut grp: *mut group = ::core::ptr::null_mut::<group>();
            grp = fpm_unix_get_group(
                wp,
                (*c).listen_group,
                ZLOG_ERROR as ::core::ffi::c_int | ZLOG_HAVE_ERRNO,
            );
            if php_zend_type_core::ptr_is_absent(grp.is_null()) {
                return -(1 as ::core::ffi::c_int);
            }
            (*wp).socket_gid = (*grp).gr_gid as gid_t;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_unix_set_socket_permissions(
    mut wp: *mut fpm_worker_pool_s,
    mut path: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if (*wp).socket_uid != -(1 as ::core::ffi::c_int) as uid_t
        || (*wp).socket_gid != -(1 as ::core::ffi::c_int) as gid_t
    {
        if 0 as ::core::ffi::c_int
            > chown(path, (*wp).socket_uid as __uid_t, (*wp).socket_gid as __gid_t)
        {
            zlog_ex(
                b"fpm_unix_set_socket_permissions\0" as *const u8
                    as *const ::core::ffi::c_char,
                387 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"[pool %s] failed to chown() the socket '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
                (*(*wp).config).listen_address,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_unix_free_socket_permissions(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_unix_conf_wp(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    let mut pwd: *mut passwd = ::core::ptr::null_mut::<passwd>();
    let mut is_root: ::core::ffi::c_int = (geteuid() == 0) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(is_root) {
        if !(*(*wp).config).user.is_null()
            && *(*(*wp).config).user as ::core::ffi::c_int != 0
        {
            if fpm_unix_is_id((*(*wp).config).user) {
                if !fpm_unix_parse_uid(
                    wp,
                    (*(*wp).config).user,
                    &raw mut (*wp).set_uid,
                ) {
                    return -(1 as ::core::ffi::c_int);
                }
                pwd = getpwuid((*wp).set_uid as __uid_t);
                if php_zend_type_core::ptr_is_present(pwd.is_null()) {
                    (*wp).set_gid = (*pwd).pw_gid as gid_t;
                    (*wp).set_user = strdup((*pwd).pw_name);
                }
            } else {
                let mut pwd_0: *mut passwd = ::core::ptr::null_mut::<passwd>();
                pwd_0 = fpm_unix_get_passwd(
                    wp,
                    (*(*wp).config).user,
                    ZLOG_ERROR as ::core::ffi::c_int,
                );
                if php_zend_type_core::ptr_is_absent(pwd_0.is_null()) {
                    return -(1 as ::core::ffi::c_int);
                }
                (*wp).set_uid = (*pwd_0).pw_uid as uid_t;
                (*wp).set_gid = (*pwd_0).pw_gid as gid_t;
                (*wp).user = strdup((*pwd_0).pw_name);
                (*wp).home = strdup((*pwd_0).pw_dir);
            }
        }
        if !(*(*wp).config).group.is_null()
            && *(*(*wp).config).group as ::core::ffi::c_int != 0
        {
            if fpm_unix_is_id((*(*wp).config).group) {
                if !fpm_unix_parse_gid(
                    wp,
                    (*(*wp).config).group,
                    &raw mut (*wp).set_gid,
                ) {
                    return -(1 as ::core::ffi::c_int);
                }
            } else {
                let mut grp: *mut group = ::core::ptr::null_mut::<group>();
                grp = fpm_unix_get_group(
                    wp,
                    (*(*wp).config).group,
                    ZLOG_ERROR as ::core::ffi::c_int,
                );
                if php_zend_type_core::ptr_is_absent(grp.is_null()) {
                    return -(1 as ::core::ffi::c_int);
                }
                (*wp).set_gid = (*grp).gr_gid as gid_t;
            }
        }
        if php_zend_type_core::value_is_zero(fpm_globals.run_as_root) {
            if php_zend_type_core::value_is_zero((*wp).set_uid) || php_zend_type_core::value_is_zero((*wp).set_gid) {
                zlog_ex(
                    b"fpm_unix_conf_wp\0" as *const u8 as *const ::core::ffi::c_char,
                    456 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] please specify user and group other than root\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
    } else {
        if !(*(*wp).config).user.is_null()
            && *(*(*wp).config).user as ::core::ffi::c_int != 0
        {
            zlog_ex(
                b"fpm_unix_conf_wp\0" as *const u8 as *const ::core::ffi::c_char,
                462 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"[pool %s] 'user' directive is ignored when FPM is not running as root\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
        }
        if !(*(*wp).config).group.is_null()
            && *(*(*wp).config).group as ::core::ffi::c_int != 0
        {
            zlog_ex(
                b"fpm_unix_conf_wp\0" as *const u8 as *const ::core::ffi::c_char,
                465 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"[pool %s] 'group' directive is ignored when FPM is not running as root\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
        }
        if !(*(*wp).config).chroot.is_null()
            && *(*(*wp).config).chroot as ::core::ffi::c_int != 0
        {
            zlog_ex(
                b"fpm_unix_conf_wp\0" as *const u8 as *const ::core::ffi::c_char,
                468 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"[pool %s] 'chroot' directive is ignored when FPM is not running as root\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
        }
        if (*(*wp).config).process_priority != 64 as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_unix_conf_wp\0" as *const u8 as *const ::core::ffi::c_char,
                471 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"[pool %s] 'process.priority' directive is ignored when FPM is not running as root\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
        }
        pwd = getpwuid(getuid());
        if php_zend_type_core::ptr_is_present(pwd.is_null()) {
            (*wp).user = strdup((*pwd).pw_name);
            (*wp).home = strdup((*pwd).pw_dir);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_unix_init_child(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    let mut is_root: ::core::ffi::c_int = (geteuid() == 0) as ::core::ffi::c_int;
    let mut made_chroot: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*(*wp).config).rlimit_files != 0 {
        let mut r: rlimit = rlimit { rlim_cur: 0, rlim_max: 0 };
        r.rlim_cur = (*(*wp).config).rlimit_files as rlim_t;
        r.rlim_max = r.rlim_cur;
        if 0 as ::core::ffi::c_int > setrlimit(RLIMIT_NOFILE, &raw mut r) {
            zlog_ex(
                b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                496 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"[pool %s] failed to set rlimit_files for this pool. Please check your system limits or decrease rlimit_files. setrlimit(RLIMIT_NOFILE, %d)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
                (*(*wp).config).rlimit_files,
            );
        }
    }
    if (*(*wp).config).rlimit_core != 0 {
        let mut r_0: rlimit = rlimit { rlim_cur: 0, rlim_max: 0 };
        r_0.rlim_cur = if (*(*wp).config).rlimit_core == -(1 as ::core::ffi::c_int) {
            RLIM_INFINITY
        } else {
            (*(*wp).config).rlimit_core as rlim_t
        };
        r_0.rlim_max = r_0.rlim_cur;
        if 0 as ::core::ffi::c_int > setrlimit(RLIMIT_CORE, &raw mut r_0) {
            zlog_ex(
                b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                506 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"[pool %s] failed to set rlimit_core for this pool. Please check your system limits or decrease rlimit_core. setrlimit(RLIMIT_CORE, %d)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
                (*(*wp).config).rlimit_core,
            );
        }
    }
    if php_zend_type_core::value_is_nonzero(is_root) && !(*(*wp).config).chroot.is_null()
        && *(*(*wp).config).chroot as ::core::ffi::c_int != 0
    {
        if 0 as ::core::ffi::c_int > chroot((*(*wp).config).chroot) {
            zlog_ex(
                b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                512 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"[pool %s] failed to chroot(%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
                (*(*wp).config).chroot,
            );
            return -(1 as ::core::ffi::c_int);
        }
        made_chroot = 1 as ::core::ffi::c_int;
    }
    if !(*(*wp).config).chdir.is_null()
        && *(*(*wp).config).chdir as ::core::ffi::c_int != 0
    {
        if 0 as ::core::ffi::c_int > chdir((*(*wp).config).chdir) {
            zlog_ex(
                b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                520 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"[pool %s] failed to chdir(%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
                (*(*wp).config).chdir,
            );
            return -(1 as ::core::ffi::c_int);
        }
    } else if php_zend_type_core::value_is_nonzero(made_chroot) {
        if 0 as ::core::ffi::c_int
            > chdir(b"/\0" as *const u8 as *const ::core::ffi::c_char)
        {
            zlog_ex(
                b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                525 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"[pool %s] failed to chdir(/)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
        }
    }
    if php_zend_type_core::value_is_nonzero(is_root) {
        if (*(*wp).config).process_priority != 64 as ::core::ffi::c_int {
            if setpriority(PRIO_PROCESS, 0 as id_t, (*(*wp).config).process_priority)
                < 0 as ::core::ffi::c_int
            {
                zlog_ex(
                    b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                    533 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"[pool %s] Unable to set priority for this new process\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if php_zend_type_core::value_is_nonzero((*wp).set_gid) {
            if 0 as ::core::ffi::c_int > setgid((*wp).set_gid as __gid_t) {
                zlog_ex(
                    b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                    540 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"[pool %s] failed to setgid(%lu)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*wp).set_gid as uintmax_t,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if php_zend_type_core::value_is_nonzero((*wp).set_uid) {
            if 0 as ::core::ffi::c_int
                > initgroups(
                    (if php_zend_type_core::ptr_is_present((*wp).set_user.is_null()) {
                        (*wp).set_user
                    } else {
                        (*(*wp).config).user
                    }),
                    (*wp).set_gid as __gid_t,
                )
            {
                zlog_ex(
                    b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                    546 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"[pool %s] failed to initgroups(%s, %lu)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).user,
                    (*wp).set_gid as uintmax_t,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if 0 as ::core::ffi::c_int > setuid((*wp).set_uid as __uid_t) {
                zlog_ex(
                    b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                    550 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"[pool %s] failed to setuid(%lu)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*wp).set_uid as uintmax_t,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    if (*(*wp).config).process_dumpable != 0 {
        let mut dumpable: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        if php_zend_type_core::value_is_nonzero(dumpable)
            && 0 as ::core::ffi::c_int
                > prctl(
                    PR_SET_DUMPABLE,
                    1 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                )
        {
            zlog_ex(
                b"fpm_unix_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                566 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"[pool %s] failed to prctl(PR_SET_DUMPABLE)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
        }
    }
    if 0 as ::core::ffi::c_int > fpm_clock_init() {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_unix_init_main() -> ::core::ffi::c_int {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut is_root: ::core::ffi::c_int = (geteuid() == 0) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(fpm_global_config.rlimit_files) {
        let mut r: rlimit = rlimit { rlim_cur: 0, rlim_max: 0 };
        r.rlim_cur = fpm_global_config.rlimit_files as rlim_t;
        r.rlim_max = r.rlim_cur;
        if 0 as ::core::ffi::c_int > setrlimit(RLIMIT_NOFILE, &raw mut r) {
            zlog_ex(
                b"fpm_unix_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                639 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"failed to set rlimit_files for this pool. Please check your system limits or decrease rlimit_files. setrlimit(RLIMIT_NOFILE, %d)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fpm_global_config.rlimit_files,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::value_is_nonzero(fpm_global_config.rlimit_core) {
        let mut r_0: rlimit = rlimit { rlim_cur: 0, rlim_max: 0 };
        r_0.rlim_cur = if fpm_global_config.rlimit_core == -(1 as ::core::ffi::c_int) {
            RLIM_INFINITY
        } else {
            fpm_global_config.rlimit_core as rlim_t
        };
        r_0.rlim_max = r_0.rlim_cur;
        if 0 as ::core::ffi::c_int > setrlimit(RLIMIT_CORE, &raw mut r_0) {
            zlog_ex(
                b"fpm_unix_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                650 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"failed to set rlimit_core for this pool. Please check your system limits or decrease rlimit_core. setrlimit(RLIMIT_CORE, %d)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fpm_global_config.rlimit_core,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    fpm_pagesize = getpagesize() as size_t;
    if php_zend_type_core::value_is_nonzero(fpm_global_config.daemonize) {
        let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
        let mut rfds: fd_set = fd_set { fds_bits: [0; 16] };
        let mut ret: ::core::ffi::c_int = 0;
        if pipe(&raw mut fpm_globals.send_config_pipe as *mut ::core::ffi::c_int)
            == -(1 as ::core::ffi::c_int)
        {
            zlog_ex(
                b"fpm_unix_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                674 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"failed to create pipe\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        let mut pid: pid_t = fork() as pid_t;
        match pid {
            -1 => {
                zlog_ex(
                    b"fpm_unix_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                    683 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"failed to daemonize\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            0 => {
                close(fpm_globals.send_config_pipe[0 as ::core::ffi::c_int as usize]);
            }
            _ => {
                close(fpm_globals.send_config_pipe[1 as ::core::ffi::c_int as usize]);
                let mut __i: ::core::ffi::c_uint = 0;
                let mut __arr: *mut fd_set = &raw mut rfds;
                __i = 0 as ::core::ffi::c_uint;
                while (__i as usize)
                    < (::core::mem::size_of::<fd_set>() as usize)
                        .wrapping_div(::core::mem::size_of::<__fd_mask>() as usize)
                {
                    (*__arr).fds_bits[__i as usize] = 0 as __fd_mask;
                    __i = __i.wrapping_add(1);
                }
                rfds
                    .fds_bits[(fpm_globals
                    .send_config_pipe[0 as ::core::ffi::c_int as usize] / __NFDBITS)
                    as usize]
                    |= ((1 as ::core::ffi::c_ulong)
                        << fpm_globals.send_config_pipe[0 as ::core::ffi::c_int as usize]
                            % __NFDBITS) as __fd_mask;
                tv.tv_sec = 10 as __time_t;
                tv.tv_usec = 0 as __suseconds_t;
                zlog_ex(
                    b"fpm_unix_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                    704 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"The calling process is waiting for the master process to ping via fd=%d\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fpm_globals.send_config_pipe[0 as ::core::ffi::c_int as usize],
                );
                ret = select(
                    fpm_globals.send_config_pipe[0 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int,
                    &raw mut rfds,
                    ::core::ptr::null_mut::<fd_set>(),
                    ::core::ptr::null_mut::<fd_set>(),
                    &raw mut tv,
                );
                if ret == -(1 as ::core::ffi::c_int) {
                    zlog_ex(
                        b"fpm_unix_init_main\0" as *const u8
                            as *const ::core::ffi::c_char,
                        707 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                        b"failed to select\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(FPM_EXIT_SOFTWARE);
                }
                if php_zend_type_core::value_is_nonzero(ret) {
                    let mut readval: ::core::ffi::c_int = 0;
                    ret = read(
                        fpm_globals.send_config_pipe[0 as ::core::ffi::c_int as usize],
                        &raw mut readval as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    ) as ::core::ffi::c_int;
                    if ret == -(1 as ::core::ffi::c_int) {
                        zlog_ex(
                            b"fpm_unix_init_main\0" as *const u8
                                as *const ::core::ffi::c_char,
                            714 as ::core::ffi::c_int,
                            ZLOG_ERROR as ::core::ffi::c_int
                                | 0x100 as ::core::ffi::c_int,
                            b"failed to read from pipe\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        exit(FPM_EXIT_SOFTWARE);
                    }
                    if ret == 0 as ::core::ffi::c_int {
                        zlog_ex(
                            b"fpm_unix_init_main\0" as *const u8
                                as *const ::core::ffi::c_char,
                            719 as ::core::ffi::c_int,
                            ZLOG_ERROR as ::core::ffi::c_int,
                            b"no data have been read from pipe\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        exit(FPM_EXIT_SOFTWARE);
                    } else if readval == 1 as ::core::ffi::c_int {
                        zlog_ex(
                            b"fpm_unix_init_main\0" as *const u8
                                as *const ::core::ffi::c_char,
                            723 as ::core::ffi::c_int,
                            ZLOG_DEBUG as ::core::ffi::c_int,
                            b"I received a valid acknowledge from the master process, I can exit without error\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fpm_cleanups_run(FPM_CLEANUP_PARENT_EXIT as ::core::ffi::c_int);
                        exit(FPM_EXIT_OK);
                    } else {
                        zlog_ex(
                            b"fpm_unix_init_main\0" as *const u8
                                as *const ::core::ffi::c_char,
                            727 as ::core::ffi::c_int,
                            ZLOG_DEBUG as ::core::ffi::c_int,
                            b"The master process returned an error !\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        exit(FPM_EXIT_SOFTWARE);
                    }
                } else {
                    zlog_ex(
                        b"fpm_unix_init_main\0" as *const u8
                            as *const ::core::ffi::c_char,
                        732 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int,
                        b"the master process didn't send back its status (via the pipe to the calling process)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(FPM_EXIT_SOFTWARE);
                }
            }
        }
    }
    setsid();
    if 0 as ::core::ffi::c_int > fpm_clock_init() {
        return -(1 as ::core::ffi::c_int);
    }
    if fpm_global_config.process_priority != 64 as ::core::ffi::c_int {
        if php_zend_type_core::value_is_nonzero(is_root) {
            if setpriority(PRIO_PROCESS, 0 as id_t, fpm_global_config.process_priority)
                < 0 as ::core::ffi::c_int
            {
                zlog_ex(
                    b"fpm_unix_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                    748 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"Unable to set priority for the master process\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
        } else {
            zlog_ex(
                b"fpm_unix_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                752 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"'process.priority' directive is ignored when FPM is not running as root\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    fpm_globals.parent_pid = getpid() as pid_t;
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if 0 as ::core::ffi::c_int > fpm_unix_conf_wp(wp) {
            return -(1 as ::core::ffi::c_int);
        }
        wp = (*wp).next;
    }
    return 0 as ::core::ffi::c_int;
}
pub const ZLOG_HAVE_ERRNO: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const CHAR_BIT: ::core::ffi::c_int = __CHAR_BIT__;
pub const EX_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EX_SOFTWARE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const __CHAR_BIT__: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
