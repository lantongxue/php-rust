// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct fpm_scoreboard_s {
    _private: [u8; 0],
}
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn write(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ssize_t;
    fn pipe(__pipedes: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn dup(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn dup2(__fd: ::core::ffi::c_int, __fd2: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn isatty(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn php_openlog(
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
    );
    fn php_closelog();
    static mut fpm_globals: fpm_globals_s;
    static mut fpm_global_config: fpm_global_config_s;
    fn zlog_set_fd(
        new_fd: ::core::ffi::c_int,
        is_stderr: zlog_bool,
    ) -> ::core::ffi::c_int;
    fn zlog_set_launched();
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn zlog_stream_init_ex(
        stream: *mut zlog_stream,
        flags: ::core::ffi::c_int,
        fd: ::core::ffi::c_int,
    );
    fn zlog_stream_set_decorating(stream: *mut zlog_stream, decorate: zlog_bool);
    fn zlog_stream_set_wrapping(stream: *mut zlog_stream, wrap: zlog_bool);
    fn zlog_stream_set_is_stdout(stream: *mut zlog_stream, is_stdout: zlog_bool);
    fn zlog_stream_set_child_pid(
        stream: *mut zlog_stream,
        child_pid: ::core::ffi::c_int,
    );
    fn zlog_stream_set_msg_quoting(stream: *mut zlog_stream, quote: zlog_bool);
    fn zlog_stream_set_msg_prefix(
        stream: *mut zlog_stream,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> zlog_bool;
    fn zlog_stream_set_msg_suffix(
        stream: *mut zlog_stream,
        suffix: *const ::core::ffi::c_char,
        final_suffix: *const ::core::ffi::c_char,
    ) -> zlog_bool;
    fn zlog_stream_str(
        stream: *mut zlog_stream,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
    ) -> ssize_t;
    fn zlog_stream_finish(stream: *mut zlog_stream) -> zlog_bool;
    fn fpm_event_set(
        ev: *mut fpm_event_s,
        fd: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        callback: Option<
            unsafe extern "C" fn(
                *mut fpm_event_s,
                ::core::ffi::c_short,
                *mut ::core::ffi::c_void,
            ) -> (),
        >,
        arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn fpm_event_add(
        ev: *mut fpm_event_s,
        timeout: ::core::ffi::c_ulong,
    ) -> ::core::ffi::c_int;
    fn fpm_event_del(ev: *mut fpm_event_s) -> ::core::ffi::c_int;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_event_s {
    pub fd: ::core::ffi::c_int,
    pub timeout: timeval,
    pub frequency: timeval,
    pub callback: Option<
        unsafe extern "C" fn(
            *mut fpm_event_s,
            ::core::ffi::c_short,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
    pub arg: *mut ::core::ffi::c_void,
    pub flags: ::core::ffi::c_int,
    pub index: ::core::ffi::c_int,
    pub which: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_child_s {
    pub prev: *mut fpm_child_s,
    pub next: *mut fpm_child_s,
    pub started: timeval,
    pub wp: *mut fpm_worker_pool_s,
    pub ev_stdout: fpm_event_s,
    pub ev_stderr: fpm_event_s,
    pub ev_free: fpm_event_s,
    pub shm_slot_i: ::core::ffi::c_int,
    pub fd_stdout: ::core::ffi::c_int,
    pub fd_stderr: ::core::ffi::c_int,
    pub tracer: Option<unsafe extern "C" fn(*mut fpm_child_s) -> ()>,
    pub slow_logged: timeval,
    pub idle_kill: bool,
    pub postponed_free: bool,
    pub pid: pid_t,
    pub scoreboard_i: ::core::ffi::c_int,
    pub log_stream: *mut zlog_stream,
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
static mut fd_stderr_original: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut fd_stdout: [::core::ffi::c_int; 2] = [0; 2];
static mut fd_stderr: [::core::ffi::c_int; 2] = [0; 2];
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_init_main() -> ::core::ffi::c_int {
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
#[inline]
unsafe extern "C" fn fpm_use_error_log() -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(fpm_global_config.daemonize)
        || isatty(STDERR_FILENO) == 0 && php_zend_type_core::value_is_zero(fpm_globals.force_stderr)
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_init_final() -> ::core::ffi::c_int {
    if 0 as ::core::ffi::c_int > fpm_stdio_redirect_stderr_to_error_log()
        || 0 as ::core::ffi::c_int > fpm_stdio_redirect_stderr_to_dev_null_for_syslog()
    {
        return -(1 as ::core::ffi::c_int);
    }
    zlog_set_launched();
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_save_original_stderr() -> ::core::ffi::c_int {
    zlog_ex(
        b"fpm_stdio_save_original_stderr\0" as *const u8 as *const ::core::ffi::c_char,
        81 as ::core::ffi::c_int,
        ZLOG_DEBUG as ::core::ffi::c_int,
        b"saving original STDERR fd: dup()\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fd_stderr_original = dup(STDERR_FILENO);
    if 0 as ::core::ffi::c_int > fd_stderr_original {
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
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_restore_original_stderr(
    mut close_after_restore: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if -(1 as ::core::ffi::c_int) != fd_stderr_original {
        zlog_ex(
            b"fpm_stdio_restore_original_stderr\0" as *const u8
                as *const ::core::ffi::c_char,
            95 as ::core::ffi::c_int,
            ZLOG_DEBUG as ::core::ffi::c_int,
            b"restoring original STDERR fd: dup2()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if 0 as ::core::ffi::c_int > dup2(fd_stderr_original, STDERR_FILENO) {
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
            close(fd_stderr_original);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_redirect_stderr_to_error_log() -> ::core::ffi::c_int {
    if fpm_use_error_log() != 0 {
        if fpm_globals.error_log_fd > 0 as ::core::ffi::c_int
            && fpm_globals.error_log_fd != STDERR_FILENO
        {
            if 0 as ::core::ffi::c_int > dup2(fpm_globals.error_log_fd, STDERR_FILENO) {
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
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_redirect_stderr_to_dev_null_for_syslog() -> ::core::ffi::c_int {
    if fpm_use_error_log() != 0 {
        if fpm_globals.error_log_fd == ZLOG_SYSLOG {
            dup2(STDOUT_FILENO, STDERR_FILENO);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_init_child(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    if fpm_globals.error_log_fd == ZLOG_SYSLOG {
        php_closelog();
    } else if fpm_globals.error_log_fd > 0 as ::core::ffi::c_int {
        close(fpm_globals.error_log_fd);
    }
    fpm_globals.error_log_fd = -(1 as ::core::ffi::c_int);
    zlog_set_fd(-(1 as ::core::ffi::c_int), 0 as zlog_bool);
    return 0 as ::core::ffi::c_int;
}
pub const FPM_STDIO_CMD_FLUSH: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"\0fscf\0")
};
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_flush_child() -> ::core::ffi::c_int {
    return write(
        STDERR_FILENO,
        FPM_STDIO_CMD_FLUSH.as_ptr() as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    ) as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_stdio_child_said(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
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
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_prepare_pipes(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    if 0 as ::core::ffi::c_int == (*(*(*child).wp).config).catch_workers_output {
        return 0 as ::core::ffi::c_int;
    }
    if 0 as ::core::ffi::c_int > pipe(&raw mut fd_stdout as *mut ::core::ffi::c_int) {
        zlog_ex(
            b"fpm_stdio_prepare_pipes\0" as *const u8 as *const ::core::ffi::c_char,
            295 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to prepare the stdout pipe\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int > pipe(&raw mut fd_stderr as *mut ::core::ffi::c_int) {
        zlog_ex(
            b"fpm_stdio_prepare_pipes\0" as *const u8 as *const ::core::ffi::c_char,
            300 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to prepare the stderr pipe\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        close(fd_stdout[0 as ::core::ffi::c_int as usize]);
        close(fd_stdout[1 as ::core::ffi::c_int as usize]);
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int
        > fd_set_blocked(
            fd_stdout[0 as ::core::ffi::c_int as usize],
            0 as ::core::ffi::c_int,
        )
        || 0 as ::core::ffi::c_int
            > fd_set_blocked(
                fd_stderr[0 as ::core::ffi::c_int as usize],
                0 as ::core::ffi::c_int,
            )
    {
        zlog_ex(
            b"fpm_stdio_prepare_pipes\0" as *const u8 as *const ::core::ffi::c_char,
            307 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to unblock pipes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        close(fd_stdout[0 as ::core::ffi::c_int as usize]);
        close(fd_stdout[1 as ::core::ffi::c_int as usize]);
        close(fd_stderr[0 as ::core::ffi::c_int as usize]);
        close(fd_stderr[1 as ::core::ffi::c_int as usize]);
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_parent_use_pipes(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    if 0 as ::core::ffi::c_int == (*(*(*child).wp).config).catch_workers_output {
        return 0 as ::core::ffi::c_int;
    }
    close(fd_stdout[1 as ::core::ffi::c_int as usize]);
    close(fd_stderr[1 as ::core::ffi::c_int as usize]);
    (*child).fd_stdout = fd_stdout[0 as ::core::ffi::c_int as usize];
    (*child).fd_stderr = fd_stderr[0 as ::core::ffi::c_int as usize];
    fpm_event_set(
        &raw mut (*child).ev_stdout,
        (*child).fd_stdout,
        FPM_EV_READ,
        Some(
            fpm_stdio_child_said
                as unsafe extern "C" fn(
                    *mut fpm_event_s,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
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
                as unsafe extern "C" fn(
                    *mut fpm_event_s,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        child as *mut ::core::ffi::c_void,
    );
    fpm_event_add(&raw mut (*child).ev_stderr, 0 as ::core::ffi::c_ulong);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_discard_pipes(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    if 0 as ::core::ffi::c_int == (*(*(*child).wp).config).catch_workers_output {
        return 0 as ::core::ffi::c_int;
    }
    close(fd_stdout[1 as ::core::ffi::c_int as usize]);
    close(fd_stderr[1 as ::core::ffi::c_int as usize]);
    close(fd_stdout[0 as ::core::ffi::c_int as usize]);
    close(fd_stderr[0 as ::core::ffi::c_int as usize]);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_child_use_pipes(mut child: *mut fpm_child_s) {
    if (*(*(*child).wp).config).catch_workers_output != 0 {
        dup2(fd_stdout[1 as ::core::ffi::c_int as usize], STDOUT_FILENO);
        dup2(fd_stderr[1 as ::core::ffi::c_int as usize], STDERR_FILENO);
        close(fd_stdout[0 as ::core::ffi::c_int as usize]);
        close(fd_stdout[1 as ::core::ffi::c_int as usize]);
        close(fd_stderr[0 as ::core::ffi::c_int as usize]);
        close(fd_stderr[1 as ::core::ffi::c_int as usize]);
    } else {
        dup2(STDOUT_FILENO, STDERR_FILENO);
    };
}
#[no_mangle]
pub unsafe extern "C" fn fpm_stdio_open_error_log(
    mut reopen: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut fd: ::core::ffi::c_int = 0;
    if strcasecmp(
        fpm_global_config.error_log,
        b"syslog\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        php_openlog(
            fpm_global_config.syslog_ident,
            LOG_PID | LOG_CONS,
            fpm_global_config.syslog_facility,
        );
        fpm_globals.error_log_fd = ZLOG_SYSLOG;
        if fpm_use_error_log() != 0 {
            zlog_set_fd(fpm_globals.error_log_fd, 0 as zlog_bool);
        }
        return 0 as ::core::ffi::c_int;
    }
    fd = open(
        fpm_global_config.error_log,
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
            fpm_global_config.error_log,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_nonzero(reopen) {
        dup2(fd, fpm_globals.error_log_fd);
        close(fd);
        fd = fpm_globals.error_log_fd;
    } else {
        fpm_globals.error_log_fd = fd;
        if fpm_use_error_log() != 0 {
            let mut is_stderr: bool = strcmp(
                fpm_global_config.error_log,
                b"/dev/stderr\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
                || strcmp(
                    fpm_global_config.error_log,
                    b"/proc/self/fd/2\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int;
            zlog_set_fd(fpm_globals.error_log_fd, is_stderr as zlog_bool);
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
pub const STREAM_SET_MSG_PREFIX_FMT: [::core::ffi::c_char; 34] = unsafe {
    ::core::mem::transmute::<
        [u8; 34],
        [::core::ffi::c_char; 34],
    >(*b"[pool %s] child %d said into %s: \0")
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __S_IREAD: ::core::ffi::c_int = 0o400 as ::core::ffi::c_int;
pub const __S_IWRITE: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
