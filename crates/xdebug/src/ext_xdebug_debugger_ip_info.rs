#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn socket(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sendmsg(
        __fd: ::core::ffi::c_int,
        __message: *const msghdr,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn recvmsg(
        __fd: ::core::ffi::c_int,
        __message: *mut msghdr,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    fn if_indextoname(
        __ifindex: ::core::ffi::c_uint,
        __ifname: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn __res_ninit(_: res_state) -> ::core::ffi::c_int;
    fn __res_nclose(_: res_state);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
pub type ssize_t = isize;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type socklen_t = __socklen_t;
pub type __u8 = ::core::ffi::c_uchar;
pub type __u16 = ::core::ffi::c_ushort;
pub type __u32 = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct iovec {
    pub iov_base: *mut ::core::ffi::c_void,
    pub iov_len: size_t,
}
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
pub struct msghdr {
    pub msg_name: *mut ::core::ffi::c_void,
    pub msg_namelen: socklen_t,
    pub msg_iov: *mut iovec,
    pub msg_iovlen: size_t,
    pub msg_control: *mut ::core::ffi::c_void,
    pub msg_controllen: size_t,
    pub msg_flags: ::core::ffi::c_int,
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
pub type __kernel_sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_nl {
    pub nl_family: __kernel_sa_family_t,
    pub nl_pad: ::core::ffi::c_ushort,
    pub nl_pid: __u32,
    pub nl_groups: __u32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct nlmsghdr {
    pub nlmsg_len: __u32,
    pub nlmsg_type: __u16,
    pub nlmsg_flags: __u16,
    pub nlmsg_seq: __u32,
    pub nlmsg_pid: __u32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifaddrmsg {
    pub ifa_family: __u8,
    pub ifa_prefixlen: __u8,
    pub ifa_flags: __u8,
    pub ifa_scope: __u8,
    pub ifa_index: __u32,
}
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const __IFA_MAX: C2RustUnnamed_0 = 12;
pub const IFA_PROTO: C2RustUnnamed_0 = 11;
pub const IFA_TARGET_NETNSID: C2RustUnnamed_0 = 10;
pub const IFA_RT_PRIORITY: C2RustUnnamed_0 = 9;
pub const IFA_FLAGS: C2RustUnnamed_0 = 8;
pub const IFA_MULTICAST: C2RustUnnamed_0 = 7;
pub const IFA_CACHEINFO: C2RustUnnamed_0 = 6;
pub const IFA_ANYCAST: C2RustUnnamed_0 = 5;
pub const IFA_BROADCAST: C2RustUnnamed_0 = 4;
pub const IFA_LABEL: C2RustUnnamed_0 = 3;
pub const IFA_LOCAL: C2RustUnnamed_0 = 2;
pub const IFA_ADDRESS: C2RustUnnamed_0 = 1;
pub const IFA_UNSPEC: C2RustUnnamed_0 = 0;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const __RTM_MAX: C2RustUnnamed_1 = 123;
pub const RTM_GETTUNNEL: C2RustUnnamed_1 = 122;
pub const RTM_DELTUNNEL: C2RustUnnamed_1 = 121;
pub const RTM_NEWTUNNEL: C2RustUnnamed_1 = 120;
pub const RTM_GETNEXTHOPBUCKET: C2RustUnnamed_1 = 118;
pub const RTM_DELNEXTHOPBUCKET: C2RustUnnamed_1 = 117;
pub const RTM_NEWNEXTHOPBUCKET: C2RustUnnamed_1 = 116;
pub const RTM_GETVLAN: C2RustUnnamed_1 = 114;
pub const RTM_DELVLAN: C2RustUnnamed_1 = 113;
pub const RTM_NEWVLAN: C2RustUnnamed_1 = 112;
pub const RTM_GETLINKPROP: C2RustUnnamed_1 = 110;
pub const RTM_DELLINKPROP: C2RustUnnamed_1 = 109;
pub const RTM_NEWLINKPROP: C2RustUnnamed_1 = 108;
pub const RTM_GETNEXTHOP: C2RustUnnamed_1 = 106;
pub const RTM_DELNEXTHOP: C2RustUnnamed_1 = 105;
pub const RTM_NEWNEXTHOP: C2RustUnnamed_1 = 104;
pub const RTM_GETCHAIN: C2RustUnnamed_1 = 102;
pub const RTM_DELCHAIN: C2RustUnnamed_1 = 101;
pub const RTM_NEWCHAIN: C2RustUnnamed_1 = 100;
pub const RTM_NEWCACHEREPORT: C2RustUnnamed_1 = 96;
pub const RTM_SETSTATS: C2RustUnnamed_1 = 95;
pub const RTM_GETSTATS: C2RustUnnamed_1 = 94;
pub const RTM_NEWSTATS: C2RustUnnamed_1 = 92;
pub const RTM_GETNSID: C2RustUnnamed_1 = 90;
pub const RTM_DELNSID: C2RustUnnamed_1 = 89;
pub const RTM_NEWNSID: C2RustUnnamed_1 = 88;
pub const RTM_GETMDB: C2RustUnnamed_1 = 86;
pub const RTM_DELMDB: C2RustUnnamed_1 = 85;
pub const RTM_NEWMDB: C2RustUnnamed_1 = 84;
pub const RTM_GETNETCONF: C2RustUnnamed_1 = 82;
pub const RTM_DELNETCONF: C2RustUnnamed_1 = 81;
pub const RTM_NEWNETCONF: C2RustUnnamed_1 = 80;
pub const RTM_SETDCB: C2RustUnnamed_1 = 79;
pub const RTM_GETDCB: C2RustUnnamed_1 = 78;
pub const RTM_GETADDRLABEL: C2RustUnnamed_1 = 74;
pub const RTM_DELADDRLABEL: C2RustUnnamed_1 = 73;
pub const RTM_NEWADDRLABEL: C2RustUnnamed_1 = 72;
pub const RTM_NEWNDUSEROPT: C2RustUnnamed_1 = 68;
pub const RTM_SETNEIGHTBL: C2RustUnnamed_1 = 67;
pub const RTM_GETNEIGHTBL: C2RustUnnamed_1 = 66;
pub const RTM_NEWNEIGHTBL: C2RustUnnamed_1 = 64;
pub const RTM_GETANYCAST: C2RustUnnamed_1 = 62;
pub const RTM_GETMULTICAST: C2RustUnnamed_1 = 58;
pub const RTM_NEWPREFIX: C2RustUnnamed_1 = 52;
pub const RTM_GETACTION: C2RustUnnamed_1 = 50;
pub const RTM_DELACTION: C2RustUnnamed_1 = 49;
pub const RTM_NEWACTION: C2RustUnnamed_1 = 48;
pub const RTM_GETTFILTER: C2RustUnnamed_1 = 46;
pub const RTM_DELTFILTER: C2RustUnnamed_1 = 45;
pub const RTM_NEWTFILTER: C2RustUnnamed_1 = 44;
pub const RTM_GETTCLASS: C2RustUnnamed_1 = 42;
pub const RTM_DELTCLASS: C2RustUnnamed_1 = 41;
pub const RTM_NEWTCLASS: C2RustUnnamed_1 = 40;
pub const RTM_GETQDISC: C2RustUnnamed_1 = 38;
pub const RTM_DELQDISC: C2RustUnnamed_1 = 37;
pub const RTM_NEWQDISC: C2RustUnnamed_1 = 36;
pub const RTM_GETRULE: C2RustUnnamed_1 = 34;
pub const RTM_DELRULE: C2RustUnnamed_1 = 33;
pub const RTM_NEWRULE: C2RustUnnamed_1 = 32;
pub const RTM_GETNEIGH: C2RustUnnamed_1 = 30;
pub const RTM_DELNEIGH: C2RustUnnamed_1 = 29;
pub const RTM_NEWNEIGH: C2RustUnnamed_1 = 28;
pub const RTM_GETROUTE: C2RustUnnamed_1 = 26;
pub const RTM_DELROUTE: C2RustUnnamed_1 = 25;
pub const RTM_NEWROUTE: C2RustUnnamed_1 = 24;
pub const RTM_GETADDR: C2RustUnnamed_1 = 22;
pub const RTM_DELADDR: C2RustUnnamed_1 = 21;
pub const RTM_NEWADDR: C2RustUnnamed_1 = 20;
pub const RTM_SETLINK: C2RustUnnamed_1 = 19;
pub const RTM_GETLINK: C2RustUnnamed_1 = 18;
pub const RTM_DELLINK: C2RustUnnamed_1 = 17;
pub const RTM_NEWLINK: C2RustUnnamed_1 = 16;
pub const RTM_BASE: C2RustUnnamed_1 = 16;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rtattr {
    pub rta_len: ::core::ffi::c_ushort,
    pub rta_type: ::core::ffi::c_ushort,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __res_state {
    pub retrans: ::core::ffi::c_int,
    pub retry: ::core::ffi::c_int,
    pub options: ::core::ffi::c_ulong,
    pub nscount: ::core::ffi::c_int,
    pub nsaddr_list: [sockaddr_in; 3],
    pub id: ::core::ffi::c_ushort,
    pub dnsrch: [*mut ::core::ffi::c_char; 7],
    pub defdname: [::core::ffi::c_char; 256],
    pub pfcode: ::core::ffi::c_ulong,
    pub ndots_nsort_ipv6_unavail_unused: [u8; 4],
    pub sort_list: [C2RustUnnamed_4; 10],
    pub __glibc_unused_qhook: *mut ::core::ffi::c_void,
    pub __glibc_unused_rhook: *mut ::core::ffi::c_void,
    pub res_h_errno: ::core::ffi::c_int,
    pub _vcsock: ::core::ffi::c_int,
    pub _flags: ::core::ffi::c_uint,
    pub _u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub pad: [::core::ffi::c_char; 52],
    pub _ext: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub nscount: uint16_t,
    pub nsmap: [uint16_t; 3],
    pub nssocks: [::core::ffi::c_int; 3],
    pub nscount6: uint16_t,
    pub nsinit: uint16_t,
    pub nsaddrs: [*mut sockaddr_in6; 3],
    pub __glibc_reserved: [::core::ffi::c_uint; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub addr: in_addr,
    pub mask: uint32_t,
}
pub type res_state = *mut __res_state;
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PF_NETLINK: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_NETLINK: ::core::ffi::c_int = PF_NETLINK;
pub const INET6_ADDRSTRLEN: ::core::ffi::c_int = 46 as ::core::ffi::c_int;
pub const NETLINK_ROUTE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NLM_F_REQUEST: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const NLM_F_ROOT: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const NLMSG_ALIGNTO: ::core::ffi::c_uint = 4 as ::core::ffi::c_uint;
pub const NLMSG_HDRLEN: ::core::ffi::c_int = ((::core::mem::size_of::<nlmsghdr>()
    as usize)
    .wrapping_add(NLMSG_ALIGNTO as usize)
    .wrapping_sub(1 as usize)
    & !NLMSG_ALIGNTO.wrapping_sub(1 as ::core::ffi::c_uint) as usize)
    as ::core::ffi::c_int;
pub const NLMSG_ERROR: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const NLMSG_DONE: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const RTA_ALIGNTO: ::core::ffi::c_uint = 4 as ::core::ffi::c_uint;
pub const BUFFER_SIZE: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
unsafe extern "C" fn convert_to_quad(
    mut domain: ::core::ffi::c_int,
    mut buf: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_char {
    let mut ip: *mut ::core::ffi::c_char = calloc(
        1 as size_t,
        (INET6_ADDRSTRLEN + 1 as ::core::ffi::c_int) as size_t,
    ) as *mut ::core::ffi::c_char;
    inet_ntop(domain, buf, ip, INET6_ADDRSTRLEN as socklen_t);
    return ip;
}
unsafe extern "C" fn get_ip(
    mut fd: ::core::ffi::c_int,
    mut sa: *mut sockaddr_nl,
    mut domain: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut nl: *mut nlmsghdr = ::core::ptr::null_mut::<nlmsghdr>();
    let mut ifa: *mut ifaddrmsg = ::core::ptr::null_mut::<ifaddrmsg>();
    let mut iov: iovec = iovec {
        iov_base: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        iov_len: 0,
    };
    let mut msg: msghdr = msghdr {
        msg_name: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        msg_namelen: 0,
        msg_iov: ::core::ptr::null_mut::<iovec>(),
        msg_iovlen: 0,
        msg_control: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        msg_controllen: 0,
        msg_flags: 0,
    };
    let mut r: ::core::ffi::c_int = 0;
    memset(
        &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        BUFFER_SIZE as size_t,
    );
    nl = &raw mut buf as *mut ::core::ffi::c_char as *mut nlmsghdr;
    (*nl).nlmsg_len = (::core::mem::size_of::<ifaddrmsg>() as usize)
        .wrapping_add(NLMSG_HDRLEN as usize) as __u32;
    (*nl).nlmsg_type = RTM_GETADDR as ::core::ffi::c_int as __u16;
    (*nl).nlmsg_flags = (NLM_F_REQUEST | NLM_F_ROOT) as __u16;
    ifa = (nl as *mut ::core::ffi::c_char).offset(NLMSG_HDRLEN as isize)
        as *mut ::core::ffi::c_void as *mut ifaddrmsg;
    (*ifa).ifa_family = domain as __u8;
    iov.iov_base = nl as *mut ::core::ffi::c_void;
    iov.iov_len = (*nl).nlmsg_len as size_t;
    msg.msg_name = sa as *mut ::core::ffi::c_void;
    msg.msg_namelen = ::core::mem::size_of::<sockaddr_nl>() as socklen_t;
    msg.msg_iov = &raw mut iov;
    msg.msg_iovlen = 1 as size_t;
    msg.msg_control = NULL;
    msg.msg_controllen = 0 as size_t;
    msg.msg_flags = 0 as ::core::ffi::c_int;
    r = sendmsg(fd, &raw mut msg, 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    return if r < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn get_msg(
    mut fd: ::core::ffi::c_int,
    mut sa: *mut sockaddr_nl,
    mut buf: *mut ::core::ffi::c_void,
    mut len: size_t,
) -> ::core::ffi::c_int {
    let mut iov: iovec = iovec {
        iov_base: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        iov_len: 0,
    };
    let mut msg: msghdr = msghdr {
        msg_name: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        msg_namelen: 0,
        msg_iov: ::core::ptr::null_mut::<iovec>(),
        msg_iovlen: 0,
        msg_control: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        msg_controllen: 0,
        msg_flags: 0,
    };
    iov.iov_base = buf;
    iov.iov_len = len;
    memset(
        &raw mut msg as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<msghdr>() as size_t,
    );
    msg.msg_name = sa as *mut ::core::ffi::c_void;
    msg.msg_namelen = ::core::mem::size_of::<sockaddr_nl>() as socklen_t;
    msg.msg_iov = &raw mut iov;
    msg.msg_iovlen = 1 as size_t;
    return recvmsg(fd, &raw mut msg, 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
unsafe extern "C" fn parse_ifa_msg(
    mut ifa: *mut ifaddrmsg,
    mut buf: *mut ::core::ffi::c_void,
    mut len: size_t,
    mut wanted_iface: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut ifname: [::core::ffi::c_char; 16] = [0; 16];
    let mut rta: *mut rtattr = ::core::ptr::null_mut::<rtattr>();
    let mut fa: ::core::ffi::c_int = (*ifa).ifa_family as ::core::ffi::c_int;
    if_indextoname(
        (*ifa).ifa_index as ::core::ffi::c_uint,
        &raw mut ifname as *mut ::core::ffi::c_char,
    );
    if strcmp(&raw mut ifname as *mut ::core::ffi::c_char, wanted_iface)
        != 0 as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    rta = buf as *mut rtattr;
    while len >= ::core::mem::size_of::<rtattr>() as ::core::ffi::c_int as size_t
        && (*rta).rta_len as usize >= ::core::mem::size_of::<rtattr>() as usize
        && (*rta).rta_len as size_t <= len
    {
        if (*rta).rta_type as ::core::ffi::c_int == IFA_ADDRESS as ::core::ffi::c_int {
            return convert_to_quad(
                fa,
                (rta as *mut ::core::ffi::c_char)
                    .offset(
                        ((::core::mem::size_of::<rtattr>() as usize)
                            .wrapping_add(RTA_ALIGNTO as usize)
                            .wrapping_sub(1 as usize)
                            & !RTA_ALIGNTO.wrapping_sub(1 as ::core::ffi::c_uint)
                                as usize)
                            .wrapping_add(0 as usize) as isize,
                    ) as *mut ::core::ffi::c_void,
            );
        }
        len = len
            .wrapping_sub(
                (((*rta).rta_len as ::core::ffi::c_uint)
                    .wrapping_add(RTA_ALIGNTO)
                    .wrapping_sub(1 as ::core::ffi::c_uint)
                    & !RTA_ALIGNTO.wrapping_sub(1 as ::core::ffi::c_uint)) as size_t,
            );
        rta = (rta as *mut ::core::ffi::c_char)
            .offset(
                (((*rta).rta_len as ::core::ffi::c_uint)
                    .wrapping_add(RTA_ALIGNTO)
                    .wrapping_sub(1 as ::core::ffi::c_uint)
                    & !RTA_ALIGNTO.wrapping_sub(1 as ::core::ffi::c_uint)) as isize,
            ) as *mut rtattr;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn parse_nl_msg(
    mut buf: *mut ::core::ffi::c_void,
    mut len: size_t,
    mut iface: *const ::core::ffi::c_char,
    mut if_address: *mut *mut ::core::ffi::c_char,
) -> uint32_t {
    let mut nl: *mut nlmsghdr = ::core::ptr::null_mut::<nlmsghdr>();
    let mut nlmsg_type: uint32_t = NLMSG_ERROR as uint32_t;
    nl = buf as *mut nlmsghdr;
    while len as uint32_t
        >= ::core::mem::size_of::<nlmsghdr>() as ::core::ffi::c_int as uint32_t
        && (*nl).nlmsg_len as usize >= ::core::mem::size_of::<nlmsghdr>() as usize
        && (*nl).nlmsg_len as uint32_t <= len as uint32_t
        && (*nl).nlmsg_type as ::core::ffi::c_int != NLMSG_DONE
    {
        nlmsg_type = (*nl).nlmsg_type as uint32_t;
        if (*nl).nlmsg_type as ::core::ffi::c_int == NLMSG_ERROR {
            return -(1 as ::core::ffi::c_int) as uint32_t;
        }
        if (*nl).nlmsg_type as ::core::ffi::c_int == RTM_NEWADDR as ::core::ffi::c_int {
            let mut ifa: *mut ifaddrmsg = ::core::ptr::null_mut::<ifaddrmsg>();
            ifa = (nl as *mut ::core::ffi::c_char).offset(NLMSG_HDRLEN as isize)
                as *mut ::core::ffi::c_void as *mut ifaddrmsg;
            if (*if_address).is_null() {
                *if_address = parse_ifa_msg(
                    ifa,
                    (ifa as *mut ::core::ffi::c_char)
                        .offset(
                            ((::core::mem::size_of::<ifaddrmsg>() as usize)
                                .wrapping_add(NLMSG_ALIGNTO as usize)
                                .wrapping_sub(1 as usize)
                                & !NLMSG_ALIGNTO.wrapping_sub(1 as ::core::ffi::c_uint)
                                    as usize) as isize,
                        ) as *mut rtattr as *mut ::core::ffi::c_void,
                    ((*nl).nlmsg_len as size_t)
                        .wrapping_sub(
                            (::core::mem::size_of::<ifaddrmsg>() as size_t)
                                .wrapping_add(
                                    ((::core::mem::size_of::<nlmsghdr>() as usize)
                                        .wrapping_add(4 as usize)
                                        .wrapping_sub(1 as usize)
                                        & !(4 as ::core::ffi::c_uint)
                                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize)
                                        as ::core::ffi::c_int as size_t,
                                )
                                .wrapping_add(NLMSG_ALIGNTO as size_t)
                                .wrapping_sub(1 as size_t)
                                & !NLMSG_ALIGNTO.wrapping_sub(1 as ::core::ffi::c_uint)
                                    as size_t,
                        ),
                    iface,
                );
                if !(*if_address).is_null() {
                    return NLMSG_DONE as uint32_t;
                }
            }
        }
        len = len
            .wrapping_sub(
                (((*nl).nlmsg_len as ::core::ffi::c_uint)
                    .wrapping_add(NLMSG_ALIGNTO)
                    .wrapping_sub(1 as ::core::ffi::c_uint)
                    & !NLMSG_ALIGNTO.wrapping_sub(1 as ::core::ffi::c_uint)) as size_t,
            );
        nl = (nl as *mut ::core::ffi::c_char)
            .offset(
                (((*nl).nlmsg_len as ::core::ffi::c_uint)
                    .wrapping_add(NLMSG_ALIGNTO)
                    .wrapping_sub(1 as ::core::ffi::c_uint)
                    & !NLMSG_ALIGNTO.wrapping_sub(1 as ::core::ffi::c_uint)) as isize,
            ) as *mut nlmsghdr;
    }
    return nlmsg_type;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_ip_for_interface(
    mut iface: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut fd: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut if_address: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut nl_msg_type: uint32_t = NLMSG_DONE as uint32_t;
    let mut sa: sockaddr_nl = sockaddr_nl {
        nl_family: 0,
        nl_pad: 0,
        nl_pid: 0,
        nl_groups: 0,
    };
    fd = socket(AF_NETLINK, SOCK_RAW as ::core::ffi::c_int, NETLINK_ROUTE);
    if fd < 0 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    memset(
        &raw mut sa as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sockaddr_nl>() as size_t,
    );
    sa.nl_family = AF_NETLINK as __kernel_sa_family_t;
    len = get_ip(fd, &raw mut sa, AF_INET);
    if len < 0 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    loop {
        len = get_msg(
            fd,
            &raw mut sa,
            &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            BUFFER_SIZE as size_t,
        );
        if len < 0 as ::core::ffi::c_int {
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        nl_msg_type = parse_nl_msg(
            &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            len as size_t,
            iface,
            &raw mut if_address,
        );
        if !(nl_msg_type != NLMSG_DONE as uint32_t
            && nl_msg_type != NLMSG_ERROR as uint32_t)
        {
            break;
        }
    }
    return if_address;
}
unsafe extern "C" fn get_gateway_and_iface(
    mut addr: *mut in_addr_t,
    mut interface: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut destination: ::core::ffi::c_long = 0;
    let mut gateway: ::core::ffi::c_long = 0;
    let mut iface: [::core::ffi::c_char; 16] = [0; 16];
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    memset(
        &raw mut iface as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
    );
    memset(
        &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
    );
    file = fopen(
        b"/proc/net/route\0" as *const u8 as *const ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if file.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    while !fgets(
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as ::core::ffi::c_int,
            file,
        )
        .is_null()
    {
        if sscanf(
            &raw mut buf as *mut ::core::ffi::c_char,
            b"%s %lx %lx\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut iface as *mut ::core::ffi::c_char,
            &raw mut destination,
            &raw mut gateway,
        ) == 3 as ::core::ffi::c_int
        {
            if destination == 0 as ::core::ffi::c_long {
                *addr = gateway as in_addr_t;
                strcpy(interface, &raw mut iface as *mut ::core::ffi::c_char);
                fclose(file);
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    if !file.is_null() {
        fclose(file);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_gateway_ip() -> *mut ::core::ffi::c_char {
    let mut addr: in_addr_t = 0 as in_addr_t;
    let mut iface: [::core::ffi::c_char; 16] = [0; 16];
    let mut addrbuf: [::core::ffi::c_char; 46] = [0; 46];
    memset(
        &raw mut iface as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
    );
    if get_gateway_and_iface(&raw mut addr, &raw mut iface as *mut ::core::ffi::c_char)
        != 0
    {
        return strdup(
            inet_ntop(
                AF_INET,
                &raw mut addr as *const ::core::ffi::c_void,
                &raw mut addrbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
            ),
        );
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_private_nameserver() -> *mut ::core::ffi::c_char {
    let mut res: res_state = malloc(::core::mem::size_of::<__res_state>() as size_t)
        as res_state;
    let mut ns_addr: in_addr_t = 0 as in_addr_t;
    let mut nameserver_buf: [::core::ffi::c_char; 20] = [0; 20];
    let mut nameserver: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    __res_ninit(res);
    if (*res).nscount > 0 as ::core::ffi::c_int
        && (*res).nsaddr_list[0 as ::core::ffi::c_int as usize].sin_family
            as ::core::ffi::c_int == AF_INET
    {
        ns_addr = (*res).nsaddr_list[0 as ::core::ffi::c_int as usize].sin_addr.s_addr;
        if ns_addr & 0xff as in_addr_t == 0xa as in_addr_t
            || ns_addr & 0xf0ff as in_addr_t == 0x10ac as in_addr_t
            || ns_addr & 0xffff as in_addr_t == 0xa8c0 as in_addr_t
            || ns_addr & 0xff as in_addr_t == 0x7f as in_addr_t
        {
            ap_php_snprintf(
                &raw mut nameserver_buf as *mut ::core::ffi::c_char,
                16 as size_t,
                b"%d.%d.%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
                ns_addr & 0xff as in_addr_t,
                (ns_addr & 0xff00 as in_addr_t) >> 8 as ::core::ffi::c_int,
                (ns_addr & 0xff0000 as in_addr_t) >> 16 as ::core::ffi::c_int,
                (ns_addr & 0xff000000 as in_addr_t) >> 24 as ::core::ffi::c_int,
            );
            nameserver = strdup(&raw mut nameserver_buf as *mut ::core::ffi::c_char);
        }
    }
    __res_nclose(res);
    free(res as *mut ::core::ffi::c_void);
    return nameserver;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
