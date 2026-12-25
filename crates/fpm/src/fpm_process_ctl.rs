// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn kill(__pid: __pid_t, __sig: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn execvp(
        __file: *const ::core::ffi::c_char,
        __argv: *const *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn getpid() -> __pid_t;
    static mut fpm_globals: fpm_globals_s;
    fn fpm_clock_get(tv: *mut timeval) -> ::core::ffi::c_int;
    static mut fpm_global_config: fpm_global_config_s;
    fn fpm_conf_unlink_pid() -> ::core::ffi::c_int;
    static mut fpm_worker_all_pools: *mut fpm_worker_pool_s;
    fn fpm_children_make(
        wp: *mut fpm_worker_pool_s,
        in_event_loop: ::core::ffi::c_int,
        nb_to_spawn: ::core::ffi::c_int,
        is_debug: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
    fn fpm_scoreboard_update(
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
    fn fpm_request_check_timed_out(
        child: *mut fpm_child_s,
        tv: *mut timeval,
        terminate_timeout: ::core::ffi::c_int,
        slowlog_timeout: ::core::ffi::c_int,
        track_finished: ::core::ffi::c_int,
    );
    fn fpm_request_is_idle(child: *mut fpm_child_s) -> ::core::ffi::c_int;
    fn fpm_request_last_activity(
        child: *mut fpm_child_s,
        tv: *mut timeval,
    ) -> ::core::ffi::c_int;
    fn fpm_signals_block() -> ::core::ffi::c_int;
    static mut fpm_signal_names: [*const ::core::ffi::c_char; 66];
    fn fpm_cleanup_add(
        type_0: ::core::ffi::c_int,
        cleanup: Option<
            unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
        >,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn fpm_cleanups_run(type_0: ::core::ffi::c_int);
    fn fpm_socket_get_listening_queue(
        sock: ::core::ffi::c_int,
        cur_lq: *mut ::core::ffi::c_uint,
        max_lq: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn fpm_stdio_restore_original_stderr(
        close_after_restore: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_2 = 5;
pub const ZLOG_ERROR: C2RustUnnamed_2 = 4;
pub const ZLOG_WARNING: C2RustUnnamed_2 = 3;
pub const ZLOG_NOTICE: C2RustUnnamed_2 = 2;
pub const ZLOG_DEBUG: C2RustUnnamed_2 = 1;
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed_6 = 4;
pub const FPM_PCTL_STATE_TERMINATING: C2RustUnnamed_3 = 3;
pub const FPM_PCTL_STATE_FINISHING: C2RustUnnamed_3 = 4;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed_6 = 8;
pub const FPM_PCTL_STATE_RELOADING: C2RustUnnamed_3 = 2;
pub const FPM_PCTL_STATE_NORMAL: C2RustUnnamed_3 = 1;
pub const FPM_PCTL_ACTION_LAST_CHILD_EXITED: C2RustUnnamed_4 = 2;
pub const FPM_PCTL_ACTION_TIMEOUT: C2RustUnnamed_4 = 1;
pub const FPM_PCTL_STATE_UNSPECIFIED: C2RustUnnamed_3 = 0;
pub const FPM_PCTL_ACTION_SET: C2RustUnnamed_4 = 0;
pub const FPM_PCTL_KILL: C2RustUnnamed_5 = 4;
pub const FPM_PCTL_QUIT: C2RustUnnamed_5 = 3;
pub const FPM_PCTL_CONT: C2RustUnnamed_5 = 2;
pub const FPM_PCTL_STOP: C2RustUnnamed_5 = 1;
pub const FPM_PCTL_TERM: C2RustUnnamed_5 = 0;
pub const FPM_CLEANUP_ALL: C2RustUnnamed_6 = -1;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub type C2RustUnnamed_4 = ::core::ffi::c_uint;
pub type C2RustUnnamed_5 = ::core::ffi::c_uint;
pub type C2RustUnnamed_6 = ::core::ffi::c_int;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed_6 = 14;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed_6 = 2;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed_6 = 1;
pub const FPM_EXIT_OK: ::core::ffi::c_int = EX_OK;
pub const FPM_EXIT_SOFTWARE: ::core::ffi::c_int = EX_SOFTWARE;
pub const FPM_EV_TIMEOUT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const FPM_SCOREBOARD_ACTION_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FPM_SCOREBOARD_ACTION_INC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FPM_IDLE_SERVER_MAINTENANCE_HEARTBEAT: ::core::ffi::c_int = 1000
    as ::core::ffi::c_int;
static mut fpm_state: ::core::ffi::c_int = FPM_PCTL_STATE_NORMAL as ::core::ffi::c_int;
static mut fpm_signal_sent: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut fpm_state_names: [*const ::core::ffi::c_char; 5] = [
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"normal\0" as *const u8 as *const ::core::ffi::c_char,
    b"reloading\0" as *const u8 as *const ::core::ffi::c_char,
    b"terminating\0" as *const u8 as *const ::core::ffi::c_char,
    b"finishing\0" as *const u8 as *const ::core::ffi::c_char,
];
static mut saved_argc: ::core::ffi::c_int = 0;
static mut saved_argv: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
unsafe extern "C" fn fpm_pctl_cleanup(
    mut which: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut i: ::core::ffi::c_int = 0;
    if which != FPM_CLEANUP_PARENT_EXEC as ::core::ffi::c_int {
        i = 0 as ::core::ffi::c_int;
        while i < saved_argc {
            free(*saved_argv.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
        free(saved_argv as *mut ::core::ffi::c_void);
    }
}
static mut pctl_event: fpm_event_s = fpm_event_s {
    fd: 0,
    timeout: timeval { tv_sec: 0, tv_usec: 0 },
    frequency: timeval { tv_sec: 0, tv_usec: 0 },
    callback: None,
    arg: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    flags: 0,
    index: 0,
    which: 0,
};
unsafe extern "C" fn fpm_pctl_action(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    fpm_pctl(
        FPM_PCTL_STATE_UNSPECIFIED as ::core::ffi::c_int,
        FPM_PCTL_ACTION_TIMEOUT as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn fpm_pctl_timeout_set(
    mut sec: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    fpm_event_set(
        &raw mut pctl_event,
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_int,
        Some(
            fpm_pctl_action
                as unsafe extern "C" fn(
                    *mut fpm_event_s,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    );
    fpm_event_add(
        &raw mut pctl_event,
        (sec * 1000 as ::core::ffi::c_int) as ::core::ffi::c_ulong,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_pctl_exit() {
    zlog_ex(
        b"fpm_pctl_exit\0" as *const u8 as *const ::core::ffi::c_char,
        69 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"exiting, bye-bye!\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fpm_conf_unlink_pid();
    fpm_cleanups_run(FPM_CLEANUP_PARENT_EXIT_MAIN as ::core::ffi::c_int);
    exit(FPM_EXIT_OK);
}
unsafe extern "C" fn fpm_pctl_exec() {
    zlog_ex(
        b"fpm_pctl_exec\0" as *const u8 as *const ::core::ffi::c_char,
        80 as ::core::ffi::c_int,
        ZLOG_DEBUG as ::core::ffi::c_int,
        b"Blocking some signals before reexec\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    if 0 as ::core::ffi::c_int > fpm_signals_block() {
        zlog_ex(
            b"fpm_pctl_exec\0" as *const u8 as *const ::core::ffi::c_char,
            82 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"concurrent reloads may be unstable\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    zlog_ex(
        b"fpm_pctl_exec\0" as *const u8 as *const ::core::ffi::c_char,
        100 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"reloading: execvp(\"%s\", {\"%s\"%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s%s})\0"
            as *const u8 as *const ::core::ffi::c_char,
        *saved_argv.offset(0 as ::core::ffi::c_int as isize),
        *saved_argv.offset(0 as ::core::ffi::c_int as isize),
        if saved_argc > 1 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 1 as ::core::ffi::c_int {
            *saved_argv.offset(1 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 1 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 2 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 2 as ::core::ffi::c_int {
            *saved_argv.offset(2 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 2 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 3 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 3 as ::core::ffi::c_int {
            *saved_argv.offset(3 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 3 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 4 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 4 as ::core::ffi::c_int {
            *saved_argv.offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 4 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 5 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 5 as ::core::ffi::c_int {
            *saved_argv.offset(5 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 5 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 6 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 6 as ::core::ffi::c_int {
            *saved_argv.offset(6 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 6 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 7 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 7 as ::core::ffi::c_int {
            *saved_argv.offset(7 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 7 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 8 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 8 as ::core::ffi::c_int {
            *saved_argv.offset(8 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 8 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 9 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 9 as ::core::ffi::c_int {
            *saved_argv.offset(9 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 9 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 10 as ::core::ffi::c_int {
            b", \"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 10 as ::core::ffi::c_int {
            *saved_argv.offset(10 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if saved_argc > 10 as ::core::ffi::c_int {
            b"\"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    fpm_cleanups_run(FPM_CLEANUP_PARENT_EXEC as ::core::ffi::c_int);
    fpm_stdio_restore_original_stderr(1 as ::core::ffi::c_int);
    execvp(
        *saved_argv.offset(0 as ::core::ffi::c_int as isize),
        saved_argv as *const *mut ::core::ffi::c_char,
    );
    zlog_ex(
        b"fpm_pctl_exec\0" as *const u8 as *const ::core::ffi::c_char,
        107 as ::core::ffi::c_int,
        ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
        b"failed to reload: execvp() failed\0" as *const u8 as *const ::core::ffi::c_char,
    );
    exit(FPM_EXIT_SOFTWARE);
}
unsafe extern "C" fn fpm_pctl_action_last() {
    match fpm_state {
        2 => {
            fpm_pctl_exec();
        }
        4 | 3 => {
            fpm_pctl_exit();
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn fpm_pctl_kill(
    mut pid: pid_t,
    mut how: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut s: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match how {
        0 => {
            s = SIGTERM;
        }
        1 => {
            s = SIGSTOP;
        }
        2 => {
            s = SIGCONT;
        }
        3 => {
            s = SIGQUIT;
        }
        4 => {
            s = SIGKILL;
        }
        _ => {}
    }
    return kill(pid as __pid_t, s);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_pctl_kill_all(mut signo: ::core::ffi::c_int) {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut alive_children: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
        child = (*wp).children;
        while php_zend_type_core::ptr_is_present(child.is_null()) {
            let mut res: ::core::ffi::c_int = kill((*child).pid as __pid_t, signo);
            zlog_ex(
                b"fpm_pctl_kill_all\0" as *const u8 as *const ::core::ffi::c_char,
                165 as ::core::ffi::c_int,
                ZLOG_DEBUG as ::core::ffi::c_int,
                b"[pool %s] sending signal %d %s to child %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*(*child).wp).config).name,
                signo,
                if !fpm_signal_names[signo as usize].is_null() {
                    fpm_signal_names[signo as usize]
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                (*child).pid,
            );
            if res == 0 as ::core::ffi::c_int {
                alive_children += 1;
            }
            child = (*child).next;
        }
        wp = (*wp).next;
    }
    if php_zend_type_core::value_is_nonzero(alive_children) {
        zlog_ex(
            b"fpm_pctl_kill_all\0" as *const u8 as *const ::core::ffi::c_char,
            174 as ::core::ffi::c_int,
            ZLOG_DEBUG as ::core::ffi::c_int,
            b"%d child(ren) still alive\0" as *const u8 as *const ::core::ffi::c_char,
            alive_children,
        );
    }
}
unsafe extern "C" fn fpm_pctl_action_next() {
    let mut sig: ::core::ffi::c_int = 0;
    let mut timeout: ::core::ffi::c_int = 0;
    if php_zend_type_core::value_is_zero(fpm_globals.running_children) {
        fpm_pctl_action_last();
    }
    if fpm_signal_sent == 0 as ::core::ffi::c_int {
        if fpm_state == FPM_PCTL_STATE_TERMINATING as ::core::ffi::c_int {
            sig = SIGTERM;
        } else {
            sig = SIGQUIT;
        }
        timeout = fpm_global_config.process_control_timeout;
    } else {
        if fpm_signal_sent == SIGQUIT {
            sig = SIGTERM;
        } else {
            sig = SIGKILL;
        }
        timeout = 1 as ::core::ffi::c_int;
    }
    fpm_pctl_kill_all(sig);
    fpm_signal_sent = sig;
    fpm_pctl_timeout_set(timeout);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_pctl(
    mut new_state: ::core::ffi::c_int,
    mut action: ::core::ffi::c_int,
) {
    let mut current_block_13: u64;
    match action {
        0 => {
            if fpm_state == new_state {
                return;
            }
            let mut current_block_6: u64;
            match fpm_state {
                1 => {
                    current_block_6 = 3640593987805443782;
                }
                2 => {
                    if new_state == FPM_PCTL_STATE_FINISHING as ::core::ffi::c_int {
                        current_block_6 = 3640593987805443782;
                    } else {
                        current_block_6 = 1136341558629942983;
                    }
                }
                4 => {
                    current_block_6 = 1136341558629942983;
                }
                3 => {
                    current_block_6 = 8112262412550264686;
                }
                _ => {
                    current_block_6 = 3640593987805443782;
                }
            }
            match current_block_6 {
                1136341558629942983 => {
                    if new_state == FPM_PCTL_STATE_TERMINATING as ::core::ffi::c_int {
                        current_block_6 = 3640593987805443782;
                    } else {
                        current_block_6 = 8112262412550264686;
                    }
                }
                _ => {}
            }
            match current_block_6 {
                3640593987805443782 => {}
                _ => {
                    zlog_ex(
                        b"fpm_pctl\0" as *const u8 as *const ::core::ffi::c_char,
                        231 as ::core::ffi::c_int,
                        ZLOG_DEBUG as ::core::ffi::c_int,
                        b"not switching to '%s' state, because already in '%s' state\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fpm_state_names[new_state as usize],
                        fpm_state_names[fpm_state as usize],
                    );
                    return;
                }
            }
            fpm_signal_sent = 0 as ::core::ffi::c_int;
            fpm_state = new_state;
            zlog_ex(
                b"fpm_pctl\0" as *const u8 as *const ::core::ffi::c_char,
                239 as ::core::ffi::c_int,
                ZLOG_DEBUG as ::core::ffi::c_int,
                b"switching to '%s' state\0" as *const u8 as *const ::core::ffi::c_char,
                fpm_state_names[fpm_state as usize],
            );
            current_block_13 = 4371418684330454246;
        }
        1 => {
            current_block_13 = 4371418684330454246;
        }
        2 => {
            fpm_pctl_action_last();
            current_block_13 = 17407779659766490442;
        }
        _ => {
            current_block_13 = 17407779659766490442;
        }
    }
    match current_block_13 {
        4371418684330454246 => {
            fpm_pctl_action_next();
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn fpm_pctl_can_spawn_children() -> ::core::ffi::c_int {
    return (fpm_state == FPM_PCTL_STATE_NORMAL as ::core::ffi::c_int)
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_pctl_child_exited() -> ::core::ffi::c_int {
    if fpm_state == FPM_PCTL_STATE_NORMAL as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_zero(fpm_globals.running_children) {
        fpm_pctl(
            FPM_PCTL_STATE_UNSPECIFIED as ::core::ffi::c_int,
            FPM_PCTL_ACTION_LAST_CHILD_EXITED as ::core::ffi::c_int,
        );
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_pctl_init_main() -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    saved_argc = fpm_globals.argc;
    saved_argv = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul((saved_argc + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(saved_argv.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    i = 0 as ::core::ffi::c_int;
    while i < saved_argc {
        let ref mut fresh0 = *saved_argv.offset(i as isize);
        *fresh0 = strdup(*fpm_globals.argv.offset(i as isize));
        if (*saved_argv.offset(i as isize)).is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    let ref mut fresh1 = *saved_argv.offset(i as isize);
    *fresh1 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if 0 as ::core::ffi::c_int
        > fpm_cleanup_add(
            FPM_CLEANUP_ALL as ::core::ffi::c_int,
            Some(
                fpm_pctl_cleanup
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
unsafe extern "C" fn fpm_pctl_check_request_timeout(mut now: *mut timeval) {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        let mut track_finished: ::core::ffi::c_int = (*(*wp).config)
            .request_terminate_timeout_track_finished;
        let mut terminate_timeout: ::core::ffi::c_int = (*(*wp).config)
            .request_terminate_timeout;
        let mut slowlog_timeout: ::core::ffi::c_int = (*(*wp).config)
            .request_slowlog_timeout;
        let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
        if php_zend_type_core::value_is_nonzero(terminate_timeout) || php_zend_type_core::value_is_nonzero(slowlog_timeout) {
            child = (*wp).children;
            while php_zend_type_core::ptr_is_present(child.is_null()) {
                fpm_request_check_timed_out(
                    child,
                    now,
                    terminate_timeout,
                    slowlog_timeout,
                    track_finished,
                );
                child = (*child).next;
            }
        }
        wp = (*wp).next;
    }
}
unsafe extern "C" fn fpm_pctl_kill_idle_child(mut child: *mut fpm_child_s) {
    if (*child).idle_kill {
        fpm_pctl_kill((*child).pid, FPM_PCTL_KILL as ::core::ffi::c_int);
    } else {
        (*child).idle_kill = true_0 != 0;
        fpm_pctl_kill((*child).pid, FPM_PCTL_QUIT as ::core::ffi::c_int);
    };
}
unsafe extern "C" fn fpm_pctl_perform_idle_server_maintenance(mut now: *mut timeval) {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
        let mut last_idle_child: *mut fpm_child_s = ::core::ptr::null_mut::<
            fpm_child_s,
        >();
        let mut idle: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut active: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut children_to_fork: ::core::ffi::c_int = 0;
        let mut cur_lq: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        if php_zend_type_core::ptr_is_present((*wp).config.is_null()) {
            if (*wp).listen_address_domain as ::core::ffi::c_uint
                == FPM_AF_INET as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if 0 as ::core::ffi::c_int
                    > fpm_socket_get_listening_queue(
                        (*wp).listening_socket,
                        &raw mut cur_lq,
                        ::core::ptr::null_mut::<::core::ffi::c_uint>(),
                    )
                {
                    cur_lq = 0 as ::core::ffi::c_uint;
                }
            }
            fpm_scoreboard_update_begin((*wp).scoreboard as *mut fpm_scoreboard_s);
            child = (*wp).children;
            while php_zend_type_core::ptr_is_present(child.is_null()) {
                if fpm_request_is_idle(child) != 0 {
                    if php_zend_type_core::ptr_is_absent(last_idle_child.is_null()) {
                        last_idle_child = child;
                    } else if if (*child).started.tv_sec
                        == (*last_idle_child).started.tv_sec
                    {
                        ((*child).started.tv_usec < (*last_idle_child).started.tv_usec)
                            as ::core::ffi::c_int
                    } else {
                        ((*child).started.tv_sec < (*last_idle_child).started.tv_sec)
                            as ::core::ffi::c_int
                    } != 0
                    {
                        last_idle_child = child;
                    }
                    idle += 1;
                } else {
                    active += 1;
                }
                child = (*child).next;
            }
            fpm_scoreboard_update_commit(
                idle,
                active,
                cur_lq as ::core::ffi::c_int,
                -(1 as ::core::ffi::c_int),
                -(1 as ::core::ffi::c_int),
                -(1 as ::core::ffi::c_int),
                0 as ::core::ffi::c_int,
                0 as size_t,
                FPM_SCOREBOARD_ACTION_SET,
                (*wp).scoreboard as *mut fpm_scoreboard_s,
            );
            if (*(*wp).config).pm == PM_STYLE_ONDEMAND as ::core::ffi::c_int {
                let mut last: timeval = timeval { tv_sec: 0, tv_usec: 0 };
                let mut now_0: timeval = timeval { tv_sec: 0, tv_usec: 0 };
                zlog_ex(
                    b"fpm_pctl_perform_idle_server_maintenance\0" as *const u8
                        as *const ::core::ffi::c_char,
                    382 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"[pool %s] currently %d active children, %d spare children\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    active,
                    idle,
                );
                if php_zend_type_core::ptr_is_present(last_idle_child.is_null()) {
                    fpm_request_last_activity(last_idle_child, &raw mut last);
                    fpm_clock_get(&raw mut now_0);
                    if last.tv_sec
                        < now_0.tv_sec
                            - (*(*wp).config).pm_process_idle_timeout as __time_t
                    {
                        fpm_pctl_kill_idle_child(last_idle_child);
                    }
                }
            } else if !((*(*wp).config).pm != PM_STYLE_DYNAMIC as ::core::ffi::c_int) {
                zlog_ex(
                    b"fpm_pctl_perform_idle_server_maintenance\0" as *const u8
                        as *const ::core::ffi::c_char,
                    398 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"[pool %s] currently %d active children, %d spare children, %d running children. Spawning rate %d\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    active,
                    idle,
                    (*wp).running_children,
                    (*wp).idle_spawn_rate,
                );
                if idle > (*(*wp).config).pm_max_spare_servers
                    && php_zend_type_core::ptr_is_present(last_idle_child.is_null())
                {
                    fpm_pctl_kill_idle_child(last_idle_child);
                    (*wp).idle_spawn_rate = 1 as ::core::ffi::c_int;
                } else if idle < (*(*wp).config).pm_min_spare_servers {
                    if (*wp).running_children >= (*(*wp).config).pm_max_children {
                        if php_zend_type_core::value_is_zero((*wp).warn_max_children) && php_zend_type_core::ptr_is_absent((*wp).shared.is_null()) {
                            fpm_scoreboard_update(
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                1 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                0 as size_t,
                                FPM_SCOREBOARD_ACTION_INC,
                                (*wp).scoreboard as *mut fpm_scoreboard_s,
                            );
                            zlog_ex(
                                b"fpm_pctl_perform_idle_server_maintenance\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                410 as ::core::ffi::c_int,
                                ZLOG_WARNING as ::core::ffi::c_int,
                                b"[pool %s] server reached pm.max_children setting (%d), consider raising it\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(*wp).config).name,
                                (*(*wp).config).pm_max_children,
                            );
                            (*wp).warn_max_children = 1 as ::core::ffi::c_int;
                        }
                        (*wp).idle_spawn_rate = 1 as ::core::ffi::c_int;
                    } else {
                        if (*wp).idle_spawn_rate >= 8 as ::core::ffi::c_int {
                            zlog_ex(
                                b"fpm_pctl_perform_idle_server_maintenance\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                418 as ::core::ffi::c_int,
                                ZLOG_WARNING as ::core::ffi::c_int,
                                b"[pool %s] seems busy (you may need to increase pm.start_servers, or pm.min/max_spare_servers), spawning %d children, there are %d idle, and %d total children\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(*wp).config).name,
                                (*wp).idle_spawn_rate,
                                idle,
                                (*wp).running_children,
                            );
                        }
                        children_to_fork = if (*wp).idle_spawn_rate
                            < (*(*wp).config).pm_min_spare_servers - idle
                        {
                            (*wp).idle_spawn_rate
                        } else {
                            (*(*wp).config).pm_min_spare_servers - idle
                        };
                        children_to_fork = if children_to_fork
                            < (*(*wp).config).pm_max_children - (*wp).running_children
                        {
                            children_to_fork
                        } else {
                            (*(*wp).config).pm_max_children - (*wp).running_children
                        };
                        if children_to_fork <= 0 as ::core::ffi::c_int {
                            if php_zend_type_core::value_is_zero((*wp).warn_max_children) && php_zend_type_core::ptr_is_absent((*wp).shared.is_null()) {
                                fpm_scoreboard_update(
                                    0 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                    1 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                    0 as size_t,
                                    FPM_SCOREBOARD_ACTION_INC,
                                    (*wp).scoreboard as *mut fpm_scoreboard_s,
                                );
                                zlog_ex(
                                    b"fpm_pctl_perform_idle_server_maintenance\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    429 as ::core::ffi::c_int,
                                    ZLOG_WARNING as ::core::ffi::c_int,
                                    b"[pool %s] server reached pm.max_children setting (%d), consider raising it\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*(*wp).config).name,
                                    (*(*wp).config).pm_max_children,
                                );
                                (*wp).warn_max_children = 1 as ::core::ffi::c_int;
                            }
                            (*wp).idle_spawn_rate = 1 as ::core::ffi::c_int;
                        } else {
                            (*wp).warn_max_children = 0 as ::core::ffi::c_int;
                            fpm_children_make(
                                wp,
                                1 as ::core::ffi::c_int,
                                children_to_fork,
                                1 as ::core::ffi::c_int,
                            );
                            if php_zend_type_core::value_is_nonzero(fpm_globals.is_child) {
                                return;
                            }
                            zlog_ex(
                                b"fpm_pctl_perform_idle_server_maintenance\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                446 as ::core::ffi::c_int,
                                ZLOG_DEBUG as ::core::ffi::c_int,
                                b"[pool %s] %d child(ren) have been created dynamically\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(*wp).config).name,
                                children_to_fork,
                            );
                            if (*wp).idle_spawn_rate < (*(*wp).config).pm_max_spawn_rate
                            {
                                (*wp).idle_spawn_rate *= 2 as ::core::ffi::c_int;
                            }
                        }
                    }
                } else {
                    (*wp).idle_spawn_rate = 1 as ::core::ffi::c_int;
                }
            }
        }
        wp = (*wp).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn fpm_pctl_heartbeat(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    static mut heartbeat: fpm_event_s = fpm_event_s {
        fd: 0,
        timeout: timeval { tv_sec: 0, tv_usec: 0 },
        frequency: timeval { tv_sec: 0, tv_usec: 0 },
        callback: None,
        arg: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        flags: 0,
        index: 0,
        which: 0,
    };
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    if fpm_globals.parent_pid != getpid() {
        return;
    }
    if which as ::core::ffi::c_int == FPM_EV_TIMEOUT {
        fpm_clock_get(&raw mut now);
        fpm_pctl_check_request_timeout(&raw mut now);
        return;
    }
    fpm_globals.heartbeat = if fpm_globals.heartbeat > 130 as ::core::ffi::c_int {
        fpm_globals.heartbeat
    } else {
        130 as ::core::ffi::c_int
    };
    zlog_ex(
        b"fpm_pctl_heartbeat\0" as *const u8 as *const ::core::ffi::c_char,
        478 as ::core::ffi::c_int,
        ZLOG_DEBUG as ::core::ffi::c_int,
        b"heartbeat have been set up with a timeout of %dms\0" as *const u8
            as *const ::core::ffi::c_char,
        fpm_globals.heartbeat,
    );
    fpm_event_set(
        &raw mut heartbeat,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int,
        Some(
            fpm_pctl_heartbeat
                as unsafe extern "C" fn(
                    *mut fpm_event_s,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    );
    fpm_event_add(&raw mut heartbeat, fpm_globals.heartbeat as ::core::ffi::c_ulong);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_pctl_perform_idle_server_maintenance_heartbeat(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    static mut heartbeat: fpm_event_s = fpm_event_s {
        fd: 0,
        timeout: timeval { tv_sec: 0, tv_usec: 0 },
        frequency: timeval { tv_sec: 0, tv_usec: 0 },
        callback: None,
        arg: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        flags: 0,
        index: 0,
        which: 0,
    };
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    if fpm_globals.parent_pid != getpid() {
        return;
    }
    if which as ::core::ffi::c_int == FPM_EV_TIMEOUT {
        fpm_clock_get(&raw mut now);
        if fpm_pctl_can_spawn_children() != 0 {
            fpm_pctl_perform_idle_server_maintenance(&raw mut now);
            if php_zend_type_core::value_is_nonzero(fpm_globals.is_child) {
                return;
            }
        }
        return;
    }
    fpm_event_set(
        &raw mut heartbeat,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int,
        Some(
            fpm_pctl_perform_idle_server_maintenance_heartbeat
                as unsafe extern "C" fn(
                    *mut fpm_event_s,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    );
    fpm_event_add(
        &raw mut heartbeat,
        FPM_IDLE_SERVER_MAINTENANCE_HEARTBEAT as ::core::ffi::c_ulong,
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_pctl_on_socket_accept(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut wp: *mut fpm_worker_pool_s = arg as *mut fpm_worker_pool_s;
    let mut child: *mut fpm_child_s = ::core::ptr::null_mut::<fpm_child_s>();
    if fpm_globals.parent_pid != getpid() {
        return;
    }
    (*wp).socket_event_set = 0 as ::core::ffi::c_int;
    if (*wp).running_children >= (*(*wp).config).pm_max_children {
        if php_zend_type_core::value_is_zero((*wp).warn_max_children) && php_zend_type_core::ptr_is_absent((*wp).shared.is_null()) {
            fpm_scoreboard_update(
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                0 as size_t,
                FPM_SCOREBOARD_ACTION_INC,
                (*wp).scoreboard as *mut fpm_scoreboard_s,
            );
            zlog_ex(
                b"fpm_pctl_on_socket_accept\0" as *const u8
                    as *const ::core::ffi::c_char,
                533 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"[pool %s] server reached max_children setting (%d), consider raising it\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
                (*(*wp).config).pm_max_children,
            );
            (*wp).warn_max_children = 1 as ::core::ffi::c_int;
        }
        return;
    }
    child = (*wp).children;
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        if fpm_request_is_idle(child) != 0 {
            return;
        }
        child = (*child).next;
    }
    (*wp).warn_max_children = 0 as ::core::ffi::c_int;
    fpm_children_make(
        wp,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::value_is_nonzero(fpm_globals.is_child) {
        return;
    }
    zlog_ex(
        b"fpm_pctl_on_socket_accept\0" as *const u8 as *const ::core::ffi::c_char,
        553 as ::core::ffi::c_int,
        ZLOG_DEBUG as ::core::ffi::c_int,
        b"[pool %s] got accept without idle child available .... I forked\0" as *const u8
            as *const ::core::ffi::c_char,
        (*(*wp).config).name,
    );
}
pub const SIGSTOP: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const SIGCONT: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const EX_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EX_SOFTWARE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SIGTERM: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const SIGQUIT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SIGKILL: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
