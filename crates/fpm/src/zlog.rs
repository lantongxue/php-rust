// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn gettimeofday(
        __tv: *mut timeval,
        __tz: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn write(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ssize_t;
    fn getpid() -> __pid_t;
    fn strftime(
        __s: *mut ::core::ffi::c_char,
        __maxsize: size_t,
        __format: *const ::core::ffi::c_char,
        __tp: *const tm,
    ) -> size_t;
    fn localtime_r(__timer: *const time_t, __tp: *mut tm) -> *mut tm;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn ap_php_vsnprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn php_syslog(_: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    static mut fpm_globals: fpm_globals_s;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type time_t = __time_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
}
pub type zlog_bool = ::core::ffi::c_uchar;
pub const ZLOG_NOTICE: C2RustUnnamed = 2;
pub const ZLOG_ALERT: C2RustUnnamed = 5;
pub const ZLOG_DEBUG: C2RustUnnamed = 1;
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
pub struct zlog_stream {
    pub flags: ::core::ffi::c_int,
    pub use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger: [u8; 2],
    pub c2rust_padding: [u8; 2],
    pub fd: ::core::ffi::c_int,
    pub line: ::core::ffi::c_int,
    pub child_pid: ::core::ffi::c_int,
    pub function: *const ::core::ffi::c_char,
    pub buf: zlog_stream_buffer,
    pub len: size_t,
    pub buf_init_size: size_t,
    pub prefix_len: size_t,
    pub msg_prefix: *mut ::core::ffi::c_char,
    pub msg_prefix_len: size_t,
    pub msg_suffix: *mut ::core::ffi::c_char,
    pub msg_suffix_len: size_t,
    pub msg_final_suffix: *mut ::core::ffi::c_char,
    pub msg_final_suffix_len: size_t,
}
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl zlog_stream {
    pub fn use_syslog(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 0) & 1) as u32
    }
    pub fn set_use_syslog(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_fd(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 1) & 1) as u32
    }
    pub fn set_use_fd(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_buffer(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 2) & 1) as u32
    }
    pub fn set_use_buffer(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_stderr(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 3) & 1) as u32
    }
    pub fn set_use_stderr(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn prefix_buffer(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 4) & 1) as u32
    }
    pub fn set_prefix_buffer(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn finished(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 5) & 1) as u32
    }
    pub fn set_finished(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn full(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 6) & 1) as u32
    }
    pub fn set_full(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn wrap(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 7) & 1) as u32
    }
    pub fn set_wrap(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn msg_quote(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 8) & 1) as u32
    }
    pub fn set_msg_quote(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn decorate(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 9) & 1) as u32
    }
    pub fn set_decorate(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn is_stdout(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 10) & 1) as u32
    }
    pub fn set_is_stdout(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 10)) | ((value & 1) << 10);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn over_limit(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 11) & 1) as u32
    }
    pub fn set_over_limit(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 11)) | ((value & 1) << 11);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_external_logger(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 12) & 1) as u32
    }
    pub fn set_use_external_logger(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 12)) | ((value & 1) << 12);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zlog_stream_buffer {
    pub data: *mut ::core::ffi::c_char,
    pub size: size_t,
}
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const ZLOG_ERROR: C2RustUnnamed = 4;
pub const ZLOG_WARNING: C2RustUnnamed = 3;
pub const STDOUT_FILENO: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STDERR_FILENO: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LOG_ALERT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LOG_ERR: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const LOG_WARNING: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const LOG_NOTICE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const LOG_DEBUG: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ZLOG_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZLOG_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZLOG_LEVEL_MASK: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ZLOG_ACCESS_LOG: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const ZLOG_HAVE_ERRNO: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const ZLOG_SYSLOG: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const ZLOG_DEFAULT_LIMIT: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const ZLOG_DEFAULT_BUFFERING: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MAX_BUF_LENGTH: ::core::ffi::c_int = 2048 as ::core::ffi::c_int;
static mut zlog_fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut zlog_fd_is_stderr: bool = false_0 != 0;
static mut zlog_level: ::core::ffi::c_int = ZLOG_NOTICE as ::core::ffi::c_int;
static mut zlog_limit: ::core::ffi::c_int = ZLOG_DEFAULT_LIMIT;
static mut zlog_buffering: zlog_bool = ZLOG_DEFAULT_BUFFERING as zlog_bool;
static mut launched: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut external_logger: Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_char, size_t) -> (),
> = None;
static mut level_names: [*const ::core::ffi::c_char; 6] = [
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"DEBUG\0" as *const u8 as *const ::core::ffi::c_char,
    b"NOTICE\0" as *const u8 as *const ::core::ffi::c_char,
    b"WARNING\0" as *const u8 as *const ::core::ffi::c_char,
    b"ERROR\0" as *const u8 as *const ::core::ffi::c_char,
    b"ALERT\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut syslog_priorities: [::core::ffi::c_int; 6] = [
    0,
    LOG_DEBUG,
    LOG_NOTICE,
    LOG_WARNING,
    LOG_ERR,
    LOG_ALERT,
];
#[no_mangle]
pub unsafe extern "C" fn zlog_set_external_logger(
    mut logger: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_char, size_t) -> (),
    >,
) {
    external_logger = logger;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_get_level_name(
    mut log_level: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    if log_level < 0 as ::core::ffi::c_int {
        log_level = zlog_level;
    } else if log_level < ZLOG_DEBUG as ::core::ffi::c_int
        || log_level > ZLOG_ALERT as ::core::ffi::c_int
    {
        return b"unknown value\0" as *const u8 as *const ::core::ffi::c_char
    }
    return level_names[log_level as usize];
}
#[no_mangle]
pub unsafe extern "C" fn zlog_set_launched() {
    launched = 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_print_time(
    mut tv: *mut timeval,
    mut timebuf: *mut ::core::ffi::c_char,
    mut timebuf_len: size_t,
) -> size_t {
    let mut t: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut len: size_t = 0;
    len = strftime(
        timebuf,
        timebuf_len,
        b"[%d-%b-%Y %H:%M:%S\0" as *const u8 as *const ::core::ffi::c_char,
        localtime_r(&raw mut (*tv).tv_sec as *const time_t, &raw mut t),
    );
    if zlog_level == ZLOG_DEBUG as ::core::ffi::c_int {
        len = len
            .wrapping_add(
                ap_php_snprintf(
                    timebuf.offset(len as isize),
                    timebuf_len.wrapping_sub(len),
                    b".%06d\0" as *const u8 as *const ::core::ffi::c_char,
                    (*tv).tv_usec as ::core::ffi::c_int,
                ) as size_t,
            );
    }
    len = len
        .wrapping_add(
            ap_php_snprintf(
                timebuf.offset(len as isize),
                timebuf_len.wrapping_sub(len),
                b"] \0" as *const u8 as *const ::core::ffi::c_char,
            ) as size_t,
        );
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_set_fd(
    mut new_fd: ::core::ffi::c_int,
    mut is_stderr: zlog_bool,
) -> ::core::ffi::c_int {
    let mut old_fd: ::core::ffi::c_int = zlog_fd;
    zlog_fd = new_fd;
    zlog_fd_is_stderr = php_zend_type_core::value_is_nonzero(is_stderr);
    return old_fd;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_set_level(
    mut new_value: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut old_value: ::core::ffi::c_int = zlog_level;
    if new_value < ZLOG_DEBUG as ::core::ffi::c_int
        || new_value > ZLOG_ALERT as ::core::ffi::c_int
    {
        return old_value;
    }
    zlog_level = new_value;
    return old_value;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_set_limit(
    mut new_value: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut old_value: ::core::ffi::c_int = zlog_limit;
    zlog_limit = new_value;
    return old_value;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_set_buffering(
    mut buffering: zlog_bool,
) -> ::core::ffi::c_int {
    let mut old_value: ::core::ffi::c_int = zlog_buffering as ::core::ffi::c_int;
    zlog_buffering = buffering;
    return old_value;
}
#[inline]
unsafe extern "C" fn zlog_truncate_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut buf_size: size_t,
    mut space_left: size_t,
) -> size_t {
    memcpy(
        buf
            .offset(buf_size as isize)
            .offset(
                -(::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize as isize),
            )
            .offset(1 as ::core::ffi::c_int as isize)
            .offset(-(space_left as isize)) as *mut ::core::ffi::c_void,
        b"...\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    return buf_size.wrapping_sub(space_left);
}
#[inline]
unsafe extern "C" fn zlog_external(
    mut flags: ::core::ffi::c_int,
    mut buf: *mut ::core::ffi::c_char,
    mut buf_size: size_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    let mut ap: crate::valist::VaListImpl;
    let mut len: size_t = 0;
    ap = crate::valist::VaListImpl::from_va_list(args.clone());
    len = ap_php_vsnprintf(buf, buf_size, fmt, ap.as_va_list()) as size_t;
    if len >= buf_size {
        len = zlog_truncate_buf(buf, buf_size, 0 as size_t);
    }
    external_logger
        .expect("non-null function pointer")(flags & ZLOG_LEVEL_MASK, buf, len);
}
unsafe extern "C" fn zlog_buf_prefix(
    mut function: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_int,
    mut buf: *mut ::core::ffi::c_char,
    mut buf_size: size_t,
    mut use_syslog: ::core::ffi::c_int,
) -> size_t {
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut len: size_t = 0 as size_t;
    if php_zend_type_core::value_is_nonzero(use_syslog) {
        if zlog_level == ZLOG_DEBUG as ::core::ffi::c_int {
            len = len
                .wrapping_add(
                    ap_php_snprintf(
                        buf,
                        buf_size,
                        b"[%s] %s(), line %d: \0" as *const u8
                            as *const ::core::ffi::c_char,
                        level_names[(flags & ZLOG_LEVEL_MASK) as usize],
                        function,
                        line,
                    ) as size_t,
                );
        } else {
            len = len
                .wrapping_add(
                    ap_php_snprintf(
                        buf,
                        buf_size,
                        b"[%s] \0" as *const u8 as *const ::core::ffi::c_char,
                        level_names[(flags & ZLOG_LEVEL_MASK) as usize],
                    ) as size_t,
                );
        }
    } else {
        if php_zend_type_core::value_is_zero(fpm_globals.is_child) {
            gettimeofday(&raw mut tv, ::core::ptr::null_mut::<::core::ffi::c_void>());
            len = zlog_print_time(&raw mut tv, buf, buf_size);
        }
        if zlog_level == ZLOG_DEBUG as ::core::ffi::c_int {
            if php_zend_type_core::value_is_zero(fpm_globals.is_child) {
                len = len
                    .wrapping_add(
                        ap_php_snprintf(
                            buf.offset(len as isize),
                            buf_size.wrapping_sub(len),
                            b"%s: pid %d, %s(), line %d: \0" as *const u8
                                as *const ::core::ffi::c_char,
                            level_names[(flags & ZLOG_LEVEL_MASK) as usize],
                            getpid(),
                            function,
                            line,
                        ) as size_t,
                    );
            } else {
                len = len
                    .wrapping_add(
                        ap_php_snprintf(
                            buf.offset(len as isize),
                            buf_size.wrapping_sub(len),
                            b"%s: %s(), line %d: \0" as *const u8
                                as *const ::core::ffi::c_char,
                            level_names[(flags & ZLOG_LEVEL_MASK) as usize],
                            function,
                            line,
                        ) as size_t,
                    );
            }
        } else {
            len = len
                .wrapping_add(
                    ap_php_snprintf(
                        buf.offset(len as isize),
                        buf_size.wrapping_sub(len),
                        b"%s: \0" as *const u8 as *const ::core::ffi::c_char,
                        level_names[(flags & ZLOG_LEVEL_MASK) as usize],
                    ) as size_t,
                );
        }
    }
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn vzlog(
    mut function: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_int,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    let mut buf: [::core::ffi::c_char; 2048] = [0; 2048];
    let mut buf_size: size_t = MAX_BUF_LENGTH as size_t;
    let mut len: size_t = 0 as size_t;
    let mut truncated: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut saved_errno: ::core::ffi::c_int = 0;
    if external_logger.is_some() {
        zlog_external(
            flags,
            &raw mut buf as *mut ::core::ffi::c_char,
            buf_size,
            fmt,
            args.clone(),
        );
    }
    if flags & ZLOG_LEVEL_MASK < zlog_level {
        return;
    }
    saved_errno = *__errno_location();
    len = zlog_buf_prefix(
        function,
        line,
        flags,
        &raw mut buf as *mut ::core::ffi::c_char,
        buf_size,
        (zlog_fd == ZLOG_SYSLOG) as ::core::ffi::c_int,
    );
    if len > buf_size.wrapping_sub(1 as size_t) {
        truncated = 1 as ::core::ffi::c_int;
    } else {
        len = len
            .wrapping_add(
                ap_php_vsnprintf(
                    (&raw mut buf as *mut ::core::ffi::c_char).offset(len as isize),
                    buf_size.wrapping_sub(len),
                    fmt,
                    args.clone(),
                ) as size_t,
            );
        if len >= buf_size {
            truncated = 1 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::value_is_zero(truncated) {
        if php_zend_type_core::flags_any_set(flags, ZLOG_HAVE_ERRNO) {
            len = len
                .wrapping_add(
                    ap_php_snprintf(
                        (&raw mut buf as *mut ::core::ffi::c_char).offset(len as isize),
                        buf_size.wrapping_sub(len),
                        b": %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                        strerror(saved_errno),
                        saved_errno,
                    ) as size_t,
                );
            if len >= zlog_limit as size_t || len >= buf_size {
                truncated = 1 as ::core::ffi::c_int;
            }
        }
    }
    if php_zend_type_core::value_is_nonzero(truncated) {
        len = zlog_truncate_buf(
            &raw mut buf as *mut ::core::ffi::c_char,
            if (zlog_limit as size_t) < buf_size {
                zlog_limit as size_t
            } else {
                buf_size
            },
            1 as size_t,
        );
    }
    if zlog_fd == ZLOG_SYSLOG {
        buf[len as usize] = '\0' as i32 as ::core::ffi::c_char;
        php_syslog(
            syslog_priorities[zlog_level as usize],
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut buf as *mut ::core::ffi::c_char,
        );
        let fresh0 = len;
        len = len.wrapping_add(1);
        buf[fresh0 as usize] = '\n' as i32 as ::core::ffi::c_char;
    } else {
        let fresh1 = len;
        len = len.wrapping_add(1);
        buf[fresh1 as usize] = '\n' as i32 as ::core::ffi::c_char;
        ({
            let mut __x: ssize_t = write(
                if zlog_fd > -(1 as ::core::ffi::c_int) {
                    zlog_fd
                } else {
                    2 as ::core::ffi::c_int
                },
                &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                len,
            ) as ssize_t;
        });
    }
    if !zlog_fd_is_stderr && zlog_fd != -(1 as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(launched)
        && flags & ZLOG_LEVEL_MASK >= ZLOG_NOTICE as ::core::ffi::c_int
    {
        ({
            let mut __x: ssize_t = write(
                2 as ::core::ffi::c_int,
                &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                len,
            ) as ssize_t;
        });
    }
}
#[no_mangle]
pub unsafe extern "C" fn zlog_ex(
    mut function: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_int,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: crate::valist::VaListImpl;
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    vzlog(function, line, flags, fmt, args_0.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn zlog_msg_ex(
    mut function: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_int,
    mut prefix: *const ::core::ffi::c_char,
    mut msg: *const ::core::ffi::c_char,
) {
    let mut stream: zlog_stream = zlog_stream {
        flags: 0,
        use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger: [0; 2],
        c2rust_padding: [0; 2],
        fd: 0,
        line: 0,
        child_pid: 0,
        function: ::core::ptr::null::<::core::ffi::c_char>(),
        buf: zlog_stream_buffer {
            data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
        },
        len: 0,
        buf_init_size: 0,
        prefix_len: 0,
        msg_prefix: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        msg_prefix_len: 0,
        msg_suffix: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        msg_suffix_len: 0,
        msg_final_suffix: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        msg_final_suffix_len: 0,
    };
    let mut prefix_len: size_t = strlen(prefix);
    let mut msg_len: size_t = strlen(msg);
    zlog_stream_init_internal(
        &raw mut stream,
        flags,
        msg_len.wrapping_add(prefix_len),
        0 as ::core::ffi::c_int,
    );
    zlog_stream_prefix_ex(&raw mut stream, function, line);
    zlog_stream_str(&raw mut stream, prefix, prefix_len);
    zlog_stream_str(&raw mut stream, msg, msg_len);
    zlog_stream_finish(&raw mut stream);
    zlog_stream_destroy(&raw mut stream);
}
unsafe extern "C" fn zlog_stream_buf_alloc_ex(
    mut stream: *mut zlog_stream,
    mut needed: size_t,
) -> zlog_bool {
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut size: size_t = if php_zend_type_core::value_is_nonzero((*stream).buf.size) {
        (*stream).buf.size
    } else {
        (*stream).buf_init_size
    };
    size = if (zlog_limit as size_t)
        < (if (if php_zend_type_core::ptr_is_present((*stream).buf.data.is_null()) {
            size << 1 as ::core::ffi::c_int
        } else {
            size
        }) > needed
        {
            (if php_zend_type_core::ptr_is_present((*stream).buf.data.is_null()) {
                size << 1 as ::core::ffi::c_int
            } else {
                size
            })
        } else {
            needed
        })
    {
        zlog_limit as size_t
    } else if (if php_zend_type_core::ptr_is_present((*stream).buf.data.is_null()) {
        size << 1 as ::core::ffi::c_int
    } else {
        size
    }) > needed
    {
        if php_zend_type_core::ptr_is_present((*stream).buf.data.is_null()) {
            size << 1 as ::core::ffi::c_int
        } else {
            size
        }
    } else {
        needed
    };
    buf = realloc((*stream).buf.data as *mut ::core::ffi::c_void, size)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
        return 0 as zlog_bool;
    }
    (*stream).buf.data = buf;
    (*stream).buf.size = size;
    return 1 as zlog_bool;
}
#[inline]
unsafe extern "C" fn zlog_stream_buf_alloc(mut stream: *mut zlog_stream) -> zlog_bool {
    if php_zend_type_core::ptr_is_present((*stream).buf.data.is_null())
        && (*stream).buf.size
            >= (if (zlog_limit as size_t) < (*stream).buf_init_size {
                zlog_limit as size_t
            } else {
                (*stream).buf_init_size
            })
    {
        return 1 as zlog_bool;
    }
    return zlog_stream_buf_alloc_ex(stream, 0 as size_t);
}
#[inline]
unsafe extern "C" fn zlog_stream_direct_write_ex(
    mut stream: *mut zlog_stream,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
    mut append: *const ::core::ffi::c_char,
    mut append_len: size_t,
) -> ssize_t {
    if (*stream).use_fd() != 0 {
        ({
            let mut __x: ssize_t = write(
                (*stream).fd,
                buf as *const ::core::ffi::c_void,
                len,
            ) as ssize_t;
        });
        if php_zend_type_core::value_is_positive(append_len) {
            ({
                let mut __x: ssize_t = write(
                    (*stream).fd,
                    append as *const ::core::ffi::c_void,
                    append_len,
                ) as ssize_t;
            });
        }
    }
    if (*stream).use_stderr() != 0 {
        ({
            let mut __x: ssize_t = write(
                2 as ::core::ffi::c_int,
                buf as *const ::core::ffi::c_void,
                len,
            ) as ssize_t;
        });
        if php_zend_type_core::value_is_positive(append_len) {
            ({
                let mut __x: ssize_t = write(
                    2 as ::core::ffi::c_int,
                    append as *const ::core::ffi::c_void,
                    append_len,
                ) as ssize_t;
            });
        }
    }
    return len as ssize_t;
}
unsafe extern "C" fn zlog_stream_direct_write(
    mut stream: *mut zlog_stream,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ssize_t {
    return zlog_stream_direct_write_ex(
        stream,
        buf,
        len,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
}
#[inline]
unsafe extern "C" fn zlog_stream_unbuffered_write(
    mut stream: *mut zlog_stream,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ssize_t {
    let mut append: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut append_len: size_t = 0 as size_t;
    let mut required_len: size_t = 0;
    let mut reserved_len: size_t = 0;
    let mut written: ssize_t = 0;
    if php_zend_type_core::value_is_zero((*stream).len) {
        (*stream).len = zlog_stream_prefix_ex(stream, (*stream).function, (*stream).line)
            as size_t;
    }
    reserved_len = (*stream)
        .len
        .wrapping_add((*stream).msg_suffix_len)
        .wrapping_add((*stream).msg_quote() as size_t);
    required_len = reserved_len.wrapping_add(len);
    if required_len >= zlog_limit as size_t {
        if (*stream).wrap() != 0 {
            let mut available_len: size_t = 0;
            if required_len == zlog_limit as size_t {
                append = ::core::ptr::null::<::core::ffi::c_char>();
                append_len = 0 as size_t;
            } else {
                append = b"\n\0" as *const u8 as *const ::core::ffi::c_char;
                append_len = 1 as size_t;
            }
            available_len = (zlog_limit as size_t)
                .wrapping_sub(reserved_len)
                .wrapping_sub(1 as size_t);
            zlog_stream_direct_write(stream, buf, available_len);
            if php_zend_type_core::ptr_is_present(append.is_null()) {
                if (*stream).msg_quote() != 0 {
                    zlog_stream_direct_write(
                        stream,
                        b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                        1 as size_t,
                    );
                }
                if php_zend_type_core::ptr_is_present((*stream).msg_suffix.is_null()) {
                    zlog_stream_direct_write(
                        stream,
                        (*stream).msg_suffix,
                        (*stream).msg_suffix_len,
                    );
                }
                zlog_stream_direct_write(stream, append, append_len);
            }
            (*stream).len = 0 as size_t;
            written = zlog_stream_unbuffered_write(
                stream,
                buf.offset(available_len as isize),
                len.wrapping_sub(available_len),
            );
            if php_zend_type_core::value_is_positive(written) {
                return available_len.wrapping_add(written as size_t) as ssize_t;
            }
            return written;
        }
        (*stream).set_full(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        if required_len == zlog_limit as size_t {
            append = ::core::ptr::null::<::core::ffi::c_char>();
        } else {
            append = b"...\0" as *const u8 as *const ::core::ffi::c_char;
            append_len = (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as size_t;
            len = (zlog_limit as size_t)
                .wrapping_sub((*stream).len)
                .wrapping_sub(append_len);
        }
    }
    written = zlog_stream_direct_write_ex(stream, buf, len, append, append_len);
    if php_zend_type_core::value_is_positive(written) {
        (*stream).len = (*stream).len.wrapping_add(written as size_t);
    }
    return written;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_start(mut stream: *mut zlog_stream) {
    (*stream).set_finished(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*stream).len = 0 as size_t;
    (*stream).set_full(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*stream).set_over_limit(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
}
unsafe extern "C" fn zlog_stream_buf_copy_cstr(
    mut stream: *mut zlog_stream,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> ssize_t {
    if (*stream).buf.size.wrapping_sub((*stream).len) <= str_len
        && zlog_stream_buf_alloc_ex(stream, str_len.wrapping_add((*stream).len)) == 0
    {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if (*stream).buf.size.wrapping_sub((*stream).len) <= str_len {
        (*stream).set_over_limit(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        str_len = (*stream).buf.size.wrapping_sub((*stream).len);
    }
    memcpy(
        (*stream).buf.data.offset((*stream).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        str_len,
    );
    (*stream).len = (*stream).len.wrapping_add(str_len);
    return str_len as ssize_t;
}
unsafe extern "C" fn zlog_stream_buf_copy_char(
    mut stream: *mut zlog_stream,
    mut c: ::core::ffi::c_char,
) -> ssize_t {
    if (*stream).buf.size == (*stream).len
        && zlog_stream_buf_alloc_ex(stream, 1 as size_t) == 0
    {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if (*stream).buf.size == (*stream).len {
        (*stream).set_over_limit(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        return 0 as ssize_t;
    }
    let fresh2 = (*stream).len;
    (*stream).len = (*stream).len.wrapping_add(1);
    *(*stream).buf.data.offset(fresh2 as isize) = c;
    return 1 as ssize_t;
}
unsafe extern "C" fn zlog_stream_buf_flush(mut stream: *mut zlog_stream) -> ssize_t {
    let mut written: ssize_t = 0;
    if (*stream).use_syslog() != 0 {
        zlog_stream_buf_copy_char(stream, '\0' as i32 as ::core::ffi::c_char);
        php_syslog(
            syslog_priorities[zlog_level as usize],
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*stream).buf.data,
        );
        (*stream).len = (*stream).len.wrapping_sub(1);
    }
    if (*stream).use_external_logger() != 0 {
        external_logger
            .expect(
                "non-null function pointer",
            )(
            (*stream).flags & ZLOG_LEVEL_MASK,
            (*stream).buf.data.offset((*stream).prefix_len as isize),
            (*stream).len.wrapping_sub((*stream).prefix_len),
        );
    }
    zlog_stream_buf_copy_char(stream, '\n' as i32 as ::core::ffi::c_char);
    written = zlog_stream_direct_write(stream, (*stream).buf.data, (*stream).len);
    (*stream).len = 0 as size_t;
    return written;
}
unsafe extern "C" fn zlog_stream_buf_append(
    mut stream: *mut zlog_stream,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> ssize_t {
    let mut available_len: size_t = 0;
    let mut required_len: size_t = 0;
    let mut reserved_len: size_t = 0;
    let mut over_limit: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::value_is_zero((*stream).len) {
        (*stream).len = zlog_stream_prefix_ex(stream, (*stream).function, (*stream).line)
            as size_t;
    }
    reserved_len = (*stream)
        .len
        .wrapping_add((*stream).msg_suffix_len)
        .wrapping_add((*stream).msg_quote() as size_t);
    required_len = reserved_len.wrapping_add(str_len);
    if required_len >= zlog_limit as size_t {
        let mut rhs = {
            over_limit = 1 as ::core::ffi::c_int;
            over_limit as ::core::ffi::c_uint
        } as ::core::ffi::c_uint;
        (*stream).set_over_limit(rhs);
        available_len = (zlog_limit as size_t)
            .wrapping_sub(reserved_len)
            .wrapping_sub(1 as size_t);
    } else {
        available_len = str_len;
    }
    if zlog_stream_buf_copy_cstr(stream, str, available_len) < 0 as ssize_t {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if php_zend_type_core::value_is_zero(over_limit) {
        return available_len as ssize_t;
    }
    if (*stream).wrap() != 0 {
        if (*stream).msg_quote() != 0 {
            zlog_stream_buf_copy_char(stream, '"' as i32 as ::core::ffi::c_char);
        }
        if php_zend_type_core::ptr_is_present((*stream).msg_suffix.is_null()) {
            zlog_stream_buf_copy_cstr(
                stream,
                (*stream).msg_suffix,
                (*stream).msg_suffix_len,
            );
        }
        zlog_stream_buf_flush(stream);
        zlog_stream_prefix_ex(stream, (*stream).function, (*stream).line);
        return available_len
            .wrapping_add(
                zlog_stream_buf_append(
                    stream,
                    str.offset(available_len as isize),
                    str_len.wrapping_sub(available_len),
                ) as size_t,
            ) as ssize_t;
    }
    (*stream).len = zlog_truncate_buf((*stream).buf.data, (*stream).len, 0 as size_t);
    (*stream).set_full(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    return available_len as ssize_t;
}
#[inline]
unsafe extern "C" fn zlog_stream_init_internal(
    mut stream: *mut zlog_stream,
    mut flags: ::core::ffi::c_int,
    mut capacity: size_t,
    mut fd: ::core::ffi::c_int,
) {
    if fd == 0 as ::core::ffi::c_int {
        fd = zlog_fd;
    }
    memset(
        stream as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zlog_stream>() as size_t,
    );
    (*stream).flags = flags;
    (*stream)
        .set_use_syslog(
            (fd == ZLOG_SYSLOG) as ::core::ffi::c_int as ::core::ffi::c_uint
                as ::core::ffi::c_uint,
        );
    (*stream)
        .set_use_fd(
            (fd > 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_uint
                as ::core::ffi::c_uint,
        );
    (*stream).fd = if fd > -(1 as ::core::ffi::c_int) { fd } else { STDERR_FILENO };
    (*stream).buf_init_size = capacity;
    if php_zend_type_core::flags_any_set(flags, ZLOG_ACCESS_LOG) {
        (*stream)
            .set_use_external_logger(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        (*stream).set_use_buffer(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        (*stream)
            .set_use_stderr(
                (fd < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_uint as ::core::ffi::c_uint,
            );
    } else {
        (*stream)
            .set_use_external_logger(
                external_logger.is_some() as ::core::ffi::c_int as ::core::ffi::c_uint
                    as ::core::ffi::c_uint,
            );
        (*stream)
            .set_use_buffer(
                (zlog_buffering as ::core::ffi::c_int != 0 || external_logger.is_some()
                    || php_zend_type_core::value_is_nonzero((*stream).use_syslog() as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_uint as ::core::ffi::c_uint,
            );
        (*stream)
            .set_use_stderr(
                (fd < 0 as ::core::ffi::c_int
                    || fd != STDERR_FILENO && fd != STDOUT_FILENO && php_zend_type_core::value_is_zero(launched)
                        && flags & ZLOG_LEVEL_MASK >= ZLOG_NOTICE as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_uint as ::core::ffi::c_uint,
            );
        (*stream)
            .set_prefix_buffer(
                (flags & ZLOG_LEVEL_MASK >= zlog_level
                    && (php_zend_type_core::value_is_nonzero((*stream).use_fd() as ::core::ffi::c_int)
                        || php_zend_type_core::value_is_nonzero((*stream).use_stderr() as ::core::ffi::c_int)
                        || php_zend_type_core::value_is_nonzero((*stream).use_syslog() as ::core::ffi::c_int)))
                    as ::core::ffi::c_int as ::core::ffi::c_uint as ::core::ffi::c_uint,
            );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_init(
    mut stream: *mut zlog_stream,
    mut flags: ::core::ffi::c_int,
) {
    zlog_stream_init_internal(stream, flags, 1024 as size_t, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_init_ex(
    mut stream: *mut zlog_stream,
    mut flags: ::core::ffi::c_int,
    mut fd: ::core::ffi::c_int,
) {
    zlog_stream_init_internal(stream, flags, 1024 as size_t, fd);
    (*stream).set_wrap(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_set_decorating(
    mut stream: *mut zlog_stream,
    mut decorate: zlog_bool,
) {
    if php_zend_type_core::value_is_nonzero(decorate) {
        (*stream).set_decorate(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    } else {
        (*stream).set_decorate(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        (*stream).set_msg_quote(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        (*stream).set_prefix_buffer(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_set_wrapping(
    mut stream: *mut zlog_stream,
    mut wrap: zlog_bool,
) {
    (*stream)
        .set_wrap(
            (if php_zend_type_core::value_is_nonzero(wrap as ::core::ffi::c_int) {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
        );
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_set_is_stdout(
    mut stream: *mut zlog_stream,
    mut is_stdout: zlog_bool,
) {
    (*stream)
        .set_is_stdout(
            (if php_zend_type_core::value_is_nonzero(is_stdout as ::core::ffi::c_int) {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
        );
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_set_child_pid(
    mut stream: *mut zlog_stream,
    mut child_pid: ::core::ffi::c_int,
) {
    (*stream).child_pid = child_pid;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_set_msg_quoting(
    mut stream: *mut zlog_stream,
    mut quote: zlog_bool,
) {
    (*stream)
        .set_msg_quote(
            (if php_zend_type_core::value_is_nonzero(quote as ::core::ffi::c_int)
                && php_zend_type_core::value_is_nonzero((*stream).decorate() as ::core::ffi::c_int)
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
        );
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_set_msg_prefix(
    mut stream: *mut zlog_stream,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> zlog_bool {
    let mut buf: [::core::ffi::c_char; 512] = [0; 512];
    let mut len: size_t = 0;
    let mut written: ::core::ffi::c_int = 0;
    let mut args_0: crate::valist::VaListImpl;
    if (*stream).decorate() == 0 {
        return ZLOG_TRUE as zlog_bool;
    }
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    written = ap_php_vsnprintf(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        fmt,
        args_0.as_va_list(),
    );
    if written < 0 as ::core::ffi::c_int {
        return ZLOG_FALSE as zlog_bool;
    }
    len = if (written as size_t)
        < (if (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
            .wrapping_sub(1 as usize) < (zlog_limit as size_t).wrapping_div(2 as size_t)
        {
            (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
                .wrapping_sub(1 as usize)
        } else {
            (zlog_limit as usize).wrapping_div(2 as usize)
        })
    {
        written as size_t
    } else if (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as usize)
        .wrapping_sub(1 as usize) < (zlog_limit as size_t).wrapping_div(2 as size_t)
    {
        (::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t)
            .wrapping_sub(1 as size_t)
    } else {
        (zlog_limit as size_t).wrapping_div(2 as size_t)
    };
    if (*stream).msg_prefix_len < len {
        (*stream).msg_prefix = (if php_zend_type_core::value_is_nonzero((*stream).msg_prefix_len) {
            realloc(
                (*stream).msg_prefix as *mut ::core::ffi::c_void,
                len.wrapping_add(1 as size_t),
            )
        } else {
            malloc(len.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent((*stream).msg_prefix.is_null()) {
            return ZLOG_FALSE as zlog_bool;
        }
    }
    memcpy(
        (*stream).msg_prefix as *mut ::core::ffi::c_void,
        &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        len,
    );
    *(*stream).msg_prefix.offset(len as isize) = 0 as ::core::ffi::c_char;
    (*stream).msg_prefix_len = len;
    return ZLOG_TRUE as zlog_bool;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_set_msg_suffix(
    mut stream: *mut zlog_stream,
    mut suffix: *const ::core::ffi::c_char,
    mut final_suffix: *const ::core::ffi::c_char,
) -> zlog_bool {
    let mut len: size_t = 0;
    if (*stream).wrap() == 0 || (*stream).decorate() == 0 {
        return ZLOG_TRUE as zlog_bool;
    }
    if php_zend_type_core::ptr_is_present(suffix.is_null()) && php_zend_type_core::ptr_is_present(final_suffix.is_null()) {
        (*stream).msg_suffix_len = strlen(suffix);
        (*stream).msg_final_suffix_len = strlen(final_suffix);
        len = (*stream)
            .msg_suffix_len
            .wrapping_add((*stream).msg_final_suffix_len)
            .wrapping_add(2 as size_t);
        if php_zend_type_core::ptr_is_present((*stream).msg_suffix.is_null()) {
            free((*stream).msg_suffix as *mut ::core::ffi::c_void);
        }
        (*stream).msg_suffix = malloc(len) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent((*stream).msg_suffix.is_null()) {
            return ZLOG_FALSE as zlog_bool;
        }
        (*stream).msg_final_suffix = (*stream)
            .msg_suffix
            .offset((*stream).msg_suffix_len as isize)
            .offset(1 as ::core::ffi::c_int as isize);
        memcpy(
            (*stream).msg_suffix as *mut ::core::ffi::c_void,
            suffix as *const ::core::ffi::c_void,
            (*stream).msg_suffix_len.wrapping_add(1 as size_t),
        );
        memcpy(
            (*stream).msg_final_suffix as *mut ::core::ffi::c_void,
            final_suffix as *const ::core::ffi::c_void,
            (*stream).msg_final_suffix_len.wrapping_add(1 as size_t),
        );
        return ZLOG_TRUE as zlog_bool;
    }
    if php_zend_type_core::ptr_is_present(suffix.is_null()) {
        (*stream).msg_suffix_len = strlen(suffix);
        len = (*stream).msg_suffix_len.wrapping_add(1 as size_t);
        if php_zend_type_core::ptr_is_present((*stream).msg_suffix.is_null()) {
            free((*stream).msg_suffix as *mut ::core::ffi::c_void);
        }
        (*stream).msg_suffix = malloc(len) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent((*stream).msg_suffix.is_null()) {
            return ZLOG_FALSE as zlog_bool;
        }
        memcpy(
            (*stream).msg_suffix as *mut ::core::ffi::c_void,
            suffix as *const ::core::ffi::c_void,
            len,
        );
        return ZLOG_TRUE as zlog_bool;
    }
    if php_zend_type_core::ptr_is_present(final_suffix.is_null()) {
        (*stream).msg_final_suffix_len = strlen(final_suffix);
        len = (*stream).msg_final_suffix_len.wrapping_add(1 as size_t);
        if php_zend_type_core::ptr_is_present((*stream).msg_final_suffix.is_null()) {
            free((*stream).msg_final_suffix as *mut ::core::ffi::c_void);
        }
        (*stream).msg_final_suffix = malloc(len) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent((*stream).msg_final_suffix.is_null()) {
            return ZLOG_FALSE as zlog_bool;
        }
        memcpy(
            (*stream).msg_final_suffix as *mut ::core::ffi::c_void,
            final_suffix as *const ::core::ffi::c_void,
            len,
        );
        return ZLOG_TRUE as zlog_bool;
    }
    return ZLOG_TRUE as zlog_bool;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_prefix_ex(
    mut stream: *mut zlog_stream,
    mut function: *const ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
) -> ssize_t {
    let mut len: size_t = 0;
    if (*stream).prefix_buffer() == 0 {
        return 0 as ssize_t;
    }
    if php_zend_type_core::value_is_nonzero((*stream).wrap() as ::core::ffi::c_int) && php_zend_type_core::ptr_is_absent((*stream).function.is_null()) {
        (*stream).function = function;
        (*stream).line = line;
    }
    if (*stream).use_buffer() != 0 {
        if zlog_stream_buf_alloc(stream) == 0 {
            return -(1 as ::core::ffi::c_int) as ssize_t;
        }
        len = zlog_buf_prefix(
            function,
            line,
            (*stream).flags,
            (*stream).buf.data,
            (*stream).buf.size,
            (*stream).use_syslog() as ::core::ffi::c_int,
        );
        if (len.wrapping_add(1 as size_t) <= (*stream).buf.size) as ::core::ffi::c_int
            as ::core::ffi::c_long == 0
        {
            len = if len.wrapping_add(1 as size_t) < zlog_limit as size_t {
                len.wrapping_add(1 as size_t)
            } else {
                zlog_limit as size_t
            };
            if zlog_stream_buf_alloc_ex(stream, len) == 0 {
                return -(1 as ::core::ffi::c_int) as ssize_t;
            }
            zlog_buf_prefix(
                function,
                line,
                (*stream).flags,
                (*stream).buf.data,
                (*stream).buf.size,
                (*stream).use_syslog() as ::core::ffi::c_int,
            );
        }
        (*stream).prefix_len = len;
        (*stream).len = (*stream).prefix_len;
        if php_zend_type_core::ptr_is_present((*stream).msg_prefix.is_null()) {
            zlog_stream_buf_copy_cstr(
                stream,
                (*stream).msg_prefix,
                (*stream).msg_prefix_len,
            );
        }
        if (*stream).msg_quote() != 0 {
            zlog_stream_buf_copy_char(stream, '"' as i32 as ::core::ffi::c_char);
        }
        return (*stream).len as ssize_t;
    } else {
        let mut sbuf: [::core::ffi::c_char; 1024] = [0; 1024];
        let mut written: ssize_t = 0;
        len = zlog_buf_prefix(
            function,
            line,
            (*stream).flags,
            &raw mut sbuf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
            (*stream).use_syslog() as ::core::ffi::c_int,
        );
        written = zlog_stream_direct_write(
            stream,
            &raw mut sbuf as *mut ::core::ffi::c_char,
            if len < ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize {
                len
            } else {
                ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t
            },
        );
        if php_zend_type_core::ptr_is_present((*stream).msg_prefix.is_null()) {
            written
                += zlog_stream_direct_write(
                    stream,
                    (*stream).msg_prefix,
                    (*stream).msg_prefix_len,
                );
        }
        if (*stream).msg_quote() != 0 {
            written
                += zlog_stream_direct_write(
                    stream,
                    b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                    1 as size_t,
                );
        }
        return written;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_vformat(
    mut stream: *mut zlog_stream,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) -> ssize_t {
    let mut sbuf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut len: size_t = 0;
    len = ap_php_vsnprintf(
        &raw mut sbuf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
        fmt,
        args.clone(),
    ) as size_t;
    if len >= ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize {
        len = (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize)
            .wrapping_sub(1 as usize) as size_t;
    }
    return zlog_stream_str(stream, &raw mut sbuf as *mut ::core::ffi::c_char, len);
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_format(
    mut stream: *mut zlog_stream,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> ssize_t {
    let mut len: ssize_t = 0;
    let mut args_0: crate::valist::VaListImpl;
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    len = zlog_stream_vformat(stream, fmt, args_0.as_va_list());
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_str(
    mut stream: *mut zlog_stream,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
) -> ssize_t {
    if php_zend_type_core::value_is_zero(str_len) || php_zend_type_core::value_is_nonzero((*stream).full() as ::core::ffi::c_int) {
        return 0 as ssize_t;
    }
    if (*stream).finished() != 0 {
        zlog_stream_start(stream);
    }
    if (*stream).use_buffer() != 0 {
        return zlog_stream_buf_append(stream, str, str_len);
    }
    return zlog_stream_unbuffered_write(stream, str, str_len);
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_char(
    mut stream: *mut zlog_stream,
    mut c: ::core::ffi::c_char,
) -> ssize_t {
    if (*stream).full() != 0 {
        return 0 as ssize_t;
    }
    if (*stream).finished() != 0 {
        zlog_stream_start(stream);
    }
    if (*stream).use_buffer() != 0 {
        return zlog_stream_buf_copy_char(stream, c);
    }
    let tmp: [::core::ffi::c_char; 1] = [c];
    return zlog_stream_direct_write(
        stream,
        &raw const tmp as *const ::core::ffi::c_char,
        1 as size_t,
    );
}
#[inline]
unsafe extern "C" fn zlog_stream_finish_buffer_suffix(mut stream: *mut zlog_stream) {
    if (*stream).msg_quote() != 0 {
        zlog_stream_buf_copy_char(stream, '"' as i32 as ::core::ffi::c_char);
    }
    if php_zend_type_core::ptr_is_present((*stream).msg_suffix.is_null()) {
        zlog_stream_buf_copy_cstr(
            stream,
            (*stream).msg_suffix,
            (*stream).msg_suffix_len,
        );
    }
    if php_zend_type_core::ptr_is_present((*stream).msg_final_suffix.is_null()) {
        if (*stream).len.wrapping_add((*stream).msg_final_suffix_len)
            >= zlog_limit as size_t
        {
            let mut quoting: zlog_bool = (*stream).msg_quote() as zlog_bool;
            let mut final_suffix_wrap: size_t = (*stream)
                .len
                .wrapping_add((*stream).msg_final_suffix_len)
                .wrapping_add(1 as size_t)
                .wrapping_sub(zlog_limit as size_t);
            zlog_stream_buf_copy_cstr(
                stream,
                (*stream).msg_final_suffix,
                (*stream).msg_final_suffix_len.wrapping_sub(final_suffix_wrap),
            );
            zlog_stream_buf_copy_char(stream, '\n' as i32 as ::core::ffi::c_char);
            zlog_stream_buf_flush(stream);
            (*stream).set_msg_quote(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            zlog_stream_prefix_ex(stream, (*stream).function, (*stream).line);
            (*stream)
                .set_msg_quote(quoting as ::core::ffi::c_uint as ::core::ffi::c_uint);
            zlog_stream_buf_copy_cstr(
                stream,
                (*stream)
                    .msg_final_suffix
                    .offset(
                        (*stream).msg_final_suffix_len.wrapping_sub(final_suffix_wrap)
                            as isize,
                    ),
                final_suffix_wrap,
            );
            zlog_stream_buf_copy_char(stream, '\n' as i32 as ::core::ffi::c_char);
        } else {
            zlog_stream_buf_copy_cstr(
                stream,
                (*stream).msg_final_suffix,
                (*stream).msg_final_suffix_len,
            );
        }
    }
}
#[inline]
unsafe extern "C" fn zlog_stream_finish_direct_suffix(mut stream: *mut zlog_stream) {
    if (*stream).msg_quote() != 0 {
        zlog_stream_direct_write(
            stream,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            1 as size_t,
        );
        (*stream).len = (*stream).len.wrapping_add(1);
    }
    if php_zend_type_core::ptr_is_present((*stream).msg_suffix.is_null()) {
        zlog_stream_direct_write(stream, (*stream).msg_suffix, (*stream).msg_suffix_len);
        (*stream).len = (*stream).len.wrapping_add((*stream).msg_suffix_len);
    }
    if php_zend_type_core::ptr_is_present((*stream).msg_final_suffix.is_null()) {
        if (*stream).len.wrapping_add((*stream).msg_final_suffix_len)
            >= zlog_limit as size_t
        {
            let mut quoting: zlog_bool = (*stream).msg_quote() as zlog_bool;
            let mut final_suffix_wrap: size_t = (*stream)
                .len
                .wrapping_add((*stream).msg_final_suffix_len)
                .wrapping_add(1 as size_t)
                .wrapping_sub(zlog_limit as size_t);
            zlog_stream_direct_write_ex(
                stream,
                (*stream).msg_final_suffix,
                (*stream).msg_final_suffix_len.wrapping_sub(final_suffix_wrap),
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                1 as size_t,
            );
            (*stream).set_msg_quote(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            zlog_stream_prefix_ex(stream, (*stream).function, (*stream).line);
            (*stream)
                .set_msg_quote(quoting as ::core::ffi::c_uint as ::core::ffi::c_uint);
            zlog_stream_direct_write_ex(
                stream,
                (*stream)
                    .msg_final_suffix
                    .offset(
                        (*stream).msg_final_suffix_len.wrapping_sub(final_suffix_wrap)
                            as isize,
                    ),
                final_suffix_wrap,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                1 as size_t,
            );
        } else {
            zlog_stream_direct_write_ex(
                stream,
                (*stream).msg_final_suffix,
                (*stream).msg_final_suffix_len,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                1 as size_t,
            );
        }
    } else {
        zlog_stream_direct_write(
            stream,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            1 as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_finish(mut stream: *mut zlog_stream) -> zlog_bool {
    if (*stream).finished() as ::core::ffi::c_int != 0 || php_zend_type_core::value_is_zero((*stream).len) {
        return ZLOG_TRUE as zlog_bool;
    }
    if (*stream).use_buffer() != 0 {
        if (*stream).decorate() != 0 {
            zlog_stream_finish_buffer_suffix(stream);
        }
        zlog_stream_buf_flush(stream);
    } else if (*stream).decorate() != 0 {
        zlog_stream_finish_direct_suffix(stream);
    } else {
        zlog_stream_direct_write(
            stream,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            1 as size_t,
        );
    }
    (*stream).set_finished(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    return ZLOG_TRUE as zlog_bool;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_destroy(mut stream: *mut zlog_stream) {
    if php_zend_type_core::ptr_is_present((*stream).buf.data.is_null()) {
        free((*stream).buf.data as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*stream).msg_prefix.is_null()) {
        free((*stream).msg_prefix as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*stream).msg_suffix.is_null()) {
        free((*stream).msg_suffix as *mut ::core::ffi::c_void);
    } else if php_zend_type_core::ptr_is_present((*stream).msg_final_suffix.is_null()) {
        free((*stream).msg_final_suffix as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_close(mut stream: *mut zlog_stream) -> zlog_bool {
    let mut finished: zlog_bool = zlog_stream_finish(stream);
    zlog_stream_destroy(stream);
    return finished;
}
#[no_mangle]
pub unsafe extern "C" fn zlog_stream_is_over_limit(
    mut stream: *mut zlog_stream,
) -> zlog_bool {
    return (*stream).over_limit() as zlog_bool;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
