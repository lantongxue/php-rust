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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn getpid() -> __pid_t;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    static mut fpm_globals: fpm_globals_s;
    fn fpm_children_bury();
    fn fpm_pctl(new_state: ::core::ffi::c_int, action: ::core::ffi::c_int);
    fn fpm_pctl_heartbeat(
        ev: *mut fpm_event_s,
        which: ::core::ffi::c_short,
        arg: *mut ::core::ffi::c_void,
    );
    fn fpm_pctl_perform_idle_server_maintenance_heartbeat(
        ev: *mut fpm_event_s,
        which: ::core::ffi::c_short,
        arg: *mut ::core::ffi::c_void,
    );
    fn fpm_cleanup_add(
        type_0: ::core::ffi::c_int,
        cleanup: Option<
            unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
        >,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn fpm_shm_get_size_allocated() -> size_t;
    static mut fpm_worker_all_pools: *mut fpm_worker_pool_s;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn fpm_stdio_open_error_log(reopen: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn fpm_stdio_restore_original_stderr(
        close_after_restore: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fpm_stdio_redirect_stderr_to_error_log() -> ::core::ffi::c_int;
    fn fpm_signals_get_fd() -> ::core::ffi::c_int;
    fn fpm_clock_get(tv: *mut timeval) -> ::core::ffi::c_int;
    fn fpm_event_select_module() -> *mut fpm_event_module_s;
    fn fpm_log_open(reopen: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn fpm_event_poll_module() -> *mut fpm_event_module_s;
    fn fpm_event_epoll_module() -> *mut fpm_event_module_s;
    fn fpm_event_port_module() -> *mut fpm_event_module_s;
    fn fpm_event_kqueue_module() -> *mut fpm_event_module_s;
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
pub struct fpm_event_queue_s {
    pub prev: *mut fpm_event_queue_s,
    pub next: *mut fpm_event_queue_s,
    pub ev: *mut fpm_event_s,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_event_module_s {
    pub name: *const ::core::ffi::c_char,
    pub support_edge_trigger: ::core::ffi::c_int,
    pub init: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub clean: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub wait: Option<
        unsafe extern "C" fn(
            *mut fpm_event_queue_s,
            ::core::ffi::c_ulong,
        ) -> ::core::ffi::c_int,
    >,
    pub add: Option<unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int>,
    pub remove: Option<unsafe extern "C" fn(*mut fpm_event_s) -> ::core::ffi::c_int>,
}
pub const ZLOG_DEBUG: C2RustUnnamed_2 = 1;
pub const ZLOG_NOTICE: C2RustUnnamed_2 = 2;
pub const ZLOG_ERROR: C2RustUnnamed_2 = 4;
pub const FPM_PCTL_ACTION_SET: C2RustUnnamed_0 = 0;
pub const FPM_PCTL_STATE_RELOADING: C2RustUnnamed = 2;
pub const FPM_PCTL_STATE_FINISHING: C2RustUnnamed = 4;
pub const FPM_PCTL_STATE_TERMINATING: C2RustUnnamed = 3;
pub const FPM_CLEANUP_ALL: C2RustUnnamed_1 = -1;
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
pub struct key_value_s {
    pub next: *mut key_value_s,
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_char,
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
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const FPM_PCTL_STATE_NORMAL: C2RustUnnamed = 1;
pub const FPM_PCTL_STATE_UNSPECIFIED: C2RustUnnamed = 0;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const FPM_PCTL_ACTION_LAST_CHILD_EXITED: C2RustUnnamed_0 = 2;
pub const FPM_PCTL_ACTION_TIMEOUT: C2RustUnnamed_0 = 1;
pub type C2RustUnnamed_1 = ::core::ffi::c_int;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed_1 = 14;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed_1 = 8;
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed_1 = 4;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed_1 = 2;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed_1 = 1;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_2 = 5;
pub const ZLOG_WARNING: C2RustUnnamed_2 = 3;
pub const FPM_EV_TIMEOUT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const FPM_EV_READ: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const FPM_EV_PERSIST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
static mut module: *mut fpm_event_module_s = ::core::ptr::null::<fpm_event_module_s>()
    as *mut fpm_event_module_s;
static mut fpm_event_queue_timer: *mut fpm_event_queue_s = ::core::ptr::null::<
    fpm_event_queue_s,
>() as *mut fpm_event_queue_s;
static mut fpm_event_queue_fd: *mut fpm_event_queue_s = ::core::ptr::null::<
    fpm_event_queue_s,
>() as *mut fpm_event_queue_s;
static mut children_bury_timer: fpm_event_s = fpm_event_s {
    fd: 0,
    timeout: timeval { tv_sec: 0, tv_usec: 0 },
    frequency: timeval { tv_sec: 0, tv_usec: 0 },
    callback: None,
    arg: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    flags: 0,
    index: 0,
    which: 0,
};
unsafe extern "C" fn fpm_event_cleanup(
    mut which: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    fpm_event_queue_destroy(&raw mut fpm_event_queue_timer);
    fpm_event_queue_destroy(&raw mut fpm_event_queue_fd);
}
unsafe extern "C" fn fpm_postponed_children_bury(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    fpm_children_bury();
}
unsafe extern "C" fn fpm_got_signal(
    mut ev: *mut fpm_event_s,
    mut which: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut c: ::core::ffi::c_char = 0;
    let mut res: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut fd: ::core::ffi::c_int = (*ev).fd;
    loop {
        loop {
            res = read(fd, &raw mut c as *mut ::core::ffi::c_void, 1 as size_t)
                as ::core::ffi::c_int;
            if !(res == -(1 as ::core::ffi::c_int) && *__errno_location() == EINTR) {
                break;
            }
        }
        if res <= 0 as ::core::ffi::c_int {
            if res < 0 as ::core::ffi::c_int && *__errno_location() != EAGAIN
                && *__errno_location() != EWOULDBLOCK
            {
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    74 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"unable to read from the signal pipe\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return;
        }
        match c as ::core::ffi::c_int {
            67 => {
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    81 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"received SIGCHLD\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_event_set(
                    &raw mut children_bury_timer,
                    -(1 as ::core::ffi::c_int),
                    0 as ::core::ffi::c_int,
                    Some(
                        fpm_postponed_children_bury
                            as unsafe extern "C" fn(
                                *mut fpm_event_s,
                                ::core::ffi::c_short,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                    ::core::ptr::null_mut::<::core::ffi::c_void>(),
                );
                fpm_event_add(&raw mut children_bury_timer, 0 as ::core::ffi::c_ulong);
            }
            73 => {
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    90 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"received SIGINT\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    91 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"Terminating ...\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_pctl(
                    FPM_PCTL_STATE_TERMINATING as ::core::ffi::c_int,
                    FPM_PCTL_ACTION_SET as ::core::ffi::c_int,
                );
            }
            84 => {
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    95 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"received SIGTERM\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    96 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"Terminating ...\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_pctl(
                    FPM_PCTL_STATE_TERMINATING as ::core::ffi::c_int,
                    FPM_PCTL_ACTION_SET as ::core::ffi::c_int,
                );
            }
            81 => {
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    100 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"received SIGQUIT\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    101 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"Finishing ...\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_pctl(
                    FPM_PCTL_STATE_FINISHING as ::core::ffi::c_int,
                    FPM_PCTL_ACTION_SET as ::core::ffi::c_int,
                );
            }
            49 => {
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    105 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"received SIGUSR1\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_stdio_restore_original_stderr(0 as ::core::ffi::c_int);
                if 0 as ::core::ffi::c_int
                    == fpm_stdio_open_error_log(1 as ::core::ffi::c_int)
                {
                    zlog_ex(
                        b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                        112 as ::core::ffi::c_int,
                        ZLOG_NOTICE as ::core::ffi::c_int,
                        b"error log file re-opened\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                } else {
                    zlog_ex(
                        b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                        114 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int,
                        b"unable to re-opened error log file\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                ret = fpm_log_open(1 as ::core::ffi::c_int);
                if ret == 0 as ::core::ffi::c_int {
                    zlog_ex(
                        b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                        119 as ::core::ffi::c_int,
                        ZLOG_NOTICE as ::core::ffi::c_int,
                        b"access log file re-opened\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                } else if ret == -(1 as ::core::ffi::c_int) {
                    zlog_ex(
                        b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                        121 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int,
                        b"unable to re-opened access log file\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                fpm_stdio_redirect_stderr_to_error_log();
            }
            50 => {
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    130 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"received SIGUSR2\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zlog_ex(
                    b"fpm_got_signal\0" as *const u8 as *const ::core::ffi::c_char,
                    131 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"Reloading in progress ...\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                fpm_pctl(
                    FPM_PCTL_STATE_RELOADING as ::core::ffi::c_int,
                    FPM_PCTL_ACTION_SET as ::core::ffi::c_int,
                );
            }
            _ => {}
        }
        if php_zend_type_core::value_is_nonzero(fpm_globals.is_child) {
            break;
        }
    };
}
unsafe extern "C" fn fpm_event_queue_isset(
    mut queue: *mut fpm_event_queue_s,
    mut ev: *mut fpm_event_s,
) -> *mut fpm_event_s {
    if php_zend_type_core::ptr_is_absent(ev.is_null()) {
        return ::core::ptr::null_mut::<fpm_event_s>();
    }
    while php_zend_type_core::ptr_is_present(queue.is_null()) {
        if (*queue).ev == ev {
            return ev;
        }
        queue = (*queue).next;
    }
    return ::core::ptr::null_mut::<fpm_event_s>();
}
unsafe extern "C" fn fpm_event_queue_add(
    mut queue: *mut *mut fpm_event_queue_s,
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    let mut elt: *mut fpm_event_queue_s = ::core::ptr::null_mut::<fpm_event_queue_s>();
    if php_zend_type_core::ptr_is_absent(queue.is_null()) || php_zend_type_core::ptr_is_absent(ev.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    if !fpm_event_queue_isset(*queue, ev).is_null() {
        return 0 as ::core::ffi::c_int;
    }
    elt = malloc(::core::mem::size_of::<fpm_event_queue_s>() as size_t)
        as *mut fpm_event_queue_s;
    if php_zend_type_core::ptr_is_absent(elt.is_null()) {
        zlog_ex(
            b"fpm_event_queue_add\0" as *const u8 as *const ::core::ffi::c_char,
            174 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"Unable to add the event to queue: malloc() failed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*elt).prev = ::core::ptr::null_mut::<fpm_event_queue_s>();
    (*elt).next = ::core::ptr::null_mut::<fpm_event_queue_s>();
    (*elt).ev = ev;
    if php_zend_type_core::ptr_is_present((*queue).is_null()) {
        (**queue).prev = elt;
        (*elt).next = *queue;
    }
    *queue = elt;
    if *queue == fpm_event_queue_fd && (*module).add.is_some() {
        (*module).add.expect("non-null function pointer")(ev);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_event_queue_del(
    mut queue: *mut *mut fpm_event_queue_s,
    mut ev: *mut fpm_event_s,
) -> ::core::ffi::c_int {
    let mut q: *mut fpm_event_queue_s = ::core::ptr::null_mut::<fpm_event_queue_s>();
    if php_zend_type_core::ptr_is_absent(queue.is_null()) || php_zend_type_core::ptr_is_absent(ev.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    q = *queue;
    while php_zend_type_core::ptr_is_present(q.is_null()) {
        if (*q).ev == ev {
            if php_zend_type_core::ptr_is_present((*q).prev.is_null()) {
                (*(*q).prev).next = (*q).next;
            }
            if php_zend_type_core::ptr_is_present((*q).next.is_null()) {
                (*(*q).next).prev = (*q).prev;
            }
            if q == *queue {
                *queue = (*q).next;
                if php_zend_type_core::ptr_is_present((*queue).is_null()) {
                    (**queue).prev = ::core::ptr::null_mut::<fpm_event_queue_s>();
                }
            }
            if *queue == fpm_event_queue_fd && (*module).remove.is_some() {
                (*module).remove.expect("non-null function pointer")(ev);
            }
            free(q as *mut ::core::ffi::c_void);
            return 0 as ::core::ffi::c_int;
        }
        q = (*q).next;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn fpm_event_queue_destroy(mut queue: *mut *mut fpm_event_queue_s) {
    let mut q: *mut fpm_event_queue_s = ::core::ptr::null_mut::<fpm_event_queue_s>();
    let mut tmp: *mut fpm_event_queue_s = ::core::ptr::null_mut::<fpm_event_queue_s>();
    if php_zend_type_core::ptr_is_absent(queue.is_null()) {
        return;
    }
    if *queue == fpm_event_queue_fd && (*module).clean.is_some() {
        (*module).clean.expect("non-null function pointer")();
    }
    q = *queue;
    while php_zend_type_core::ptr_is_present(q.is_null()) {
        tmp = q;
        q = (*q).next;
        free(tmp as *mut ::core::ffi::c_void);
    }
    *queue = ::core::ptr::null_mut::<fpm_event_queue_s>();
}
#[no_mangle]
pub unsafe extern "C" fn fpm_event_pre_init(
    mut mechanism: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    module = fpm_event_kqueue_module();
    if php_zend_type_core::ptr_is_present(module.is_null()) {
        if php_zend_type_core::ptr_is_absent(mechanism.is_null())
            || strcasecmp((*module).name, mechanism) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    module = fpm_event_port_module();
    if php_zend_type_core::ptr_is_present(module.is_null()) {
        if php_zend_type_core::ptr_is_absent(mechanism.is_null())
            || strcasecmp((*module).name, mechanism) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    module = fpm_event_epoll_module();
    if php_zend_type_core::ptr_is_present(module.is_null()) {
        if php_zend_type_core::ptr_is_absent(mechanism.is_null())
            || strcasecmp((*module).name, mechanism) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    module = fpm_event_poll_module();
    if php_zend_type_core::ptr_is_present(module.is_null()) {
        if php_zend_type_core::ptr_is_absent(mechanism.is_null())
            || strcasecmp((*module).name, mechanism) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    module = fpm_event_select_module();
    if php_zend_type_core::ptr_is_present(module.is_null()) {
        if php_zend_type_core::ptr_is_absent(mechanism.is_null())
            || strcasecmp((*module).name, mechanism) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present(mechanism.is_null()) {
        zlog_ex(
            b"fpm_event_pre_init\0" as *const u8 as *const ::core::ffi::c_char,
            298 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"event mechanism '%s' is not available on this system\0" as *const u8
                as *const ::core::ffi::c_char,
            mechanism,
        );
    } else {
        zlog_ex(
            b"fpm_event_pre_init\0" as *const u8 as *const ::core::ffi::c_char,
            300 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"unable to find a suitable event mechanism on this system\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_event_mechanism_name() -> *const ::core::ffi::c_char {
    return if php_zend_type_core::ptr_is_present(module.is_null()) {
        (*module).name
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn fpm_event_support_edge_trigger() -> ::core::ffi::c_int {
    return if php_zend_type_core::ptr_is_present(module.is_null()) {
        (*module).support_edge_trigger
    } else {
        0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn fpm_event_init_main() -> ::core::ffi::c_int {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut max: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(module.is_null()) {
        zlog_ex(
            b"fpm_event_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            322 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"no event module found\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*module).wait.is_none() {
        zlog_ex(
            b"fpm_event_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            327 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"Incomplete event implementation. Please open a bug report on https://github.com/php/php-src/issues.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    max = 1 as ::core::ffi::c_int;
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if php_zend_type_core::ptr_is_present((*wp).config.is_null()) {
            if (*(*wp).config).catch_workers_output != 0
                && (*(*wp).config).pm_max_children > 0 as ::core::ffi::c_int
            {
                max += (*(*wp).config).pm_max_children * 2 as ::core::ffi::c_int;
            }
        }
        wp = (*wp).next;
    }
    if (*module).init.expect("non-null function pointer")(max) < 0 as ::core::ffi::c_int
    {
        zlog_ex(
            b"fpm_event_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            341 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"Unable to initialize the event module %s\0" as *const u8
                as *const ::core::ffi::c_char,
            (*module).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    zlog_ex(
        b"fpm_event_init_main\0" as *const u8 as *const ::core::ffi::c_char,
        345 as ::core::ffi::c_int,
        ZLOG_DEBUG as ::core::ffi::c_int,
        b"event module is %s and %d fds have been reserved\0" as *const u8
            as *const ::core::ffi::c_char,
        (*module).name,
        max,
    );
    if 0 as ::core::ffi::c_int
        > fpm_cleanup_add(
            FPM_CLEANUP_ALL as ::core::ffi::c_int,
            Some(
                fpm_event_cleanup
                    as unsafe extern "C" fn(
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
            NULL,
        )
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_event_loop(mut err: ::core::ffi::c_int) {
    static mut signal_fd_event: fpm_event_s = fpm_event_s {
        fd: 0,
        timeout: timeval { tv_sec: 0, tv_usec: 0 },
        frequency: timeval { tv_sec: 0, tv_usec: 0 },
        callback: None,
        arg: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        flags: 0,
        index: 0,
        which: 0,
    };
    if fpm_globals.parent_pid != getpid() {
        return;
    }
    fpm_event_set(
        &raw mut signal_fd_event,
        fpm_signals_get_fd(),
        FPM_EV_READ,
        Some(
            fpm_got_signal
                as unsafe extern "C" fn(
                    *mut fpm_event_s,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        NULL,
    );
    fpm_event_add(&raw mut signal_fd_event, 0 as ::core::ffi::c_ulong);
    if fpm_globals.heartbeat > 0 as ::core::ffi::c_int {
        fpm_pctl_heartbeat(
            ::core::ptr::null_mut::<fpm_event_s>(),
            0 as ::core::ffi::c_short,
            NULL,
        );
    }
    if php_zend_type_core::value_is_zero(err) {
        fpm_pctl_perform_idle_server_maintenance_heartbeat(
            ::core::ptr::null_mut::<fpm_event_s>(),
            0 as ::core::ffi::c_short,
            NULL,
        );
        zlog_ex(
            b"fpm_event_loop\0" as *const u8 as *const ::core::ffi::c_char,
            373 as ::core::ffi::c_int,
            ZLOG_DEBUG as ::core::ffi::c_int,
            b"%zu bytes have been reserved in SHM\0" as *const u8
                as *const ::core::ffi::c_char,
            fpm_shm_get_size_allocated(),
        );
        zlog_ex(
            b"fpm_event_loop\0" as *const u8 as *const ::core::ffi::c_char,
            374 as ::core::ffi::c_int,
            ZLOG_NOTICE as ::core::ffi::c_int,
            b"ready to handle connections\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    loop {
        let mut q: *mut fpm_event_queue_s = ::core::ptr::null_mut::<fpm_event_queue_s>();
        let mut q2: *mut fpm_event_queue_s = ::core::ptr::null_mut::<
            fpm_event_queue_s,
        >();
        let mut ms: timeval = timeval { tv_sec: 0, tv_usec: 0 };
        let mut tmp: timeval = timeval { tv_sec: 0, tv_usec: 0 };
        let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
        let mut timeout: ::core::ffi::c_ulong = 0;
        let mut ret: ::core::ffi::c_int = 0;
        if fpm_globals.parent_pid != getpid() {
            return;
        }
        fpm_clock_get(&raw mut now);
        ms.tv_usec = 0 as __suseconds_t;
        ms.tv_sec = ms.tv_usec as __time_t;
        q = fpm_event_queue_timer;
        while php_zend_type_core::ptr_is_present(q.is_null()) {
            if !(php_zend_type_core::value_is_nonzero(ms.tv_sec) || php_zend_type_core::value_is_nonzero(ms.tv_usec)) {
                ms = (*(*q).ev).timeout;
            } else if if (*(*q).ev).timeout.tv_sec == ms.tv_sec {
                ((*(*q).ev).timeout.tv_usec < ms.tv_usec) as ::core::ffi::c_int
            } else {
                ((*(*q).ev).timeout.tv_sec < ms.tv_sec) as ::core::ffi::c_int
            } != 0
            {
                ms = (*(*q).ev).timeout;
            }
            q = (*q).next;
        }
        if !(php_zend_type_core::value_is_nonzero(ms.tv_sec) || php_zend_type_core::value_is_nonzero(ms.tv_usec))
            || (if ms.tv_sec == now.tv_sec {
                (ms.tv_usec < now.tv_usec) as ::core::ffi::c_int
            } else {
                (ms.tv_sec < now.tv_sec) as ::core::ffi::c_int
            }) != 0
            || (if ms.tv_sec == now.tv_sec {
                (ms.tv_usec == now.tv_usec) as ::core::ffi::c_int
            } else {
                (ms.tv_sec == now.tv_sec) as ::core::ffi::c_int
            }) != 0
        {
            timeout = 1000 as ::core::ffi::c_ulong;
        } else {
            tmp.tv_sec = ms.tv_sec - now.tv_sec;
            tmp.tv_usec = ms.tv_usec - now.tv_usec;
            if php_zend_type_core::value_is_negative(tmp.tv_usec) {
                tmp.tv_sec -= 1;
                tmp.tv_usec += 1000000 as __suseconds_t;
            }
            timeout = (tmp.tv_sec as ::core::ffi::c_long * 1000 as ::core::ffi::c_long
                + tmp.tv_usec as ::core::ffi::c_long / 1000 as ::core::ffi::c_long
                + 1 as ::core::ffi::c_long) as ::core::ffi::c_ulong;
        }
        ret = (*module)
            .wait
            .expect("non-null function pointer")(fpm_event_queue_fd, timeout);
        if ret == -(2 as ::core::ffi::c_int) {
            return;
        }
        if ret > 0 as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_event_loop\0" as *const u8 as *const ::core::ffi::c_char,
                426 as ::core::ffi::c_int,
                ZLOG_DEBUG as ::core::ffi::c_int,
                b"event module triggered %d events\0" as *const u8
                    as *const ::core::ffi::c_char,
                ret,
            );
        }
        q = fpm_event_queue_timer;
        while php_zend_type_core::ptr_is_present(q.is_null()) {
            let mut next: *mut fpm_event_queue_s = (*q).next;
            fpm_clock_get(&raw mut now);
            if php_zend_type_core::ptr_is_present((*q).ev.is_null()) {
                if (if now.tv_sec == (*(*q).ev).timeout.tv_sec {
                    (now.tv_usec > (*(*q).ev).timeout.tv_usec) as ::core::ffi::c_int
                } else {
                    (now.tv_sec > (*(*q).ev).timeout.tv_sec) as ::core::ffi::c_int
                }) != 0
                    || (if now.tv_sec == (*(*q).ev).timeout.tv_sec {
                        (now.tv_usec == (*(*q).ev).timeout.tv_usec) as ::core::ffi::c_int
                    } else {
                        (now.tv_sec == (*(*q).ev).timeout.tv_sec) as ::core::ffi::c_int
                    }) != 0
                {
                    let mut ev: *mut fpm_event_s = (*q).ev;
                    if php_zend_type_core::flags_any_set((*ev).flags, FPM_EV_PERSIST) {
                        (*ev).timeout.tv_sec = now.tv_sec + (*ev).frequency.tv_sec;
                        (*ev).timeout.tv_usec = now.tv_usec + (*ev).frequency.tv_usec;
                        if (*ev).timeout.tv_usec >= 1000000 as __suseconds_t {
                            (*ev).timeout.tv_sec += 1;
                            (*ev).timeout.tv_usec -= 1000000 as __suseconds_t;
                        }
                    } else {
                        q2 = q;
                        if php_zend_type_core::ptr_is_present((*q).prev.is_null()) {
                            (*(*q).prev).next = (*q).next;
                        }
                        if php_zend_type_core::ptr_is_present((*q).next.is_null()) {
                            (*(*q).next).prev = (*q).prev;
                        }
                        if q == fpm_event_queue_timer {
                            fpm_event_queue_timer = (*q).next;
                            if php_zend_type_core::ptr_is_present(fpm_event_queue_timer.is_null()) {
                                (*fpm_event_queue_timer).prev = ::core::ptr::null_mut::<
                                    fpm_event_queue_s,
                                >();
                            }
                        }
                        free(q2 as *mut ::core::ffi::c_void);
                    }
                    fpm_event_fire(ev);
                    if fpm_globals.parent_pid != getpid() {
                        return;
                    }
                }
            }
            q = next;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn fpm_event_fire(mut ev: *mut fpm_event_s) {
    if php_zend_type_core::ptr_is_absent(ev.is_null()) || (*ev).callback.is_none() {
        return;
    }
    Some((*ev).callback.expect("non-null function pointer"))
        .expect("non-null function pointer")(ev, (*ev).which, (*ev).arg);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_event_set(
    mut ev: *mut fpm_event_s,
    mut fd: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_int,
    mut callback: Option<
        unsafe extern "C" fn(
            *mut fpm_event_s,
            ::core::ffi::c_short,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(ev.is_null()) || callback.is_none() || fd < -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    memset(
        ev as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<fpm_event_s>() as size_t,
    );
    (*ev).fd = fd;
    (*ev).callback = callback;
    (*ev).arg = arg;
    (*ev).flags = flags;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_event_add(
    mut ev: *mut fpm_event_s,
    mut frequency: ::core::ffi::c_ulong,
) -> ::core::ffi::c_int {
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut tmp: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    if php_zend_type_core::ptr_is_absent(ev.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    (*ev).index = -(1 as ::core::ffi::c_int);
    if php_zend_type_core::flags_any_set((*ev).flags, FPM_EV_READ) {
        (*ev).which = FPM_EV_READ as ::core::ffi::c_short;
        if fpm_event_queue_add(&raw mut fpm_event_queue_fd, ev)
            != 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 0 as ::core::ffi::c_int;
    }
    (*ev).which = FPM_EV_TIMEOUT as ::core::ffi::c_short;
    fpm_clock_get(&raw mut now);
    if frequency >= 1000 as ::core::ffi::c_ulong {
        tmp.tv_sec = frequency.wrapping_div(1000 as ::core::ffi::c_ulong) as __time_t;
        tmp.tv_usec = frequency
            .wrapping_rem(1000 as ::core::ffi::c_ulong)
            .wrapping_mul(1000 as ::core::ffi::c_ulong) as __suseconds_t;
    } else {
        tmp.tv_sec = 0 as __time_t;
        tmp.tv_usec = frequency.wrapping_mul(1000 as ::core::ffi::c_ulong)
            as __suseconds_t;
    }
    (*ev).frequency = tmp;
    (*ev).timeout.tv_sec = now.tv_sec + (*ev).frequency.tv_sec;
    (*ev).timeout.tv_usec = now.tv_usec + (*ev).frequency.tv_usec;
    if (*ev).timeout.tv_usec >= 1000000 as __suseconds_t {
        (*ev).timeout.tv_sec += 1;
        (*ev).timeout.tv_usec -= 1000000 as __suseconds_t;
    }
    if fpm_event_queue_add(&raw mut fpm_event_queue_timer, ev) != 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_event_del(mut ev: *mut fpm_event_s) -> ::core::ffi::c_int {
    if (*ev).index >= 0 as ::core::ffi::c_int
        && fpm_event_queue_del(&raw mut fpm_event_queue_fd, ev)
            != 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (*ev).index < 0 as ::core::ffi::c_int
        && fpm_event_queue_del(&raw mut fpm_event_queue_timer, ev)
            != 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
