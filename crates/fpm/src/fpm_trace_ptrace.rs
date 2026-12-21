// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn ptrace(__request: __ptrace_request, ...) -> ::core::ffi::c_long;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
}
pub type __pid_t = ::core::ffi::c_int;
pub type pid_t = __pid_t;
pub type __ptrace_request = ::core::ffi::c_uint;
pub const PTRACE_GET_SYSCALL_USER_DISPATCH_CONFIG: __ptrace_request = 16913;
pub const PTRACE_SET_SYSCALL_USER_DISPATCH_CONFIG: __ptrace_request = 16912;
pub const PTRACE_GET_RSEQ_CONFIGURATION: __ptrace_request = 16911;
pub const PTRACE_GET_SYSCALL_INFO: __ptrace_request = 16910;
pub const PTRACE_SECCOMP_GET_METADATA: __ptrace_request = 16909;
pub const PTRACE_SECCOMP_GET_FILTER: __ptrace_request = 16908;
pub const PTRACE_SETSIGMASK: __ptrace_request = 16907;
pub const PTRACE_GETSIGMASK: __ptrace_request = 16906;
pub const PTRACE_PEEKSIGINFO: __ptrace_request = 16905;
pub const PTRACE_LISTEN: __ptrace_request = 16904;
pub const PTRACE_INTERRUPT: __ptrace_request = 16903;
pub const PTRACE_SEIZE: __ptrace_request = 16902;
pub const PTRACE_SETREGSET: __ptrace_request = 16901;
pub const PTRACE_GETREGSET: __ptrace_request = 16900;
pub const PTRACE_SETSIGINFO: __ptrace_request = 16899;
pub const PTRACE_GETSIGINFO: __ptrace_request = 16898;
pub const PTRACE_GETEVENTMSG: __ptrace_request = 16897;
pub const PTRACE_SETOPTIONS: __ptrace_request = 16896;
pub const PTRACE_SINGLEBLOCK: __ptrace_request = 33;
pub const PTRACE_SYSEMU_SINGLESTEP: __ptrace_request = 32;
pub const PTRACE_SYSEMU: __ptrace_request = 31;
pub const PTRACE_ARCH_PRCTL: __ptrace_request = 30;
pub const PTRACE_SET_THREAD_AREA: __ptrace_request = 26;
pub const PTRACE_GET_THREAD_AREA: __ptrace_request = 25;
pub const PTRACE_SYSCALL: __ptrace_request = 24;
pub const PTRACE_SETFPXREGS: __ptrace_request = 19;
pub const PTRACE_GETFPXREGS: __ptrace_request = 18;
pub const PTRACE_DETACH: __ptrace_request = 17;
pub const PTRACE_ATTACH: __ptrace_request = 16;
pub const PTRACE_SETFPREGS: __ptrace_request = 15;
pub const PTRACE_GETFPREGS: __ptrace_request = 14;
pub const PTRACE_SETREGS: __ptrace_request = 13;
pub const PTRACE_GETREGS: __ptrace_request = 12;
pub const PTRACE_SINGLESTEP: __ptrace_request = 9;
pub const PTRACE_KILL: __ptrace_request = 8;
pub const PTRACE_CONT: __ptrace_request = 7;
pub const PTRACE_POKEUSER: __ptrace_request = 6;
pub const PTRACE_POKEDATA: __ptrace_request = 5;
pub const PTRACE_POKETEXT: __ptrace_request = 4;
pub const PTRACE_PEEKUSER: __ptrace_request = 3;
pub const PTRACE_PEEKDATA: __ptrace_request = 2;
pub const PTRACE_PEEKTEXT: __ptrace_request = 1;
pub const PTRACE_TRACEME: __ptrace_request = 0;
pub const ZLOG_ERROR: C2RustUnnamed = 4;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed = 5;
pub const ZLOG_WARNING: C2RustUnnamed = 3;
pub const ZLOG_NOTICE: C2RustUnnamed = 2;
pub const ZLOG_DEBUG: C2RustUnnamed = 1;
static mut traced_pid: pid_t = 0;
#[no_mangle]
pub unsafe extern "C" fn fpm_trace_signal(mut pid: pid_t) -> ::core::ffi::c_int {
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
#[no_mangle]
pub unsafe extern "C" fn fpm_trace_ready(mut pid: pid_t) -> ::core::ffi::c_int {
    traced_pid = pid;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_trace_close(mut pid: pid_t) -> ::core::ffi::c_int {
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
    traced_pid = 0 as ::core::ffi::c_int as pid_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_trace_get_long(
    mut addr: ::core::ffi::c_long,
    mut data: *mut ::core::ffi::c_long,
) -> ::core::ffi::c_int {
    *__errno_location() = 0 as ::core::ffi::c_int;
    *data = ptrace(
        PTRACE_PEEKDATA,
        traced_pid,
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
            traced_pid,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
