use php_zend_helpers::core_api2::{zlog_ex};
use php_zend_helpers::sys::{__errno_location};
// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
unsafe extern "C" {
    fn ptrace(__request: __ptrace_request, ...) -> ::core::ffi::c_long;
}
pub type __pid_t = ::core::ffi::c_int;
pub type pid_t = __pid_t;
pub type __ptrace_request = ::core::ffi::c_uint;



























pub const PTRACE_DETACH: __ptrace_request = 17;
pub const PTRACE_ATTACH: __ptrace_request = 16;











pub const PTRACE_PEEKDATA: __ptrace_request = 2;


pub const ZLOG_ERROR: C2RustUnnamed = 4;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed = 5;
pub const ZLOG_WARNING: C2RustUnnamed = 3;
pub const ZLOG_NOTICE: C2RustUnnamed = 2;
pub const ZLOG_DEBUG: C2RustUnnamed = 1;
static traced_pid: php_zend_helpers::SyncCell<pid_t> = php_zend_helpers::SyncCell::new(0);
#[no_mangle]
pub fn fpm_trace_signal(mut pid: pid_t) -> ::core::ffi::c_int {
    unsafe {
    if 0 as ::core::ffi::c_long
        > ptrace(PTRACE_ATTACH, pid, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int)
    {
        zlog_ex(
            b"fpm_trace_signal\0" as *const u8 as *const ::core::ffi::c_char,
            30 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to ptrace(ATTACH) child %d\0" as *const u8
                as *const ::core::ffi::c_char,
            pid,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
    }
}
pub fn fpm_trace_ready(mut pid: pid_t) -> ::core::ffi::c_int {
    traced_pid.set(pid);
    return 0 as ::core::ffi::c_int;
    }
pub fn fpm_trace_close(mut pid: pid_t) -> ::core::ffi::c_int {
    unsafe {
    if 0 as ::core::ffi::c_long
        > ptrace(
            PTRACE_DETACH,
            pid,
            1 as ::core::ffi::c_int as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
        )
    {
        zlog_ex(
            b"fpm_trace_close\0" as *const u8 as *const ::core::ffi::c_char,
            47 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to ptrace(DETACH) child %d\0" as *const u8
                as *const ::core::ffi::c_char,
            pid,
        );
        return -(1 as ::core::ffi::c_int);
    }
    traced_pid.set(0 as ::core::ffi::c_int as pid_t);
    return 0 as ::core::ffi::c_int;
    }
}
pub fn fpm_trace_get_long(
    mut addr: ::core::ffi::c_long,
    mut data: *mut ::core::ffi::c_long,
) -> ::core::ffi::c_int {
    unsafe {
    *__errno_location() = 0 as ::core::ffi::c_int;
    *data = ptrace(
        PTRACE_PEEKDATA,
        traced_pid.get(),
        addr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
    );
    if *__errno_location() != 0 {
        zlog_ex(
            b"fpm_trace_get_long\0" as *const u8 as *const ::core::ffi::c_char,
            73 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to ptrace(PEEKDATA) pid %d\0" as *const u8
                as *const ::core::ffi::c_char,
            traced_pid.get(),
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
    }
}
