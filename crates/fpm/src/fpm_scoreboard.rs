// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn sysconf(__name: ::core::ffi::c_int) -> ::core::ffi::c_long;
    fn getpid() -> __pid_t;
    fn fpm_shm_alloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn fpm_shm_free(mem: *mut ::core::ffi::c_void, size: size_t) -> ::core::ffi::c_int;
    static mut fpm_worker_all_pools: *mut fpm_worker_pool_s;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn time(__timer: *mut time_t) -> time_t;
    fn sched_yield() -> ::core::ffi::c_int;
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
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _SC_SIGSTKSZ: C2RustUnnamed = 250;
pub const _SC_MINSIGSTKSZ: C2RustUnnamed = 249;
pub const _SC_THREAD_ROBUST_PRIO_PROTECT: C2RustUnnamed = 248;
pub const _SC_THREAD_ROBUST_PRIO_INHERIT: C2RustUnnamed = 247;
pub const _SC_XOPEN_STREAMS: C2RustUnnamed = 246;
pub const _SC_TRACE_USER_EVENT_MAX: C2RustUnnamed = 245;
pub const _SC_TRACE_SYS_MAX: C2RustUnnamed = 244;
pub const _SC_TRACE_NAME_MAX: C2RustUnnamed = 243;
pub const _SC_TRACE_EVENT_NAME_MAX: C2RustUnnamed = 242;
pub const _SC_SS_REPL_MAX: C2RustUnnamed = 241;
pub const _SC_V7_LPBIG_OFFBIG: C2RustUnnamed = 240;
pub const _SC_V7_LP64_OFF64: C2RustUnnamed = 239;
pub const _SC_V7_ILP32_OFFBIG: C2RustUnnamed = 238;
pub const _SC_V7_ILP32_OFF32: C2RustUnnamed = 237;
pub const _SC_RAW_SOCKETS: C2RustUnnamed = 236;
pub const _SC_IPV6: C2RustUnnamed = 235;
pub const _SC_LEVEL4_CACHE_LINESIZE: C2RustUnnamed = 199;
pub const _SC_LEVEL4_CACHE_ASSOC: C2RustUnnamed = 198;
pub const _SC_LEVEL4_CACHE_SIZE: C2RustUnnamed = 197;
pub const _SC_LEVEL3_CACHE_LINESIZE: C2RustUnnamed = 196;
pub const _SC_LEVEL3_CACHE_ASSOC: C2RustUnnamed = 195;
pub const _SC_LEVEL3_CACHE_SIZE: C2RustUnnamed = 194;
pub const _SC_LEVEL2_CACHE_LINESIZE: C2RustUnnamed = 193;
pub const _SC_LEVEL2_CACHE_ASSOC: C2RustUnnamed = 192;
pub const _SC_LEVEL2_CACHE_SIZE: C2RustUnnamed = 191;
pub const _SC_LEVEL1_DCACHE_LINESIZE: C2RustUnnamed = 190;
pub const _SC_LEVEL1_DCACHE_ASSOC: C2RustUnnamed = 189;
pub const _SC_LEVEL1_DCACHE_SIZE: C2RustUnnamed = 188;
pub const _SC_LEVEL1_ICACHE_LINESIZE: C2RustUnnamed = 187;
pub const _SC_LEVEL1_ICACHE_ASSOC: C2RustUnnamed = 186;
pub const _SC_LEVEL1_ICACHE_SIZE: C2RustUnnamed = 185;
pub const _SC_TRACE_LOG: C2RustUnnamed = 184;
pub const _SC_TRACE_INHERIT: C2RustUnnamed = 183;
pub const _SC_TRACE_EVENT_FILTER: C2RustUnnamed = 182;
pub const _SC_TRACE: C2RustUnnamed = 181;
pub const _SC_HOST_NAME_MAX: C2RustUnnamed = 180;
pub const _SC_V6_LPBIG_OFFBIG: C2RustUnnamed = 179;
pub const _SC_V6_LP64_OFF64: C2RustUnnamed = 178;
pub const _SC_V6_ILP32_OFFBIG: C2RustUnnamed = 177;
pub const _SC_V6_ILP32_OFF32: C2RustUnnamed = 176;
pub const _SC_2_PBS_CHECKPOINT: C2RustUnnamed = 175;
pub const _SC_STREAMS: C2RustUnnamed = 174;
pub const _SC_SYMLOOP_MAX: C2RustUnnamed = 173;
pub const _SC_2_PBS_TRACK: C2RustUnnamed = 172;
pub const _SC_2_PBS_MESSAGE: C2RustUnnamed = 171;
pub const _SC_2_PBS_LOCATE: C2RustUnnamed = 170;
pub const _SC_2_PBS_ACCOUNTING: C2RustUnnamed = 169;
pub const _SC_2_PBS: C2RustUnnamed = 168;
pub const _SC_USER_GROUPS_R: C2RustUnnamed = 167;
pub const _SC_USER_GROUPS: C2RustUnnamed = 166;
pub const _SC_TYPED_MEMORY_OBJECTS: C2RustUnnamed = 165;
pub const _SC_TIMEOUTS: C2RustUnnamed = 164;
pub const _SC_SYSTEM_DATABASE_R: C2RustUnnamed = 163;
pub const _SC_SYSTEM_DATABASE: C2RustUnnamed = 162;
pub const _SC_THREAD_SPORADIC_SERVER: C2RustUnnamed = 161;
pub const _SC_SPORADIC_SERVER: C2RustUnnamed = 160;
pub const _SC_SPAWN: C2RustUnnamed = 159;
pub const _SC_SIGNALS: C2RustUnnamed = 158;
pub const _SC_SHELL: C2RustUnnamed = 157;
pub const _SC_REGEX_VERSION: C2RustUnnamed = 156;
pub const _SC_REGEXP: C2RustUnnamed = 155;
pub const _SC_SPIN_LOCKS: C2RustUnnamed = 154;
pub const _SC_READER_WRITER_LOCKS: C2RustUnnamed = 153;
pub const _SC_NETWORKING: C2RustUnnamed = 152;
pub const _SC_SINGLE_PROCESS: C2RustUnnamed = 151;
pub const _SC_MULTI_PROCESS: C2RustUnnamed = 150;
pub const _SC_MONOTONIC_CLOCK: C2RustUnnamed = 149;
pub const _SC_FILE_SYSTEM: C2RustUnnamed = 148;
pub const _SC_FILE_LOCKING: C2RustUnnamed = 147;
pub const _SC_FILE_ATTRIBUTES: C2RustUnnamed = 146;
pub const _SC_PIPE: C2RustUnnamed = 145;
pub const _SC_FIFO: C2RustUnnamed = 144;
pub const _SC_FD_MGMT: C2RustUnnamed = 143;
pub const _SC_DEVICE_SPECIFIC_R: C2RustUnnamed = 142;
pub const _SC_DEVICE_SPECIFIC: C2RustUnnamed = 141;
pub const _SC_DEVICE_IO: C2RustUnnamed = 140;
pub const _SC_THREAD_CPUTIME: C2RustUnnamed = 139;
pub const _SC_CPUTIME: C2RustUnnamed = 138;
pub const _SC_CLOCK_SELECTION: C2RustUnnamed = 137;
pub const _SC_C_LANG_SUPPORT_R: C2RustUnnamed = 136;
pub const _SC_C_LANG_SUPPORT: C2RustUnnamed = 135;
pub const _SC_BASE: C2RustUnnamed = 134;
pub const _SC_BARRIERS: C2RustUnnamed = 133;
pub const _SC_ADVISORY_INFO: C2RustUnnamed = 132;
pub const _SC_XOPEN_REALTIME_THREADS: C2RustUnnamed = 131;
pub const _SC_XOPEN_REALTIME: C2RustUnnamed = 130;
pub const _SC_XOPEN_LEGACY: C2RustUnnamed = 129;
pub const _SC_XBS5_LPBIG_OFFBIG: C2RustUnnamed = 128;
pub const _SC_XBS5_LP64_OFF64: C2RustUnnamed = 127;
pub const _SC_XBS5_ILP32_OFFBIG: C2RustUnnamed = 126;
pub const _SC_XBS5_ILP32_OFF32: C2RustUnnamed = 125;
pub const _SC_NL_TEXTMAX: C2RustUnnamed = 124;
pub const _SC_NL_SETMAX: C2RustUnnamed = 123;
pub const _SC_NL_NMAX: C2RustUnnamed = 122;
pub const _SC_NL_MSGMAX: C2RustUnnamed = 121;
pub const _SC_NL_LANGMAX: C2RustUnnamed = 120;
pub const _SC_NL_ARGMAX: C2RustUnnamed = 119;
pub const _SC_USHRT_MAX: C2RustUnnamed = 118;
pub const _SC_ULONG_MAX: C2RustUnnamed = 117;
pub const _SC_UINT_MAX: C2RustUnnamed = 116;
pub const _SC_UCHAR_MAX: C2RustUnnamed = 115;
pub const _SC_SHRT_MIN: C2RustUnnamed = 114;
pub const _SC_SHRT_MAX: C2RustUnnamed = 113;
pub const _SC_SCHAR_MIN: C2RustUnnamed = 112;
pub const _SC_SCHAR_MAX: C2RustUnnamed = 111;
pub const _SC_SSIZE_MAX: C2RustUnnamed = 110;
pub const _SC_NZERO: C2RustUnnamed = 109;
pub const _SC_MB_LEN_MAX: C2RustUnnamed = 108;
pub const _SC_WORD_BIT: C2RustUnnamed = 107;
pub const _SC_LONG_BIT: C2RustUnnamed = 106;
pub const _SC_INT_MIN: C2RustUnnamed = 105;
pub const _SC_INT_MAX: C2RustUnnamed = 104;
pub const _SC_CHAR_MIN: C2RustUnnamed = 103;
pub const _SC_CHAR_MAX: C2RustUnnamed = 102;
pub const _SC_CHAR_BIT: C2RustUnnamed = 101;
pub const _SC_XOPEN_XPG4: C2RustUnnamed = 100;
pub const _SC_XOPEN_XPG3: C2RustUnnamed = 99;
pub const _SC_XOPEN_XPG2: C2RustUnnamed = 98;
pub const _SC_2_UPE: C2RustUnnamed = 97;
pub const _SC_2_C_VERSION: C2RustUnnamed = 96;
pub const _SC_2_CHAR_TERM: C2RustUnnamed = 95;
pub const _SC_XOPEN_SHM: C2RustUnnamed = 94;
pub const _SC_XOPEN_ENH_I18N: C2RustUnnamed = 93;
pub const _SC_XOPEN_CRYPT: C2RustUnnamed = 92;
pub const _SC_XOPEN_UNIX: C2RustUnnamed = 91;
pub const _SC_XOPEN_XCU_VERSION: C2RustUnnamed = 90;
pub const _SC_XOPEN_VERSION: C2RustUnnamed = 89;
pub const _SC_PASS_MAX: C2RustUnnamed = 88;
pub const _SC_ATEXIT_MAX: C2RustUnnamed = 87;
pub const _SC_AVPHYS_PAGES: C2RustUnnamed = 86;
pub const _SC_PHYS_PAGES: C2RustUnnamed = 85;
pub const _SC_NPROCESSORS_ONLN: C2RustUnnamed = 84;
pub const _SC_NPROCESSORS_CONF: C2RustUnnamed = 83;
pub const _SC_THREAD_PROCESS_SHARED: C2RustUnnamed = 82;
pub const _SC_THREAD_PRIO_PROTECT: C2RustUnnamed = 81;
pub const _SC_THREAD_PRIO_INHERIT: C2RustUnnamed = 80;
pub const _SC_THREAD_PRIORITY_SCHEDULING: C2RustUnnamed = 79;
pub const _SC_THREAD_ATTR_STACKSIZE: C2RustUnnamed = 78;
pub const _SC_THREAD_ATTR_STACKADDR: C2RustUnnamed = 77;
pub const _SC_THREAD_THREADS_MAX: C2RustUnnamed = 76;
pub const _SC_THREAD_STACK_MIN: C2RustUnnamed = 75;
pub const _SC_THREAD_KEYS_MAX: C2RustUnnamed = 74;
pub const _SC_THREAD_DESTRUCTOR_ITERATIONS: C2RustUnnamed = 73;
pub const _SC_TTY_NAME_MAX: C2RustUnnamed = 72;
pub const _SC_LOGIN_NAME_MAX: C2RustUnnamed = 71;
pub const _SC_GETPW_R_SIZE_MAX: C2RustUnnamed = 70;
pub const _SC_GETGR_R_SIZE_MAX: C2RustUnnamed = 69;
pub const _SC_THREAD_SAFE_FUNCTIONS: C2RustUnnamed = 68;
pub const _SC_THREADS: C2RustUnnamed = 67;
pub const _SC_T_IOV_MAX: C2RustUnnamed = 66;
pub const _SC_PII_OSI_M: C2RustUnnamed = 65;
pub const _SC_PII_OSI_CLTS: C2RustUnnamed = 64;
pub const _SC_PII_OSI_COTS: C2RustUnnamed = 63;
pub const _SC_PII_INTERNET_DGRAM: C2RustUnnamed = 62;
pub const _SC_PII_INTERNET_STREAM: C2RustUnnamed = 61;
pub const _SC_IOV_MAX: C2RustUnnamed = 60;
pub const _SC_UIO_MAXIOV: C2RustUnnamed = 60;
pub const _SC_SELECT: C2RustUnnamed = 59;
pub const _SC_POLL: C2RustUnnamed = 58;
pub const _SC_PII_OSI: C2RustUnnamed = 57;
pub const _SC_PII_INTERNET: C2RustUnnamed = 56;
pub const _SC_PII_SOCKET: C2RustUnnamed = 55;
pub const _SC_PII_XTI: C2RustUnnamed = 54;
pub const _SC_PII: C2RustUnnamed = 53;
pub const _SC_2_LOCALEDEF: C2RustUnnamed = 52;
pub const _SC_2_SW_DEV: C2RustUnnamed = 51;
pub const _SC_2_FORT_RUN: C2RustUnnamed = 50;
pub const _SC_2_FORT_DEV: C2RustUnnamed = 49;
pub const _SC_2_C_DEV: C2RustUnnamed = 48;
pub const _SC_2_C_BIND: C2RustUnnamed = 47;
pub const _SC_2_VERSION: C2RustUnnamed = 46;
pub const _SC_CHARCLASS_NAME_MAX: C2RustUnnamed = 45;
pub const _SC_RE_DUP_MAX: C2RustUnnamed = 44;
pub const _SC_LINE_MAX: C2RustUnnamed = 43;
pub const _SC_EXPR_NEST_MAX: C2RustUnnamed = 42;
pub const _SC_EQUIV_CLASS_MAX: C2RustUnnamed = 41;
pub const _SC_COLL_WEIGHTS_MAX: C2RustUnnamed = 40;
pub const _SC_BC_STRING_MAX: C2RustUnnamed = 39;
pub const _SC_BC_SCALE_MAX: C2RustUnnamed = 38;
pub const _SC_BC_DIM_MAX: C2RustUnnamed = 37;
pub const _SC_BC_BASE_MAX: C2RustUnnamed = 36;
pub const _SC_TIMER_MAX: C2RustUnnamed = 35;
pub const _SC_SIGQUEUE_MAX: C2RustUnnamed = 34;
pub const _SC_SEM_VALUE_MAX: C2RustUnnamed = 33;
pub const _SC_SEM_NSEMS_MAX: C2RustUnnamed = 32;
pub const _SC_RTSIG_MAX: C2RustUnnamed = 31;
pub const _SC_PAGESIZE: C2RustUnnamed = 30;
pub const _SC_VERSION: C2RustUnnamed = 29;
pub const _SC_MQ_PRIO_MAX: C2RustUnnamed = 28;
pub const _SC_MQ_OPEN_MAX: C2RustUnnamed = 27;
pub const _SC_DELAYTIMER_MAX: C2RustUnnamed = 26;
pub const _SC_AIO_PRIO_DELTA_MAX: C2RustUnnamed = 25;
pub const _SC_AIO_MAX: C2RustUnnamed = 24;
pub const _SC_AIO_LISTIO_MAX: C2RustUnnamed = 23;
pub const _SC_SHARED_MEMORY_OBJECTS: C2RustUnnamed = 22;
pub const _SC_SEMAPHORES: C2RustUnnamed = 21;
pub const _SC_MESSAGE_PASSING: C2RustUnnamed = 20;
pub const _SC_MEMORY_PROTECTION: C2RustUnnamed = 19;
pub const _SC_MEMLOCK_RANGE: C2RustUnnamed = 18;
pub const _SC_MEMLOCK: C2RustUnnamed = 17;
pub const _SC_MAPPED_FILES: C2RustUnnamed = 16;
pub const _SC_FSYNC: C2RustUnnamed = 15;
pub const _SC_SYNCHRONIZED_IO: C2RustUnnamed = 14;
pub const _SC_PRIORITIZED_IO: C2RustUnnamed = 13;
pub const _SC_ASYNCHRONOUS_IO: C2RustUnnamed = 12;
pub const _SC_TIMERS: C2RustUnnamed = 11;
pub const _SC_PRIORITY_SCHEDULING: C2RustUnnamed = 10;
pub const _SC_REALTIME_SIGNALS: C2RustUnnamed = 9;
pub const _SC_SAVED_IDS: C2RustUnnamed = 8;
pub const _SC_JOB_CONTROL: C2RustUnnamed = 7;
pub const _SC_TZNAME_MAX: C2RustUnnamed = 6;
pub const _SC_STREAM_MAX: C2RustUnnamed = 5;
pub const _SC_OPEN_MAX: C2RustUnnamed = 4;
pub const _SC_NGROUPS_MAX: C2RustUnnamed = 3;
pub const _SC_CLK_TCK: C2RustUnnamed = 2;
pub const _SC_CHILD_MAX: C2RustUnnamed = 1;
pub const _SC_ARG_MAX: C2RustUnnamed = 0;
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
pub const FPM_SCOREBOARD_ACTION_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FPM_SCOREBOARD_LOCK_HANG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FPM_SCOREBOARD_LOCK_NOHANG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FPM_SCOREBOARD_SPINLOCK_MAX_RETRIES: ::core::ffi::c_int = 50000
    as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn fpm_spinlock(
    mut lock: *mut atomic_t,
    mut try_once: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(try_once) {
        return if // Stable equivalent of the nightly atomic_cxchg intrinsic
                // (C __sync_bool_compare_and_swap, fpm_atomic.h).
                ::core::sync::atomic::AtomicU64::from_ptr(lock)
                    .compare_exchange(
                        0,
                        1,
                        ::core::sync::atomic::Ordering::SeqCst,
                        ::core::sync::atomic::Ordering::SeqCst,
                    )
                    .is_ok() as ::core::ffi::c_int != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
    }
    while !// Stable equivalent of the nightly atomic_cxchg intrinsic
                // (C __sync_bool_compare_and_swap, fpm_atomic.h).
                ::core::sync::atomic::AtomicU64::from_ptr(lock)
                    .compare_exchange(
                        0,
                        1,
                        ::core::sync::atomic::Ordering::SeqCst,
                        ::core::sync::atomic::Ordering::SeqCst,
                    )
                    .is_ok()
    {
        sched_yield();
    }
    return 1 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn fpm_spinlock_with_max_retries(
    mut lock: *mut atomic_t,
    mut max_retries: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut retries: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    loop {
        if // Stable equivalent of the nightly atomic_cxchg intrinsic
                // (C __sync_bool_compare_and_swap, fpm_atomic.h).
                ::core::sync::atomic::AtomicU64::from_ptr(lock)
                    .compare_exchange(
                        0,
                        1,
                        ::core::sync::atomic::Ordering::SeqCst,
                        ::core::sync::atomic::Ordering::SeqCst,
                    )
                    .is_ok()
        {
            return 1 as ::core::ffi::c_int;
        }
        sched_yield();
        retries = retries.wrapping_add(1);
        if retries > max_retries {
            return 0 as ::core::ffi::c_int;
        }
    };
}
static mut fpm_scoreboard: *mut fpm_scoreboard_s = ::core::ptr::null::<
    fpm_scoreboard_s,
>() as *mut fpm_scoreboard_s;
static mut fpm_scoreboard_i: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut fpm_scoreboard_tick: ::core::ffi::c_float = 0.;
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_init_main() -> ::core::ffi::c_int {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    fpm_scoreboard_tick = sysconf(_SC_CLK_TCK as ::core::ffi::c_int)
        as ::core::ffi::c_float;
    zlog_ex(
        b"fpm_scoreboard_init_main\0" as *const u8 as *const ::core::ffi::c_char,
        38 as ::core::ffi::c_int,
        ZLOG_DEBUG as ::core::ffi::c_int,
        b"got clock tick '%.0f'\0" as *const u8 as *const ::core::ffi::c_char,
        fpm_scoreboard_tick as ::core::ffi::c_double,
    );
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        let mut scoreboard_procs_size: size_t = 0;
        let mut shm_mem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
            ::core::ffi::c_void,
        >();
        if (*(*wp).config).pm_max_children < 1 as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_scoreboard_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                47 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[pool %s] Unable to create scoreboard SHM because max_client is not set\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if php_zend_type_core::ptr_is_present((*wp).scoreboard.is_null()) {
            zlog_ex(
                b"fpm_scoreboard_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                52 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[pool %s] Unable to create scoreboard SHM because it already exists\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        scoreboard_procs_size = (::core::mem::size_of::<fpm_scoreboard_proc_s>()
            as usize)
            .wrapping_mul((*(*wp).config).pm_max_children as usize) as size_t;
        shm_mem = fpm_shm_alloc(
            (::core::mem::size_of::<fpm_scoreboard_s>() as size_t)
                .wrapping_add(scoreboard_procs_size),
        );
        if php_zend_type_core::ptr_is_absent(shm_mem.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        (*wp).scoreboard = shm_mem as *mut fpm_scoreboard_s;
        (*(*wp).scoreboard).pm = (*(*wp).config).pm;
        (*(*wp).scoreboard).nprocs = (*(*wp).config).pm_max_children
            as ::core::ffi::c_uint;
        (*(*wp).scoreboard).start_epoch = time(::core::ptr::null_mut::<time_t>());
        strlcpy(
            &raw mut (*(*wp).scoreboard).pool as *mut ::core::ffi::c_char,
            (*(*wp).config).name,
            ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
        );
        if php_zend_type_core::ptr_is_present((*wp).shared.is_null()) {
            (*(*wp).scoreboard).shared = (*(*wp).shared).scoreboard
                as *mut fpm_scoreboard_s;
        }
        wp = (*wp).next;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn fpm_scoreboard_readers_decrement(
    mut scoreboard: *mut fpm_scoreboard_s,
) {
    fpm_spinlock(&raw mut (*scoreboard).c2rust_unnamed.lock, 1 as ::core::ffi::c_int);
    if (*scoreboard).reader_count > 0 as ::core::ffi::c_uint {
        (*scoreboard).reader_count = (*scoreboard)
            .reader_count
            .wrapping_sub(1 as ::core::ffi::c_uint);
    }
    ::core::ptr::write_volatile(
        &mut (*scoreboard).c2rust_unnamed.lock as *mut atomic_t,
        0 as ::core::ffi::c_ulong as atomic_t,
    );
}
unsafe extern "C" fn fpm_scoreboard_get_for_update(
    mut scoreboard: *mut fpm_scoreboard_s,
) -> *mut fpm_scoreboard_s {
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        scoreboard = fpm_scoreboard;
    }
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        zlog_ex(
            b"fpm_scoreboard_get_for_update\0" as *const u8
                as *const ::core::ffi::c_char,
            98 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"Unable to update scoreboard: the SHM has not been found\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return scoreboard;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_update_begin(
    mut scoreboard: *mut fpm_scoreboard_s,
) {
    scoreboard = fpm_scoreboard_get_for_update(scoreboard);
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        return;
    }
    let mut retries: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        fpm_spinlock(
            &raw mut (*scoreboard).c2rust_unnamed.lock,
            1 as ::core::ffi::c_int,
        );
        if (*scoreboard).reader_count == 0 as ::core::ffi::c_uint {
            if fpm_spinlock_with_max_retries(
                &raw mut (*scoreboard).writer_active,
                FPM_SCOREBOARD_SPINLOCK_MAX_RETRIES as ::core::ffi::c_uint,
            ) == 0
            {
                zlog_ex(
                    b"fpm_scoreboard_update_begin\0" as *const u8
                        as *const ::core::ffi::c_char,
                    118 as ::core::ffi::c_int,
                    ZLOG_WARNING as ::core::ffi::c_int,
                    b"scoreboard: writer %d waited too long for another writer to release lock.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    getpid(),
                );
            }
            ::core::ptr::write_volatile(
                &mut (*scoreboard).c2rust_unnamed.lock as *mut atomic_t,
                0 as ::core::ffi::c_ulong as atomic_t,
            );
            break;
        } else {
            ::core::ptr::write_volatile(
                &mut (*scoreboard).c2rust_unnamed.lock as *mut atomic_t,
                0 as ::core::ffi::c_ulong as atomic_t,
            );
            retries += 1;
            if retries > FPM_SCOREBOARD_SPINLOCK_MAX_RETRIES {
                fpm_scoreboard_readers_decrement(scoreboard);
                zlog_ex(
                    b"fpm_scoreboard_update_begin\0" as *const u8
                        as *const ::core::ffi::c_char,
                    133 as ::core::ffi::c_int,
                    ZLOG_WARNING as ::core::ffi::c_int,
                    b"scoreboard: writer detected a potential crashed reader, decrementing reader count.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                retries = 0 as ::core::ffi::c_int;
            }
            sched_yield();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_update_commit(
    mut idle: ::core::ffi::c_int,
    mut active: ::core::ffi::c_int,
    mut lq: ::core::ffi::c_int,
    mut lq_len: ::core::ffi::c_int,
    mut requests: ::core::ffi::c_int,
    mut max_children_reached: ::core::ffi::c_int,
    mut slow_rq: ::core::ffi::c_int,
    mut memory_peak: size_t,
    mut action: ::core::ffi::c_int,
    mut scoreboard: *mut fpm_scoreboard_s,
) {
    scoreboard = fpm_scoreboard_get_for_update(scoreboard);
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        return;
    }
    if action == FPM_SCOREBOARD_ACTION_SET {
        if idle >= 0 as ::core::ffi::c_int {
            (*scoreboard).idle = idle;
        }
        if active >= 0 as ::core::ffi::c_int {
            (*scoreboard).active = active;
        }
        if lq >= 0 as ::core::ffi::c_int {
            (*scoreboard).lq = lq;
        }
        if lq_len >= 0 as ::core::ffi::c_int {
            (*scoreboard).lq_len = lq_len as ::core::ffi::c_uint;
        }
        if (*scoreboard).lq > (*scoreboard).lq_max {
            (*scoreboard).lq_max = (*scoreboard).lq;
        }
        if requests >= 0 as ::core::ffi::c_int {
            (*scoreboard).requests = requests as ::core::ffi::c_ulong;
        }
        if max_children_reached >= 0 as ::core::ffi::c_int {
            (*scoreboard).max_children_reached = max_children_reached
                as ::core::ffi::c_uint;
        }
        if slow_rq > 0 as ::core::ffi::c_int {
            (*scoreboard).slow_rq = slow_rq as ::core::ffi::c_ulong;
        }
    } else {
        if (*scoreboard).idle + idle > 0 as ::core::ffi::c_int {
            (*scoreboard).idle += idle;
        } else {
            (*scoreboard).idle = 0 as ::core::ffi::c_int;
        }
        if (*scoreboard).active + active > 0 as ::core::ffi::c_int {
            (*scoreboard).active += active;
        } else {
            (*scoreboard).active = 0 as ::core::ffi::c_int;
        }
        if (*scoreboard).requests.wrapping_add(requests as ::core::ffi::c_ulong)
            > 0 as ::core::ffi::c_ulong
        {
            (*scoreboard).requests = (*scoreboard)
                .requests
                .wrapping_add(requests as ::core::ffi::c_ulong);
        } else {
            (*scoreboard).requests = 0 as ::core::ffi::c_ulong;
        }
        if (*scoreboard)
            .max_children_reached
            .wrapping_add(max_children_reached as ::core::ffi::c_uint)
            > 0 as ::core::ffi::c_uint
        {
            (*scoreboard).max_children_reached = (*scoreboard)
                .max_children_reached
                .wrapping_add(max_children_reached as ::core::ffi::c_uint);
        } else {
            (*scoreboard).max_children_reached = 0 as ::core::ffi::c_uint;
        }
        if (*scoreboard).slow_rq.wrapping_add(slow_rq as ::core::ffi::c_ulong)
            > 0 as ::core::ffi::c_ulong
        {
            (*scoreboard).slow_rq = (*scoreboard)
                .slow_rq
                .wrapping_add(slow_rq as ::core::ffi::c_ulong);
        } else {
            (*scoreboard).slow_rq = 0 as ::core::ffi::c_ulong;
        }
    }
    if (*scoreboard).active > (*scoreboard).active_max {
        (*scoreboard).active_max = (*scoreboard).active;
    }
    if (*scoreboard).memory_peak < memory_peak {
        (*scoreboard).memory_peak = memory_peak;
    }
    ::core::ptr::write_volatile(
        &mut (*scoreboard).writer_active as *mut atomic_t,
        0 as ::core::ffi::c_ulong as atomic_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_update(
    mut idle: ::core::ffi::c_int,
    mut active: ::core::ffi::c_int,
    mut lq: ::core::ffi::c_int,
    mut lq_len: ::core::ffi::c_int,
    mut requests: ::core::ffi::c_int,
    mut max_children_reached: ::core::ffi::c_int,
    mut slow_rq: ::core::ffi::c_int,
    mut memory_peak: size_t,
    mut action: ::core::ffi::c_int,
    mut scoreboard: *mut fpm_scoreboard_s,
) {
    fpm_scoreboard_update_begin(scoreboard);
    fpm_scoreboard_update_commit(
        idle,
        active,
        lq,
        lq_len,
        requests,
        max_children_reached,
        slow_rq,
        memory_peak,
        action,
        scoreboard,
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_get() -> *mut fpm_scoreboard_s {
    return fpm_scoreboard;
}
#[inline]
unsafe extern "C" fn fpm_scoreboard_proc_get_ex(
    mut scoreboard: *mut fpm_scoreboard_s,
    mut child_index: ::core::ffi::c_int,
    mut nprocs: ::core::ffi::c_uint,
) -> *mut fpm_scoreboard_proc_s {
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        return ::core::ptr::null_mut::<fpm_scoreboard_proc_s>();
    }
    if child_index < 0 as ::core::ffi::c_int
        || child_index as ::core::ffi::c_uint >= nprocs
    {
        return ::core::ptr::null_mut::<fpm_scoreboard_proc_s>();
    }
    return (&raw mut (*scoreboard).procs as *mut fpm_scoreboard_proc_s)
        .offset(child_index as isize) as *mut fpm_scoreboard_proc_s;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_proc_get(
    mut scoreboard: *mut fpm_scoreboard_s,
    mut child_index: ::core::ffi::c_int,
) -> *mut fpm_scoreboard_proc_s {
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        scoreboard = fpm_scoreboard;
    }
    if child_index < 0 as ::core::ffi::c_int {
        child_index = fpm_scoreboard_i;
    }
    return fpm_scoreboard_proc_get_ex(scoreboard, child_index, (*scoreboard).nprocs);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_proc_get_from_child(
    mut child: *mut fpm_child_s,
) -> *mut fpm_scoreboard_proc_s {
    let mut wp: *mut fpm_worker_pool_s = (*child).wp;
    let mut nprocs: ::core::ffi::c_uint = (*(*wp).config).pm_max_children
        as ::core::ffi::c_uint;
    let mut scoreboard: *mut fpm_scoreboard_s = (*wp).scoreboard
        as *mut fpm_scoreboard_s;
    let mut child_index: ::core::ffi::c_int = (*child).scoreboard_i;
    return fpm_scoreboard_proc_get_ex(scoreboard, child_index, nprocs);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_acquire(
    mut scoreboard: *mut fpm_scoreboard_s,
    mut nohang: ::core::ffi::c_int,
) -> *mut fpm_scoreboard_s {
    let mut s: *mut fpm_scoreboard_s = if php_zend_type_core::ptr_is_present(scoreboard.is_null()) {
        scoreboard
    } else {
        fpm_scoreboard
    };
    if php_zend_type_core::ptr_is_absent(s.is_null()) {
        return ::core::ptr::null_mut::<fpm_scoreboard_s>();
    }
    let mut retries: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        fpm_spinlock(&raw mut (*s).c2rust_unnamed.lock, 1 as ::core::ffi::c_int);
        if php_zend_type_core::value_is_zero((*s).writer_active) {
            (*s).reader_count = (*s).reader_count.wrapping_add(1 as ::core::ffi::c_uint);
            ::core::ptr::write_volatile(
                &mut (*s).c2rust_unnamed.lock as *mut atomic_t,
                0 as ::core::ffi::c_ulong as atomic_t,
            );
            break;
        } else {
            ::core::ptr::write_volatile(
                &mut (*s).c2rust_unnamed.lock as *mut atomic_t,
                0 as ::core::ffi::c_ulong as atomic_t,
            );
            sched_yield();
            retries += 1;
            if retries > FPM_SCOREBOARD_SPINLOCK_MAX_RETRIES {
                zlog_ex(
                    b"fpm_scoreboard_acquire\0" as *const u8
                        as *const ::core::ffi::c_char,
                    310 as ::core::ffi::c_int,
                    ZLOG_WARNING as ::core::ffi::c_int,
                    b"scoreboard: reader waited too long for writer to release lock.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                fpm_scoreboard_readers_decrement(s);
                return ::core::ptr::null_mut::<fpm_scoreboard_s>();
            }
        }
    }
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_release(mut scoreboard: *mut fpm_scoreboard_s) {
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        return;
    }
    fpm_scoreboard_readers_decrement(scoreboard);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_copy(
    mut scoreboard: *mut fpm_scoreboard_s,
    mut copy_procs: ::core::ffi::c_int,
) -> *mut fpm_scoreboard_s {
    let mut scoreboard_copy: *mut fpm_scoreboard_s = ::core::ptr::null_mut::<
        fpm_scoreboard_s,
    >();
    let mut scoreboard_proc_p: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut scoreboard_size: size_t = 0;
    let mut scoreboard_nprocs_size: size_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut mem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        scoreboard = fpm_scoreboard_get();
    }
    if php_zend_type_core::value_is_nonzero(copy_procs) {
        scoreboard_size = ::core::mem::size_of::<fpm_scoreboard_s>() as usize as size_t;
        scoreboard_nprocs_size = (::core::mem::size_of::<fpm_scoreboard_proc_s>()
            as usize)
            .wrapping_mul((*scoreboard).nprocs as usize) as size_t;
        mem = malloc(scoreboard_size.wrapping_add(scoreboard_nprocs_size));
    } else {
        mem = malloc(::core::mem::size_of::<fpm_scoreboard_s>() as size_t);
    }
    if php_zend_type_core::ptr_is_absent(mem.is_null()) {
        zlog_ex(
            b"fpm_scoreboard_copy\0" as *const u8 as *const ::core::ffi::c_char,
            350 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"scoreboard: failed to allocate memory for copy\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<fpm_scoreboard_s>();
    }
    scoreboard_copy = mem as *mut fpm_scoreboard_s;
    scoreboard = fpm_scoreboard_acquire(scoreboard, FPM_SCOREBOARD_LOCK_NOHANG);
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        free(mem);
        zlog_ex(
            b"fpm_scoreboard_copy\0" as *const u8 as *const ::core::ffi::c_char,
            359 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"scoreboard: failed to lock (already locked)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<fpm_scoreboard_s>();
    }
    *scoreboard_copy = *scoreboard;
    if php_zend_type_core::value_is_nonzero(copy_procs) {
        mem = mem.offset(scoreboard_size as isize);
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_uint) < (*scoreboard).nprocs {
            scoreboard_proc_p = fpm_scoreboard_proc_acquire(
                scoreboard,
                i,
                FPM_SCOREBOARD_LOCK_HANG,
            );
            *(&raw mut (*scoreboard_copy).procs as *mut fpm_scoreboard_proc_s)
                .offset(i as isize) = *scoreboard_proc_p;
            fpm_scoreboard_proc_release(scoreboard_proc_p);
            i += 1;
            mem = mem
                .offset(
                    ::core::mem::size_of::<fpm_scoreboard_proc_s>() as usize as isize,
                );
        }
    }
    fpm_scoreboard_release(scoreboard);
    return scoreboard_copy;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_free_copy(
    mut scoreboard: *mut fpm_scoreboard_s,
) {
    free(scoreboard as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_proc_acquire(
    mut scoreboard: *mut fpm_scoreboard_s,
    mut child_index: ::core::ffi::c_int,
    mut nohang: ::core::ffi::c_int,
) -> *mut fpm_scoreboard_proc_s {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    proc_0 = fpm_scoreboard_proc_get(scoreboard, child_index);
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        return ::core::ptr::null_mut::<fpm_scoreboard_proc_s>();
    }
    if fpm_spinlock(&raw mut (*proc_0).c2rust_unnamed.lock, nohang) == 0 {
        return ::core::ptr::null_mut::<fpm_scoreboard_proc_s>();
    }
    return proc_0;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_proc_release(
    mut proc_0: *mut fpm_scoreboard_proc_s,
) {
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        return;
    }
    ::core::ptr::write_volatile(
        &mut (*proc_0).c2rust_unnamed.lock as *mut atomic_t,
        0 as ::core::ffi::c_ulong as atomic_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_free(mut wp: *mut fpm_worker_pool_s) {
    let mut scoreboard_procs_size: size_t = 0;
    let mut scoreboard: *mut fpm_scoreboard_s = (*wp).scoreboard
        as *mut fpm_scoreboard_s;
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        zlog_ex(
            b"fpm_scoreboard_free\0" as *const u8 as *const ::core::ffi::c_char,
            417 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"**scoreboard is NULL\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    scoreboard_procs_size = (::core::mem::size_of::<fpm_scoreboard_proc_s>() as usize)
        .wrapping_mul((*(*wp).config).pm_max_children as usize) as size_t;
    fpm_shm_free(
        scoreboard as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<fpm_scoreboard_s>() as size_t)
            .wrapping_add(scoreboard_procs_size),
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_child_use(
    mut child: *mut fpm_child_s,
    mut pid: pid_t,
) {
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    fpm_scoreboard = (*(*child).wp).scoreboard as *mut fpm_scoreboard_s;
    fpm_scoreboard_i = (*child).scoreboard_i;
    proc_0 = fpm_scoreboard_proc_get_from_child(child);
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        return;
    }
    (*proc_0).pid = pid;
    (*proc_0).start_epoch = time(::core::ptr::null_mut::<time_t>());
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_proc_free(mut child: *mut fpm_child_s) {
    let mut wp: *mut fpm_worker_pool_s = (*child).wp;
    let mut scoreboard: *mut fpm_scoreboard_s = (*wp).scoreboard
        as *mut fpm_scoreboard_s;
    let mut child_index: ::core::ffi::c_int = (*child).scoreboard_i;
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        return;
    }
    if child_index < 0 as ::core::ffi::c_int
        || child_index >= (*(*wp).config).pm_max_children
    {
        return;
    }
    if (*(&raw mut (*scoreboard).procs as *mut fpm_scoreboard_proc_s)
        .offset(child_index as isize))
        .used > 0 as ::core::ffi::c_int
    {
        memset(
            (&raw mut (*scoreboard).procs as *mut fpm_scoreboard_proc_s)
                .offset(child_index as isize) as *mut fpm_scoreboard_proc_s
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<fpm_scoreboard_proc_s>() as size_t,
        );
    }
    (*scoreboard).free_proc = child_index;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_proc_alloc(
    mut child: *mut fpm_child_s,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut wp: *mut fpm_worker_pool_s = (*child).wp;
    let mut scoreboard: *mut fpm_scoreboard_s = (*wp).scoreboard
        as *mut fpm_scoreboard_s;
    let mut nprocs: ::core::ffi::c_int = (*(*wp).config).pm_max_children;
    if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    if (*scoreboard).free_proc >= 0 as ::core::ffi::c_int
        && (*scoreboard).free_proc < nprocs
    {
        if (*(&raw mut (*scoreboard).procs as *mut fpm_scoreboard_proc_s)
            .offset((*scoreboard).free_proc as isize))
            .used == 0
        {
            i = (*scoreboard).free_proc;
        }
    }
    if i < 0 as ::core::ffi::c_int {
        zlog_ex(
            b"fpm_scoreboard_proc_alloc\0" as *const u8 as *const ::core::ffi::c_char,
            483 as ::core::ffi::c_int,
            ZLOG_DEBUG as ::core::ffi::c_int,
            b"[pool %s] the proc->free_slot was not free. Let's search\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*scoreboard).pool as *mut ::core::ffi::c_char,
        );
        i = 0 as ::core::ffi::c_int;
        while i < nprocs {
            if (*(&raw mut (*scoreboard).procs as *mut fpm_scoreboard_proc_s)
                .offset(i as isize))
                .used == 0
            {
                break;
            }
            i += 1;
        }
    }
    if i < 0 as ::core::ffi::c_int || i >= nprocs {
        zlog_ex(
            b"fpm_scoreboard_proc_alloc\0" as *const u8 as *const ::core::ffi::c_char,
            493 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[pool %s] no free scoreboard slot\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*scoreboard).pool as *mut ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*(&raw mut (*scoreboard).procs as *mut fpm_scoreboard_proc_s).offset(i as isize))
        .used = 1 as ::core::ffi::c_int;
    (*child).scoreboard_i = i;
    if i + 1 as ::core::ffi::c_int >= nprocs {
        (*scoreboard).free_proc = 0 as ::core::ffi::c_int;
    } else {
        (*scoreboard).free_proc = i + 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_scoreboard_get_tick() -> ::core::ffi::c_float {
    return fpm_scoreboard_tick;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
