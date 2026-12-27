extern "C" {
    fn sigemptyset(__set: *mut sigset_t) -> ::core::ffi::c_int;
    fn sigfillset(__set: *mut sigset_t) -> ::core::ffi::c_int;
    fn zend_sigaction(
        signo: ::core::ffi::c_int,
        act: *const sigaction,
        oldact: *mut sigaction,
    );
}
pub type __uint32_t = u32;
pub type __uid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __sigset_t = php_zend_layout::Sigset;
pub type sigset_t = __sigset_t;
pub type sigval = php_zend_layout::Sigval;
pub type __sigval_t = sigval;
pub type siginfo_t = php_zend_layout::Siginfo<C2RustUnnamed>;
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
pub type C2RustUnnamed_3 = php_zend_layout::C2rustunnamed3V2<C2RustUnnamed_4, __uint32_t>;
pub type C2RustUnnamed_4 = php_zend_layout::C2rustunnamed4;
pub type C2RustUnnamed_5 = php_zend_layout::C2rustunnamed5<__pid_t, __uid_t, __clock_t>;
pub type C2RustUnnamed_6 = php_zend_layout::C2rustunnamed6<__pid_t, __uid_t, __sigval_t>;
pub type C2RustUnnamed_7 = php_zend_layout::C2rustunnamed7<__sigval_t>;
pub type C2RustUnnamed_8 = php_zend_layout::C2rustunnamed8<__pid_t, __uid_t>;
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
pub type sigaction = php_zend_layout::Sigaction<C2RustUnnamed_9, __sigset_t>;
pub type C2RustUnnamed_9 = php_zend_layout::C2rustunnamed9<__sighandler_t, siginfo_t>;
pub type Sigfunc = unsafe extern "C" fn(
    ::core::ffi::c_int,
    *mut siginfo_t,
    *mut ::core::ffi::c_void,
) -> ();
pub const SA_SIGINFO: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SA_ONSTACK: ::core::ffi::c_int = 0x8000000 as ::core::ffi::c_int;
pub const SA_RESTART: ::core::ffi::c_int = 0x10000000 as ::core::ffi::c_int;
pub const SA_INTERRUPT: ::core::ffi::c_int = 0x20000000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_signal4(
    mut signo: ::core::ffi::c_int,
    mut func: Option<Sigfunc>,
    mut restart: ::core::ffi::c_int,
    mut mask_all: ::core::ffi::c_int,
) -> Option<Sigfunc> {
    let mut act: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    let mut oact: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    act.__sigaction_handler.sa_sigaction = func
        as Option<
            unsafe extern "C" fn(
                ::core::ffi::c_int,
                *mut siginfo_t,
                *mut ::core::ffi::c_void,
            ) -> (),
        >;
    if php_zend_type_core::value_is_nonzero(mask_all) {
        sigfillset(&raw mut act.sa_mask);
    } else {
        sigemptyset(&raw mut act.sa_mask);
    }
    act.sa_flags = SA_ONSTACK;
    act.sa_flags |= SA_SIGINFO;
    if php_zend_type_core::value_is_zero(restart) {
        act.sa_flags |= SA_INTERRUPT;
    } else {
        act.sa_flags |= SA_RESTART;
    }
    zend_sigaction(signo, &raw mut act, &raw mut oact);
    return oact.__sigaction_handler.sa_sigaction as Option<Sigfunc>;
}
#[no_mangle]
pub unsafe extern "C" fn php_signal(
    mut signo: ::core::ffi::c_int,
    mut func: Option<Sigfunc>,
    mut restart: ::core::ffi::c_int,
) -> Option<Sigfunc> {
    return php_signal4(signo, func, restart, 0 as ::core::ffi::c_int);
}
