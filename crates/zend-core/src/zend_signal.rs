use crate::zend::zend_error;
use php_zend_helpers::sys::{__errno_location, getpid, kill, memcpy, memset, sigemptyset};
use php_zend_helpers::core_api::{zend_error_noreturn};
unsafe extern "C" {
    fn sigfillset(__set: *mut sigset_t) -> ::core::ffi::c_int;
    fn sigaddset(__set: *mut sigset_t, __signo: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sigdelset(__set: *mut sigset_t, __signo: ::core::ffi::c_int) -> ::core::ffi::c_int;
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
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __sigset_t = php_zend_layout::Sigset;
pub type sigset_t = __sigset_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type __sigval_t = sigval;
pub type sigval = php_zend_layout::Sigval;
pub type siginfo_t = php_zend_layout::Siginfo<C2RustUnnamed>;
pub type C2RustUnnamed = php_zend_layout::C2rustunnamedV5<C2RustUnnamed_8, C2RustUnnamed_7, C2RustUnnamed_6, C2RustUnnamed_5, C2RustUnnamed_2, C2RustUnnamed_1, C2RustUnnamed_0>;
pub type C2RustUnnamed_0 = php_zend_layout::C2rustunnamed0V7;
pub type C2RustUnnamed_1 = php_zend_layout::C2rustunnamed1V6;
pub type C2RustUnnamed_2 = php_zend_layout::C2rustunnamed2V3<C2RustUnnamed_3>;
pub type C2RustUnnamed_3 = php_zend_layout::C2rustunnamed3V2<C2RustUnnamed_4, __uint32_t>;
pub type C2RustUnnamed_4 = php_zend_layout::C2rustunnamed4;
pub type C2RustUnnamed_5 = php_zend_layout::C2rustunnamed5<__pid_t, __uid_t, __clock_t>;
pub type C2RustUnnamed_6 = php_zend_layout::C2rustunnamed6<__pid_t, __uid_t, __sigval_t>;
pub type C2RustUnnamed_7 = php_zend_layout::C2rustunnamed7<__sigval_t>;
pub type C2RustUnnamed_8 = php_zend_layout::C2rustunnamed8<__pid_t, __uid_t>;
pub type __sighandler_t = php_zend_layout::SighandlerT;
pub type sigaction = php_zend_layout::Sigaction<C2RustUnnamed_9, __sigset_t>;
pub type C2RustUnnamed_9 = php_zend_layout::C2rustunnamed9<__sighandler_t, siginfo_t>;
pub type _zend_signal_entry_t = php_zend_layout::ZendSignalEntry;
pub type zend_signal_entry_t = _zend_signal_entry_t;
pub type _zend_signal_t = php_zend_layout::ZendSignal<siginfo_t>;
pub type zend_signal_t = _zend_signal_t;
pub type _zend_signal_queue_t = php_zend_layout::ZendSignalQueue<zend_signal_t>;
pub type zend_signal_queue_t = _zend_signal_queue_t;
pub type _zend_signal_globals_t = php_zend_layout::ZendSignalGlobals<zend_signal_entry_t, zend_signal_queue_t>;
pub type zend_signal_globals_t = _zend_signal_globals_t;
pub const SA_SIGINFO: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SA_ONSTACK: ::core::ffi::c_int = 0x8000000 as ::core::ffi::c_int;
pub const SA_NODEFER: ::core::ffi::c_int = 0x40000000 as ::core::ffi::c_int;
pub const SA_RESETHAND: ::core::ffi::c_uint = 0x80000000 as ::core::ffi::c_uint;
pub const NSIG: ::core::ffi::c_int = _NSIG;
pub static zend_signal_globals: php_zend_helpers::SyncCell<zend_signal_globals_t> = php_zend_helpers::SyncCell::new(_zend_signal_globals_t {
    depth: 0,
    blocked: 0,
    running: 0,
    active: 0,
    check: false,
    reset: false,
    handlers: [_zend_signal_entry_t {
        flags: 0,
        handler: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    }; 65],
    pstorage: [_zend_signal_queue_t {
        zend_signal: _zend_signal_t {
            signo: 0,
            siginfo: ::core::ptr::null::<siginfo_t>() as *mut siginfo_t,
            context: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        },
        next: ::core::ptr::null::<_zend_signal_queue_t>() as *mut _zend_signal_queue_t,
    }; 64],
    phead: ::core::ptr::null::<zend_signal_queue_t>() as *mut zend_signal_queue_t,
    ptail: ::core::ptr::null::<zend_signal_queue_t>() as *mut zend_signal_queue_t,
    pavail: ::core::ptr::null::<zend_signal_queue_t>() as *mut zend_signal_queue_t,
});
pub const TIMEOUT_SIG: ::core::ffi::c_int = SIGPROF;
static zend_sigs: [::core::ffi::c_int; 7] = [
    TIMEOUT_SIG,
    SIGHUP,
    SIGINT,
    SIGQUIT,
    SIGTERM,
    SIGUSR1,
    SIGUSR2,
];
pub const SA_FLAGS_MASK: ::core::ffi::c_uint = !(SA_NODEFER as ::core::ffi::c_uint | SA_RESETHAND);
static global_orig_handlers: php_zend_helpers::SyncCell<[zend_signal_entry_t; 65]> = php_zend_helpers::SyncCell::new([_zend_signal_entry_t {
    flags: 0,
    handler: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
}; 65]);
static global_sigmask: php_zend_helpers::SyncCell<sigset_t> = php_zend_helpers::SyncCell::new(__sigset_t { __val: [0; 16] });
fn zend_signal_handler_defer(
    mut signo: ::core::ffi::c_int,
    mut siginfo: *mut siginfo_t,
    mut context: *mut ::core::ffi::c_void,
) {
    unsafe {
    let mut errno_save: ::core::ffi::c_int = *__errno_location();
    let mut queue: *mut zend_signal_queue_t = ::core::ptr::null_mut::<zend_signal_queue_t>();
    let mut qtmp: *mut zend_signal_queue_t = ::core::ptr::null_mut::<zend_signal_queue_t>();
    if (crate::zend_type_core::value_is_nonzero((*zend_signal_globals.as_ptr()).active)) {
        if ((*zend_signal_globals.as_ptr()).depth == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            if (crate::zend_type_core::value_is_nonzero((*zend_signal_globals.as_ptr()).blocked))
            {
                (*zend_signal_globals.as_ptr()).blocked = 0 as ::core::ffi::c_int;
            }
            if ((*zend_signal_globals.as_ptr()).running == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                (*zend_signal_globals.as_ptr()).running = 1 as ::core::ffi::c_int;
                zend_signal_handler(signo, siginfo, context);
                queue = (*zend_signal_globals.as_ptr()).phead;
                (*zend_signal_globals.as_ptr()).phead = ::core::ptr::null_mut::<zend_signal_queue_t>();
                while crate::zend_type_core::ptr_is_present(queue.is_null()) {
                    zend_signal_handler(
                        (*queue).zend_signal.signo,
                        (*queue).zend_signal.siginfo,
                        (*queue).zend_signal.context,
                    );
                    qtmp = (*queue).next as *mut zend_signal_queue_t;
                    (*queue).next = (*zend_signal_globals.as_ptr()).pavail as *mut _zend_signal_queue_t;
                    (*queue).zend_signal.signo = 0 as ::core::ffi::c_int;
                    (*zend_signal_globals.as_ptr()).pavail = queue;
                    queue = qtmp;
                }
                (*zend_signal_globals.as_ptr()).running = 0 as ::core::ffi::c_int;
            }
        } else {
            (*zend_signal_globals.as_ptr()).blocked = 1 as ::core::ffi::c_int;
            queue = (*zend_signal_globals.as_ptr()).pavail;
            if crate::zend_type_core::ptr_is_present(queue.is_null()) {
                (*zend_signal_globals.as_ptr()).pavail = (*queue).next as *mut zend_signal_queue_t;
                (*queue).zend_signal.signo = signo;
                (*queue).zend_signal.siginfo = siginfo;
                (*queue).zend_signal.context = context;
                (*queue).next = ::core::ptr::null_mut::<_zend_signal_queue_t>();
                if crate::zend_type_core::ptr_is_present((*zend_signal_globals.as_ptr()).phead.is_null()) && crate::zend_type_core::ptr_is_present((*zend_signal_globals.as_ptr()).ptail.is_null()) {
                    (*(*zend_signal_globals.as_ptr()).ptail).next = queue as *mut _zend_signal_queue_t;
                } else {
                    (*zend_signal_globals.as_ptr()).phead = queue;
                }
                (*zend_signal_globals.as_ptr()).ptail = queue;
            }
        }
    } else {
        zend_signal_handler(signo, siginfo, context);
    }
    *__errno_location() = errno_save;
    }
}
pub fn zend_signal_handler_unblock() {
    unsafe {
    let mut queue: *mut zend_signal_queue_t = ::core::ptr::null_mut::<zend_signal_queue_t>();
    let mut zend_signal_0: zend_signal_t = _zend_signal_t {
        signo: 0,
        siginfo: ::core::ptr::null::<siginfo_t>() as *mut siginfo_t,
        context: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    };
    if (crate::zend_type_core::value_is_nonzero((*zend_signal_globals.as_ptr()).active)) {
        let mut oldmask: sigset_t = __sigset_t { __val: [0; 16] };
        sigprocmask(
            0 as ::core::ffi::c_int,
            global_sigmask.as_ptr(),
            &raw mut oldmask,
        );
        queue = (*zend_signal_globals.as_ptr()).phead;
        (*zend_signal_globals.as_ptr()).phead = (*queue).next as *mut zend_signal_queue_t;
        zend_signal_0 = (*queue).zend_signal;
        (*queue).next = (*zend_signal_globals.as_ptr()).pavail as *mut _zend_signal_queue_t;
        (*queue).zend_signal.signo = 0 as ::core::ffi::c_int;
        (*zend_signal_globals.as_ptr()).pavail = queue;
        zend_signal_handler_defer(
            zend_signal_0.signo,
            zend_signal_0.siginfo,
            zend_signal_0.context,
        );
        sigprocmask(
            2 as ::core::ffi::c_int,
            &raw mut oldmask,
            ::core::ptr::null_mut::<sigset_t>(),
        );
    }
    }
}
fn zend_signal_handler(
    mut signo: ::core::ffi::c_int,
    mut siginfo: *mut siginfo_t,
    mut context: *mut ::core::ffi::c_void,
) {
    unsafe {
    let mut errno_save: ::core::ffi::c_int = *__errno_location();
    let mut sa: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    let mut sigset: sigset_t = __sigset_t { __val: [0; 16] };
    let mut p_sig: zend_signal_entry_t = _zend_signal_entry_t {
        flags: 0,
        handler: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    };
    p_sig = (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize];
    if crate::zend_type_core::ptr_is_absent(p_sig.handler.is_null()) {
        if sigaction(signo, ::core::ptr::null::<sigaction>(), &raw mut sa)
            == 0 as ::core::ffi::c_int
        {
            sa.__sigaction_handler.sa_handler = SIG_DFL;
            sigemptyset(&raw mut sa.sa_mask);
            sigemptyset(&raw mut sigset);
            sigaddset(&raw mut sigset, signo);
            if sigaction(signo, &raw mut sa, ::core::ptr::null_mut::<sigaction>())
                == 0 as ::core::ffi::c_int
            {
                sigprocmask(
                    1 as ::core::ffi::c_int,
                    &raw mut sigset,
                    ::core::ptr::null_mut::<sigset_t>(),
                );
                kill(getpid(), signo);
            }
        }
    } else if p_sig.handler
        != ::core::mem::transmute::<__sighandler_t, *mut ::core::ffi::c_void>(
            ::core::mem::transmute::<::libc::intptr_t, __sighandler_t>(
                1 as ::core::ffi::c_int as ::libc::intptr_t,
            ),
        )
    {
        if crate::zend_type_core::flags_any_set(p_sig.flags, SA_SIGINFO) {
            if crate::zend_type_core::flags_any_set(p_sig.flags as ::core::ffi::c_uint, SA_RESETHAND) {
                (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].flags =
                    0 as ::core::ffi::c_int;
                (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].handler =
                    ::core::mem::transmute::<__sighandler_t, *mut ::core::ffi::c_void>(SIG_DFL);
            }
            Some(
                ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    php_zend_layout::OptRustFn3<::core::ffi::c_int, *mut siginfo_t, *mut ::core::ffi::c_void, ()>,
                >(p_sig.handler)
                .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(signo, siginfo, context);
        } else {
            Some(
                ::core::mem::transmute::<
                    *mut ::core::ffi::c_void,
                    php_zend_layout::OptRustFn1<::core::ffi::c_int, ()>,
                >(p_sig.handler)
                .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(signo);
        }
    }
    *__errno_location() = errno_save;
    }
}
pub fn zend_sigaction(
    mut signo: ::core::ffi::c_int,
    mut act: *const sigaction,
    mut oldact: *mut sigaction,
) {
    unsafe {
    let mut sa: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    let mut sigset: sigset_t = __sigset_t { __val: [0; 16] };
    if crate::zend_type_core::ptr_is_present(oldact.is_null()) {
        (*oldact).sa_flags =
            (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].flags;
        (*oldact).__sigaction_handler.sa_handler =
            ::core::mem::transmute::<*mut ::core::ffi::c_void, __sighandler_t>(
                (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].handler,
            );
        (*oldact).sa_mask = global_sigmask.get() as __sigset_t;
    }
    if crate::zend_type_core::ptr_is_present(act.is_null()) {
        (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].flags =
            (*act).sa_flags;
        if crate::zend_type_core::flags_any_set((*act).sa_flags, SA_SIGINFO) {
            (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].handler =
                ::core::mem::transmute::<
                    php_zend_layout::OptRustFn3<::core::ffi::c_int, *mut siginfo_t, *mut ::core::ffi::c_void, ()>,
                    *mut ::core::ffi::c_void,
                >((*act).__sigaction_handler.sa_sigaction);
        } else {
            (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].handler =
                ::core::mem::transmute::<__sighandler_t, *mut ::core::ffi::c_void>(
                    (*act).__sigaction_handler.sa_handler,
                );
        }
        memset(
            &raw mut sa as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sigaction>() as size_t,
        );
        if (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].handler
            == ::core::mem::transmute::<__sighandler_t, *mut ::core::ffi::c_void>(
                ::core::mem::transmute::<::libc::intptr_t, __sighandler_t>(
                    1 as ::core::ffi::c_int as ::libc::intptr_t,
                ),
            )
        {
            sa.__sigaction_handler.sa_sigaction = ::core::mem::transmute::<
                *mut ::core::ffi::c_void,
                php_zend_layout::OptRustFn3<::core::ffi::c_int, *mut siginfo_t, *mut ::core::ffi::c_void, ()>,
            >(::core::mem::transmute::<
                __sighandler_t,
                *mut ::core::ffi::c_void,
            >(
                ::core::mem::transmute::<::libc::intptr_t, __sighandler_t>(
                    1 as ::core::ffi::c_int as ::libc::intptr_t,
                ),
            ));
        } else {
            sa.sa_flags = ((SA_ONSTACK | SA_SIGINFO) as ::core::ffi::c_uint
                | (*act).sa_flags as ::core::ffi::c_uint & SA_FLAGS_MASK)
                as ::core::ffi::c_int;
            sa.__sigaction_handler.sa_sigaction = Some(
                zend_signal_handler_defer
                   ,
            )
               ;
            sa.sa_mask = global_sigmask.get() as __sigset_t;
        }
        if sigaction(signo, &raw mut sa, ::core::ptr::null_mut::<sigaction>())
            < 0 as ::core::ffi::c_int
        {
            zend_error_noreturn(
                E_ERROR,
                b"Error installing signal handler for %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                signo,
            );
        }
        sigemptyset(&raw mut sigset);
        sigaddset(&raw mut sigset, signo);
        sigprocmask(
            1 as ::core::ffi::c_int,
            &raw mut sigset,
            ::core::ptr::null_mut::<sigset_t>(),
        );
    }
    }
}
pub fn zend_signal(
    mut signo: ::core::ffi::c_int,
    mut handler: php_zend_layout::OptRustFn1<::core::ffi::c_int, ()>,
) {
    {
    let mut sa: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    php_zend_helpers::c_memset(
        &raw mut sa as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sigaction>() as size_t,
    );
    sa.sa_flags = 0 as ::core::ffi::c_int;
    sa.__sigaction_handler.sa_handler = handler as __sighandler_t;
    sa.sa_mask = global_sigmask.get() as __sigset_t;
    zend_sigaction(signo, &raw mut sa, ::core::ptr::null_mut::<sigaction>());
    }
}
fn zend_signal_register(
    mut signo: ::core::ffi::c_int,
    mut handler: php_zend_layout::OptRustFn3<::core::ffi::c_int, *mut siginfo_t, *mut ::core::ffi::c_void, ()>,
) -> zend_result {
    unsafe {
    let mut sa: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    if sigaction(signo, ::core::ptr::null::<sigaction>(), &raw mut sa) == 0 as ::core::ffi::c_int {
        if crate::zend_type_core::flags_any_set(sa.sa_flags, SA_SIGINFO) && sa.__sigaction_handler.sa_sigaction == handler {
            return FAILURE;
        }
        (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].flags =
            sa.sa_flags;
        if crate::zend_type_core::flags_any_set(sa.sa_flags, SA_SIGINFO) {
            (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].handler =
                ::core::mem::transmute::<
                    php_zend_layout::OptRustFn3<::core::ffi::c_int, *mut siginfo_t, *mut ::core::ffi::c_void, ()>,
                    *mut ::core::ffi::c_void,
                >(sa.__sigaction_handler.sa_sigaction);
        } else {
            (*zend_signal_globals.as_ptr()).handlers[(signo - 1 as ::core::ffi::c_int) as usize].handler =
                ::core::mem::transmute::<__sighandler_t, *mut ::core::ffi::c_void>(
                    sa.__sigaction_handler.sa_handler,
                );
        }
        sa.sa_flags = SA_SIGINFO;
        sa.__sigaction_handler.sa_sigaction = handler;
        sa.sa_mask = global_sigmask.get() as __sigset_t;
        if sigaction(signo, &raw mut sa, ::core::ptr::null_mut::<sigaction>())
            < 0 as ::core::ffi::c_int
        {
            zend_error_noreturn(
                E_ERROR,
                b"Error installing signal handler for %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                signo,
            );
        }
        return SUCCESS;
    }
    return FAILURE;
    }
}
pub fn zend_signal_activate() {
    unsafe {
    let mut x: size_t = 0;
    memcpy(
        &raw mut (*zend_signal_globals.as_ptr()).handlers as *mut ::core::ffi::c_void,
        global_orig_handlers.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[zend_signal_entry_t; 65]>() as size_t,
    );
    if (*zend_signal_globals.as_ptr()).reset {
        x = 0 as size_t;
        while x
            < (::core::mem::size_of::<[::core::ffi::c_int; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        {
            zend_signal_register(
                zend_sigs[x as usize],
                Some(
                    zend_signal_handler_defer
                       ,
                ),
            );
            x = x.wrapping_add(1);
        }
    }
    (*zend_signal_globals.as_ptr()).active = 1 as ::core::ffi::c_int;
    (*zend_signal_globals.as_ptr()).depth = 0 as ::core::ffi::c_int;
    }
}
pub fn zend_signal_deactivate() {
    unsafe {
    if (*zend_signal_globals.as_ptr()).check {
        let mut x: size_t = 0;
        let mut sa: sigaction = sigaction {
            __sigaction_handler: C2RustUnnamed_9 { sa_handler: None },
            sa_mask: __sigset_t { __val: [0; 16] },
            sa_flags: 0,
            sa_restorer: None,
        };
        if (*zend_signal_globals.as_ptr()).depth != 0 as ::core::ffi::c_int {
            zend_error(
                E_CORE_WARNING,
                b"zend_signal: shutdown with non-zero blocking depth (%d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*zend_signal_globals.as_ptr()).depth,
            );
        }
        x = 0 as size_t;
        while x
            < (::core::mem::size_of::<[::core::ffi::c_int; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        {
            sigaction(
                zend_sigs[x as usize],
                ::core::ptr::null::<sigaction>(),
                &raw mut sa,
            );
            if sa.__sigaction_handler.sa_sigaction
                != Some(
                    zend_signal_handler_defer
                       ,
                )
                && sa.__sigaction_handler.sa_sigaction
                    != ::core::mem::transmute::<
                        *mut ::core::ffi::c_void,
                        php_zend_layout::OptRustFn3<::core::ffi::c_int, *mut siginfo_t, *mut ::core::ffi::c_void, ()>,
                    >(::core::mem::transmute::<
                        __sighandler_t,
                        *mut ::core::ffi::c_void,
                    >(::core::mem::transmute::<
                        ::libc::intptr_t,
                        __sighandler_t,
                    >(
                        1 as ::core::ffi::c_int as ::libc::intptr_t,
                    )))
            {
                zend_error(
                    E_CORE_WARNING,
                    b"zend_signal: handler was replaced for signal (%d) after startup\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_sigs[x as usize],
                );
            }
            x = x.wrapping_add(1);
        }
    }
    php_zend_helpers::c_write_volatile(
        (&raw mut (*zend_signal_globals.as_ptr()).active as *mut ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
    );
    (*zend_signal_globals.as_ptr()).running = 0 as ::core::ffi::c_int;
    (*zend_signal_globals.as_ptr()).blocked = 0 as ::core::ffi::c_int;
    (*zend_signal_globals.as_ptr()).depth = 0 as ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_present((*zend_signal_globals.as_ptr()).phead.is_null()) && crate::zend_type_core::ptr_is_present((*zend_signal_globals.as_ptr()).ptail.is_null()) {
        (*(*zend_signal_globals.as_ptr()).ptail).next = (*zend_signal_globals.as_ptr()).pavail as *mut _zend_signal_queue_t;
        (*zend_signal_globals.as_ptr()).pavail = (*zend_signal_globals.as_ptr()).phead;
        (*zend_signal_globals.as_ptr()).phead = ::core::ptr::null_mut::<zend_signal_queue_t>();
        (*zend_signal_globals.as_ptr()).ptail = ::core::ptr::null_mut::<zend_signal_queue_t>();
    }
    }
}
fn zend_signal_globals_ctor(
    mut zend_signal_globals_0: *mut zend_signal_globals_t,
) {
    unsafe {
    let mut x: size_t = 0;
    memset(
        zend_signal_globals_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_signal_globals_t>() as size_t,
    );
    (*zend_signal_globals_0).reset = true;
    x = 0 as size_t;
    while x
        < (::core::mem::size_of::<[zend_signal_queue_t; 64]>() as usize)
            .wrapping_div(::core::mem::size_of::<zend_signal_queue_t>() as usize)
    {
        let mut queue: *mut zend_signal_queue_t =
            (&raw mut (*zend_signal_globals_0).pstorage as *mut zend_signal_queue_t)
                .offset(x as isize) as *mut zend_signal_queue_t;
        (*queue).zend_signal.signo = 0 as ::core::ffi::c_int;
        (*queue).next = (*zend_signal_globals_0).pavail as *mut _zend_signal_queue_t;
        (*zend_signal_globals_0).pavail = queue;
        x = x.wrapping_add(1);
    }
    }
}
pub fn zend_signal_init() {
    unsafe {
    let mut signo: ::core::ffi::c_int = 0;
    let mut sa: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_9 { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    memset(
        global_orig_handlers.as_ptr() as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[zend_signal_entry_t; 65]>() as size_t,
    );
    signo = 1 as ::core::ffi::c_int;
    while signo < NSIG {
        if sigaction(signo, ::core::ptr::null::<sigaction>(), &raw mut sa)
            == 0 as ::core::ffi::c_int
        {
            (*global_orig_handlers.as_ptr())[(signo - 1 as ::core::ffi::c_int) as usize].flags = sa.sa_flags;
            if crate::zend_type_core::flags_any_set(sa.sa_flags, SA_SIGINFO) {
                (*global_orig_handlers.as_ptr())[(signo - 1 as ::core::ffi::c_int) as usize].handler =
                    ::core::mem::transmute::<
                        php_zend_layout::OptRustFn3<::core::ffi::c_int, *mut siginfo_t, *mut ::core::ffi::c_void, ()>,
                        *mut ::core::ffi::c_void,
                    >(sa.__sigaction_handler.sa_sigaction);
            } else {
                (*global_orig_handlers.as_ptr())[(signo - 1 as ::core::ffi::c_int) as usize].handler =
                    ::core::mem::transmute::<__sighandler_t, *mut ::core::ffi::c_void>(
                        sa.__sigaction_handler.sa_handler,
                    );
            }
        }
        signo += 1;
    }
    }
}
pub fn zend_signal_startup() {
    unsafe {
    zend_signal_globals_ctor(zend_signal_globals.as_ptr());
    sigfillset(global_sigmask.as_ptr());
    sigdelset(global_sigmask.as_ptr(), SIGILL);
    sigdelset(global_sigmask.as_ptr(), SIGABRT);
    sigdelset(global_sigmask.as_ptr(), SIGFPE);
    sigdelset(global_sigmask.as_ptr(), SIGKILL);
    sigdelset(global_sigmask.as_ptr(), SIGSEGV);
    sigdelset(global_sigmask.as_ptr(), SIGCONT);
    sigdelset(global_sigmask.as_ptr(), SIGSTOP);
    sigdelset(global_sigmask.as_ptr(), SIGTSTP);
    sigdelset(global_sigmask.as_ptr(), SIGTTIN);
    sigdelset(global_sigmask.as_ptr(), SIGTTOU);
    sigdelset(global_sigmask.as_ptr(), SIGBUS);
    sigdelset(global_sigmask.as_ptr(), SIGSYS);
    sigdelset(global_sigmask.as_ptr(), SIGTRAP);
    zend_signal_init();
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_CORE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long;
pub const SIGBUS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const SIGSYS: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const SIGSTOP: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const SIGTSTP: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const SIGCONT: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const SIGTTIN: ::core::ffi::c_int = 21 as ::core::ffi::c_int;
pub const SIGTTOU: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const SIGPROF: ::core::ffi::c_int = 27 as ::core::ffi::c_int;
pub const SIGUSR1: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const SIGUSR2: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const __SIGRTMAX: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const SIG_DFL: __sighandler_t = None;
pub const SIGINT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SIGILL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SIGABRT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SIGFPE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const SIGSEGV: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const SIGTERM: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const SIGHUP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SIGQUIT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SIGTRAP: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const SIGKILL: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const _NSIG: ::core::ffi::c_int = __SIGRTMAX + 1 as ::core::ffi::c_int;
