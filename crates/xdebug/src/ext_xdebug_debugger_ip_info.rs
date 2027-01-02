use php_zend_helpers::sys::{calloc, free, malloc, memset, strcmp, strdup};
use php_zend_helpers::core_api::{ap_php_snprintf};
use php_zend_helpers::sys::{sscanf};
use php_zend_helpers::sys::{fclose, fgets, fopen};
use php_zend_helpers::sys::{if_indextoname, inet_ntop, socket, strcpy};
pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
unsafe extern "C" {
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
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type socklen_t = __socklen_t;
pub type __u8 = ::core::ffi::c_uchar;
pub type __u16 = ::core::ffi::c_ushort;
pub type __u32 = ::core::ffi::c_uint;
pub type iovec = php_zend_layout::Iovec;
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
pub type msghdr = php_zend_layout::Msghdr<socklen_t, iovec>;
pub type sockaddr_in6 = php_zend_layout::SockaddrIn6<sa_family_t, in_port_t, in6_addr>;
pub type in6_addr = php_zend_layout::In6Addr<C2RustUnnamed>;
pub type C2RustUnnamed = php_zend_layout::C2rustunnamedV6;
pub type in_port_t = uint16_t;
pub type sockaddr_in = php_zend_layout::SockaddrIn<sa_family_t, in_port_t, in_addr>;
pub type in_addr = php_zend_layout::InAddr<in_addr_t>;
pub type in_addr_t = uint32_t;




pub type C2RustUnnamed_0 = ::core::ffi::c_uint;













pub type C2RustUnnamed_1 = ::core::ffi::c_uint;










































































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
pub type C2RustUnnamed_2 = php_zend_layout::C2rustunnamed2V12<C2RustUnnamed_3>;
pub type C2RustUnnamed_3 = php_zend_layout::C2rustunnamed3V27<sockaddr_in6>;
pub type C2RustUnnamed_4 = php_zend_layout::C2rustunnamed4V7<in_addr>;
pub type res_state = *mut __res_state;
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

pub const AF_INET: ::core::ffi::c_int = PF_INET;

pub const INET6_ADDRSTRLEN: ::core::ffi::c_int = 46 as ::core::ffi::c_int;















fn get_gateway_and_iface(
    mut addr: *mut in_addr_t,
    mut interface: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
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
}
pub fn xdebug_get_gateway_ip() -> *mut ::core::ffi::c_char {
    {
    let mut addr: in_addr_t = 0 as in_addr_t;
    let mut iface: [::core::ffi::c_char; 16] = [0; 16];
    let mut addrbuf: [::core::ffi::c_char; 46] = [0; 46];
    php_zend_helpers::c_memset(
        &raw mut iface as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
    );
    if get_gateway_and_iface(&raw mut addr, &raw mut iface as *mut ::core::ffi::c_char)
        != 0
    {
        return php_zend_helpers::c_strdup(
            php_zend_helpers::c_inet_ntop(
                AF_INET,
                &raw mut addr as *const ::core::ffi::c_void,
                &raw mut addrbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
            ),
        );
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
pub fn xdebug_get_private_nameserver() -> *mut ::core::ffi::c_char {
    unsafe {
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
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
