// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_x25 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_ns {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_iso {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_ipx {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_inarp {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_eon {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_dl {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_ax25 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_at {
    _private: [u8; 0],
}
#[repr(C)]
pub struct fpm_event_s {
    _private: [u8; 0],
}
#[repr(C)]
pub struct fpm_child_s {
    _private: [u8; 0],
}
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn setenv(
        __name: *const ::core::ffi::c_char,
        __value: *const ::core::ffi::c_char,
        __replace: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn unsetenv(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strspn(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn socket(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bind(
        __fd: ::core::ffi::c_int,
        __addr: __CONST_SOCKADDR_ARG,
        __len: socklen_t,
    ) -> ::core::ffi::c_int;
    fn connect(
        __fd: ::core::ffi::c_int,
        __addr: __CONST_SOCKADDR_ARG,
        __len: socklen_t,
    ) -> ::core::ffi::c_int;
    fn getsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *mut ::core::ffi::c_void,
        __optlen: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn setsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *const ::core::ffi::c_void,
        __optlen: socklen_t,
    ) -> ::core::ffi::c_int;
    fn listen(__fd: ::core::ffi::c_int, __n: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    fn umask(__mask: __mode_t) -> __mode_t;
    fn getaddrinfo(
        __name: *const ::core::ffi::c_char,
        __service: *const ::core::ffi::c_char,
        __req: *const addrinfo,
        __pai: *mut *mut addrinfo,
    ) -> ::core::ffi::c_int;
    fn freeaddrinfo(__ai: *mut addrinfo);
    fn gai_strerror(__ecode: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn zlog_set_level(new_value: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut fpm_worker_all_pools: *mut fpm_worker_pool_s;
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
    fn fpm_unix_resolve_socket_permissions(
        wp: *mut fpm_worker_pool_s,
    ) -> ::core::ffi::c_int;
    fn fpm_unix_set_socket_permissions(
        wp: *mut fpm_worker_pool_s,
        path: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn fpm_cleanup_add(
        type_0: ::core::ffi::c_int,
        cleanup: Option<
            unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
        >,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __mode_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
pub type gid_t = __gid_t;
pub type mode_t = __mode_t;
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
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type socklen_t = __socklen_t;
pub type __socket_type = ::core::ffi::c_uint;
pub const SOCK_NONBLOCK: __socket_type = 2048;
pub const SOCK_CLOEXEC: __socket_type = 524288;
pub const SOCK_PACKET: __socket_type = 10;
pub const SOCK_DCCP: __socket_type = 6;
pub const SOCK_SEQPACKET: __socket_type = 5;
pub const SOCK_RDM: __socket_type = 4;
pub const SOCK_RAW: __socket_type = 3;
pub const SOCK_DGRAM: __socket_type = 2;
pub const SOCK_STREAM: __socket_type = 1;
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_un {
    pub sun_family: sa_family_t,
    pub sun_path: [::core::ffi::c_char; 108],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in6 {
    pub sin6_family: sa_family_t,
    pub sin6_port: in_port_t,
    pub sin6_flowinfo: uint32_t,
    pub sin6_addr: in6_addr,
    pub sin6_scope_id: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in6_addr {
    pub __in6_u: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub __u6_addr8: [uint8_t; 16],
    pub __u6_addr16: [uint16_t; 8],
    pub __u6_addr32: [uint32_t; 4],
}
pub type in_port_t = uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in {
    pub sin_family: sa_family_t,
    pub sin_port: in_port_t,
    pub sin_addr: in_addr,
    pub sin_zero: [::core::ffi::c_uchar; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in_addr {
    pub s_addr: in_addr_t,
}
pub type in_addr_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union __CONST_SOCKADDR_ARG {
    pub __sockaddr__: *const sockaddr,
    pub __sockaddr_at__: *const sockaddr_at,
    pub __sockaddr_ax25__: *const sockaddr_ax25,
    pub __sockaddr_dl__: *const sockaddr_dl,
    pub __sockaddr_eon__: *const sockaddr_eon,
    pub __sockaddr_in__: *const sockaddr_in,
    pub __sockaddr_in6__: *const sockaddr_in6,
    pub __sockaddr_inarp__: *const sockaddr_inarp,
    pub __sockaddr_ipx__: *const sockaddr_ipx,
    pub __sockaddr_iso__: *const sockaddr_iso,
    pub __sockaddr_ns__: *const sockaddr_ns,
    pub __sockaddr_un__: *const sockaddr_un,
    pub __sockaddr_x25__: *const sockaddr_x25,
}
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const IPPROTO_MAX: C2RustUnnamed_0 = 263;
pub const IPPROTO_MPTCP: C2RustUnnamed_0 = 262;
pub const IPPROTO_RAW: C2RustUnnamed_0 = 255;
pub const IPPROTO_ETHERNET: C2RustUnnamed_0 = 143;
pub const IPPROTO_MPLS: C2RustUnnamed_0 = 137;
pub const IPPROTO_UDPLITE: C2RustUnnamed_0 = 136;
pub const IPPROTO_SCTP: C2RustUnnamed_0 = 132;
pub const IPPROTO_L2TP: C2RustUnnamed_0 = 115;
pub const IPPROTO_COMP: C2RustUnnamed_0 = 108;
pub const IPPROTO_PIM: C2RustUnnamed_0 = 103;
pub const IPPROTO_ENCAP: C2RustUnnamed_0 = 98;
pub const IPPROTO_BEETPH: C2RustUnnamed_0 = 94;
pub const IPPROTO_MTP: C2RustUnnamed_0 = 92;
pub const IPPROTO_AH: C2RustUnnamed_0 = 51;
pub const IPPROTO_ESP: C2RustUnnamed_0 = 50;
pub const IPPROTO_GRE: C2RustUnnamed_0 = 47;
pub const IPPROTO_RSVP: C2RustUnnamed_0 = 46;
pub const IPPROTO_IPV6: C2RustUnnamed_0 = 41;
pub const IPPROTO_DCCP: C2RustUnnamed_0 = 33;
pub const IPPROTO_TP: C2RustUnnamed_0 = 29;
pub const IPPROTO_IDP: C2RustUnnamed_0 = 22;
pub const IPPROTO_UDP: C2RustUnnamed_0 = 17;
pub const IPPROTO_PUP: C2RustUnnamed_0 = 12;
pub const IPPROTO_EGP: C2RustUnnamed_0 = 8;
pub const IPPROTO_TCP: C2RustUnnamed_0 = 6;
pub const IPPROTO_IPIP: C2RustUnnamed_0 = 4;
pub const IPPROTO_IGMP: C2RustUnnamed_0 = 2;
pub const IPPROTO_ICMP: C2RustUnnamed_0 = 1;
pub const IPPROTO_IP: C2RustUnnamed_0 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct addrinfo {
    pub ai_flags: ::core::ffi::c_int,
    pub ai_family: ::core::ffi::c_int,
    pub ai_socktype: ::core::ffi::c_int,
    pub ai_protocol: ::core::ffi::c_int,
    pub ai_addrlen: socklen_t,
    pub ai_addr: *mut sockaddr,
    pub ai_canonname: *mut ::core::ffi::c_char,
    pub ai_next: *mut addrinfo,
}
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_1 = 5;
pub const ZLOG_ERROR: C2RustUnnamed_1 = 4;
pub const ZLOG_WARNING: C2RustUnnamed_1 = 3;
pub const ZLOG_NOTICE: C2RustUnnamed_1 = 2;
pub const ZLOG_DEBUG: C2RustUnnamed_1 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_array_s {
    pub data: *mut ::core::ffi::c_void,
    pub sz: size_t,
    pub used: size_t,
    pub allocated: size_t,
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
pub struct fpm_scoreboard_s {
    pub c2rust_unnamed: C2RustUnnamed_3,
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
    pub c2rust_unnamed: C2RustUnnamed_2,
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
pub union C2RustUnnamed_2 {
    pub lock: atomic_t,
    pub dummy: [::core::ffi::c_char; 16],
}
pub type atomic_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub lock: atomic_t,
    pub dummy: [::core::ffi::c_char; 16],
}
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct listening_socket_s {
    pub refcount: ::core::ffi::c_int,
    pub sock: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub key: *mut ::core::ffi::c_char,
}
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed_4 = 4;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed_4 = 8;
pub const FPM_CLEANUP_ALL: C2RustUnnamed_4 = -1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tcp_info {
    pub tcpi_state: uint8_t,
    pub tcpi_ca_state: uint8_t,
    pub tcpi_retransmits: uint8_t,
    pub tcpi_probes: uint8_t,
    pub tcpi_backoff: uint8_t,
    pub tcpi_options: uint8_t,
    pub tcpi_snd_wscale_tcpi_rcv_wscale: [u8; 1],
    pub c2rust_padding: [u8; 1],
    pub tcpi_rto: uint32_t,
    pub tcpi_ato: uint32_t,
    pub tcpi_snd_mss: uint32_t,
    pub tcpi_rcv_mss: uint32_t,
    pub tcpi_unacked: uint32_t,
    pub tcpi_sacked: uint32_t,
    pub tcpi_lost: uint32_t,
    pub tcpi_retrans: uint32_t,
    pub tcpi_fackets: uint32_t,
    pub tcpi_last_data_sent: uint32_t,
    pub tcpi_last_ack_sent: uint32_t,
    pub tcpi_last_data_recv: uint32_t,
    pub tcpi_last_ack_recv: uint32_t,
    pub tcpi_pmtu: uint32_t,
    pub tcpi_rcv_ssthresh: uint32_t,
    pub tcpi_rtt: uint32_t,
    pub tcpi_rttvar: uint32_t,
    pub tcpi_snd_ssthresh: uint32_t,
    pub tcpi_snd_cwnd: uint32_t,
    pub tcpi_advmss: uint32_t,
    pub tcpi_reordering: uint32_t,
    pub tcpi_rcv_rtt: uint32_t,
    pub tcpi_rcv_space: uint32_t,
    pub tcpi_total_retrans: uint32_t,
}
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl tcp_info {
    pub fn tcpi_snd_wscale(&self) -> u8 {
        ((u8::from_le_bytes(self.tcpi_snd_wscale_tcpi_rcv_wscale) >> 0) & 15) as u8
    }
    pub fn set_tcpi_snd_wscale(&mut self, value: u8) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.tcpi_snd_wscale_tcpi_rcv_wscale);
        bits = (bits & !(15 << 0)) | ((value & 15) << 0);
        self.tcpi_snd_wscale_tcpi_rcv_wscale = bits.to_le_bytes();
    }
    pub fn tcpi_rcv_wscale(&self) -> u8 {
        ((u8::from_le_bytes(self.tcpi_snd_wscale_tcpi_rcv_wscale) >> 4) & 15) as u8
    }
    pub fn set_tcpi_rcv_wscale(&mut self, value: u8) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.tcpi_snd_wscale_tcpi_rcv_wscale);
        bits = (bits & !(15 << 4)) | ((value & 15) << 4);
        self.tcpi_snd_wscale_tcpi_rcv_wscale = bits.to_le_bytes();
    }
}
pub const FPM_STORE_USE_SOCKET: C2RustUnnamed_5 = 3;
pub const FPM_STORE_SOCKET: C2RustUnnamed_5 = 2;
pub const FPM_GET_USE_SOCKET: C2RustUnnamed_5 = 1;
pub type C2RustUnnamed_4 = ::core::ffi::c_int;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed_4 = 14;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed_4 = 2;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed_4 = 1;
pub type C2RustUnnamed_5 = ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as __uint16_t;
}
pub const PF_UNSPEC: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const AF_UNSPEC: ::core::ffi::c_int = PF_UNSPEC;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const INET6_ADDRSTRLEN: ::core::ffi::c_int = 46 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn fpm_array_init(
    mut a: *mut fpm_array_s,
    mut sz: ::core::ffi::c_uint,
    mut initial_num: ::core::ffi::c_uint,
) -> *mut fpm_array_s {
    let mut allocated: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if php_zend_type_core::ptr_is_absent(a.is_null()) {
        a = malloc(::core::mem::size_of::<fpm_array_s>() as size_t) as *mut fpm_array_s;
        if php_zend_type_core::ptr_is_absent(a.is_null()) {
            return ::core::ptr::null_mut::<fpm_array_s>();
        }
        allocated = a as *mut ::core::ffi::c_void;
    }
    (*a).sz = sz as size_t;
    (*a).data = calloc(sz as size_t, initial_num as size_t);
    if php_zend_type_core::ptr_is_absent((*a).data.is_null()) {
        free(allocated);
        return ::core::ptr::null_mut::<fpm_array_s>();
    }
    (*a).allocated = initial_num as size_t;
    (*a).used = 0 as size_t;
    return a;
}
#[inline]
unsafe extern "C" fn fpm_array_item(
    mut a: *mut fpm_array_s,
    mut n: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    ret = ((*a).data as *mut ::core::ffi::c_char)
        .offset((*a).sz.wrapping_mul(n as size_t) as isize);
    return ret as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn fpm_array_item_remove(
    mut a: *mut fpm_array_s,
    mut n: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if (n as size_t) < (*a).used.wrapping_sub(1 as size_t) {
        let mut last: *mut ::core::ffi::c_void = fpm_array_item(
            a,
            (*a).used.wrapping_sub(1 as size_t) as ::core::ffi::c_uint,
        );
        let mut to_remove: *mut ::core::ffi::c_void = fpm_array_item(a, n);
        memcpy(to_remove, last, (*a).sz);
        ret = n as ::core::ffi::c_int;
    }
    (*a).used = (*a).used.wrapping_sub(1);
    return ret;
}
#[inline]
unsafe extern "C" fn fpm_array_push(
    mut a: *mut fpm_array_s,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*a).used == (*a).allocated {
        let mut new_allocated: size_t = if php_zend_type_core::value_is_nonzero((*a).allocated) {
            (*a).allocated.wrapping_mul(2 as size_t)
        } else {
            20 as size_t
        };
        let mut new_ptr: *mut ::core::ffi::c_void = if 1 as ::core::ffi::c_int != 0 {
            _safe_realloc((*a).data, (*a).sz, new_allocated, 0 as size_t)
        } else {
            _safe_erealloc((*a).data, (*a).sz, new_allocated, 0 as size_t)
        };
        if php_zend_type_core::ptr_is_absent(new_ptr.is_null()) {
            return ::core::ptr::null_mut::<::core::ffi::c_void>();
        }
        (*a).data = new_ptr;
        (*a).allocated = new_allocated;
    }
    ret = fpm_array_item(a, (*a).used as ::core::ffi::c_uint);
    (*a).used = (*a).used.wrapping_add(1);
    return ret;
}
#[inline]
unsafe extern "C" fn fpm_array_free(mut a: *mut fpm_array_s) {
    free((*a).data);
    (*a).data = ::core::ptr::null_mut::<::core::ffi::c_void>();
    (*a).sz = 0 as size_t;
    (*a).allocated = 0 as size_t;
    (*a).used = (*a).allocated;
}
pub const FPM_SCOREBOARD_ACTION_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut sockets_list: fpm_array_s = fpm_array_s {
    data: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    sz: 0,
    used: 0,
    allocated: 0,
};
#[inline]
unsafe extern "C" fn fpm_sockets_get_env_name(
    mut envname: *mut ::core::ffi::c_char,
    mut envname_length: size_t,
    mut idx: ::core::ffi::c_uint,
) {
    if php_zend_type_core::value_is_zero(idx) {
        strcpy(envname, b"FPM_SOCKETS\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        ap_php_snprintf(
            envname,
            envname_length,
            b"FPM_SOCKETS_%d\0" as *const u8 as *const ::core::ffi::c_char,
            idx,
        );
    };
}
unsafe extern "C" fn fpm_sockets_cleanup(
    mut which: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut socket_set_count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut socket_set: [::core::ffi::c_uint; 256] = [0; 256];
    let mut socket_set_buf: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut envname: [::core::ffi::c_char; 32] = [0; 32];
    let mut env_value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ls: *mut listening_socket_s = sockets_list.data as *mut listening_socket_s;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < sockets_list.used {
        if which != FPM_CLEANUP_PARENT_EXEC as ::core::ffi::c_int {
            close((*ls).sock);
        } else {
            let mut fd: [::core::ffi::c_char; 32] = [0; 32];
            let mut tmpenv_value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            ap_php_snprintf(
                &raw mut fd as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                (*ls).sock,
            );
            socket_set_buf = (if i
                .wrapping_rem(FPM_ENV_SOCKET_SET_SIZE as ::core::ffi::c_uint)
                == 0 as ::core::ffi::c_uint && php_zend_type_core::value_is_nonzero(i)
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint;
            tmpenv_value = realloc(
                env_value as *mut ::core::ffi::c_void,
                ((p
                    + (if php_zend_type_core::value_is_nonzero(p) {
                        1 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as size_t)
                    .wrapping_add(strlen((*ls).key))
                    .wrapping_add(1 as size_t)
                    .wrapping_add(strlen(&raw mut fd as *mut ::core::ffi::c_char))
                    .wrapping_add(socket_set_buf as size_t)
                    .wrapping_add(1 as size_t),
            ) as *mut ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(tmpenv_value.is_null()) {
                zlog_ex(
                    b"fpm_sockets_cleanup\0" as *const u8 as *const ::core::ffi::c_char,
                    78 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"failure to inherit data on parent exec for socket `%s` due to memory allocation failure\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*ls).key,
                );
                free((*ls).key as *mut ::core::ffi::c_void);
                break;
            } else {
                env_value = tmpenv_value;
                if i.wrapping_rem(FPM_ENV_SOCKET_SET_SIZE as ::core::ffi::c_uint)
                    == 0 as ::core::ffi::c_uint
                {
                    socket_set[socket_set_count as usize] = (p as ::core::ffi::c_uint)
                        .wrapping_add(socket_set_buf);
                    socket_set_count = socket_set_count.wrapping_add(1);
                    if php_zend_type_core::value_is_nonzero(i) {
                        *env_value
                            .offset(p as isize)
                            .offset(1 as ::core::ffi::c_int as isize) = 0
                            as ::core::ffi::c_char;
                    }
                }
                p
                    += sprintf(
                        env_value.offset(p as isize).offset(socket_set_buf as isize),
                        b"%s%s=%s\0" as *const u8 as *const ::core::ffi::c_char,
                        if php_zend_type_core::value_is_nonzero(p) && php_zend_type_core::value_is_zero(socket_set_buf) {
                            b",\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        (*ls).key,
                        &raw mut fd as *mut ::core::ffi::c_char,
                    );
                p = (p as ::core::ffi::c_uint).wrapping_add(socket_set_buf)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
        }
        if which == FPM_CLEANUP_PARENT_EXIT_MAIN as ::core::ffi::c_int {
            if (*ls).type_0 == FPM_AF_UNIX as ::core::ffi::c_int {
                unlink((*ls).key);
            }
        }
        free((*ls).key as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
        ls = ls.offset(1);
    }
    if php_zend_type_core::ptr_is_present(env_value.is_null()) {
        i = 0 as ::core::ffi::c_uint;
        while i < socket_set_count {
            fpm_sockets_get_env_name(
                &raw mut envname as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                i,
            );
            setenv(
                &raw mut envname as *mut ::core::ffi::c_char,
                env_value.offset(socket_set[i as usize] as isize),
                1 as ::core::ffi::c_int,
            );
            i = i.wrapping_add(1);
        }
        fpm_sockets_get_env_name(
            &raw mut envname as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
            socket_set_count,
        );
        unsetenv(&raw mut envname as *mut ::core::ffi::c_char);
        free(env_value as *mut ::core::ffi::c_void);
    }
    fpm_array_free(&raw mut sockets_list);
}
unsafe extern "C" fn fpm_get_in_addr(mut sa: *mut sockaddr) -> *mut ::core::ffi::c_void {
    if (*sa).sa_family as ::core::ffi::c_int == AF_INET {
        return &raw mut (*(sa as *mut sockaddr_in)).sin_addr as *mut ::core::ffi::c_void;
    }
    return &raw mut (*(sa as *mut sockaddr_in6)).sin6_addr as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn fpm_get_in_port(mut sa: *mut sockaddr) -> ::core::ffi::c_int {
    if (*sa).sa_family as ::core::ffi::c_int == AF_INET {
        return __bswap_16((*(sa as *mut sockaddr_in)).sin_port as __uint16_t)
            as ::core::ffi::c_int;
    }
    return __bswap_16((*(sa as *mut sockaddr_in6)).sin6_port as __uint16_t)
        as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_sockets_hash_op(
    mut sock: ::core::ffi::c_int,
    mut sa: *mut sockaddr,
    mut key: *mut ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_int,
    mut op: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    if php_zend_type_core::ptr_is_absent(key.is_null()) {
        match type_0 {
            2 => {
                alloca_allocations
                    .push(
                        ::std::vec::from_elem(
                            0,
                            (46 as ::core::ffi::c_int + 10 as ::core::ffi::c_int)
                                as ::core::ffi::c_ulong as usize,
                        ),
                    );
                key = alloca_allocations.last_mut().unwrap().as_mut_ptr()
                    as *mut ::core::ffi::c_char;
                inet_ntop(
                    (*sa).sa_family as ::core::ffi::c_int,
                    fpm_get_in_addr(sa),
                    key,
                    INET6_ADDRSTRLEN as socklen_t,
                );
                let mut key_length: size_t = strlen(key);
                ap_php_snprintf(
                    key.offset(key_length as isize),
                    ((INET6_ADDRSTRLEN + 10 as ::core::ffi::c_int) as size_t)
                        .wrapping_sub(key_length),
                    b":%d\0" as *const u8 as *const ::core::ffi::c_char,
                    fpm_get_in_port(sa),
                );
            }
            1 => {
                let mut sa_un: *mut sockaddr_un = sa as *mut sockaddr_un;
                alloca_allocations
                    .push(
                        ::std::vec::from_elem(
                            0,
                            strlen(
                                    &raw mut (*sa_un).sun_path as *mut ::core::ffi::c_char,
                                )
                                .wrapping_add(1 as size_t) as usize,
                        ),
                    );
                key = alloca_allocations.last_mut().unwrap().as_mut_ptr()
                    as *mut ::core::ffi::c_char;
                strcpy(key, &raw mut (*sa_un).sun_path as *mut ::core::ffi::c_char);
            }
            _ => return -(1 as ::core::ffi::c_int),
        }
    }
    match op {
        1 => {
            let mut i: ::core::ffi::c_uint = 0;
            let mut ls: *mut listening_socket_s = sockets_list.data
                as *mut listening_socket_s;
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < sockets_list.used {
                if strcmp((*ls).key, key) == 0 {
                    (*ls).refcount += 1;
                    return (*ls).sock;
                }
                i = i.wrapping_add(1);
                ls = ls.offset(1);
            }
        }
        2 | 3 => {
            let mut ls_0: *mut listening_socket_s = ::core::ptr::null_mut::<
                listening_socket_s,
            >();
            ls_0 = fpm_array_push(&raw mut sockets_list) as *mut listening_socket_s;
            if php_zend_type_core::ptr_is_present(ls_0.is_null()) {
                if op == FPM_STORE_SOCKET as ::core::ffi::c_int {
                    (*ls_0).refcount = 0 as ::core::ffi::c_int;
                } else {
                    (*ls_0).refcount = 1 as ::core::ffi::c_int;
                }
                (*ls_0).type_0 = type_0;
                (*ls_0).sock = sock;
                (*ls_0).key = strdup(key);
                return 0 as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn fpm_sockets_new_listening_socket(
    mut wp: *mut fpm_worker_pool_s,
    mut sa: *mut sockaddr,
    mut socklen: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut flags: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut sock: ::core::ffi::c_int = 0;
    let mut saved_umask: mode_t = 0 as mode_t;
    sock = socket(
        (*sa).sa_family as ::core::ffi::c_int,
        SOCK_STREAM as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if 0 as ::core::ffi::c_int > sock {
        zlog_ex(
            b"fpm_sockets_new_listening_socket\0" as *const u8
                as *const ::core::ffi::c_char,
            214 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to create new listening socket: socket()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int
        > setsockopt(
            sock,
            SOL_SOCKET,
            SO_REUSEADDR,
            &raw mut flags as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
        )
    {
        zlog_ex(
            b"fpm_sockets_new_listening_socket\0" as *const u8
                as *const ::core::ffi::c_char,
            219 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"failed to change socket attribute\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if (*wp).listen_address_domain as ::core::ffi::c_uint
        == FPM_AF_UNIX as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if fpm_socket_unix_test_connect(sa as *mut sockaddr_un, socklen as size_t)
            == 0 as ::core::ffi::c_int
        {
            zlog_ex(
                b"fpm_sockets_new_listening_socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                224 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"Another FPM instance seems to already listen on %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(sa as *mut sockaddr_un)).sun_path as *mut ::core::ffi::c_char,
            );
            close(sock);
            return -(1 as ::core::ffi::c_int);
        }
        unlink(
            &raw mut (*(sa as *mut sockaddr_un)).sun_path as *mut ::core::ffi::c_char,
        );
        saved_umask = umask(
            (0o777 as ::core::ffi::c_int ^ (*wp).socket_mode) as __mode_t,
        ) as mode_t;
    }
    if 0 as ::core::ffi::c_int
        > bind(
            sock,
            __CONST_SOCKADDR_ARG {
                __sockaddr__: sa,
            },
            socklen as socklen_t,
        )
    {
        zlog_ex(
            b"fpm_sockets_new_listening_socket\0" as *const u8
                as *const ::core::ffi::c_char,
            233 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"unable to bind listening socket for address '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).listen_address,
        );
        if (*wp).listen_address_domain as ::core::ffi::c_uint
            == FPM_AF_UNIX as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            umask(saved_umask as __mode_t);
        }
        close(sock);
        return -(1 as ::core::ffi::c_int);
    }
    if (*wp).listen_address_domain as ::core::ffi::c_uint
        == FPM_AF_UNIX as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut path: *mut ::core::ffi::c_char = &raw mut (*(sa as *mut sockaddr_un))
            .sun_path as *mut ::core::ffi::c_char;
        umask(saved_umask as __mode_t);
        if 0 as ::core::ffi::c_int > fpm_unix_set_socket_permissions(wp, path) {
            close(sock);
            return -(1 as ::core::ffi::c_int);
        }
    }
    if 0 as ::core::ffi::c_int > listen(sock, (*(*wp).config).listen_backlog) {
        zlog_ex(
            b"fpm_sockets_new_listening_socket\0" as *const u8
                as *const ::core::ffi::c_char,
            253 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to listen to address '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*wp).config).listen_address,
        );
        close(sock);
        return -(1 as ::core::ffi::c_int);
    }
    return sock;
}
unsafe extern "C" fn fpm_sockets_get_listening_socket(
    mut wp: *mut fpm_worker_pool_s,
    mut sa: *mut sockaddr,
    mut socklen: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut sock: ::core::ffi::c_int = 0;
    sock = fpm_sockets_hash_op(
        0 as ::core::ffi::c_int,
        sa,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        (*wp).listen_address_domain as ::core::ffi::c_int,
        FPM_GET_USE_SOCKET as ::core::ffi::c_int,
    );
    if sock >= 0 as ::core::ffi::c_int {
        return sock;
    }
    sock = fpm_sockets_new_listening_socket(wp, sa, socklen);
    fpm_sockets_hash_op(
        sock,
        sa,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        (*wp).listen_address_domain as ::core::ffi::c_int,
        FPM_STORE_USE_SOCKET as ::core::ffi::c_int,
    );
    return sock;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_sockets_domain_from_address(
    mut address: *mut ::core::ffi::c_char,
) -> fpm_address_domain {
    if !strchr(address, ':' as i32).is_null() {
        return FPM_AF_INET;
    }
    if strlen(address)
        == strspn(address, b"0123456789\0" as *const u8 as *const ::core::ffi::c_char)
            as size_t
    {
        return FPM_AF_INET;
    }
    return FPM_AF_UNIX;
}
unsafe extern "C" fn fpm_socket_af_inet_socket_by_addr(
    mut wp: *mut fpm_worker_pool_s,
    mut addr: *const ::core::ffi::c_char,
    mut port: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut hints: addrinfo = addrinfo {
        ai_flags: 0,
        ai_family: 0,
        ai_socktype: 0,
        ai_protocol: 0,
        ai_addrlen: 0,
        ai_addr: ::core::ptr::null_mut::<sockaddr>(),
        ai_canonname: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ai_next: ::core::ptr::null_mut::<addrinfo>(),
    };
    let mut servinfo: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut p: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut tmpbuf: [::core::ffi::c_char; 46] = [0; 46];
    let mut status: ::core::ffi::c_int = 0;
    let mut sock: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    memset(
        &raw mut hints as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<addrinfo>() as size_t,
    );
    hints.ai_family = AF_UNSPEC;
    hints.ai_socktype = SOCK_STREAM as ::core::ffi::c_int;
    status = getaddrinfo(addr, port, &raw mut hints, &raw mut servinfo);
    if status != 0 as ::core::ffi::c_int {
        zlog_ex(
            b"fpm_socket_af_inet_socket_by_addr\0" as *const u8
                as *const ::core::ffi::c_char,
            317 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"getaddrinfo: %s\0" as *const u8 as *const ::core::ffi::c_char,
            gai_strerror(status),
        );
        return -(1 as ::core::ffi::c_int);
    }
    p = servinfo;
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        inet_ntop(
            (*p).ai_family,
            fpm_get_in_addr((*p).ai_addr),
            &raw mut tmpbuf as *mut ::core::ffi::c_char,
            INET6_ADDRSTRLEN as socklen_t,
        );
        if sock < 0 as ::core::ffi::c_int {
            sock = fpm_sockets_get_listening_socket(
                wp,
                (*p).ai_addr,
                (*p).ai_addrlen as ::core::ffi::c_int,
            );
            if sock != -(1 as ::core::ffi::c_int) {
                zlog_ex(
                    b"fpm_socket_af_inet_socket_by_addr\0" as *const u8
                        as *const ::core::ffi::c_char,
                    325 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"Found address for %s, socket opened on %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    addr,
                    &raw mut tmpbuf as *mut ::core::ffi::c_char,
                );
            }
        } else {
            zlog_ex(
                b"fpm_socket_af_inet_socket_by_addr\0" as *const u8
                    as *const ::core::ffi::c_char,
                328 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"Found multiple addresses for %s, %s ignored\0" as *const u8
                    as *const ::core::ffi::c_char,
                addr,
                &raw mut tmpbuf as *mut ::core::ffi::c_char,
            );
        }
        p = (*p).ai_next;
    }
    freeaddrinfo(servinfo);
    return sock;
}
unsafe extern "C" fn fpm_socket_af_inet_listening_socket(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    let mut dup_address: *mut ::core::ffi::c_char = strdup(
        (*(*wp).config).listen_address,
    );
    let mut port_str: *mut ::core::ffi::c_char = strrchr(dup_address, ':' as i32);
    let mut addr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut addr_len: ::core::ffi::c_int = 0;
    let mut port: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sock: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(port_str.is_null()) {
        let fresh0 = port_str;
        port_str = port_str.offset(1);
        *fresh0 = '\0' as i32 as ::core::ffi::c_char;
        port = atoi(port_str);
        addr = dup_address;
        addr_len = strlen(addr) as ::core::ffi::c_int;
        if *addr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '[' as i32
            && *addr.offset((addr_len - 1 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int == ']' as i32
        {
            *addr.offset((addr_len - 1 as ::core::ffi::c_int) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            addr = addr.offset(1);
        }
    } else if strlen(dup_address)
        == strspn(
            dup_address,
            b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
        ) as size_t
    {
        port = atoi(dup_address);
        port_str = dup_address;
    }
    if port < 1 as ::core::ffi::c_int || port > 65535 as ::core::ffi::c_int {
        zlog_ex(
            b"fpm_socket_af_inet_listening_socket\0" as *const u8
                as *const ::core::ffi::c_char,
            365 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"invalid port value '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            port_str,
        );
        free(dup_address as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present(addr.is_null()) {
        sock = fpm_socket_af_inet_socket_by_addr(wp, addr, port_str);
    } else {
        let mut old_level: ::core::ffi::c_int = zlog_set_level(
            ZLOG_ALERT as ::core::ffi::c_int,
        );
        sock = fpm_socket_af_inet_socket_by_addr(
            wp,
            b"::\0" as *const u8 as *const ::core::ffi::c_char,
            port_str,
        );
        zlog_set_level(old_level);
        if sock < 0 as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_socket_af_inet_listening_socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                386 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"Failed implicitly binding to ::, retrying with 0.0.0.0\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            sock = fpm_socket_af_inet_socket_by_addr(
                wp,
                b"0.0.0.0\0" as *const u8 as *const ::core::ffi::c_char,
                port_str,
            );
        }
    }
    free(dup_address as *mut ::core::ffi::c_void);
    return sock;
}
unsafe extern "C" fn fpm_socket_af_unix_listening_socket(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    let mut sa_un: sockaddr_un = sockaddr_un {
        sun_family: 0,
        sun_path: [0; 108],
    };
    let mut socket_length: size_t = ::core::mem::size_of::<[::core::ffi::c_char; 108]>()
        as size_t;
    let mut address_length: size_t = strlen((*(*wp).config).listen_address);
    memset(
        &raw mut sa_un as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sockaddr_un>() as size_t,
    );
    strlcpy(
        &raw mut sa_un.sun_path as *mut ::core::ffi::c_char,
        (*(*wp).config).listen_address,
        socket_length,
    );
    if address_length >= socket_length {
        zlog_ex(
            b"fpm_socket_af_unix_listening_socket\0" as *const u8
                as *const ::core::ffi::c_char,
            416 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"[pool %s] cannot bind to UNIX socket '%s' as path is too long (found length: %zu, maximal length: %zu), trying cut socket path instead '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*(*wp).config).name,
            (*(*wp).config).listen_address,
            address_length,
            socket_length,
            &raw mut sa_un.sun_path as *mut ::core::ffi::c_char,
        );
    }
    sa_un.sun_family = AF_UNIX as sa_family_t;
    return fpm_sockets_get_listening_socket(
        wp,
        &raw mut sa_un as *mut sockaddr,
        ::core::mem::size_of::<sockaddr_un>() as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn fpm_sockets_init_main() -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_uint = 0;
    let mut lq_len: ::core::ffi::c_uint = 0;
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut envname: [::core::ffi::c_char; 32] = [0; 32];
    let mut sockpath: [::core::ffi::c_char; 256] = [0; 256];
    let mut inherited: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ls: *mut listening_socket_s = ::core::ptr::null_mut::<listening_socket_s>();
    if fpm_array_init(
            &raw mut sockets_list,
            ::core::mem::size_of::<listening_socket_s>() as ::core::ffi::c_uint,
            10 as ::core::ffi::c_uint,
        )
        .is_null()
    {
        return -(1 as ::core::ffi::c_int);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < FPM_ENV_SOCKET_SET_MAX as ::core::ffi::c_uint {
        fpm_sockets_get_env_name(
            &raw mut envname as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
            i,
        );
        inherited = getenv(&raw mut envname as *mut ::core::ffi::c_char);
        if php_zend_type_core::ptr_is_absent(inherited.is_null()) {
            break;
        }
        while php_zend_type_core::ptr_is_present(inherited.is_null()) && php_zend_type_core::value_is_nonzero(*inherited as ::core::ffi::c_int) {
            let mut comma: *mut ::core::ffi::c_char = strchr(inherited, ',' as i32);
            let mut type_0: ::core::ffi::c_int = 0;
            let mut fd_no: ::core::ffi::c_int = 0;
            let mut eq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            if php_zend_type_core::ptr_is_present(comma.is_null()) {
                *comma = '\0' as i32 as ::core::ffi::c_char;
            }
            eq = strchr(inherited, '=' as i32);
            if php_zend_type_core::ptr_is_present(eq.is_null()) {
                let mut sockpath_len: ::core::ffi::c_int = eq.offset_from(inherited)
                    as ::core::ffi::c_long as ::core::ffi::c_int;
                if sockpath_len > 255 as ::core::ffi::c_int {
                    sockpath_len = 255 as ::core::ffi::c_int;
                }
                memcpy(
                    &raw mut sockpath as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    inherited as *const ::core::ffi::c_void,
                    sockpath_len as size_t,
                );
                sockpath[sockpath_len as usize] = '\0' as i32 as ::core::ffi::c_char;
                fd_no = atoi(eq.offset(1 as ::core::ffi::c_int as isize));
                type_0 = fpm_sockets_domain_from_address(
                    &raw mut sockpath as *mut ::core::ffi::c_char,
                ) as ::core::ffi::c_int;
                zlog_ex(
                    b"fpm_sockets_init_main\0" as *const u8
                        as *const ::core::ffi::c_char,
                    485 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"using inherited socket fd=%d, \"%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    fd_no,
                    &raw mut sockpath as *mut ::core::ffi::c_char,
                );
                fpm_sockets_hash_op(
                    fd_no,
                    ::core::ptr::null_mut::<sockaddr>(),
                    &raw mut sockpath as *mut ::core::ffi::c_char,
                    type_0,
                    FPM_STORE_SOCKET as ::core::ffi::c_int,
                );
            }
            if php_zend_type_core::ptr_is_present(comma.is_null()) {
                inherited = comma.offset(1 as ::core::ffi::c_int as isize);
            } else {
                inherited = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
        }
        i = i.wrapping_add(1);
    }
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        match (*wp).listen_address_domain as ::core::ffi::c_uint {
            2 => {
                (*wp).listening_socket = fpm_socket_af_inet_listening_socket(wp);
            }
            1 => {
                if 0 as ::core::ffi::c_int > fpm_unix_resolve_socket_permissions(wp) {
                    return -(1 as ::core::ffi::c_int);
                }
                (*wp).listening_socket = fpm_socket_af_unix_listening_socket(wp);
            }
            _ => {}
        }
        if (*wp).listening_socket == -(1 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        }
        if (*wp).listen_address_domain as ::core::ffi::c_uint
            == FPM_AF_INET as ::core::ffi::c_int as ::core::ffi::c_uint
            && fpm_socket_get_listening_queue(
                (*wp).listening_socket,
                ::core::ptr::null_mut::<::core::ffi::c_uint>(),
                &raw mut lq_len,
            ) >= 0 as ::core::ffi::c_int
        {
            fpm_scoreboard_update(
                -(1 as ::core::ffi::c_int),
                -(1 as ::core::ffi::c_int),
                -(1 as ::core::ffi::c_int),
                lq_len as ::core::ffi::c_int,
                -(1 as ::core::ffi::c_int),
                -(1 as ::core::ffi::c_int),
                0 as ::core::ffi::c_int,
                0 as size_t,
                FPM_SCOREBOARD_ACTION_SET,
                (*wp).scoreboard as *mut fpm_scoreboard_s,
            );
        }
        wp = (*wp).next;
    }
    ls = sockets_list.data as *mut listening_socket_s;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < sockets_list.used {
        if (*ls).refcount == 0 as ::core::ffi::c_int {
            close((*ls).sock);
            if (*ls).type_0 == FPM_AF_UNIX as ::core::ffi::c_int {
                unlink((*ls).key);
            }
            free((*ls).key as *mut ::core::ffi::c_void);
            fpm_array_item_remove(&raw mut sockets_list, i);
        } else {
            i = i.wrapping_add(1);
            ls = ls.offset(1);
        }
    }
    if 0 as ::core::ffi::c_int
        > fpm_cleanup_add(
            FPM_CLEANUP_ALL as ::core::ffi::c_int,
            Some(
                fpm_sockets_cleanup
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
#[no_mangle]
pub unsafe extern "C" fn fpm_socket_get_listening_queue(
    mut sock: ::core::ffi::c_int,
    mut cur_lq: *mut ::core::ffi::c_uint,
    mut max_lq: *mut ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut info: tcp_info = tcp_info {
        tcpi_state: 0,
        tcpi_ca_state: 0,
        tcpi_retransmits: 0,
        tcpi_probes: 0,
        tcpi_backoff: 0,
        tcpi_options: 0,
        tcpi_snd_wscale_tcpi_rcv_wscale: [0; 1],
        c2rust_padding: [0; 1],
        tcpi_rto: 0,
        tcpi_ato: 0,
        tcpi_snd_mss: 0,
        tcpi_rcv_mss: 0,
        tcpi_unacked: 0,
        tcpi_sacked: 0,
        tcpi_lost: 0,
        tcpi_retrans: 0,
        tcpi_fackets: 0,
        tcpi_last_data_sent: 0,
        tcpi_last_ack_sent: 0,
        tcpi_last_data_recv: 0,
        tcpi_last_ack_recv: 0,
        tcpi_pmtu: 0,
        tcpi_rcv_ssthresh: 0,
        tcpi_rtt: 0,
        tcpi_rttvar: 0,
        tcpi_snd_ssthresh: 0,
        tcpi_snd_cwnd: 0,
        tcpi_advmss: 0,
        tcpi_reordering: 0,
        tcpi_rcv_rtt: 0,
        tcpi_rcv_space: 0,
        tcpi_total_retrans: 0,
    };
    let mut len: socklen_t = ::core::mem::size_of::<tcp_info>() as socklen_t;
    if 0 as ::core::ffi::c_int
        > getsockopt(
            sock,
            IPPROTO_TCP as ::core::ffi::c_int,
            TCP_INFO,
            &raw mut info as *mut ::core::ffi::c_void,
            &raw mut len,
        )
    {
        zlog_ex(
            b"fpm_socket_get_listening_queue\0" as *const u8
                as *const ::core::ffi::c_char,
            556 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to retrieve TCP_INFO for socket\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_zero(info.tcpi_sacked) {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present(cur_lq.is_null()) {
        *cur_lq = info.tcpi_unacked as ::core::ffi::c_uint;
    }
    if php_zend_type_core::ptr_is_present(max_lq.is_null()) {
        *max_lq = info.tcpi_sacked as ::core::ffi::c_uint;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_socket_unix_test_connect(
    mut sock: *mut sockaddr_un,
    mut socklen: size_t,
) -> ::core::ffi::c_int {
    let mut fd: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(sock.is_null()) || (*sock).sun_family as ::core::ffi::c_int != AF_UNIX {
        return -(1 as ::core::ffi::c_int);
    }
    fd = socket(AF_UNIX, SOCK_STREAM as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
    if fd < 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    if connect(
        fd,
        __CONST_SOCKADDR_ARG {
            __sockaddr__: sock as *mut sockaddr,
        },
        socklen as socklen_t,
    ) == -(1 as ::core::ffi::c_int)
    {
        close(fd);
        return -(1 as ::core::ffi::c_int);
    }
    close(fd);
    return 0 as ::core::ffi::c_int;
}
pub const FPM_ENV_SOCKET_SET_MAX: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const FPM_ENV_SOCKET_SET_SIZE: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const TCP_INFO: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const SOL_SOCKET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SO_REUSEADDR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
