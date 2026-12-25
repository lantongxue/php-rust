// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn socket(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn socketpair(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
        __fds: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sigemptyset(__set: *mut sigset_t) -> ::core::ffi::c_int;
    fn sigfillset(__set: *mut sigset_t) -> ::core::ffi::c_int;
    fn sigaddset(
        __set: *mut sigset_t,
        __signo: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sigprocmask(
        __how: ::core::ffi::c_int,
        __set: *const sigset_t,
        __oset: *mut sigset_t,
    ) -> ::core::ffi::c_int;
    fn sigaction(
        __sig: ::core::ffi::c_int,
        __act: *const sigaction,
        __oact: *mut sigaction,
    ) -> ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn write(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ssize_t;
    fn getpid() -> __pid_t;
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    static mut fpm_globals: fpm_globals_s;
    fn zend_signal_init();
    fn fpm_php_soft_quit();
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type sigset_t = __sigset_t;
pub type __socket_type = ::core::ffi::c_uint;
pub const SOCK_NONBLOCK: __socket_type = 2048;
pub const SOCK_CLOEXEC: __socket_type = 524288;
pub const SOCK_PACKET: __socket_type = 10;
pub const SOCK_DCCP: __socket_type = 6;
pub const SOCK_SEQPACKET: __socket_type = 5;
pub const SOCK_RDM: __socket_type = 4;
pub const SOCK_RAW: __socket_type = 3;
pub const SOCK_DGRAM: __socket_type = 2;
pub const SOCK_STREAM: __socket_type = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
}
pub type __sigval_t = sigval;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_8,
    pub _timer: C2RustUnnamed_7,
    pub _rt: C2RustUnnamed_6,
    pub _sigchld: C2RustUnnamed_5,
    pub _sigfault: C2RustUnnamed_2,
    pub _sigpoll: C2RustUnnamed_1,
    pub _sigsys: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub _addr_bnd: C2RustUnnamed_4,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_5 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_6 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigaction {
    pub __sigaction_handler: C2RustUnnamed_9,
    pub sa_mask: __sigset_t,
    pub sa_flags: ::core::ffi::c_int,
    pub sa_restorer: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_9 {
    pub sa_handler: __sighandler_t,
    pub sa_sigaction: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut siginfo_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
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
pub const ZLOG_ERROR: C2RustUnnamed_10 = 4;
pub const ZLOG_DEBUG: C2RustUnnamed_10 = 1;
pub const ZLOG_WARNING: C2RustUnnamed_10 = 3;
pub type C2RustUnnamed_10 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_10 = 5;
pub const ZLOG_NOTICE: C2RustUnnamed_10 = 2;
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
pub const NSIG: ::core::ffi::c_int = _NSIG;
pub const SA_RESTART: ::core::ffi::c_int = 0x10000000 as ::core::ffi::c_int;
pub const SIG_BLOCK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SIG_UNBLOCK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const O_NONBLOCK: ::core::ffi::c_int = 0o4000 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const F_GETFL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const F_SETFL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn fd_set_blocked(
    mut fd: ::core::ffi::c_int,
    mut blocked: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut flags: ::core::ffi::c_int = fcntl(fd, F_GETFL);
    if flags < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_nonzero(blocked) {
        flags &= !O_NONBLOCK;
    } else {
        flags |= O_NONBLOCK;
    }
    return fcntl(fd, F_SETFL, flags);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const SIG_DFL: __sighandler_t = None;
pub const SIGINT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SIGTERM: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const SIGQUIT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const _NSIG: ::core::ffi::c_int = __SIGRTMAX + 1 as ::core::ffi::c_int;
pub const SIGCHLD: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const SIGUSR1: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const SIGUSR2: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const __SIGRTMAX: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
static mut sp: [::core::ffi::c_int; 2] = [0; 2];
static mut block_sigset: sigset_t = __sigset_t { __val: [0; 16] };
static mut child_block_sigset: sigset_t = __sigset_t { __val: [0; 16] };
#[no_mangle]
pub static mut fpm_signal_names: [*const ::core::ffi::c_char; 66] = [
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"SIGHUP\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGINT\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGQUIT\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGILL\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGTRAP\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGABRT\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGBUS\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGFPE\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGKILL\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGUSR1\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGSEGV\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGUSR2\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGPIPE\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGALRM\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGTERM\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"SIGCHLD\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGCONT\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGSTOP\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGTSTP\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGTTIN\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGTTOU\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGURG\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGXCPU\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGXFSZ\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGVTALRM\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGPROF\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGWINCH\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGIO\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGPWR\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIGSYS\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
];
unsafe extern "C" fn sig_soft_quit(mut signo: ::core::ffi::c_int) {
    let mut saved_errno: ::core::ffi::c_int = *__errno_location();
    close(fpm_globals.listening_socket);
    if 0 as ::core::ffi::c_int
        > socket(AF_UNIX, SOCK_STREAM as ::core::ffi::c_int, 0 as ::core::ffi::c_int)
    {
        zlog_ex(
            b"sig_soft_quit\0" as *const u8 as *const ::core::ffi::c_char,
            149 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to create a new socket\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    fpm_php_soft_quit();
    *__errno_location() = saved_errno;
}
unsafe extern "C" fn sig_handler(mut signo: ::core::ffi::c_int) {
    static mut sig_chars: [::core::ffi::c_char; 66] = [
        0,
        0,
        'I' as i32 as ::core::ffi::c_char,
        'Q' as i32 as ::core::ffi::c_char,
        0,
        0,
        0,
        0,
        0,
        0,
        '1' as i32 as ::core::ffi::c_char,
        0,
        '2' as i32 as ::core::ffi::c_char,
        0,
        0,
        'T' as i32 as ::core::ffi::c_char,
        0,
        'C' as i32 as ::core::ffi::c_char,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut s: ::core::ffi::c_char = 0;
    let mut saved_errno: ::core::ffi::c_int = 0;
    if fpm_globals.parent_pid != getpid() {
        return;
    }
    saved_errno = *__errno_location();
    s = sig_chars[signo as usize];
    ({
        let mut __x: ssize_t = write(
            sp[1 as ::core::ffi::c_int as usize],
            &raw mut s as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        ) as ssize_t;
    });
    *__errno_location() = saved_errno;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_signals_init_main() -> ::core::ffi::c_int {
    let mut act: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    if 0 as ::core::ffi::c_int
        > socketpair(
            AF_UNIX,
            SOCK_STREAM as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            &raw mut sp as *mut ::core::ffi::c_int,
        )
    {
        zlog_ex(
            b"fpm_signals_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            190 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to init signals: socketpair()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int
        > fd_set_blocked(sp[0 as ::core::ffi::c_int as usize], 0 as ::core::ffi::c_int)
        || 0 as ::core::ffi::c_int
            > fd_set_blocked(
                sp[1 as ::core::ffi::c_int as usize],
                0 as ::core::ffi::c_int,
            )
    {
        zlog_ex(
            b"fpm_signals_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            195 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to init signals: fd_set_blocked()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int
        > fcntl(sp[0 as ::core::ffi::c_int as usize], F_SETFD, FD_CLOEXEC)
        || 0 as ::core::ffi::c_int
            > fcntl(sp[1 as ::core::ffi::c_int as usize], F_SETFD, FD_CLOEXEC)
    {
        zlog_ex(
            b"fpm_signals_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            200 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to init signals: fcntl(F_SETFD, FD_CLOEXEC)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    memset(
        &raw mut act as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sigaction>() as size_t,
    );
    act.__sigaction_handler.sa_handler = Some(
        sig_handler as unsafe extern "C" fn(::core::ffi::c_int) -> (),
    ) as __sighandler_t;
    sigfillset(&raw mut act.sa_mask);
    if 0 as ::core::ffi::c_int
        > sigaction(SIGTERM, &raw mut act, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGINT, &raw mut act, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGUSR1, &raw mut act, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGUSR2, &raw mut act, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGCHLD, &raw mut act, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGQUIT, &raw mut act, ::core::ptr::null_mut::<sigaction>())
    {
        zlog_ex(
            b"fpm_signals_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            215 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to init signals: sigaction()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    zlog_ex(
        b"fpm_signals_init_main\0" as *const u8 as *const ::core::ffi::c_char,
        219 as ::core::ffi::c_int,
        ZLOG_DEBUG as ::core::ffi::c_int,
        b"Unblocking all signals\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if 0 as ::core::ffi::c_int > fpm_signals_unblock() {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_signals_init_child() -> ::core::ffi::c_int {
    let mut act: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    let mut act_dfl: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    memset(
        &raw mut act as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sigaction>() as size_t,
    );
    memset(
        &raw mut act_dfl as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sigaction>() as size_t,
    );
    act.__sigaction_handler.sa_handler = Some(
        sig_soft_quit as unsafe extern "C" fn(::core::ffi::c_int) -> (),
    ) as __sighandler_t;
    act.sa_flags |= SA_RESTART;
    act_dfl.__sigaction_handler.sa_handler = SIG_DFL;
    close(sp[0 as ::core::ffi::c_int as usize]);
    close(sp[1 as ::core::ffi::c_int as usize]);
    if 0 as ::core::ffi::c_int
        > sigaction(SIGTERM, &raw mut act_dfl, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGINT, &raw mut act_dfl, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGUSR1, &raw mut act_dfl, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGUSR2, &raw mut act_dfl, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGCHLD, &raw mut act_dfl, ::core::ptr::null_mut::<sigaction>())
        || 0 as ::core::ffi::c_int
            > sigaction(SIGQUIT, &raw mut act, ::core::ptr::null_mut::<sigaction>())
    {
        zlog_ex(
            b"fpm_signals_init_child\0" as *const u8 as *const ::core::ffi::c_char,
            248 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to init child signals: sigaction()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    zend_signal_init();
    if 0 as ::core::ffi::c_int > fpm_signals_unblock() {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_signals_get_fd() -> ::core::ffi::c_int {
    return sp[0 as ::core::ffi::c_int as usize];
}
#[no_mangle]
pub unsafe extern "C" fn fpm_signals_init_mask() -> ::core::ffi::c_int {
    static mut init_signal_array: [::core::ffi::c_int; 3] = [SIGUSR1, SIGUSR2, SIGCHLD];
    let mut size: size_t = (::core::mem::size_of::<[::core::ffi::c_int; 3]>() as size_t)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as size_t);
    let mut i: size_t = 0 as size_t;
    if 0 as ::core::ffi::c_int > sigemptyset(&raw mut block_sigset)
        || 0 as ::core::ffi::c_int > sigemptyset(&raw mut child_block_sigset)
    {
        zlog_ex(
            b"fpm_signals_init_mask\0" as *const u8 as *const ::core::ffi::c_char,
            275 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to prepare signal block mask: sigemptyset()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    i = 0 as size_t;
    while i < size {
        let mut sig_i: ::core::ffi::c_int = init_signal_array[i as usize];
        if 0 as ::core::ffi::c_int > sigaddset(&raw mut block_sigset, sig_i)
            || 0 as ::core::ffi::c_int > sigaddset(&raw mut child_block_sigset, sig_i)
        {
            if sig_i <= NSIG && !fpm_signal_names[sig_i as usize].is_null() {
                zlog_ex(
                    b"fpm_signals_init_mask\0" as *const u8
                        as *const ::core::ffi::c_char,
                    284 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"failed to prepare signal block mask: sigaddset(%s)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    fpm_signal_names[sig_i as usize],
                );
            } else {
                zlog_ex(
                    b"fpm_signals_init_mask\0" as *const u8
                        as *const ::core::ffi::c_char,
                    286 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"failed to prepare signal block mask: sigaddset(%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    sig_i,
                );
            }
            return -(1 as ::core::ffi::c_int);
        }
        i = i.wrapping_add(1);
    }
    if 0 as ::core::ffi::c_int > sigaddset(&raw mut child_block_sigset, SIGTERM)
        || 0 as ::core::ffi::c_int > sigaddset(&raw mut child_block_sigset, SIGQUIT)
    {
        zlog_ex(
            b"fpm_signals_init_mask\0" as *const u8 as *const ::core::ffi::c_char,
            293 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to prepare child signal block mask: sigaddset()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_signals_block() -> ::core::ffi::c_int {
    if 0 as ::core::ffi::c_int
        > sigprocmask(
            SIG_BLOCK,
            &raw mut block_sigset,
            ::core::ptr::null_mut::<sigset_t>(),
        )
    {
        zlog_ex(
            b"fpm_signals_block\0" as *const u8 as *const ::core::ffi::c_char,
            302 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to block signals\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_signals_child_block() -> ::core::ffi::c_int {
    if 0 as ::core::ffi::c_int
        > sigprocmask(
            SIG_BLOCK,
            &raw mut child_block_sigset,
            ::core::ptr::null_mut::<sigset_t>(),
        )
    {
        zlog_ex(
            b"fpm_signals_child_block\0" as *const u8 as *const ::core::ffi::c_char,
            311 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to block child signals\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_signals_unblock() -> ::core::ffi::c_int {
    let mut all_signals: sigset_t = __sigset_t { __val: [0; 16] };
    sigfillset(&raw mut all_signals);
    if 0 as ::core::ffi::c_int
        > sigprocmask(
            SIG_UNBLOCK,
            &raw mut all_signals,
            ::core::ptr::null_mut::<sigset_t>(),
        )
    {
        zlog_ex(
            b"fpm_signals_unblock\0" as *const u8 as *const ::core::ffi::c_char,
            324 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to unblock signals\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
