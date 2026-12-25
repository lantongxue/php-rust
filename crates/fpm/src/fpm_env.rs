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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn setenv(
        __name: *const ::core::ffi::c_char,
        __value: *const ::core::ffi::c_char,
        __replace: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn clearenv() -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    static mut environ: *mut *mut ::core::ffi::c_char;
    static mut fpm_worker_all_pools: *mut fpm_worker_pool_s;
    static mut fpm_globals: fpm_globals_s;
    fn fpm_cleanup_add(
        type_0: ::core::ffi::c_int,
        cleanup: Option<
            unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
        >,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct key_value_s {
    pub next: *mut key_value_s,
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_char,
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
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed = 4;
pub type C2RustUnnamed = ::core::ffi::c_int;
pub const FPM_CLEANUP_ALL: C2RustUnnamed = -1;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed = 14;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed = 8;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed = 2;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed = 1;
static mut fpm_env_argv: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut fpm_env_argv_len: size_t = 0 as size_t;
#[no_mangle]
pub unsafe extern "C" fn fpm_env_setproctitle(mut title: *mut ::core::ffi::c_char) {
    let mut prefixlen: size_t = strlen(SETPROCTITLE_PREFIX.as_ptr());
    if php_zend_type_core::ptr_is_present(fpm_env_argv.is_null()) && fpm_env_argv_len > prefixlen.wrapping_add(3 as size_t)
    {
        memset(
            *fpm_env_argv.offset(0 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            fpm_env_argv_len,
        );
        strncpy(
            *fpm_env_argv.offset(0 as ::core::ffi::c_int as isize),
            SETPROCTITLE_PREFIX.as_ptr(),
            fpm_env_argv_len.wrapping_sub(2 as size_t),
        );
        strncpy(
            (*fpm_env_argv.offset(0 as ::core::ffi::c_int as isize))
                .offset(prefixlen as isize),
            title,
            fpm_env_argv_len.wrapping_sub(prefixlen).wrapping_sub(2 as size_t),
        );
        let ref mut fresh0 = *fpm_env_argv.offset(1 as ::core::ffi::c_int as isize);
        *fresh0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn fpm_env_init_child(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    let mut kv: *mut key_value_s = ::core::ptr::null_mut::<key_value_s>();
    let mut title: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    zend_spprintf(
        &raw mut title,
        0 as size_t,
        b"pool %s\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*wp).config).name,
    );
    fpm_env_setproctitle(title);
    _efree(title as *mut ::core::ffi::c_void);
    if (*(*wp).config).clear_env != 0 {
        clearenv();
    }
    kv = (*(*wp).config).env;
    while php_zend_type_core::ptr_is_present(kv.is_null()) {
        setenv((*kv).key, (*kv).value, 1 as ::core::ffi::c_int);
        kv = (*kv).next;
    }
    if php_zend_type_core::ptr_is_present((*wp).user.is_null()) {
        setenv(
            b"USER\0" as *const u8 as *const ::core::ffi::c_char,
            (*wp).user,
            1 as ::core::ffi::c_int,
        );
    }
    if php_zend_type_core::ptr_is_present((*wp).home.is_null()) {
        setenv(
            b"HOME\0" as *const u8 as *const ::core::ffi::c_char,
            (*wp).home,
            1 as ::core::ffi::c_int,
        );
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_env_conf_wp(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    let mut kv: *mut key_value_s = ::core::ptr::null_mut::<key_value_s>();
    kv = (*(*wp).config).env;
    while php_zend_type_core::ptr_is_present(kv.is_null()) {
        if *(*kv).value as ::core::ffi::c_int == '$' as i32 {
            let mut value: *mut ::core::ffi::c_char = getenv(
                (*kv).value.offset(1 as ::core::ffi::c_int as isize),
            );
            if php_zend_type_core::ptr_is_absent(value.is_null()) {
                value = b"\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            free((*kv).value as *mut ::core::ffi::c_void);
            (*kv).value = strdup(value);
        }
        if strcmp((*kv).key, b"USER\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            free((*wp).user as *mut ::core::ffi::c_void);
            (*wp).user = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if strcmp((*kv).key, b"HOME\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            free((*wp).home as *mut ::core::ffi::c_void);
            (*wp).home = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        kv = (*kv).next;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_env_cleanup(
    mut which: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut allocated_environ: *mut *mut ::core::ffi::c_char = environ;
    if php_zend_type_core::ptr_is_present(allocated_environ.is_null()) {
        environ = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        while !(*allocated_environ.offset(i as isize)).is_null() {
            free(*allocated_environ.offset(i as isize) as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free(allocated_environ as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn fpm_env_init_main() -> ::core::ffi::c_int {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut title: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if 0 as ::core::ffi::c_int > fpm_env_conf_wp(wp) {
            return -(1 as ::core::ffi::c_int);
        }
        wp = (*wp).next;
    }
    let mut i: ::core::ffi::c_int = 0;
    let mut first: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut last: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    i = 0 as ::core::ffi::c_int;
    while i < fpm_globals.argc {
        if php_zend_type_core::ptr_is_absent(first.is_null()) {
            first = *fpm_globals.argv.offset(i as isize);
        }
        if php_zend_type_core::ptr_is_absent(last.is_null())
            || *fpm_globals.argv.offset(i as isize)
                == last.offset(1 as ::core::ffi::c_int as isize)
        {
            last = (*fpm_globals.argv.offset(i as isize))
                .offset(strlen(*fpm_globals.argv.offset(i as isize)) as isize);
        }
        i += 1;
    }
    if php_zend_type_core::ptr_is_present(environ.is_null()) {
        i = 0 as ::core::ffi::c_int;
        while !(*environ.offset(i as isize)).is_null() {
            if php_zend_type_core::ptr_is_absent(first.is_null()) {
                first = *environ.offset(i as isize);
            }
            if php_zend_type_core::ptr_is_absent(last.is_null())
                || *environ.offset(i as isize)
                    == last.offset(1 as ::core::ffi::c_int as isize)
            {
                last = (*environ.offset(i as isize))
                    .offset(strlen(*environ.offset(i as isize)) as isize);
            }
            i += 1;
        }
    }
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(last.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    fpm_env_argv_len = last.offset_from(first) as ::core::ffi::c_long as size_t;
    fpm_env_argv = fpm_globals.argv;
    if php_zend_type_core::ptr_is_present(environ.is_null()) {
        let mut new_environ: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            *mut ::core::ffi::c_char,
        >();
        let mut env_nb: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        while !(*environ.offset(env_nb as isize)).is_null() {
            env_nb = env_nb.wrapping_add(1);
        }
        if 0 as ::core::ffi::c_int
            > fpm_cleanup_add(
                FPM_CLEANUP_PARENT_EXIT_MAIN as ::core::ffi::c_int,
                Some(
                    fpm_env_cleanup
                        as unsafe extern "C" fn(
                            ::core::ffi::c_int,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
            )
        {
            return -(1 as ::core::ffi::c_int);
        }
        new_environ = malloc(
            ((1 as ::core::ffi::c_uint).wrapping_add(env_nb) as size_t)
                .wrapping_mul(
                    ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                ),
        ) as *mut *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(new_environ.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        let ref mut fresh1 = *new_environ.offset(env_nb as isize);
        *fresh1 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        while env_nb > 0 as ::core::ffi::c_uint {
            env_nb = env_nb.wrapping_sub(1);
            let ref mut fresh2 = *new_environ.offset(env_nb as isize);
            *fresh2 = strdup(*environ.offset(env_nb as isize));
        }
        environ = new_environ;
    }
    zend_spprintf(
        &raw mut title,
        0 as size_t,
        b"master process (%s)\0" as *const u8 as *const ::core::ffi::c_char,
        fpm_globals.config,
    );
    fpm_env_setproctitle(title);
    _efree(title as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
pub const SETPROCTITLE_PREFIX: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"php-fpm: \0")
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
