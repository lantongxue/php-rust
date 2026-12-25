// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn dup(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn getpid() -> __pid_t;
    fn fork() -> __pid_t;
    fn waitpid(
        __pid: __pid_t,
        __stat_loc: *mut ::core::ffi::c_int,
        __options: ::core::ffi::c_int,
    ) -> __pid_t;
    static mut fpm_globals: fpm_globals_s;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut fpm_global_config: fpm_global_config_s;
    static mut fpm_worker_all_pools: *mut fpm_worker_pool_s;
    fn fpm_event_fire(ev: *mut fpm_event_s);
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
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn zlog_stream_close(stream: *mut zlog_stream) -> zlog_bool;
    fn fpm_scoreboard_free(wp: *mut fpm_worker_pool_s);
    fn fpm_scoreboard_child_use(child: *mut fpm_child_s, pid: pid_t);
    fn fpm_scoreboard_proc_free(child: *mut fpm_child_s);
    fn fpm_scoreboard_proc_alloc(child: *mut fpm_child_s) -> ::core::ffi::c_int;
    fn fpm_signals_init_child() -> ::core::ffi::c_int;
    fn fpm_signals_child_block() -> ::core::ffi::c_int;
    fn fpm_signals_unblock() -> ::core::ffi::c_int;
    static mut fpm_signal_names: [*const ::core::ffi::c_char; 66];
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn fpm_pctl(new_state: ::core::ffi::c_int, action: ::core::ffi::c_int);
    fn fpm_pctl_can_spawn_children() -> ::core::ffi::c_int;
    fn fpm_pctl_on_socket_accept(
        ev: *mut fpm_event_s,
        which: ::core::ffi::c_short,
        arg: *mut ::core::ffi::c_void,
    );
    fn fpm_pctl_child_exited() -> ::core::ffi::c_int;
    fn fpm_php_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    fn fpm_cleanup_add(
        type_0: ::core::ffi::c_int,
        cleanup: Option<
            unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
        >,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn fpm_stdio_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    fn fpm_stdio_prepare_pipes(child: *mut fpm_child_s) -> ::core::ffi::c_int;
    fn fpm_stdio_child_use_pipes(child: *mut fpm_child_s);
    fn fpm_stdio_parent_use_pipes(child: *mut fpm_child_s) -> ::core::ffi::c_int;
    fn fpm_stdio_discard_pipes(child: *mut fpm_child_s) -> ::core::ffi::c_int;
    fn fpm_unix_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    fn fpm_clock_get(tv: *mut timeval) -> ::core::ffi::c_int;
    fn fpm_status_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    fn fpm_log_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
    fn fpm_env_init_child(wp: *mut fpm_worker_pool_s) -> ::core::ffi::c_int;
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
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const PM_STYLE_ONDEMAND: C2RustUnnamed = 3;
pub const PM_STYLE_DYNAMIC: C2RustUnnamed = 2;
pub const PM_STYLE_STATIC: C2RustUnnamed = 1;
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
    pub c2rust_unnamed: C2RustUnnamed_1,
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
    pub c2rust_unnamed: C2RustUnnamed_0,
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
pub union C2RustUnnamed_0 {
    pub lock: atomic_t,
    pub dummy: [::core::ffi::c_char; 16],
}
pub type atomic_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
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
pub type zlog_bool = ::core::ffi::c_uchar;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_2 = 5;
pub const ZLOG_ERROR: C2RustUnnamed_2 = 4;
pub const ZLOG_WARNING: C2RustUnnamed_2 = 3;
pub const ZLOG_NOTICE: C2RustUnnamed_2 = 2;
pub const ZLOG_DEBUG: C2RustUnnamed_2 = 1;
pub const FPM_PCTL_ACTION_SET: C2RustUnnamed_4 = 0;
pub const FPM_PCTL_STATE_RELOADING: C2RustUnnamed_3 = 2;
pub const FPM_CLEANUP_ALL: C2RustUnnamed_5 = -1;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const FPM_PCTL_STATE_FINISHING: C2RustUnnamed_3 = 4;
pub const FPM_PCTL_STATE_TERMINATING: C2RustUnnamed_3 = 3;
pub const FPM_PCTL_STATE_NORMAL: C2RustUnnamed_3 = 1;
pub const FPM_PCTL_STATE_UNSPECIFIED: C2RustUnnamed_3 = 0;
pub type C2RustUnnamed_4 = ::core::ffi::c_uint;
pub const FPM_PCTL_ACTION_LAST_CHILD_EXITED: C2RustUnnamed_4 = 2;
pub const FPM_PCTL_ACTION_TIMEOUT: C2RustUnnamed_4 = 1;
pub type C2RustUnnamed_5 = ::core::ffi::c_int;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed_5 = 14;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed_5 = 8;
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed_5 = 4;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed_5 = 2;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed_5 = 1;
pub const FPM_EXIT_OK: ::core::ffi::c_int = EX_OK;
pub const FPM_EXIT_SOFTWARE: ::core::ffi::c_int = EX_SOFTWARE;
pub const FPM_EV_READ: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const FPM_EV_EDGE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
static mut last_faults: *mut time_t = ::core::ptr::null::<time_t>() as *mut time_t;
static mut fault: ::core::ffi::c_int = 0;
unsafe extern "C" fn fpm_children_cleanup(
    mut which: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    free(last_faults as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn fpm_child_alloc() -> *mut fpm_child_s {
    let mut ret: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    ret = malloc(::core::mem::size_of::<fpm_child_s>() as size_t) as *mut fpm_child_s;
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    memset(
        ret as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<fpm_child_s>() as size_t,
    );
    (*ret).scoreboard_i = -(1 as ::core::ffi::c_int);
    return ret;
}
unsafe extern "C" fn fpm_child_free(mut child: *mut fpm_child_s) {
    if php_zend_type_core::ptr_is_present((*child).log_stream.is_null()) {
        zlog_stream_close((*child).log_stream);
        free((*child).log_stream as *mut ::core::ffi::c_void);
    }
    free(child as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn fpm_postponed_child_free(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut child: *mut fpm_child_s = arg as *mut fpm_child_s;
    if (*child).fd_stdout != -(1 as ::core::ffi::c_int) {
        fpm_event_del(&raw mut (*child).ev_stdout);
        close((*child).fd_stdout);
    }
    if (*child).fd_stderr != -(1 as ::core::ffi::c_int) {
        fpm_event_del(&raw mut (*child).ev_stderr);
        close((*child).fd_stderr);
    }
    fpm_child_free(child);
}
unsafe extern "C" fn fpm_child_close(
    mut child: *mut fpm_child_s,
    mut in_event_loop: ::core::ffi::c_int,
) {
    if (*child).fd_stdout != -(1 as ::core::ffi::c_int) {
        if php_zend_type_core::value_is_nonzero(in_event_loop) {
            (*child).postponed_free = true_0 != 0;
            fpm_event_fire(&raw mut (*child).ev_stdout);
        }
        if (*child).fd_stdout != -(1 as ::core::ffi::c_int) {
            if php_zend_type_core::value_is_nonzero(in_event_loop) {
                fpm_event_del(&raw mut (*child).ev_stdout);
            }
            close((*child).fd_stdout);
            (*child).fd_stdout = -(1 as ::core::ffi::c_int);
        }
    }
    if (*child).fd_stderr != -(1 as ::core::ffi::c_int) {
        if php_zend_type_core::value_is_nonzero(in_event_loop) {
            (*child).postponed_free = true_0 != 0;
            fpm_event_fire(&raw mut (*child).ev_stderr);
        }
        if (*child).fd_stderr != -(1 as ::core::ffi::c_int) {
            if php_zend_type_core::value_is_nonzero(in_event_loop) {
                fpm_event_del(&raw mut (*child).ev_stderr);
            }
            close((*child).fd_stderr);
            (*child).fd_stderr = -(1 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::value_is_nonzero(in_event_loop) && php_zend_type_core::value_is_nonzero((*child).postponed_free as ::core::ffi::c_int) {
        fpm_event_set(
            &raw mut (*child).ev_free,
            -(1 as ::core::ffi::c_int),
            0 as ::core::ffi::c_int,
            Some(
                fpm_postponed_child_free
                    as unsafe extern "C" fn(
                        *mut fpm_event_s,
                        ::core::ffi::c_short,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
            child as *mut ::core::ffi::c_void,
        );
        fpm_event_add(&raw mut (*child).ev_free, 1000 as ::core::ffi::c_ulong);
    } else {
        fpm_child_free(child);
    };
}
unsafe extern "C" fn fpm_child_link(mut child: *mut fpm_child_s) {
    let mut wp: *mut fpm_worker_pool_s = (*child).wp;
    (*wp).running_children += 1;
    fpm_globals.running_children += 1;
    (*child).next = (*wp).children;
    if php_zend_type_core::ptr_is_present((*child).next.is_null()) {
        (*(*child).next).prev = child;
    }
    (*child).prev = ::core::ptr::null_mut::<fpm_child_s>();
    (*wp).children = child;
}
unsafe extern "C" fn fpm_child_unlink(mut child: *mut fpm_child_s) {
    (*(*child).wp).running_children -= 1;
    fpm_globals.running_children -= 1;
    if php_zend_type_core::ptr_is_present((*child).prev.is_null()) {
        (*(*child).prev).next = (*child).next;
    } else {
        (*(*child).wp).children = (*child).next;
    }
    if php_zend_type_core::ptr_is_present((*child).next.is_null()) {
        (*(*child).next).prev = (*child).prev;
    }
}
#[no_mangle]
pub unsafe extern "C" fn fpm_child_find(mut pid: pid_t) -> *mut fpm_child_s {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        child = (*wp).children;
        while php_zend_type_core::ptr_is_present(child.is_null()) {
            if (*child).pid == pid {
                break;
            }
            child = (*child).next;
        }
        if php_zend_type_core::ptr_is_present(child.is_null()) {
            break;
        }
        wp = (*wp).next;
    }
    if php_zend_type_core::ptr_is_absent(child.is_null()) {
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    return child;
}
unsafe extern "C" fn fpm_child_cloexec() -> ::core::ffi::c_int {
    let mut attrs: ::core::ffi::c_int = fcntl(fpm_globals.listening_socket, F_GETFD);
    if 0 as ::core::ffi::c_int > attrs {
        zlog_ex(
            b"fpm_child_cloexec\0" as *const u8 as *const ::core::ffi::c_char,
            183 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to get attributes of listening socket, errno: %d\0" as *const u8
                as *const ::core::ffi::c_char,
            *__errno_location(),
        );
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int
        > fcntl(fpm_globals.listening_socket, F_SETFD, attrs | FD_CLOEXEC)
    {
        zlog_ex(
            b"fpm_child_cloexec\0" as *const u8 as *const ::core::ffi::c_char,
            189 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to change attribute of listening socket\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_child_init(mut wp: *mut fpm_worker_pool_s) {
    fpm_globals.max_requests = (*(*wp).config).pm_max_requests;
    fpm_globals.listening_socket = dup((*wp).listening_socket);
    if 0 as ::core::ffi::c_int > fpm_stdio_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_log_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_status_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_unix_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_signals_init_child()
        || 0 as ::core::ffi::c_int > fpm_env_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_php_init_child(wp)
        || 0 as ::core::ffi::c_int > fpm_child_cloexec()
    {
        zlog_ex(
            b"fpm_child_init\0" as *const u8 as *const ::core::ffi::c_char,
            210 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[pool %s] child failed to initialize\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).name,
        );
        exit(FPM_EXIT_SOFTWARE);
    }
}
#[no_mangle]
pub unsafe extern "C" fn fpm_children_free(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    let mut next: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        next = (*child).next;
        fpm_child_close(child, 0 as ::core::ffi::c_int);
        child = next;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_children_bury() {
    let mut status: ::core::ffi::c_int = 0;
    let mut pid: pid_t = 0;
    let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    loop {
        pid = waitpid(-(1 as __pid_t), &raw mut status, WNOHANG | WUNTRACED) as pid_t;
        if !(pid > 0 as ::core::ffi::c_int) {
            break;
        }
        let mut buf: [::core::ffi::c_char; 128] = [0; 128];
        let mut severity: ::core::ffi::c_int = ZLOG_NOTICE as ::core::ffi::c_int;
        let mut restart_child: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        child = fpm_child_find(pid);
        if status & 0x7f as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                b"with code %d\0" as *const u8 as *const ::core::ffi::c_char,
                (status & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int,
            );
            if php_zend_type_core::ptr_is_present(child.is_null()) && php_zend_type_core::value_is_nonzero((*child).idle_kill as ::core::ffi::c_int) {
                restart_child = 0 as ::core::ffi::c_int;
            }
            if (status & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int
                != FPM_EXIT_OK
            {
                severity = ZLOG_WARNING as ::core::ffi::c_int;
            }
        } else if ((status & 0x7f as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_schar as ::core::ffi::c_int >> 1 as ::core::ffi::c_int
            > 0 as ::core::ffi::c_int
        {
            let mut signame: *const ::core::ffi::c_char = fpm_signal_names[(status
                & 0x7f as ::core::ffi::c_int) as usize];
            let mut have_core: *const ::core::ffi::c_char = if status & __WCOREFLAG != 0
            {
                b" - core dumped\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            };
            if php_zend_type_core::ptr_is_absent(signame.is_null()) {
                signame = b"\0" as *const u8 as *const ::core::ffi::c_char;
            }
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                b"on signal %d (%s%s)\0" as *const u8 as *const ::core::ffi::c_char,
                status & 0x7f as ::core::ffi::c_int,
                signame,
                have_core,
            );
            if php_zend_type_core::ptr_is_present(child.is_null()) && php_zend_type_core::value_is_nonzero((*child).idle_kill as ::core::ffi::c_int)
                && status & 0x7f as ::core::ffi::c_int == SIGQUIT
            {
                restart_child = 0 as ::core::ffi::c_int;
            }
            if status & 0x7f as ::core::ffi::c_int != SIGQUIT {
                severity = ZLOG_WARNING as ::core::ffi::c_int;
            }
        } else if status & 0xff as ::core::ffi::c_int == 0x7f as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                283 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"child %d stopped for tracing\0" as *const u8
                    as *const ::core::ffi::c_char,
                pid,
            );
            if php_zend_type_core::ptr_is_present(child.is_null()) && (*child).tracer.is_some() {
                (*child).tracer.expect("non-null function pointer")(child);
            }
            continue;
        }
        if php_zend_type_core::ptr_is_present(child.is_null()) {
            let mut wp: *mut fpm_worker_pool_s = (*child).wp;
            let mut tv1: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut tv2: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            fpm_child_unlink(child);
            fpm_scoreboard_proc_free(child);
            fpm_clock_get(&raw mut tv1);
            tv2.tv_sec = tv1.tv_sec - (*child).started.tv_sec;
            tv2.tv_usec = tv1.tv_usec - (*child).started.tv_usec;
            if php_zend_type_core::value_is_negative(tv2.tv_usec) {
                tv2.tv_sec -= 1;
                tv2.tv_usec += 1000000 as __suseconds_t;
            }
            if php_zend_type_core::value_is_nonzero(restart_child) {
                if fpm_pctl_can_spawn_children() == 0 {
                    severity = ZLOG_DEBUG as ::core::ffi::c_int;
                }
                zlog_ex(
                    b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                    308 as ::core::ffi::c_int,
                    severity,
                    b"[pool %s] child %d exited %s after %ld.%06d seconds from start\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    pid,
                    &raw mut buf as *mut ::core::ffi::c_char,
                    tv2.tv_sec,
                    tv2.tv_usec as ::core::ffi::c_int,
                );
            } else {
                zlog_ex(
                    b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                    310 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"[pool %s] child %d has been killed by the process management after %ld.%06d seconds from start\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    pid,
                    tv2.tv_sec,
                    tv2.tv_usec as ::core::ffi::c_int,
                );
            }
            fpm_child_close(child, 1 as ::core::ffi::c_int);
            fpm_pctl_child_exited();
            if php_zend_type_core::ptr_is_present(last_faults.is_null())
                && (status & 0x7f as ::core::ffi::c_int == SIGSEGV
                    || status & 0x7f as ::core::ffi::c_int == SIGBUS)
            {
                let mut now: time_t = tv1.tv_sec as time_t;
                let mut restart_condition: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                let mut i: ::core::ffi::c_int = 0;
                let fresh0 = fault;
                fault = fault + 1;
                *last_faults.offset(fresh0 as isize) = now;
                if fault == fpm_global_config.emergency_restart_threshold {
                    fault = 0 as ::core::ffi::c_int;
                }
                i = 0 as ::core::ffi::c_int;
                while i < fpm_global_config.emergency_restart_threshold {
                    if now - *last_faults.offset(i as isize)
                        > fpm_global_config.emergency_restart_interval as time_t
                    {
                        restart_condition = 0 as ::core::ffi::c_int;
                        break;
                    } else {
                        i += 1;
                    }
                }
                if php_zend_type_core::value_is_nonzero(restart_condition) {
                    zlog_ex(
                        b"fpm_children_bury\0" as *const u8
                            as *const ::core::ffi::c_char,
                        337 as ::core::ffi::c_int,
                        ZLOG_WARNING as ::core::ffi::c_int,
                        b"failed processes threshold (%d in %d sec) is reached, initiating reload\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fpm_global_config.emergency_restart_threshold,
                        fpm_global_config.emergency_restart_interval,
                    );
                    fpm_pctl(
                        FPM_PCTL_STATE_RELOADING as ::core::ffi::c_int,
                        FPM_PCTL_ACTION_SET as ::core::ffi::c_int,
                    );
                }
            }
            if !(php_zend_type_core::value_is_nonzero(restart_child)) {
                continue;
            }
            fpm_children_make(
                wp,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            if php_zend_type_core::value_is_nonzero(fpm_globals.is_child) {
                break;
            }
        } else if fpm_globals.parent_pid == 1 as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                351 as ::core::ffi::c_int,
                ZLOG_DEBUG as ::core::ffi::c_int,
                b"unknown child (%d) exited %s - most likely an orphan process (master process is the init process)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                pid,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
        } else {
            zlog_ex(
                b"fpm_children_bury\0" as *const u8 as *const ::core::ffi::c_char,
                353 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"unknown child (%d) exited %s - potentially a bug or pre exec child (e.g. s6-notifyoncheck)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                pid,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
        }
    };
}
unsafe extern "C" fn fpm_resources_prepare(
    mut wp: *mut fpm_worker_pool_s,
) -> *mut fpm_child_s {
    let mut c: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    c = fpm_child_alloc();
    if php_zend_type_core::ptr_is_absent(c.is_null()) {
        zlog_ex(
            b"fpm_resources_prepare\0" as *const u8 as *const ::core::ffi::c_char,
            365 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[pool %s] unable to malloc new child\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).name,
        );
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    (*c).wp = wp;
    (*c).fd_stdout = -(1 as ::core::ffi::c_int);
    (*c).fd_stderr = -(1 as ::core::ffi::c_int);
    if 0 as ::core::ffi::c_int > fpm_stdio_prepare_pipes(c) {
        fpm_child_free(c);
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    if 0 as ::core::ffi::c_int > fpm_scoreboard_proc_alloc(c) {
        fpm_stdio_discard_pipes(c);
        fpm_child_free(c);
        return ::core::ptr::null_mut::<fpm_child_s>();
    }
    return c;
}
unsafe extern "C" fn fpm_resources_discard(mut child: *mut fpm_child_s) {
    fpm_scoreboard_proc_free(child);
    fpm_stdio_discard_pipes(child);
    fpm_child_free(child);
}
unsafe extern "C" fn fpm_child_resources_use(mut child: *mut fpm_child_s) {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if !(wp == (*child).wp || wp == (*(*child).wp).shared) {
            fpm_scoreboard_free(wp);
        }
        wp = (*wp).next;
    }
    fpm_scoreboard_child_use(child, getpid() as pid_t);
    fpm_stdio_child_use_pipes(child);
    fpm_child_free(child);
}
unsafe extern "C" fn fpm_parent_resources_use(mut child: *mut fpm_child_s) {
    fpm_stdio_parent_use_pipes(child);
    fpm_child_link(child);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_children_make(
    mut wp: *mut fpm_worker_pool_s,
    mut in_event_loop: ::core::ffi::c_int,
    mut nb_to_spawn: ::core::ffi::c_int,
    mut is_debug: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut pid: pid_t = 0;
    let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    let mut max: ::core::ffi::c_int = 0;
    static mut warned: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*(*wp).config).pm == PM_STYLE_DYNAMIC as ::core::ffi::c_int {
        if php_zend_type_core::value_is_zero(in_event_loop) {
            max = (*(*wp).config).pm_start_servers;
        } else {
            max = (*wp).running_children + nb_to_spawn;
        }
    } else if (*(*wp).config).pm == PM_STYLE_ONDEMAND as ::core::ffi::c_int {
        if php_zend_type_core::value_is_zero(in_event_loop) {
            max = 0 as ::core::ffi::c_int;
        } else {
            max = (*wp).running_children + nb_to_spawn;
        }
    } else {
        max = (*(*wp).config).pm_max_children;
    }
    while fpm_pctl_can_spawn_children() != 0 && (*wp).running_children < max
        && (fpm_global_config.process_max < 1 as ::core::ffi::c_int
            || fpm_globals.running_children < fpm_global_config.process_max)
    {
        warned = 0 as ::core::ffi::c_int;
        child = fpm_resources_prepare(wp);
        if php_zend_type_core::ptr_is_absent(child.is_null()) {
            return 2 as ::core::ffi::c_int;
        }
        zlog_ex(
            b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
            457 as ::core::ffi::c_int,
            ZLOG_DEBUG as ::core::ffi::c_int,
            b"blocking signals before child birth\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if 0 as ::core::ffi::c_int > fpm_signals_child_block() {
            zlog_ex(
                b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                459 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"child may miss signals\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        pid = fork() as pid_t;
        match pid {
            0 => {
                fpm_child_resources_use(child);
                fpm_globals.is_child = 1 as ::core::ffi::c_int;
                fpm_child_init(wp);
                return 0 as ::core::ffi::c_int;
            }
            -1 => {
                zlog_ex(
                    b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                    473 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"unblocking signals\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_signals_unblock();
                zlog_ex(
                    b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                    475 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"fork() failed\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_resources_discard(child);
                return 2 as ::core::ffi::c_int;
            }
            _ => {
                zlog_ex(
                    b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                    481 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"unblocking signals, child born\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                fpm_signals_unblock();
                (*child).pid = pid;
                fpm_clock_get(&raw mut (*child).started);
                fpm_parent_resources_use(child);
                zlog_ex(
                    b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                    487 as ::core::ffi::c_int,
                    if php_zend_type_core::value_is_nonzero(is_debug) {
                        ZLOG_DEBUG as ::core::ffi::c_int
                    } else {
                        ZLOG_NOTICE as ::core::ffi::c_int
                    },
                    b"[pool %s] child %d started\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    pid,
                );
            }
        }
    }
    if php_zend_type_core::value_is_zero(warned) && fpm_global_config.process_max > 0 as ::core::ffi::c_int
        && fpm_globals.running_children >= fpm_global_config.process_max
    {
        if (*wp).running_children < max {
            warned = 1 as ::core::ffi::c_int;
            zlog_ex(
                b"fpm_children_make\0" as *const u8 as *const ::core::ffi::c_char,
                495 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"The maximum number of processes has been reached. Please review your configuration and consider raising 'process.max'\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_children_create_initial(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    if (*(*wp).config).pm == PM_STYLE_ONDEMAND as ::core::ffi::c_int {
        (*wp).ondemand_event = malloc(::core::mem::size_of::<fpm_event_s>() as size_t)
            as *mut fpm_event_s as *mut fpm_event_s;
        if php_zend_type_core::ptr_is_absent((*wp).ondemand_event.is_null()) {
            zlog_ex(
                b"fpm_children_create_initial\0" as *const u8
                    as *const ::core::ffi::c_char,
                509 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[pool %s] unable to malloc the ondemand socket event\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
            return 1 as ::core::ffi::c_int;
        }
        memset(
            (*wp).ondemand_event as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<fpm_event_s>() as size_t,
        );
        fpm_event_set(
            (*wp).ondemand_event as *mut fpm_event_s,
            (*wp).listening_socket,
            FPM_EV_READ | FPM_EV_EDGE,
            Some(
                fpm_pctl_on_socket_accept
                    as unsafe extern "C" fn(
                        *mut fpm_event_s,
                        ::core::ffi::c_short,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
            wp as *mut ::core::ffi::c_void,
        );
        (*wp).socket_event_set = 1 as ::core::ffi::c_int;
        fpm_event_add(
            (*wp).ondemand_event as *mut fpm_event_s,
            0 as ::core::ffi::c_ulong,
        );
        return 1 as ::core::ffi::c_int;
    }
    return fpm_children_make(
        wp,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_children_init_main() -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(fpm_global_config.emergency_restart_threshold)
        && php_zend_type_core::value_is_nonzero(fpm_global_config.emergency_restart_interval)
    {
        last_faults = malloc(
            (::core::mem::size_of::<time_t>() as size_t)
                .wrapping_mul(fpm_global_config.emergency_restart_threshold as size_t),
        ) as *mut time_t;
        if php_zend_type_core::ptr_is_absent(last_faults.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        memset(
            last_faults as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<time_t>() as size_t)
                .wrapping_mul(fpm_global_config.emergency_restart_threshold as size_t),
        );
    }
    if 0 as ::core::ffi::c_int
        > fpm_cleanup_add(
            FPM_CLEANUP_ALL as ::core::ffi::c_int,
            Some(
                fpm_children_cleanup
                    as unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        )
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
pub const F_GETFD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const WNOHANG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WUNTRACED: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const __WCOREFLAG: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const SIGSEGV: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const SIGQUIT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SIGBUS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const EX_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EX_SOFTWARE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
