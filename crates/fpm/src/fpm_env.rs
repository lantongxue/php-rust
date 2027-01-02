use php_zend_helpers::OffsetFromExt as _;
use crate::fpm_worker_pool::fpm_worker_all_pools;
// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
use crate::fpm::fpm_globals;
use php_zend_helpers::sys::{environ};
use php_zend_core::zend_alloc::_efree;
use php_zend_core::zend::zend_spprintf;
use crate::fpm_cleanup::fpm_cleanup_add;


use php_zend_helpers::sys::{setenv, strncpy};
use php_zend_helpers::sys::{free, getenv, malloc, memset, strcmp, strdup, strlen};
pub type fpm_event_s = php_zend_layout::FpmEventSV2;
pub type fpm_scoreboard_s = php_zend_layout::FpmScoreboardSV2;
pub type fpm_child_s = php_zend_layout::NominalFpmChild<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_scoreboard_s, php_zend_layout::ZlogStreamBuffer>;
unsafe extern "C" {
    fn clearenv() -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type key_value_s = php_zend_layout::KeyValueS;
pub type fpm_worker_pool_config_s = php_zend_layout::FpmWorkerPoolConfigS<key_value_s>;
pub type fpm_worker_pool_s = php_zend_layout::FpmWorkerPoolSV2<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_child_s, fpm_scoreboard_s, fpm_event_s>;
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
pub type fpm_globals_s = php_zend_layout::FpmGlobalsS<pid_t>;
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed = 4;
pub type C2RustUnnamed = ::core::ffi::c_int;
pub const FPM_CLEANUP_ALL: C2RustUnnamed = -1;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed = 14;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed = 8;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed = 2;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed = 1;
static fpm_env_argv: php_zend_helpers::SyncCell<*mut *mut ::core::ffi::c_char> = php_zend_helpers::SyncCell::new(::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char);
static fpm_env_argv_len: php_zend_helpers::SyncCell<size_t> = php_zend_helpers::SyncCell::new(0 as size_t);
pub fn fpm_env_setproctitle(mut title: *mut ::core::ffi::c_char) {
    unsafe {
    let mut prefixlen: size_t = strlen(SETPROCTITLE_PREFIX.as_ptr());
    if php_zend_type_core::ptr_is_present(fpm_env_argv.get().is_null()) && fpm_env_argv_len.get() > prefixlen.wrapping_add(3 as size_t)
    {
        memset(
            *fpm_env_argv.get().offset(0 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            fpm_env_argv_len.get(),
        );
        strncpy(
            *fpm_env_argv.get().offset(0 as ::core::ffi::c_int as isize),
            SETPROCTITLE_PREFIX.as_ptr(),
            fpm_env_argv_len.get().wrapping_sub(2 as size_t),
        );
        strncpy(
            (*fpm_env_argv.get().offset(0 as ::core::ffi::c_int as isize))
                .offset(prefixlen as isize),
            title,
            fpm_env_argv_len.get().wrapping_sub(prefixlen).wrapping_sub(2 as size_t),
        );
        let ref mut fresh0 = *fpm_env_argv.get().offset(1 as ::core::ffi::c_int as isize);
        *fresh0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    }
}
#[no_mangle]
pub extern "C" fn fpm_env_init_child(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    unsafe {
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
}
fn fpm_env_conf_wp(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    unsafe {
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
}
fn fpm_env_cleanup(
    mut which: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    unsafe {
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
}
#[no_mangle]
pub extern "C" fn fpm_env_init_main() -> ::core::ffi::c_int {
    unsafe {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut title: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    wp = fpm_worker_all_pools.get() as *mut _;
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
    while i < (*fpm_globals.as_ptr()).argc {
        if php_zend_type_core::ptr_is_absent(first.is_null()) {
            first = *(*fpm_globals.as_ptr()).argv.offset(i as isize);
        }
        if php_zend_type_core::ptr_is_absent(last.is_null())
            || *(*fpm_globals.as_ptr()).argv.offset(i as isize)
                == last.offset(1 as ::core::ffi::c_int as isize)
        {
            last = (*(*fpm_globals.as_ptr()).argv.offset(i as isize))
                .offset(strlen(*(*fpm_globals.as_ptr()).argv.offset(i as isize)) as isize);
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
    fpm_env_argv_len.set(last.c_offset_from(first) as ::core::ffi::c_long as size_t);
    fpm_env_argv.set((*fpm_globals.as_ptr()).argv);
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
                       ,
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
        (*fpm_globals.as_ptr()).config,
    );
    fpm_env_setproctitle(title);
    _efree(title as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
    }
}
pub const SETPROCTITLE_PREFIX: [::core::ffi::c_char; 10] = { const __S: &[u8; 10] = b"php-fpm: \0"; let mut __a = [0 as ::core::ffi::c_char; 10]; let mut __i = 0usize; while __i < 10 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a };
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
