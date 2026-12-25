// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn zend_memory_peak_usage(real_usage: bool) -> size_t;
    fn time(__timer: *mut time_t) -> time_t;
    fn fpm_php_script_filename() -> *mut ::core::ffi::c_char;
    fn fpm_php_request_uri() -> *mut ::core::ffi::c_char;
    fn fpm_php_request_method() -> *mut ::core::ffi::c_char;
    fn fpm_php_query_string() -> *mut ::core::ffi::c_char;
    fn fpm_php_auth_user() -> *mut ::core::ffi::c_char;
    fn fpm_php_content_length() -> size_t;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn fpm_scoreboard_update_begin(scoreboard: *mut fpm_scoreboard_s);
    fn fpm_scoreboard_update_commit(
        idle: ::core::ffi::c_int,
        active: ::core::ffi::c_int,
        lq: ::core::ffi::c_int,
        lq_len: ::core::ffi::c_int,
        requests: ::core::ffi::c_int,
        max_children_reached: ::core::ffi::c_int,
        slow_rq: ::core::ffi::c_int,
        memory_max: size_t,
        action: ::core::ffi::c_int,
        scoreboard: *mut fpm_scoreboard_s,
    );
    fn fpm_scoreboard_proc_get_from_child(
        child: *mut fpm_child_s,
    ) -> *mut fpm_scoreboard_proc_s;
    fn fpm_scoreboard_proc_acquire(
        scoreboard: *mut fpm_scoreboard_s,
        child_index: ::core::ffi::c_int,
        nohang: ::core::ffi::c_int,
    ) -> *mut fpm_scoreboard_proc_s;
    fn fpm_scoreboard_proc_release(proc_0: *mut fpm_scoreboard_proc_s);
    fn times(__buffer: *mut tms) -> clock_t;
    fn fpm_clock_get(tv: *mut timeval) -> ::core::ffi::c_int;
    fn fpm_trace_signal(pid: pid_t) -> ::core::ffi::c_int;
    fn fpm_pctl_kill(pid: pid_t, how: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn fpm_php_trace(_: *mut fpm_child_s);
}
pub type size_t = usize;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type clock_t = __clock_t;
pub type time_t = __time_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
pub struct fpm_scoreboard_s {
    pub c2rust_unnamed: C2RustUnnamed_0,
    pub writer_active: atomic_t,
    pub reader_count: ::core::ffi::c_uint,
    pub pool: [::core::ffi::c_char; 32],
    pub pm: ::core::ffi::c_int,
    pub start_epoch: time_t,
    pub idle: ::core::ffi::c_int,
    pub active: ::core::ffi::c_int,
    pub active_max: ::core::ffi::c_int,
    pub requests: ::core::ffi::c_ulong,
    pub max_children_reached: ::core::ffi::c_uint,
    pub lq: ::core::ffi::c_int,
    pub lq_max: ::core::ffi::c_int,
    pub lq_len: ::core::ffi::c_uint,
    pub nprocs: ::core::ffi::c_uint,
    pub free_proc: ::core::ffi::c_int,
    pub slow_rq: ::core::ffi::c_ulong,
    pub memory_peak: size_t,
    pub shared: *mut fpm_scoreboard_s,
    pub procs: [fpm_scoreboard_proc_s; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_scoreboard_proc_s {
    pub c2rust_unnamed: C2RustUnnamed,
    pub used: ::core::ffi::c_int,
    pub start_epoch: time_t,
    pub pid: pid_t,
    pub requests: ::core::ffi::c_ulong,
    pub request_stage: fpm_request_stage_e,
    pub accepted: timeval,
    pub duration: timeval,
    pub accepted_epoch: time_t,
    pub tv: timeval,
    pub request_uri: [::core::ffi::c_char; 512],
    pub query_string: [::core::ffi::c_char; 2048],
    pub request_method: [::core::ffi::c_char; 16],
    pub content_length: size_t,
    pub script_filename: [::core::ffi::c_char; 512],
    pub auth_user: [::core::ffi::c_char; 32],
    pub cpu_accepted: tms,
    pub cpu_duration: timeval,
    pub last_request_cpu: tms,
    pub last_request_cpu_duration: timeval,
    pub memory: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tms {
    pub tms_utime: clock_t,
    pub tms_stime: clock_t,
    pub tms_cutime: clock_t,
    pub tms_cstime: clock_t,
}
pub type fpm_request_stage_e = ::core::ffi::c_uint;
pub const FPM_REQUEST_FINISHED: fpm_request_stage_e = 6;
pub const FPM_REQUEST_END: fpm_request_stage_e = 5;
pub const FPM_REQUEST_EXECUTING: fpm_request_stage_e = 4;
pub const FPM_REQUEST_INFO: fpm_request_stage_e = 3;
pub const FPM_REQUEST_READING_HEADERS: fpm_request_stage_e = 2;
pub const FPM_REQUEST_ACCEPTING: fpm_request_stage_e = 1;
pub const FPM_REQUEST_CREATING: fpm_request_stage_e = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub lock: atomic_t,
    pub dummy: [::core::ffi::c_char; 16],
}
pub type atomic_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub lock: atomic_t,
    pub dummy: [::core::ffi::c_char; 16],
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
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const FPM_PCTL_KILL: C2RustUnnamed_1 = 4;
pub const FPM_PCTL_QUIT: C2RustUnnamed_1 = 3;
pub const FPM_PCTL_CONT: C2RustUnnamed_1 = 2;
pub const FPM_PCTL_STOP: C2RustUnnamed_1 = 1;
pub const FPM_PCTL_TERM: C2RustUnnamed_1 = 0;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_2 = 5;
pub const ZLOG_ERROR: C2RustUnnamed_2 = 4;
pub const ZLOG_WARNING: C2RustUnnamed_2 = 3;
pub const ZLOG_NOTICE: C2RustUnnamed_2 = 2;
pub const ZLOG_DEBUG: C2RustUnnamed_2 = 1;
pub const FPM_SCOREBOARD_ACTION_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FPM_SCOREBOARD_ACTION_INC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn str_purify_filename(
    mut dst: *mut ::core::ffi::c_char,
    mut src: *mut ::core::ffi::c_char,
    mut size: size_t,
) -> *mut ::core::ffi::c_char {
    let mut d: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    d = dst;
    end = dst.offset(size as isize).offset(-(1 as ::core::ffi::c_int as isize));
    while d < end && php_zend_type_core::value_is_nonzero(*src as ::core::ffi::c_int) {
        if (*(src as *mut ::core::ffi::c_uchar) as ::core::ffi::c_int) < ' ' as i32
            || *(src as *mut ::core::ffi::c_uchar) as ::core::ffi::c_int
                > '\u{7f}' as i32
        {
            *d = '.' as i32 as ::core::ffi::c_char;
        } else {
            *d = *src;
        }
        d = d.offset(1);
        src = src.offset(1);
    }
    *d = '\0' as i32 as ::core::ffi::c_char;
    return d;
}
static mut requests_stages: [*const ::core::ffi::c_char; 7] = [
    b"Creating\0" as *const u8 as *const ::core::ffi::c_char,
    b"Idle\0" as *const u8 as *const ::core::ffi::c_char,
    b"Reading headers\0" as *const u8 as *const ::core::ffi::c_char,
    b"Getting request information\0" as *const u8 as *const ::core::ffi::c_char,
    b"Running\0" as *const u8 as *const ::core::ffi::c_char,
    b"Ending\0" as *const u8 as *const ::core::ffi::c_char,
    b"Finishing\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub unsafe extern "C" fn fpm_request_get_stage_name(
    mut stage: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    return requests_stages[stage as usize];
}
#[no_mangle]
pub unsafe extern "C" fn fpm_request_accepting() {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    fpm_clock_get(&raw mut now);
    fpm_scoreboard_update_begin(::core::ptr::null_mut::<fpm_scoreboard_s>());
    proc_0 = fpm_scoreboard_proc_acquire(
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        zlog_ex(
            b"fpm_request_accepting\0" as *const u8 as *const ::core::ffi::c_char,
            49 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to acquire proc scoreboard\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*proc_0).request_stage = FPM_REQUEST_ACCEPTING;
    (*proc_0).tv = now;
    fpm_scoreboard_proc_release(proc_0);
    fpm_scoreboard_update_commit(
        1 as ::core::ffi::c_int,
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as size_t,
        FPM_SCOREBOARD_ACTION_INC,
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_request_reading_headers() {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut now_epoch: clock_t = 0;
    let mut cpu: tms = tms {
        tms_utime: 0,
        tms_stime: 0,
        tms_cutime: 0,
        tms_cstime: 0,
    };
    fpm_clock_get(&raw mut now);
    now_epoch = time(::core::ptr::null_mut::<time_t>()) as clock_t;
    times(&raw mut cpu);
    fpm_scoreboard_update_begin(::core::ptr::null_mut::<fpm_scoreboard_s>());
    proc_0 = fpm_scoreboard_proc_acquire(
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        zlog_ex(
            b"fpm_request_reading_headers\0" as *const u8 as *const ::core::ffi::c_char,
            81 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to acquire proc scoreboard\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*proc_0).request_stage = FPM_REQUEST_READING_HEADERS;
    (*proc_0).tv = now;
    (*proc_0).accepted = now;
    (*proc_0).accepted_epoch = now_epoch as time_t;
    (*proc_0).cpu_accepted = cpu;
    (*proc_0).requests = (*proc_0).requests.wrapping_add(1);
    (*proc_0).request_uri[0 as ::core::ffi::c_int as usize] = '\0' as i32
        as ::core::ffi::c_char;
    (*proc_0).request_method[0 as ::core::ffi::c_int as usize] = '\0' as i32
        as ::core::ffi::c_char;
    (*proc_0).script_filename[0 as ::core::ffi::c_int as usize] = '\0' as i32
        as ::core::ffi::c_char;
    (*proc_0).query_string[0 as ::core::ffi::c_int as usize] = '\0' as i32
        as ::core::ffi::c_char;
    (*proc_0).auth_user[0 as ::core::ffi::c_int as usize] = '\0' as i32
        as ::core::ffi::c_char;
    (*proc_0).content_length = 0 as size_t;
    fpm_scoreboard_proc_release(proc_0);
    fpm_scoreboard_update_commit(
        -(1 as ::core::ffi::c_int),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as size_t,
        FPM_SCOREBOARD_ACTION_INC,
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_request_info() {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut request_uri: *mut ::core::ffi::c_char = fpm_php_request_uri();
    let mut request_method: *mut ::core::ffi::c_char = fpm_php_request_method();
    let mut script_filename: *mut ::core::ffi::c_char = fpm_php_script_filename();
    let mut query_string: *mut ::core::ffi::c_char = fpm_php_query_string();
    let mut auth_user: *mut ::core::ffi::c_char = fpm_php_auth_user();
    let mut content_length: size_t = fpm_php_content_length();
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    fpm_clock_get(&raw mut now);
    proc_0 = fpm_scoreboard_proc_acquire(
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        zlog_ex(
            b"fpm_request_info\0" as *const u8 as *const ::core::ffi::c_char,
            120 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to acquire proc scoreboard\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*proc_0).request_stage = FPM_REQUEST_INFO;
    (*proc_0).tv = now;
    if php_zend_type_core::ptr_is_present(request_uri.is_null()) {
        strlcpy(
            &raw mut (*proc_0).request_uri as *mut ::core::ffi::c_char,
            request_uri,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
    }
    if php_zend_type_core::ptr_is_present(request_method.is_null()) {
        strlcpy(
            &raw mut (*proc_0).request_method as *mut ::core::ffi::c_char,
            request_method,
            ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
        );
    }
    if php_zend_type_core::ptr_is_present(query_string.is_null()) {
        strlcpy(
            &raw mut (*proc_0).query_string as *mut ::core::ffi::c_char,
            query_string,
            ::core::mem::size_of::<[::core::ffi::c_char; 2048]>() as size_t,
        );
    }
    if php_zend_type_core::ptr_is_present(auth_user.is_null()) {
        strlcpy(
            &raw mut (*proc_0).auth_user as *mut ::core::ffi::c_char,
            auth_user,
            ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
        );
    }
    (*proc_0).content_length = content_length;
    if php_zend_type_core::ptr_is_present(script_filename.is_null()) {
        strlcpy(
            &raw mut (*proc_0).script_filename as *mut ::core::ffi::c_char,
            script_filename,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
    }
    fpm_scoreboard_proc_release(proc_0);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_request_executing() {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    fpm_clock_get(&raw mut now);
    proc_0 = fpm_scoreboard_proc_acquire(
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        zlog_ex(
            b"fpm_request_executing\0" as *const u8 as *const ::core::ffi::c_char,
            163 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to acquire proc scoreboard\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*proc_0).request_stage = FPM_REQUEST_EXECUTING;
    (*proc_0).tv = now;
    fpm_scoreboard_proc_release(proc_0);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_request_end() {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut cpu: tms = tms {
        tms_utime: 0,
        tms_stime: 0,
        tms_cutime: 0,
        tms_cstime: 0,
    };
    let mut memory: size_t = zend_memory_peak_usage(1 as ::core::ffi::c_int != 0);
    fpm_clock_get(&raw mut now);
    times(&raw mut cpu);
    proc_0 = fpm_scoreboard_proc_acquire(
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        zlog_ex(
            b"fpm_request_end\0" as *const u8 as *const ::core::ffi::c_char,
            188 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to acquire proc scoreboard\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*proc_0).request_stage = FPM_REQUEST_FINISHED;
    (*proc_0).tv = now;
    (*proc_0).duration.tv_sec = now.tv_sec - (*proc_0).accepted.tv_sec;
    (*proc_0).duration.tv_usec = now.tv_usec - (*proc_0).accepted.tv_usec;
    if php_zend_type_core::value_is_negative((*proc_0).duration.tv_usec) {
        (*proc_0).duration.tv_sec -= 1;
        (*proc_0).duration.tv_usec += 1000000 as __suseconds_t;
    }
    (*proc_0).cpu_duration.tv_sec = (*proc_0).tv.tv_sec - (*proc_0).accepted.tv_sec;
    (*proc_0).cpu_duration.tv_usec = (*proc_0).tv.tv_usec - (*proc_0).accepted.tv_usec;
    if php_zend_type_core::value_is_negative((*proc_0).cpu_duration.tv_usec) {
        (*proc_0).cpu_duration.tv_sec -= 1;
        (*proc_0).cpu_duration.tv_usec += 1000000 as __suseconds_t;
    }
    (*proc_0).last_request_cpu.tms_utime = cpu.tms_utime
        - (*proc_0).cpu_accepted.tms_utime;
    (*proc_0).last_request_cpu.tms_stime = cpu.tms_stime
        - (*proc_0).cpu_accepted.tms_stime;
    (*proc_0).last_request_cpu.tms_cutime = cpu.tms_cutime
        - (*proc_0).cpu_accepted.tms_cutime;
    (*proc_0).last_request_cpu.tms_cstime = cpu.tms_cstime
        - (*proc_0).cpu_accepted.tms_cstime;
    (*proc_0).memory = memory;
    fpm_scoreboard_proc_release(proc_0);
    fpm_scoreboard_update_commit(
        -(1 as ::core::ffi::c_int),
        -(1 as ::core::ffi::c_int),
        -(1 as ::core::ffi::c_int),
        -(1 as ::core::ffi::c_int),
        -(1 as ::core::ffi::c_int),
        -(1 as ::core::ffi::c_int),
        -(1 as ::core::ffi::c_int),
        (*proc_0).memory,
        FPM_SCOREBOARD_ACTION_SET,
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_request_finished() {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    fpm_clock_get(&raw mut now);
    proc_0 = fpm_scoreboard_proc_acquire(
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        zlog_ex(
            b"fpm_request_finished\0" as *const u8 as *const ::core::ffi::c_char,
            217 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to acquire proc scoreboard\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*proc_0).request_stage = FPM_REQUEST_FINISHED;
    (*proc_0).tv = now;
    fpm_scoreboard_proc_release(proc_0);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_request_check_timed_out(
    mut child: *mut fpm_child_s,
    mut now: *mut timeval,
    mut terminate_timeout: ::core::ffi::c_int,
    mut slowlog_timeout: ::core::ffi::c_int,
    mut track_finished: ::core::ffi::c_int,
) {
    let mut proc_0: fpm_scoreboard_proc_s = fpm_scoreboard_proc_s {
        c2rust_unnamed: C2RustUnnamed { lock: 0 },
        used: 0,
        start_epoch: 0,
        pid: 0,
        requests: 0,
        request_stage: FPM_REQUEST_CREATING,
        accepted: timeval { tv_sec: 0, tv_usec: 0 },
        duration: timeval { tv_sec: 0, tv_usec: 0 },
        accepted_epoch: 0,
        tv: timeval { tv_sec: 0, tv_usec: 0 },
        request_uri: [0; 512],
        query_string: [0; 2048],
        request_method: [0; 16],
        content_length: 0,
        script_filename: [0; 512],
        auth_user: [0; 32],
        cpu_accepted: tms {
            tms_utime: 0,
            tms_stime: 0,
            tms_cutime: 0,
            tms_cstime: 0,
        },
        cpu_duration: timeval { tv_sec: 0, tv_usec: 0 },
        last_request_cpu: tms {
            tms_utime: 0,
            tms_stime: 0,
            tms_cutime: 0,
            tms_cstime: 0,
        },
        last_request_cpu_duration: timeval { tv_sec: 0, tv_usec: 0 },
        memory: 0,
    };
    let mut proc_p: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    proc_p = fpm_scoreboard_proc_acquire(
        (*(*child).wp).scoreboard as *mut fpm_scoreboard_s,
        (*child).scoreboard_i,
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(proc_p.is_null()) {
        zlog_ex(
            b"fpm_request_check_timed_out\0" as *const u8 as *const ::core::ffi::c_char,
            232 as ::core::ffi::c_int,
            ZLOG_NOTICE as ::core::ffi::c_int,
            b"failed to acquire scoreboard\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    proc_0 = *proc_p;
    fpm_scoreboard_proc_release(proc_p);
    if php_zend_type_core::value_is_nonzero((*child).slow_logged.tv_sec) {
        if (*child).slow_logged.tv_sec != proc_0.accepted.tv_sec
            || (*child).slow_logged.tv_usec != proc_0.accepted.tv_usec
        {
            (*child).slow_logged.tv_sec = 0 as __time_t;
            (*child).slow_logged.tv_usec = 0 as __suseconds_t;
        }
    }
    if proc_0.request_stage as ::core::ffi::c_uint
        > FPM_REQUEST_ACCEPTING as ::core::ffi::c_int as ::core::ffi::c_uint
        && ((proc_0.request_stage as ::core::ffi::c_uint)
            < FPM_REQUEST_END as ::core::ffi::c_int as ::core::ffi::c_uint
            || php_zend_type_core::value_is_nonzero(track_finished))
    {
        let mut purified_script_filename: [::core::ffi::c_char; 512] = [0; 512];
        let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
        tv.tv_sec = (*now).tv_sec - proc_0.accepted.tv_sec;
        tv.tv_usec = (*now).tv_usec - proc_0.accepted.tv_usec;
        if php_zend_type_core::value_is_negative(tv.tv_usec) {
            tv.tv_sec -= 1;
            tv.tv_usec += 1000000 as __suseconds_t;
        }
        if php_zend_type_core::value_is_zero((*child).slow_logged.tv_sec) && php_zend_type_core::value_is_nonzero(slowlog_timeout)
            && proc_0.request_stage as ::core::ffi::c_uint
                == FPM_REQUEST_EXECUTING as ::core::ffi::c_int as ::core::ffi::c_uint
            && tv.tv_sec >= slowlog_timeout as __time_t
        {
            str_purify_filename(
                &raw mut purified_script_filename as *mut ::core::ffi::c_char,
                &raw mut proc_0.script_filename as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
            );
            (*child).slow_logged = proc_0.accepted;
            (*child).tracer = Some(
                fpm_php_trace as unsafe extern "C" fn(*mut fpm_child_s) -> (),
            ) as Option<unsafe extern "C" fn(*mut fpm_child_s) -> ()>;
            fpm_trace_signal((*child).pid);
            zlog_ex(
                b"fpm_request_check_timed_out\0" as *const u8
                    as *const ::core::ffi::c_char,
                268 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"[pool %s] child %d, script '%s' (request: \"%s %s%s%s\") executing too slow (%d.%06d sec), logging\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*(*child).wp).config).name,
                (*child).pid,
                &raw mut purified_script_filename as *mut ::core::ffi::c_char,
                &raw mut proc_0.request_method as *mut ::core::ffi::c_char,
                &raw mut proc_0.request_uri as *mut ::core::ffi::c_char,
                if proc_0.query_string[0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int != 0
                {
                    b"?\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut proc_0.query_string as *mut ::core::ffi::c_char,
                tv.tv_sec as ::core::ffi::c_int,
                tv.tv_usec as ::core::ffi::c_int,
            );
        } else if php_zend_type_core::value_is_nonzero(terminate_timeout) && tv.tv_sec >= terminate_timeout as __time_t {
            str_purify_filename(
                &raw mut purified_script_filename as *mut ::core::ffi::c_char,
                &raw mut proc_0.script_filename as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
            );
            fpm_pctl_kill((*child).pid, FPM_PCTL_TERM as ::core::ffi::c_int);
            zlog_ex(
                b"fpm_request_check_timed_out\0" as *const u8
                    as *const ::core::ffi::c_char,
                279 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"[pool %s] child %d, script '%s' (request: \"%s %s%s%s\") execution timed out (%d.%06d sec), terminating\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*(*child).wp).config).name,
                (*child).pid,
                &raw mut purified_script_filename as *mut ::core::ffi::c_char,
                &raw mut proc_0.request_method as *mut ::core::ffi::c_char,
                &raw mut proc_0.request_uri as *mut ::core::ffi::c_char,
                if proc_0.query_string[0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int != 0
                {
                    b"?\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut proc_0.query_string as *mut ::core::ffi::c_char,
                tv.tv_sec as ::core::ffi::c_int,
                tv.tv_usec as ::core::ffi::c_int,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn fpm_request_is_idle(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    proc_0 = fpm_scoreboard_proc_get_from_child(child);
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    return ((*proc_0).request_stage as ::core::ffi::c_uint
        == FPM_REQUEST_ACCEPTING as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_request_last_activity(
    mut child: *mut fpm_child_s,
    mut tv: *mut timeval,
) -> ::core::ffi::c_int {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    if php_zend_type_core::ptr_is_absent(tv.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    proc_0 = fpm_scoreboard_proc_get_from_child(child);
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    *tv = (*proc_0).tv;
    return 1 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
