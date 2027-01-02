use crate::zlog::zlog_stream_set_wrapping;
// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
use crate::fpm::fpm_globals;
use crate::fpm_conf::fpm_global_config;
use php_zend_helpers::core_api2::{zlog_ex};
use php_c2rust_main::main_php_syslog::php_openlog;
use php_zend_helpers::sys::{fcntl, open};
use crate::zlog::zlog_stream_init_ex;
use php_zend_helpers::sys::{__errno_location, dup, dup2, pipe};
use php_zend_helpers::sys::{close, isatty, malloc, memcmp, read, strcasecmp, strcmp, write};
use php_c2rust_main::main_php_syslog::php_closelog;
use crate::fpm_events::fpm_event_set;
use crate::fpm_events::fpm_event_add;
use crate::fpm_events::fpm_event_del;
use crate::zlog::zlog_set_launched;
use crate::zlog::zlog_set_fd;
use crate::zlog::zlog_stream_set_decorating;
use crate::zlog::zlog_stream_set_is_stdout;
use crate::zlog::zlog_stream_set_child_pid;
use crate::zlog::zlog_stream_set_msg_quoting;
use crate::zlog::zlog_stream_set_msg_prefix;
use crate::zlog::zlog_stream_set_msg_suffix;
use crate::zlog::zlog_stream_str;
use crate::zlog::zlog_stream_finish;
pub type fpm_scoreboard_s = php_zend_layout::FpmScoreboardSV2;
unsafe extern "C" {

}
pub type size_t = usize;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type timeval = php_zend_layout::Timeval;
pub type fpm_globals_s = php_zend_layout::FpmGlobalsS<pid_t>;
pub type key_value_s = php_zend_layout::KeyValueS;
pub type fpm_global_config_s = php_zend_layout::FpmGlobalConfigS;
pub type fpm_worker_pool_config_s = php_zend_layout::FpmWorkerPoolConfigS<key_value_s>;
pub type fpm_worker_pool_s = php_zend_layout::FpmWorkerPoolSV2<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_child_s, fpm_scoreboard_s, fpm_event_s>;
pub type fpm_event_s = php_zend_layout::FpmEventS<timeval>;
pub type fpm_child_s = php_zend_layout::NominalFpmChild<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_scoreboard_s, zlog_stream_buffer>;
pub type zlog_stream = php_zend_layout::ZlogStreamV3<zlog_stream_buffer>;
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
pub type zlog_stream_buffer = php_zend_layout::ZlogStreamBuffer;
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
pub type zlog_bool = ::core::ffi::c_uchar;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed = 5;
pub const ZLOG_ERROR: C2RustUnnamed = 4;
pub const ZLOG_WARNING: C2RustUnnamed = 3;
pub const ZLOG_NOTICE: C2RustUnnamed = 2;
pub const ZLOG_DEBUG: C2RustUnnamed = 1;
pub const O_WRONLY: ::core::ffi::c_int = 0o1 as ::core::ffi::c_int;
pub const O_RDWR: ::core::ffi::c_int = 0o2 as ::core::ffi::c_int;
pub const O_CREAT: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
pub const O_APPEND: ::core::ffi::c_int = 0o2000 as ::core::ffi::c_int;
pub const O_NONBLOCK: ::core::ffi::c_int = 0o4000 as ::core::ffi::c_int;
pub const F_GETFD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const F_GETFL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const F_SETFL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const S_IRUSR: ::core::ffi::c_int = __S_IREAD;
pub const S_IWUSR: ::core::ffi::c_int = __S_IWRITE;
pub const STDIN_FILENO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STDOUT_FILENO: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STDERR_FILENO: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LOG_PID: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const LOG_CONS: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const ZLOG_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZLOG_SYSLOG: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const FPM_EV_READ: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
use crate::fpm_signals::fd_set_blocked as fd_set_blocked;
static fd_stderr_original: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(-(1 as ::core::ffi::c_int));
static fd_stdout: php_zend_helpers::SyncCell<[::core::ffi::c_int; 2]> = php_zend_helpers::SyncCell::new([0; 2]);
static fd_stderr: php_zend_helpers::SyncCell<[::core::ffi::c_int; 2]> = php_zend_helpers::SyncCell::new([0; 2]);
pub fn fpm_stdio_init_main() -> ::core::ffi::c_int {
    unsafe {
    let mut fd: ::core::ffi::c_int = open(
        b"/dev/null\0" as *const u8 as *const ::core::ffi::c_char,
        O_RDWR,
    );
    if 0 as ::core::ffi::c_int > fd {
        zlog_ex(
            b"fpm_stdio_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            32 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to init stdio: open(\"/dev/null\")\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int > dup2(fd, STDIN_FILENO)
        || 0 as ::core::ffi::c_int > dup2(fd, STDOUT_FILENO)
    {
        zlog_ex(
            b"fpm_stdio_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            37 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to init stdio: dup2()\0" as *const u8 as *const ::core::ffi::c_char,
        );
        close(fd);
        return -(1 as ::core::ffi::c_int);
    }
    close(fd);
    return 0 as ::core::ffi::c_int;
    }
}
#[inline]
fn fpm_use_error_log() -> ::core::ffi::c_int {
    {
    if php_zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut_c(fpm_global_config.as_ptr()).daemonize)
        || php_zend_helpers::c_isatty(STDERR_FILENO) == 0 && php_zend_type_core::value_is_zero(php_zend_helpers::ptr_mut_c(fpm_globals.as_ptr()).force_stderr)
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
    }
}
pub fn fpm_stdio_init_final() -> ::core::ffi::c_int {
    if 0 as ::core::ffi::c_int > fpm_stdio_redirect_stderr_to_error_log()
        || 0 as ::core::ffi::c_int > fpm_stdio_redirect_stderr_to_dev_null_for_syslog()
    {
        return -(1 as ::core::ffi::c_int);
    }
    zlog_set_launched();
    return 0 as ::core::ffi::c_int;
    }
pub fn fpm_stdio_save_original_stderr() -> ::core::ffi::c_int {
    unsafe {
    zlog_ex(
        b"fpm_stdio_save_original_stderr\0" as *const u8 as *const ::core::ffi::c_char,
        81 as ::core::ffi::c_int,
        ZLOG_DEBUG as ::core::ffi::c_int,
        b"saving original STDERR fd: dup()\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fd_stderr_original.set(dup(STDERR_FILENO));
    if 0 as ::core::ffi::c_int > fd_stderr_original.get() {
        zlog_ex(
            b"fpm_stdio_save_original_stderr\0" as *const u8
                as *const ::core::ffi::c_char,
            84 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to save original STDERR fd, access.log records may appear in error_log: dup()\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
    }
}
pub fn fpm_stdio_restore_original_stderr(
    mut close_after_restore: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
    if -(1 as ::core::ffi::c_int) != fd_stderr_original.get() {
        zlog_ex(
            b"fpm_stdio_restore_original_stderr\0" as *const u8
                as *const ::core::ffi::c_char,
            95 as ::core::ffi::c_int,
            ZLOG_DEBUG as ::core::ffi::c_int,
            b"restoring original STDERR fd: dup2()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if 0 as ::core::ffi::c_int > dup2(fd_stderr_original.get(), STDERR_FILENO) {
            zlog_ex(
                b"fpm_stdio_restore_original_stderr\0" as *const u8
                    as *const ::core::ffi::c_char,
                97 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"failed to restore original STDERR fd, access.log records may appear in error_log: dup2()\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        } else if php_zend_type_core::value_is_nonzero(close_after_restore) {
            close(fd_stderr_original.get());
        }
    }
    return 0 as ::core::ffi::c_int;
    }
}
pub fn fpm_stdio_redirect_stderr_to_error_log() -> ::core::ffi::c_int {
    unsafe {
    if fpm_use_error_log() != 0 {
        if (*fpm_globals.as_ptr()).error_log_fd > 0 as ::core::ffi::c_int
            && (*fpm_globals.as_ptr()).error_log_fd != STDERR_FILENO
        {
            if 0 as ::core::ffi::c_int > dup2((*fpm_globals.as_ptr()).error_log_fd, STDERR_FILENO) {
                zlog_ex(
                    b"fpm_stdio_redirect_stderr_to_error_log\0" as *const u8
                        as *const ::core::ffi::c_char,
                    117 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"failed to tie stderr fd with error_log fd: dup2()\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    return 0 as ::core::ffi::c_int;
    }
}
pub fn fpm_stdio_redirect_stderr_to_dev_null_for_syslog() -> ::core::ffi::c_int {
    {
    if fpm_use_error_log() != 0 {
        if php_zend_helpers::ptr_mut_c(fpm_globals.as_ptr()).error_log_fd == ZLOG_SYSLOG {
            php_zend_helpers::c_dup2(STDOUT_FILENO, STDERR_FILENO);
        }
    }
    return 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub extern "C" fn fpm_stdio_init_child(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    {
    if php_zend_helpers::ptr_mut_c(fpm_globals.as_ptr()).error_log_fd == ZLOG_SYSLOG {
        php_closelog();
    } else if php_zend_helpers::ptr_mut_c(fpm_globals.as_ptr()).error_log_fd > 0 as ::core::ffi::c_int {
        php_zend_helpers::c_close(php_zend_helpers::ptr_mut_c(fpm_globals.as_ptr()).error_log_fd);
    }
    php_zend_helpers::ptr_mut_c(fpm_globals.as_ptr()).error_log_fd = -(1 as ::core::ffi::c_int);
    zlog_set_fd(-(1 as ::core::ffi::c_int), 0 as zlog_bool);
    return 0 as ::core::ffi::c_int;
    }
}
pub const FPM_STDIO_CMD_FLUSH: [::core::ffi::c_char; 6] = { const __S: &[u8; 6] = b"\0fscf\0"; let mut __a = [0 as ::core::ffi::c_char; 6]; let mut __i = 0usize; while __i < 6 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a };
pub fn fpm_stdio_flush_child() -> ::core::ffi::c_int {
    unsafe {
    return write(
        STDERR_FILENO,
        FPM_STDIO_CMD_FLUSH.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    ) as ::core::ffi::c_int;
    }
}
fn fpm_stdio_child_said(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    unsafe {
    let mut fd: ::core::ffi::c_int = (*ev).fd;
    let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    let mut is_stdout: ::core::ffi::c_int = 0;
    let mut event: *mut fpm_event_s = ::core::ptr::null_mut::<fpm_event_s>();
    let mut in_buf: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cmd_pos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut pos: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut read_fail: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut create_log_stream: ::core::ffi::c_int = 0;
    let mut log_stream: *mut zlog_stream = ::core::ptr::null_mut::<zlog_stream>();
    if php_zend_type_core::ptr_is_absent(arg.is_null()) {
        return;
    }
    child = arg as *mut fpm_child_s;
    is_stdout = (fd == (*child).fd_stdout) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(is_stdout) {
        event = &raw mut (*child).ev_stdout;
    } else {
        event = &raw mut (*child).ev_stderr;
    }
    create_log_stream = php_zend_type_core::ptr_is_absent((*child).log_stream.is_null()) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(create_log_stream) {
        (*child).log_stream = malloc(::core::mem::size_of::<zlog_stream>() as size_t)
            as *mut zlog_stream;
        log_stream = (*child).log_stream;
        zlog_stream_init_ex(
            log_stream,
            ZLOG_WARNING as ::core::ffi::c_int,
            STDERR_FILENO,
        );
        zlog_stream_set_decorating(
            log_stream,
            (*(*(*child).wp).config).decorate_workers_output as zlog_bool,
        );
        zlog_stream_set_wrapping(log_stream, ZLOG_TRUE as zlog_bool);
        zlog_stream_set_msg_prefix(
            log_stream,
            STREAM_SET_MSG_PREFIX_FMT.as_ptr(),
            (*(*(*child).wp).config).name,
            (*child).pid,
            if php_zend_type_core::value_is_nonzero(is_stdout) {
                b"stdout\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"stderr\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        zlog_stream_set_msg_quoting(log_stream, ZLOG_TRUE as zlog_bool);
        zlog_stream_set_is_stdout(log_stream, is_stdout as zlog_bool);
        zlog_stream_set_child_pid(log_stream, (*child).pid);
    } else {
        log_stream = (*child).log_stream;
        if (*log_stream).is_stdout() != is_stdout as ::core::ffi::c_uint
            || (*log_stream).child_pid != (*child).pid
        {
            zlog_stream_finish(log_stream);
            zlog_stream_set_msg_prefix(
                log_stream,
                STREAM_SET_MSG_PREFIX_FMT.as_ptr(),
                (*(*(*child).wp).config).name,
                (*child).pid,
                if php_zend_type_core::value_is_nonzero(is_stdout) {
                    b"stdout\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"stderr\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_stream_set_is_stdout(log_stream, is_stdout as zlog_bool);
            zlog_stream_set_child_pid(log_stream, (*child).pid);
        }
    }
    '_stdio_read: loop {
        in_buf = read(
            fd,
            &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int;
        if in_buf <= 0 as ::core::ffi::c_int {
            if in_buf == 0 as ::core::ffi::c_int || !(*__errno_location() == EAGAIN) {
                read_fail = if in_buf < 0 as ::core::ffi::c_int {
                    in_buf
                } else {
                    1 as ::core::ffi::c_int
                };
            }
            break;
        } else {
            start = 0 as ::core::ffi::c_int;
            if cmd_pos > 0 as ::core::ffi::c_int {
                if (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(cmd_pos as usize) <= in_buf as usize
                    && memcmp(
                        &raw mut buf as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        FPM_STDIO_CMD_FLUSH.as_ptr().offset(cmd_pos as isize)
                            as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                            .wrapping_sub(cmd_pos as size_t),
                    ) == 0
                {
                    zlog_stream_finish(log_stream);
                    start = (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                        .wrapping_sub(cmd_pos as usize) as ::core::ffi::c_int;
                } else {
                    zlog_stream_str(
                        log_stream,
                        FPM_STDIO_CMD_FLUSH
                            .as_ptr()
                            .offset(0 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_char,
                        cmd_pos as size_t,
                    );
                }
                cmd_pos = 0 as ::core::ffi::c_int;
            }
            pos = start;
            while pos < in_buf {
                match buf[pos as usize] as ::core::ffi::c_int {
                    10 => {
                        zlog_stream_str(
                            log_stream,
                            (&raw mut buf as *mut ::core::ffi::c_char)
                                .offset(start as isize),
                            (pos - start) as size_t,
                        );
                        zlog_stream_finish(log_stream);
                        start = pos + 1 as ::core::ffi::c_int;
                    }
                    0 => {
                        if (pos as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize,
                            ) <= in_buf as usize
                        {
                            if memcmp(
                                (&raw mut buf as *mut ::core::ffi::c_char)
                                    .offset(pos as isize) as *const ::core::ffi::c_void,
                                FPM_STDIO_CMD_FLUSH.as_ptr() as *const ::core::ffi::c_void,
                                ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
                            ) == 0
                            {
                                zlog_stream_str(
                                    log_stream,
                                    (&raw mut buf as *mut ::core::ffi::c_char)
                                        .offset(start as isize),
                                    (pos - start) as size_t,
                                );
                                zlog_stream_finish(log_stream);
                                start = (pos as usize)
                                    .wrapping_add(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize,
                                    ) as ::core::ffi::c_int;
                                pos = start - 1 as ::core::ffi::c_int;
                            }
                        } else if memcmp(
                            (&raw mut buf as *mut ::core::ffi::c_char)
                                .offset(pos as isize) as *const ::core::ffi::c_void,
                            FPM_STDIO_CMD_FLUSH.as_ptr() as *const ::core::ffi::c_void,
                            (in_buf - pos) as size_t,
                        ) == 0
                        {
                            cmd_pos = in_buf - pos;
                            zlog_stream_str(
                                log_stream,
                                (&raw mut buf as *mut ::core::ffi::c_char)
                                    .offset(start as isize),
                                (pos - start) as size_t,
                            );
                            continue '_stdio_read;
                        }
                    }
                    _ => {}
                }
                pos += 1;
            }
            if start < pos {
                zlog_stream_str(
                    log_stream,
                    (&raw mut buf as *mut ::core::ffi::c_char).offset(start as isize),
                    (pos - start) as size_t,
                );
            }
        }
    }
    if php_zend_type_core::value_is_nonzero(read_fail) {
        if php_zend_type_core::value_is_nonzero(create_log_stream) {
            zlog_stream_set_msg_suffix(
                log_stream,
                ::core::ptr::null::<::core::ffi::c_char>(),
                b", pipe is closed\0" as *const u8 as *const ::core::ffi::c_char,
            );
            zlog_stream_finish(log_stream);
        }
        if read_fail < 0 as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_stdio_child_said\0" as *const u8 as *const ::core::ffi::c_char,
                271 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"unable to read what child %d said into %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*child).pid,
                if php_zend_type_core::value_is_nonzero(is_stdout) {
                    b"stdout\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"stderr\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        fpm_event_del(event);
        (*child).postponed_free = true_0 != 0;
        if php_zend_type_core::value_is_nonzero(is_stdout) {
            close((*child).fd_stdout);
            (*child).fd_stdout = -(1 as ::core::ffi::c_int);
        } else {
            close((*child).fd_stderr);
            (*child).fd_stderr = -(1 as ::core::ffi::c_int);
        }
    }
    }
}
#[no_mangle]
pub extern "C" fn fpm_stdio_prepare_pipes(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    unsafe {
    if 0 as ::core::ffi::c_int == (*(*(*child).wp).config).catch_workers_output {
        return 0 as ::core::ffi::c_int;
    }
    if 0 as ::core::ffi::c_int > pipe(fd_stdout.as_ptr() as *mut ::core::ffi::c_int) {
        zlog_ex(
            b"fpm_stdio_prepare_pipes\0" as *const u8 as *const ::core::ffi::c_char,
            295 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to prepare the stdout pipe\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int > pipe(fd_stderr.as_ptr() as *mut ::core::ffi::c_int) {
        zlog_ex(
            b"fpm_stdio_prepare_pipes\0" as *const u8 as *const ::core::ffi::c_char,
            300 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to prepare the stderr pipe\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        close((*fd_stdout.as_ptr())[0 as ::core::ffi::c_int as usize]);
        close((*fd_stdout.as_ptr())[1 as ::core::ffi::c_int as usize]);
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int
        > fd_set_blocked(
            (*fd_stdout.as_ptr())[0 as ::core::ffi::c_int as usize],
            0 as ::core::ffi::c_int,
        )
        || 0 as ::core::ffi::c_int
            > fd_set_blocked(
                (*fd_stderr.as_ptr())[0 as ::core::ffi::c_int as usize],
                0 as ::core::ffi::c_int,
            )
    {
        zlog_ex(
            b"fpm_stdio_prepare_pipes\0" as *const u8 as *const ::core::ffi::c_char,
            307 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to unblock pipes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        close((*fd_stdout.as_ptr())[0 as ::core::ffi::c_int as usize]);
        close((*fd_stdout.as_ptr())[1 as ::core::ffi::c_int as usize]);
        close((*fd_stderr.as_ptr())[0 as ::core::ffi::c_int as usize]);
        close((*fd_stderr.as_ptr())[1 as ::core::ffi::c_int as usize]);
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub extern "C" fn fpm_stdio_parent_use_pipes(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    unsafe {
    if 0 as ::core::ffi::c_int == (*(*(*child).wp).config).catch_workers_output {
        return 0 as ::core::ffi::c_int;
    }
    close((*fd_stdout.as_ptr())[1 as ::core::ffi::c_int as usize]);
    close((*fd_stderr.as_ptr())[1 as ::core::ffi::c_int as usize]);
    (*child).fd_stdout = (*fd_stdout.as_ptr())[0 as ::core::ffi::c_int as usize];
    (*child).fd_stderr = (*fd_stderr.as_ptr())[0 as ::core::ffi::c_int as usize];
    fpm_event_set(
        &raw mut (*child).ev_stdout,
        (*child).fd_stdout,
        FPM_EV_READ,
        Some(
            fpm_stdio_child_said
               ,
        ),
        child as *mut ::core::ffi::c_void,
    );
    fpm_event_add(&raw mut (*child).ev_stdout, 0 as ::core::ffi::c_ulong);
    fpm_event_set(
        &raw mut (*child).ev_stderr,
        (*child).fd_stderr,
        FPM_EV_READ,
        Some(
            fpm_stdio_child_said
               ,
        ),
        child as *mut ::core::ffi::c_void,
    );
    fpm_event_add(&raw mut (*child).ev_stderr, 0 as ::core::ffi::c_ulong);
    return 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub extern "C" fn fpm_stdio_discard_pipes(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    {
    if 0 as ::core::ffi::c_int == php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(child).wp).config).catch_workers_output {
        return 0 as ::core::ffi::c_int;
    }
    php_zend_helpers::c_close(php_zend_helpers::ptr_mut_c(fd_stdout.as_ptr())[1 as ::core::ffi::c_int as usize]);
    php_zend_helpers::c_close(php_zend_helpers::ptr_mut_c(fd_stderr.as_ptr())[1 as ::core::ffi::c_int as usize]);
    php_zend_helpers::c_close(php_zend_helpers::ptr_mut_c(fd_stdout.as_ptr())[0 as ::core::ffi::c_int as usize]);
    php_zend_helpers::c_close(php_zend_helpers::ptr_mut_c(fd_stderr.as_ptr())[0 as ::core::ffi::c_int as usize]);
    return 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub extern "C" fn fpm_stdio_child_use_pipes(mut child: *mut fpm_child_s) {
    {
    if php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(child).wp).config).catch_workers_output != 0 {
        php_zend_helpers::c_dup2(php_zend_helpers::ptr_mut_c(fd_stdout.as_ptr())[1 as ::core::ffi::c_int as usize], STDOUT_FILENO);
        php_zend_helpers::c_dup2(php_zend_helpers::ptr_mut_c(fd_stderr.as_ptr())[1 as ::core::ffi::c_int as usize], STDERR_FILENO);
        php_zend_helpers::c_close(php_zend_helpers::ptr_mut_c(fd_stdout.as_ptr())[0 as ::core::ffi::c_int as usize]);
        php_zend_helpers::c_close(php_zend_helpers::ptr_mut_c(fd_stdout.as_ptr())[1 as ::core::ffi::c_int as usize]);
        php_zend_helpers::c_close(php_zend_helpers::ptr_mut_c(fd_stderr.as_ptr())[0 as ::core::ffi::c_int as usize]);
        php_zend_helpers::c_close(php_zend_helpers::ptr_mut_c(fd_stderr.as_ptr())[1 as ::core::ffi::c_int as usize]);
    } else {
        php_zend_helpers::c_dup2(STDOUT_FILENO, STDERR_FILENO);
    };
    }
}
#[no_mangle]
pub extern "C" fn fpm_stdio_open_error_log(
    mut reopen: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
    let mut fd: ::core::ffi::c_int = 0;
    if strcasecmp(
        (*fpm_global_config.as_ptr()).error_log,
        b"syslog\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        php_openlog(
            (*fpm_global_config.as_ptr()).syslog_ident,
            LOG_PID | LOG_CONS,
            (*fpm_global_config.as_ptr()).syslog_facility,
        );
        (*fpm_globals.as_ptr()).error_log_fd = ZLOG_SYSLOG;
        if fpm_use_error_log() != 0 {
            zlog_set_fd((*fpm_globals.as_ptr()).error_log_fd, 0 as zlog_bool);
        }
        return 0 as ::core::ffi::c_int;
    }
    fd = open(
        (*fpm_global_config.as_ptr()).error_log,
        O_WRONLY | O_APPEND | O_CREAT,
        S_IRUSR | S_IWUSR,
    );
    if 0 as ::core::ffi::c_int > fd {
        zlog_ex(
            b"fpm_stdio_open_error_log\0" as *const u8 as *const ::core::ffi::c_char,
            386 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to open error_log (%s)\0" as *const u8
                as *const ::core::ffi::c_char,
            (*fpm_global_config.as_ptr()).error_log,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_nonzero(reopen) {
        dup2(fd, (*fpm_globals.as_ptr()).error_log_fd);
        close(fd);
        fd = (*fpm_globals.as_ptr()).error_log_fd;
    } else {
        (*fpm_globals.as_ptr()).error_log_fd = fd;
        if fpm_use_error_log() != 0 {
            let mut is_stderr: bool = strcmp(
                (*fpm_global_config.as_ptr()).error_log,
                b"/dev/stderr\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
                || strcmp(
                    (*fpm_global_config.as_ptr()).error_log,
                    b"/proc/self/fd/2\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int;
            zlog_set_fd((*fpm_globals.as_ptr()).error_log_fd, is_stderr as zlog_bool);
        }
    }
    if 0 as ::core::ffi::c_int > fcntl(fd, F_SETFD, fcntl(fd, F_GETFD) | FD_CLOEXEC) {
        zlog_ex(
            b"fpm_stdio_open_error_log\0" as *const u8 as *const ::core::ffi::c_char,
            405 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to change attribute of error_log\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return 0 as ::core::ffi::c_int;
    }
}
pub const STREAM_SET_MSG_PREFIX_FMT: [::core::ffi::c_char; 34] = { const __S: &[u8; 34] = b"[pool %s] child %d said into %s: \0"; let mut __a = [0 as ::core::ffi::c_char; 34]; let mut __i = 0usize; while __i < 34 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a };
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __S_IREAD: ::core::ffi::c_int = 0o400 as ::core::ffi::c_int;
pub const __S_IWRITE: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
