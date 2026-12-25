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
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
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
extern "C" {
    fn select(
        __nfds: ::core::ffi::c_int,
        __readfds: *mut fd_set,
        __writefds: *mut fd_set,
        __exceptfds: *mut fd_set,
        __timeout: *mut timeval,
    ) -> ::core::ffi::c_int;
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_objects_not_comparable(o1: *mut zval, o2: *mut zval) -> ::core::ffi::c_int;
    fn zend_get_properties_for(
        obj: *mut zval,
        purpose: zend_prop_purpose,
    ) -> *mut HashTable;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_wrong_param_count();
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_properties_init(
        object: *mut zend_object,
        class_type: *mut zend_class_entry,
    );
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn zend_try_assign_typed_ref_null(ref_0: *mut zend_reference) -> zend_result;
    fn zend_try_assign_typed_ref_long(
        ref_0: *mut zend_reference,
        lval: zend_long,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_str(
        ref_0: *mut zend_reference,
        str: *mut zend_string,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_string(
        ref_0: *mut zend_reference,
        string: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_error(
        error_ce: *mut zend_class_entry,
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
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
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn write(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ssize_t;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static zend_empty_array: HashTable;
    fn zend_hash_real_init_packed(ht: *mut HashTable);
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_try_get_long(op: *const zval, failed: *mut bool) -> zend_long;
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_set_option(
        stream: *mut php_stream,
        option: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        ptrparam: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn socket(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn socketpair(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
        __fds: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bind(
        __fd: ::core::ffi::c_int,
        __addr: __CONST_SOCKADDR_ARG,
        __len: socklen_t,
    ) -> ::core::ffi::c_int;
    fn getsockname(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn connect(
        __fd: ::core::ffi::c_int,
        __addr: __CONST_SOCKADDR_ARG,
        __len: socklen_t,
    ) -> ::core::ffi::c_int;
    fn getpeername(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn send(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn recv(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn sendto(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
        __addr: __CONST_SOCKADDR_ARG,
        __addr_len: socklen_t,
    ) -> ssize_t;
    fn recvfrom(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __addr_len: *mut socklen_t,
    ) -> ssize_t;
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
    fn accept4(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __addr_len: *mut socklen_t,
        __flags: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn shutdown(
        __fd: ::core::ffi::c_int,
        __how: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sockatmark(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn _php_stream_xport_create(
        name: *const ::core::ffi::c_char,
        namelen: size_t,
        options: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        persistent_id: *const ::core::ffi::c_char,
        timeout: *mut timeval,
        context: *mut php_stream_context,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
    ) -> *mut php_stream;
    fn hstrerror(__err_num: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn getaddrinfo(
        __name: *const ::core::ffi::c_char,
        __service: *const ::core::ffi::c_char,
        __req: *const addrinfo,
        __pai: *mut *mut addrinfo,
    ) -> ::core::ffi::c_int;
    fn freeaddrinfo(__ai: *mut addrinfo);
    static mut file_globals: php_file_globals;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn if_nametoindex(__ifname: *const ::core::ffi::c_char) -> ::core::ffi::c_uint;
    fn if_indextoname(
        __ifindex: ::core::ffi::c_uint,
        __ifname: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn _php_emit_fd_setsize_warning(max_fd: ::core::ffi::c_int);
    fn _php_stream_sock_open_from_socket(
        socket_0: php_socket_t,
        persistent_id: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn php_network_gethostbyname(name: *const ::core::ffi::c_char) -> *mut hostent;
    fn php_set_sock_blocking(socketd: php_socket_t, block: bool) -> zend_result;
    fn php_do_setsockopt_ip_mcast(
        php_sock: *mut php_socket,
        level: ::core::ffi::c_int,
        optname: ::core::ffi::c_int,
        arg4: *mut zval,
    ) -> ::core::ffi::c_int;
    fn php_do_setsockopt_ipv6_mcast(
        php_sock: *mut php_socket,
        level: ::core::ffi::c_int,
        optname: ::core::ffi::c_int,
        arg4: *mut zval,
    ) -> ::core::ffi::c_int;
    fn php_add4_to_if_index(
        addr: *mut in_addr,
        php_sock: *mut php_socket,
        if_index: *mut ::core::ffi::c_uint,
    ) -> zend_result;
    fn php_set_inet6_addr(
        sin6: *mut sockaddr_in6,
        string: *mut zend_string,
        php_sock: *mut php_socket,
    ) -> ::core::ffi::c_int;
    fn php_set_inet_addr(
        sin: *mut sockaddr_in,
        string: *mut zend_string,
        php_sock: *mut php_socket,
    ) -> ::core::ffi::c_int;
    fn zif_socket_sendmsg(execute_data: *mut zend_execute_data, return_value: *mut zval);
    fn zif_socket_recvmsg(execute_data: *mut zend_execute_data, return_value: *mut zval);
    fn zif_socket_cmsg_space(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn php_socket_sendrecvmsg_init(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    );
    fn php_socket_sendrecvmsg_shutdown(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    );
    fn php_do_setsockopt_ipv6_rfc3542(
        php_sock: *mut php_socket,
        level: ::core::ffi::c_int,
        optname: ::core::ffi::c_int,
        arg4: *mut zval,
    ) -> ::core::ffi::c_int;
    fn php_do_getsockopt_ipv6_rfc3542(
        php_sock: *mut php_socket,
        level: ::core::ffi::c_int,
        optname: ::core::ffi::c_int,
        result: *mut zval,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type __fd_mask = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fd_set {
    pub fds_bits: [__fd_mask; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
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
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_handlers {
    pub offset: ::core::ffi::c_int,
    pub free_obj: zend_object_free_obj_t,
    pub dtor_obj: zend_object_dtor_obj_t,
    pub clone_obj: zend_object_clone_obj_t,
    pub clone_obj_with: zend_object_clone_obj_with_t,
    pub read_property: zend_object_read_property_t,
    pub write_property: zend_object_write_property_t,
    pub read_dimension: zend_object_read_dimension_t,
    pub write_dimension: zend_object_write_dimension_t,
    pub get_property_ptr_ptr: zend_object_get_property_ptr_ptr_t,
    pub has_property: zend_object_has_property_t,
    pub unset_property: zend_object_unset_property_t,
    pub has_dimension: zend_object_has_dimension_t,
    pub unset_dimension: zend_object_unset_dimension_t,
    pub get_properties: zend_object_get_properties_t,
    pub get_method: zend_object_get_method_t,
    pub get_constructor: zend_object_get_constructor_t,
    pub get_class_name: zend_object_get_class_name_t,
    pub cast_object: zend_object_cast_t,
    pub count_elements: zend_object_count_elements_t,
    pub get_debug_info: zend_object_get_debug_info_t,
    pub get_closure: zend_object_get_closure_t,
    pub get_gc: zend_object_get_gc_t,
    pub do_operation: zend_object_do_operation_t,
    pub compare: zend_object_compare_t,
    pub get_properties_for: zend_object_get_properties_for_t,
}
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = _zend_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object {
    pub gc: zend_refcounted_h,
    pub handle: uint32_t,
    pub extra_flags: uint32_t,
    pub ce: *mut zend_class_entry,
    pub handlers: *const zend_object_handlers,
    pub properties: *mut HashTable,
    pub properties_table: [zval; 1],
}
pub type zval = _zval_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zval_struct {
    pub value: zend_value,
    pub u1: C2RustUnnamed_0,
    pub u2: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub next: uint32_t,
    pub cache_slot: uint32_t,
    pub opline_num: uint32_t,
    pub lineno: uint32_t,
    pub num_args: uint32_t,
    pub fe_pos: uint32_t,
    pub fe_iter_idx: uint32_t,
    pub guard: uint32_t,
    pub constant_flags: uint32_t,
    pub extra: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub type_info: uint32_t,
    pub v: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub type_0: uint8_t,
    pub type_flags: uint8_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub extra: uint16_t,
}
pub type zend_value = _zend_value;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_value {
    pub lval: zend_long,
    pub dval: ::core::ffi::c_double,
    pub counted: *mut zend_refcounted,
    pub str_0: *mut zend_string,
    pub arr: *mut zend_array,
    pub obj: *mut zend_object,
    pub res: *mut zend_resource,
    pub ref_0: *mut zend_reference,
    pub ast: *mut zend_ast_ref,
    pub zv: *mut zval,
    pub ptr: *mut ::core::ffi::c_void,
    pub ce: *mut zend_class_entry,
    pub func: *mut zend_function,
    pub ww: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub w1: uint32_t,
    pub w2: uint32_t,
}
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_14,
    pub op_array: zend_op_array,
    pub internal_function: zend_internal_function,
}
pub type zend_internal_function = _zend_internal_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_function {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_internal_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub handler: zif_handler,
    pub module: *mut _zend_module_entry,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_frameless_function_info {
    pub handler: *mut ::core::ffi::c_void,
    pub num_args: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_entry {
    pub size: ::core::ffi::c_ushort,
    pub zend_api: ::core::ffi::c_uint,
    pub zend_debug: ::core::ffi::c_uchar,
    pub zts: ::core::ffi::c_uchar,
    pub ini_entry: *const _zend_ini_entry,
    pub deps: *const _zend_module_dep,
    pub name: *const ::core::ffi::c_char,
    pub functions: *const _zend_function_entry,
    pub module_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub module_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub info_func: Option<unsafe extern "C" fn(*mut zend_module_entry) -> ()>,
    pub version: *const ::core::ffi::c_char,
    pub globals_size: size_t,
    pub globals_ptr: *mut ::core::ffi::c_void,
    pub globals_ctor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub globals_dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub post_deactivate_func: Option<unsafe extern "C" fn() -> zend_result>,
    pub module_started: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_uchar,
    pub handle: *mut ::core::ffi::c_void,
    pub module_number: ::core::ffi::c_int,
    pub build_id: *const ::core::ffi::c_char,
}
pub type zend_module_entry = _zend_module_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_function_entry {
    pub fname: *const ::core::ffi::c_char,
    pub handler: zif_handler,
    pub arg_info: *const _zend_internal_arg_info,
    pub num_args: uint32_t,
    pub flags: uint32_t,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub doc_comment: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
}
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
pub type zend_execute_data = _zend_execute_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_execute_data {
    pub opline: *const zend_op,
    pub call: *mut zend_execute_data,
    pub return_value: *mut zval,
    pub func: *mut zend_function,
    pub This: zval,
    pub prev_execute_data: *mut zend_execute_data,
    pub symbol_table: *mut zend_array,
    pub run_time_cache: *mut *mut ::core::ffi::c_void,
    pub extra_named_params: *mut zend_array,
}
pub type zend_array = _zend_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_array {
    pub gc: zend_refcounted_h,
    pub u: C2RustUnnamed_6,
    pub nTableMask: uint32_t,
    pub c2rust_unnamed: C2RustUnnamed_4,
    pub nNumUsed: uint32_t,
    pub nNumOfElements: uint32_t,
    pub nTableSize: uint32_t,
    pub nInternalPointer: uint32_t,
    pub nNextFreeElement: zend_long,
    pub pDestructor: dtor_func_t,
}
pub type dtor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub arHash: *mut uint32_t,
    pub arData: *mut Bucket,
    pub arPacked: *mut zval,
}
pub type Bucket = _Bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Bucket {
    pub val: zval,
    pub h: zend_ulong,
    pub key: *mut zend_string,
}
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub v: C2RustUnnamed_7,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub flags: uint8_t,
    pub _unused: uint8_t,
    pub nIteratorsCount: uint8_t,
    pub _unused2: uint8_t,
}
pub type zend_op = _zend_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op {
    pub handler: zend_vm_opcode_handler_t,
    pub op1: znode_op,
    pub op2: znode_op,
    pub result: znode_op,
    pub extended_value: uint32_t,
    pub lineno: uint32_t,
    pub opcode: uint8_t,
    pub op1_type: uint8_t,
    pub op2_type: uint8_t,
    pub result_type: uint8_t,
}
pub type znode_op = _znode_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _znode_op {
    pub constant: uint32_t,
    pub var: uint32_t,
    pub num: uint32_t,
    pub opline_num: uint32_t,
    pub jmp_offset: uint32_t,
}
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry {
    pub name: *mut zend_string,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *mut zend_string,
    pub orig_value: *mut zend_string,
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
    pub module_number: ::core::ffi::c_int,
    pub modifiable: uint8_t,
    pub orig_modifiable: uint8_t,
    pub modified: uint8_t,
    pub def: *const zend_ini_entry_def,
}
pub type zend_ini_entry_def = _zend_ini_entry_def;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry_def {
    pub name: *const ::core::ffi::c_char,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *const ::core::ffi::c_char,
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
    pub value_length: uint32_t,
    pub name_length: uint16_t,
    pub modifiable: uint8_t,
}
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = _zend_property_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_property_info {
    pub offset: uint32_t,
    pub flags: uint32_t,
    pub name: *mut zend_string,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
    pub prototype: *const zend_property_info,
    pub hooks: *mut *mut zend_function,
}
pub type zend_class_entry = _zend_class_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_entry {
    pub type_0: ::core::ffi::c_char,
    pub name: *mut zend_string,
    pub c2rust_unnamed: C2RustUnnamed_13,
    pub refcount: ::core::ffi::c_int,
    pub ce_flags: uint32_t,
    pub default_properties_count: ::core::ffi::c_int,
    pub default_static_members_count: ::core::ffi::c_int,
    pub default_properties_table: *mut zval,
    pub default_static_members_table: *mut zval,
    pub static_members_table__ptr: *mut zval,
    pub function_table: HashTable,
    pub properties_info: HashTable,
    pub constants_table: HashTable,
    pub mutable_data__ptr: *mut zend_class_mutable_data,
    pub inheritance_cache: *mut zend_inheritance_cache_entry,
    pub properties_info_table: *mut *mut _zend_property_info,
    pub constructor: *mut zend_function,
    pub destructor: *mut zend_function,
    pub clone: *mut zend_function,
    pub __get: *mut zend_function,
    pub __set: *mut zend_function,
    pub __unset: *mut zend_function,
    pub __isset: *mut zend_function,
    pub __call: *mut zend_function,
    pub __callstatic: *mut zend_function,
    pub __tostring: *mut zend_function,
    pub __debugInfo: *mut zend_function,
    pub __serialize: *mut zend_function,
    pub __unserialize: *mut zend_function,
    pub default_object_handlers: *const zend_object_handlers,
    pub iterator_funcs_ptr: *mut zend_class_iterator_funcs,
    pub arrayaccess_funcs_ptr: *mut zend_class_arrayaccess_funcs,
    pub c2rust_unnamed_0: C2RustUnnamed_12,
    pub get_iterator: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zval,
            ::core::ffi::c_int,
        ) -> *mut zend_object_iterator,
    >,
    pub get_static_method: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_string,
        ) -> *mut zend_function,
    >,
    pub serialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut *mut ::core::ffi::c_uchar,
            *mut size_t,
            *mut zend_serialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut zend_class_entry,
            *const ::core::ffi::c_uchar,
            size_t,
            *mut zend_unserialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub num_interfaces: uint32_t,
    pub num_traits: uint32_t,
    pub num_hooked_props: uint32_t,
    pub num_hooked_prop_variance_checks: uint32_t,
    pub c2rust_unnamed_1: C2RustUnnamed_11,
    pub trait_names: *mut zend_class_name,
    pub trait_aliases: *mut *mut zend_trait_alias,
    pub trait_precedences: *mut *mut zend_trait_precedence,
    pub attributes: *mut HashTable,
    pub enum_backing_type: uint32_t,
    pub backed_enum_table: *mut HashTable,
    pub doc_comment: *mut zend_string,
    pub info: C2RustUnnamed_8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_8 {
    pub user: C2RustUnnamed_10,
    pub internal: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub builtin_functions: *const _zend_function_entry,
    pub module: *mut _zend_module_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
}
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_precedence {
    pub trait_method: zend_trait_method_reference,
    pub num_excludes: uint32_t,
    pub exclude_class_names: [*mut zend_string; 1],
}
pub type zend_trait_method_reference = _zend_trait_method_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_method_reference {
    pub method_name: *mut zend_string,
    pub class_name: *mut zend_string,
}
pub type zend_trait_alias = _zend_trait_alias;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_alias {
    pub trait_method: zend_trait_method_reference,
    pub alias: *mut zend_string,
    pub modifiers: uint32_t,
}
pub type zend_class_name = _zend_class_name;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_name {
    pub name: *mut zend_string,
    pub lc_name: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_11 {
    pub interfaces: *mut *mut zend_class_entry,
    pub interface_names: *mut zend_class_name,
}
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator {
    pub std: zend_object,
    pub data: zval,
    pub funcs: *const zend_object_iterator_funcs,
    pub index: zend_ulong,
}
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator_funcs {
    pub dtor: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub valid: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result>,
    pub get_current_data: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
    >,
    pub get_current_key: Option<
        unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
    >,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> (),
    >,
    pub get_gc: Option<
        unsafe extern "C" fn(
            *mut zend_object_iterator,
            *mut *mut zval,
            *mut ::core::ffi::c_int,
        ) -> *mut HashTable,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_12 {
    pub create_object: Option<
        unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    >,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
        ) -> ::core::ffi::c_int,
    >,
}
pub type zend_class_arrayaccess_funcs = _zend_class_arrayaccess_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_arrayaccess_funcs {
    pub zf_offsetget: *mut zend_function,
    pub zf_offsetexists: *mut zend_function,
    pub zf_offsetset: *mut zend_function,
    pub zf_offsetunset: *mut zend_function,
}
pub type zend_class_iterator_funcs = _zend_class_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_iterator_funcs {
    pub zf_new_iterator: *mut zend_function,
    pub zf_valid: *mut zend_function,
    pub zf_current: *mut zend_function,
    pub zf_key: *mut zend_function,
    pub zf_next: *mut zend_function,
    pub zf_rewind: *mut zend_function,
}
pub type zend_object_handlers = _zend_object_handlers;
pub type zend_inheritance_cache_entry = _zend_inheritance_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_inheritance_cache_entry {
    pub next: *mut zend_inheritance_cache_entry,
    pub ce: *mut zend_class_entry,
    pub parent: *mut zend_class_entry,
    pub dependencies: *mut zend_class_dependency,
    pub dependencies_count: uint32_t,
    pub num_warnings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub traits_and_interfaces: [*mut zend_class_entry; 1],
}
pub type zend_error_info = _zend_error_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_error_info {
    pub type_0: ::core::ffi::c_int,
    pub lineno: uint32_t,
    pub filename: *mut zend_string,
    pub message: *mut zend_string,
}
pub type zend_class_dependency = _zend_class_dependency;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_dependency {
    pub name: *mut zend_string,
    pub ce: *mut zend_class_entry,
}
pub type zend_class_mutable_data = _zend_class_mutable_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_mutable_data {
    pub default_properties_table: *mut zval,
    pub constants_table: *mut HashTable,
    pub ce_flags: uint32_t,
    pub backed_enum_table: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_13 {
    pub parent: *mut zend_class_entry,
    pub parent_name: *mut zend_string,
}
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op_array {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub cache_size: ::core::ffi::c_int,
    pub last_var: ::core::ffi::c_int,
    pub last: uint32_t,
    pub opcodes: *mut zend_op,
    pub static_variables_ptr__ptr: *mut HashTable,
    pub static_variables: *mut HashTable,
    pub vars: *mut *mut zend_string,
    pub refcount: *mut uint32_t,
    pub last_live_range: ::core::ffi::c_int,
    pub last_try_catch: ::core::ffi::c_int,
    pub live_range: *mut zend_live_range,
    pub try_catch_array: *mut zend_try_catch_element,
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
    pub last_literal: ::core::ffi::c_int,
    pub num_dynamic_func_defs: uint32_t,
    pub literals: *mut zval,
    pub dynamic_func_defs: *mut *mut zend_op_array,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_try_catch_element = _zend_try_catch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_try_catch_element {
    pub try_op: uint32_t,
    pub catch_op: uint32_t,
    pub finally_op: uint32_t,
    pub finally_end: uint32_t,
}
pub type zend_live_range = _zend_live_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_live_range {
    pub var: uint32_t,
    pub start: uint32_t,
    pub end: uint32_t,
}
pub type zend_arg_info = _zend_arg_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arg_info {
    pub name: *mut zend_string,
    pub type_0: zend_type,
    pub default_value: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
}
pub type zend_ast_ref = _zend_ast_ref;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_ref {
    pub gc: zend_refcounted_h,
}
pub type zend_reference = _zend_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_reference {
    pub gc: zend_refcounted_h,
    pub val: zval,
    pub sources: zend_property_info_source_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_property_info_source_list {
    pub ptr: *mut _zend_property_info,
    pub list: uintptr_t,
}
pub type zend_resource = _zend_resource;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_resource {
    pub gc: zend_refcounted_h,
    pub handle: zend_long,
    pub type_0: ::core::ffi::c_int,
    pub ptr: *mut ::core::ffi::c_void,
}
pub type zend_refcounted = _zend_refcounted;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted {
    pub gc: zend_refcounted_h,
}
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
pub type zend_object_get_gc_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zval,
        *mut ::core::ffi::c_int,
    ) -> *mut HashTable,
>;
pub type zend_object_get_closure_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zend_class_entry,
        *mut *mut zend_function,
        *mut *mut zend_object,
        bool,
    ) -> zend_result,
>;
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type zend_object_has_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_get_property_ptr_ptr_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_write_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut zval,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_read_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_clone_obj_with_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *const zend_class_entry,
        *const HashTable,
    ) -> *mut zend_object,
>;
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type socklen_t = __socklen_t;
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type __u8 = ::core::ffi::c_uchar;
pub type __u16 = ::core::ffi::c_ushort;
pub type __u32 = ::core::ffi::c_uint;
pub type __be16 = __u16;
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
pub type zend_function_entry = _zend_function_entry;
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
    pub mode: [::core::ffi::c_char; 16],
    pub flags: uint32_t,
    pub res: *mut zend_resource,
    pub stdiocast: *mut FILE,
    pub orig_path: *mut ::core::ffi::c_char,
    pub ctx: *mut zend_resource,
    pub position: zend_off_t,
    pub readbuf: *mut ::core::ffi::c_uchar,
    pub readbuflen: size_t,
    pub readpos: zend_off_t,
    pub writepos: zend_off_t,
    pub chunk_size: size_t,
    pub enclosing_stream: *mut _php_stream,
}
// Hand-written bitfield accessors (round 490): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3
    }
    pub fn set_in_free(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1
    }
    pub fn set_eof(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1
    }
    pub fn set___exposed(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
}
pub type php_stream_wrapper = _php_stream_wrapper;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper {
    pub wops: *const php_stream_wrapper_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub is_url: ::core::ffi::c_int,
}
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper_ops {
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_statbuf,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub label: *const ::core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
}
pub type php_stream_context = _php_stream_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_context {
    pub notifier: *mut php_stream_notifier,
    pub options: zval,
    pub res: *mut zend_resource,
}
pub type php_stream_notifier = _php_stream_notifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_notifier {
    pub func: php_stream_notification_func,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_notifier) -> ()>,
    pub ptr: *mut ::core::ffi::c_void,
    pub mask: ::core::ffi::c_int,
    pub progress: size_t,
    pub progress_max: size_t,
}
pub type php_stream_notification_func = Option<
    unsafe extern "C" fn(
        *mut php_stream_context,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
        size_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type php_stream_filter_chain = _php_stream_filter_chain;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_chain {
    pub head: *mut php_stream_filter,
    pub tail: *mut php_stream_filter,
    pub stream: *mut php_stream,
}
pub type php_stream_filter = _php_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter {
    pub fops: *const php_stream_filter_ops,
    pub abstract_0: zval,
    pub next: *mut php_stream_filter,
    pub prev: *mut php_stream_filter,
    pub is_persistent: ::core::ffi::c_int,
    pub chain: *mut php_stream_filter_chain,
    pub buffer: php_stream_bucket_brigade,
    pub res: *mut zend_resource,
}
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket_brigade {
    pub head: *mut php_stream_bucket,
    pub tail: *mut php_stream_bucket,
}
pub type php_stream_bucket = _php_stream_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket {
    pub next: *mut php_stream_bucket,
    pub prev: *mut php_stream_bucket,
    pub brigade: *mut php_stream_bucket_brigade,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: ::core::ffi::c_int,
}
pub type php_stream_filter_ops = _php_stream_filter_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_ops {
    pub filter: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_filter,
            *mut php_stream_bucket_brigade,
            *mut php_stream_bucket_brigade,
            *mut size_t,
            ::core::ffi::c_int,
        ) -> php_stream_filter_status_t,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_filter) -> ()>,
    pub label: *const ::core::ffi::c_char,
}
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_ops {
    pub write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int>,
    pub label: *const ::core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            zend_off_t,
            ::core::ffi::c_int,
            *mut zend_off_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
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
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_storage {
    pub ss_family: sa_family_t,
    pub __ss_padding: [::core::ffi::c_char; 118],
    pub __ss_align: ::core::ffi::c_ulong,
}
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const MSG_CMSG_CLOEXEC: C2RustUnnamed_15 = 1073741824;
pub const MSG_FASTOPEN: C2RustUnnamed_15 = 536870912;
pub const MSG_ZEROCOPY: C2RustUnnamed_15 = 67108864;
pub const MSG_BATCH: C2RustUnnamed_15 = 262144;
pub const MSG_WAITFORONE: C2RustUnnamed_15 = 65536;
pub const MSG_MORE: C2RustUnnamed_15 = 32768;
pub const MSG_NOSIGNAL: C2RustUnnamed_15 = 16384;
pub const MSG_ERRQUEUE: C2RustUnnamed_15 = 8192;
pub const MSG_RST: C2RustUnnamed_15 = 4096;
pub const MSG_CONFIRM: C2RustUnnamed_15 = 2048;
pub const MSG_SYN: C2RustUnnamed_15 = 1024;
pub const MSG_FIN: C2RustUnnamed_15 = 512;
pub const MSG_WAITALL: C2RustUnnamed_15 = 256;
pub const MSG_EOR: C2RustUnnamed_15 = 128;
pub const MSG_DONTWAIT: C2RustUnnamed_15 = 64;
pub const MSG_TRUNC: C2RustUnnamed_15 = 32;
pub const MSG_PROXY: C2RustUnnamed_15 = 16;
pub const MSG_CTRUNC: C2RustUnnamed_15 = 8;
pub const MSG_TRYHARD: C2RustUnnamed_15 = 4;
pub const MSG_DONTROUTE: C2RustUnnamed_15 = 4;
pub const MSG_PEEK: C2RustUnnamed_15 = 2;
pub const MSG_OOB: C2RustUnnamed_15 = 1;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const SCM_PIDFD: C2RustUnnamed_16 = 4;
pub const SCM_SECURITY: C2RustUnnamed_16 = 3;
pub const SCM_CREDENTIALS: C2RustUnnamed_16 = 2;
pub const SCM_RIGHTS: C2RustUnnamed_16 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct linger {
    pub l_onoff: ::core::ffi::c_int,
    pub l_linger: ::core::ffi::c_int,
}
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const SHUT_RDWR: C2RustUnnamed_17 = 2;
pub const SHUT_WR: C2RustUnnamed_17 = 1;
pub const SHUT_RD: C2RustUnnamed_17 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union __SOCKADDR_ARG {
    pub __sockaddr__: *mut sockaddr,
    pub __sockaddr_at__: *mut sockaddr_at,
    pub __sockaddr_ax25__: *mut sockaddr_ax25,
    pub __sockaddr_dl__: *mut sockaddr_dl,
    pub __sockaddr_eon__: *mut sockaddr_eon,
    pub __sockaddr_in__: *mut sockaddr_in,
    pub __sockaddr_in6__: *mut sockaddr_in6,
    pub __sockaddr_inarp__: *mut sockaddr_inarp,
    pub __sockaddr_ipx__: *mut sockaddr_ipx,
    pub __sockaddr_iso__: *mut sockaddr_iso,
    pub __sockaddr_ns__: *mut sockaddr_ns,
    pub __sockaddr_un__: *mut sockaddr_un,
    pub __sockaddr_x25__: *mut sockaddr_x25,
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
    pub __in6_u: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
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
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const IPPROTO_MAX: C2RustUnnamed_19 = 263;
pub const IPPROTO_MPTCP: C2RustUnnamed_19 = 262;
pub const IPPROTO_RAW: C2RustUnnamed_19 = 255;
pub const IPPROTO_ETHERNET: C2RustUnnamed_19 = 143;
pub const IPPROTO_MPLS: C2RustUnnamed_19 = 137;
pub const IPPROTO_UDPLITE: C2RustUnnamed_19 = 136;
pub const IPPROTO_SCTP: C2RustUnnamed_19 = 132;
pub const IPPROTO_L2TP: C2RustUnnamed_19 = 115;
pub const IPPROTO_COMP: C2RustUnnamed_19 = 108;
pub const IPPROTO_PIM: C2RustUnnamed_19 = 103;
pub const IPPROTO_ENCAP: C2RustUnnamed_19 = 98;
pub const IPPROTO_BEETPH: C2RustUnnamed_19 = 94;
pub const IPPROTO_MTP: C2RustUnnamed_19 = 92;
pub const IPPROTO_AH: C2RustUnnamed_19 = 51;
pub const IPPROTO_ESP: C2RustUnnamed_19 = 50;
pub const IPPROTO_GRE: C2RustUnnamed_19 = 47;
pub const IPPROTO_RSVP: C2RustUnnamed_19 = 46;
pub const IPPROTO_IPV6: C2RustUnnamed_19 = 41;
pub const IPPROTO_DCCP: C2RustUnnamed_19 = 33;
pub const IPPROTO_TP: C2RustUnnamed_19 = 29;
pub const IPPROTO_IDP: C2RustUnnamed_19 = 22;
pub const IPPROTO_UDP: C2RustUnnamed_19 = 17;
pub const IPPROTO_PUP: C2RustUnnamed_19 = 12;
pub const IPPROTO_EGP: C2RustUnnamed_19 = 8;
pub const IPPROTO_TCP: C2RustUnnamed_19 = 6;
pub const IPPROTO_IPIP: C2RustUnnamed_19 = 4;
pub const IPPROTO_IGMP: C2RustUnnamed_19 = 2;
pub const IPPROTO_ICMP: C2RustUnnamed_19 = 1;
pub const IPPROTO_IP: C2RustUnnamed_19 = 0;
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const IPPROTO_MH: C2RustUnnamed_20 = 135;
pub const IPPROTO_DSTOPTS: C2RustUnnamed_20 = 60;
pub const IPPROTO_NONE: C2RustUnnamed_20 = 59;
pub const IPPROTO_ICMPV6: C2RustUnnamed_20 = 58;
pub const IPPROTO_FRAGMENT: C2RustUnnamed_20 = 44;
pub const IPPROTO_ROUTING: C2RustUnnamed_20 = 43;
pub const IPPROTO_HOPOPTS: C2RustUnnamed_20 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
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
pub type php_socket_t = ::core::ffi::c_int;
pub type php_sockaddr_storage = sockaddr_storage;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_netstream_data_t {
    pub socket: php_socket_t,
    pub is_blocked: bool,
    pub timeout_event: bool,
    pub timeout: timeval,
    pub ownsize: size_t,
}
pub type php_netstream_data_t = _php_netstream_data_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_file_globals {
    pub pclose_ret: ::core::ffi::c_int,
    pub def_chunk_size: size_t,
    pub auto_detect_line_endings: bool,
    pub default_socket_timeout: zend_long,
    pub user_agent: *mut ::core::ffi::c_char,
    pub from_address: *mut ::core::ffi::c_char,
    pub user_stream_current_filename: *const ::core::ffi::c_char,
    pub default_context: *mut php_stream_context,
    pub stream_wrappers: *mut HashTable,
    pub stream_filters: *mut HashTable,
    pub wrapper_errors: *mut HashTable,
    pub pclose_wait: ::core::ffi::c_int,
    pub tmp_host_info: hostent,
    pub tmp_host_buf: *mut ::core::ffi::c_char,
    pub tmp_host_buf_len: size_t,
}
pub type zend_sockets_globals = _zend_sockets_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_sockets_globals {
    pub last_error: ::core::ffi::c_int,
    pub strerror_buf: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_addrinfo {
    pub addrinfo: addrinfo,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_socket {
    pub bsd_socket: PHP_SOCKET,
    pub type_0: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
    pub blocking: ::core::ffi::c_int,
    pub zstream: zval,
    pub std: zend_object,
}
pub type PHP_SOCKET = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sock_fprog {
    pub len: ::core::ffi::c_ushort,
    pub filter: *mut sock_filter,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sock_filter {
    pub code: __u16,
    pub jt: __u8,
    pub jf: __u8,
    pub k: __u32,
}
pub const SK_MEMINFO_DROPS: C2RustUnnamed_21 = 8;
pub const SK_MEMINFO_BACKLOG: C2RustUnnamed_21 = 7;
pub const SK_MEMINFO_OPTMEM: C2RustUnnamed_21 = 6;
pub const SK_MEMINFO_WMEM_QUEUED: C2RustUnnamed_21 = 5;
pub const SK_MEMINFO_FWD_ALLOC: C2RustUnnamed_21 = 4;
pub const SK_MEMINFO_SNDBUF: C2RustUnnamed_21 = 3;
pub const SK_MEMINFO_WMEM_ALLOC: C2RustUnnamed_21 = 2;
pub const SK_MEMINFO_RCVBUF: C2RustUnnamed_21 = 1;
pub const SK_MEMINFO_RMEM_ALLOC: C2RustUnnamed_21 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_ll {
    pub sll_family: ::core::ffi::c_ushort,
    pub sll_protocol: __be16,
    pub sll_ifindex: ::core::ffi::c_int,
    pub sll_hatype: ::core::ffi::c_ushort,
    pub sll_pkttype: ::core::ffi::c_uchar,
    pub sll_halen: ::core::ffi::c_uchar,
    pub sll_addr: [::core::ffi::c_uchar; 8],
}
pub type C2RustUnnamed_21 = ::core::ffi::c_uint;
pub const SK_MEMINFO_VARS: C2RustUnnamed_21 = 9;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const ESPIPE: ::core::ffi::c_int = 29 as ::core::ffi::c_int;
pub const SOL_SOCKET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SO_TYPE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SO_LINGER: zend_long = 13 as zend_long;
pub const SO_RCVTIMEO_OLD: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const SO_SNDTIMEO_OLD: zend_long = 21 as zend_long;
pub const SO_BINDTODEVICE: zend_long = 25 as zend_long;
pub const SO_DETACH_FILTER: ::core::ffi::c_int = 27 as ::core::ffi::c_int;
pub const SO_PROTOCOL: ::core::ffi::c_int = 38 as ::core::ffi::c_int;
pub const SO_DOMAIN: ::core::ffi::c_int = 39 as ::core::ffi::c_int;
pub const SO_DETACH_BPF: ::core::ffi::c_int = SO_DETACH_FILTER;
pub const SO_ATTACH_REUSEPORT_CBPF: zend_long = 51 as zend_long;
pub const SO_MEMINFO: zend_long = 55 as zend_long;
pub const SO_RCVTIMEO: ::core::ffi::c_int = SO_RCVTIMEO_OLD;
pub const SO_SNDTIMEO: zend_long = SO_SNDTIMEO_OLD;
pub const BPF_LD: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BPF_RET: ::core::ffi::c_int = 0x6 as ::core::ffi::c_int;
pub const BPF_W: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BPF_ABS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as __uint16_t;
}
pub const __NFDBITS: ::core::ffi::c_int = 8 as ::core::ffi::c_int
    * ::core::mem::size_of::<__fd_mask>() as ::core::ffi::c_int;
pub const FD_SETSIZE: ::core::ffi::c_int = __FD_SETSIZE;
pub const INT64_MAX: i64 = i64::MAX;
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_NO_DYNAMIC_PROPERTIES: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 29 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
#[inline(always)]
unsafe extern "C" fn add_index_zval(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_index_update(
            (*arg).value.arr as *mut HashTable,
            index,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(
    mut zv: *mut zval,
    mut size: uint32_t,
) -> *mut zval {
    let mut arr: *mut zend_array = if 0 != 0 {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if zend_try_assign_typed_ref_arr(ref_0, arr) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zval>();
            }
            return &raw mut (*ref_0).val;
        }
        zv = &raw mut (*ref_0).val as *mut zval;
    }
    zval_ptr_safe_dtor(zv as *mut zval);
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return zv;
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num)
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num)
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || php_zend_type_core::ptr_is_present((*dest).is_null())
            && zend_str_has_nul_byte(*dest) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_path_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut or_object: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
            && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_object(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (php_zend_type_core::ptr_is_absent(ce.is_null())
            || (instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_resource(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 9 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info
        &= !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_ftruncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            }) as *mut zend_string;
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        len.wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_truncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_ftruncate(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ind(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) && zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
        if zval_get_type((*zv).value.zv) as ::core::ffi::c_int != IS_UNDEF {
            (*zv).value.zv
        } else {
            ::core::ptr::null_mut::<zval>()
        }
    } else {
        zv
    };
}
pub const __FD_SETSIZE: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_object_properties_size(
    mut ce: *mut zend_class_entry,
) -> size_t {
    return (::core::mem::size_of::<zval>() as size_t)
        .wrapping_mul(
            ((*ce).default_properties_count
                - (if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                    0 as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                })) as size_t,
        );
}
#[inline(always)]
unsafe extern "C" fn zend_object_alloc(
    mut obj_size: size_t,
    mut ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    let mut obj: *mut ::core::ffi::c_void = if 0 != 0 {
        if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 8 as size_t {
            _emalloc_8()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 16 as size_t
        {
            _emalloc_16()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 24 as size_t
        {
            _emalloc_24()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 32 as size_t
        {
            _emalloc_32()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 40 as size_t
        {
            _emalloc_40()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 48 as size_t
        {
            _emalloc_48()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 56 as size_t
        {
            _emalloc_56()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 64 as size_t
        {
            _emalloc_64()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 80 as size_t
        {
            _emalloc_80()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 96 as size_t
        {
            _emalloc_96()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 112 as size_t
        {
            _emalloc_112()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 128 as size_t
        {
            _emalloc_128()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 160 as size_t
        {
            _emalloc_160()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 192 as size_t
        {
            _emalloc_192()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 224 as size_t
        {
            _emalloc_224()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 256 as size_t
        {
            _emalloc_256()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 320 as size_t
        {
            _emalloc_320()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 384 as size_t
        {
            _emalloc_384()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 448 as size_t
        {
            _emalloc_448()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 512 as size_t
        {
            _emalloc_512()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 640 as size_t
        {
            _emalloc_640()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 768 as size_t
        {
            _emalloc_768()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 896 as size_t
        {
            _emalloc_896()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(obj_size.wrapping_add(zend_object_properties_size(ce)))
        } else {
            _emalloc_huge(obj_size.wrapping_add(zend_object_properties_size(ce)))
        }
    } else {
        _emalloc(obj_size.wrapping_add(zend_object_properties_size(ce)))
    };
    memset(
        obj,
        0 as ::core::ffi::c_int,
        obj_size.wrapping_sub(::core::mem::size_of::<zend_object>() as size_t),
    );
    return obj;
}
pub const PF_UNSPEC: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const PF_INET: ::core::ffi::c_int = 2;
pub const PF_INET6: ::core::ffi::c_int = 10;
pub const PF_PACKET: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const AF_UNSPEC: ::core::ffi::c_int = PF_UNSPEC;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
pub const AF_PACKET: ::core::ffi::c_int = PF_PACKET;
pub const SOMAXCONN: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const INET6_ADDRSTRLEN: ::core::ffi::c_int = 46 as ::core::ffi::c_int;
pub const IP_MULTICAST_IF: zend_long = 32 as zend_long;
pub const O_NONBLOCK: ::core::ffi::c_int = 0o4000 as ::core::ffi::c_int;
pub const F_GETFL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[no_mangle]
pub static mut sockets_globals: zend_sockets_globals = _zend_sockets_globals {
    last_error: 0,
    strerror_buf: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
};
#[no_mangle]
pub static mut socket_ce: *mut zend_class_entry = ::core::ptr::null::<zend_class_entry>()
    as *mut zend_class_entry;
static mut socket_object_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
unsafe extern "C" fn socket_create_object(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut php_socket = zend_object_alloc(
        ::core::mem::size_of::<php_socket>() as size_t,
        class_type,
    ) as *mut php_socket;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    (*intern).bsd_socket = -(1 as ::core::ffi::c_int) as PHP_SOCKET;
    (*intern).type_0 = PF_UNSPEC;
    (*intern).error = 0 as ::core::ffi::c_int;
    (*intern).blocking = 1 as ::core::ffi::c_int;
    (*intern).zstream.u1.type_info = IS_UNDEF as uint32_t;
    return &raw mut (*intern).std;
}
unsafe extern "C" fn socket_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct Socket, use socket_create() instead\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn socket_free_obj(mut object: *mut zend_object) {
    let mut socket_0: *mut php_socket = socket_from_obj(object);
    if zval_get_type(&raw mut (*socket_0).zstream) as ::core::ffi::c_int == IS_UNDEF {
        if !((*socket_0).bsd_socket < 0 as ::core::ffi::c_int) {
            close((*socket_0).bsd_socket as ::core::ffi::c_int);
        }
    } else {
        zval_ptr_dtor(&raw mut (*socket_0).zstream);
    }
    zend_object_std_dtor(&raw mut (*socket_0).std);
}
unsafe extern "C" fn socket_get_gc(
    mut object: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut socket_0: *mut php_socket = socket_from_obj(object);
    *table = &raw mut (*socket_0).zstream;
    *n = 1 as ::core::ffi::c_int;
    return zend_std_get_properties(object);
}
#[no_mangle]
pub static mut address_info_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut address_info_object_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
#[inline]
unsafe extern "C" fn address_info_from_obj(
    mut obj: *mut zend_object,
) -> *mut php_addrinfo {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(48 as ::core::ffi::c_ulong as isize)) as *mut php_addrinfo;
}
unsafe extern "C" fn address_info_create_object(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut php_addrinfo = zend_object_alloc(
        ::core::mem::size_of::<php_addrinfo>() as size_t,
        class_type,
    ) as *mut php_addrinfo;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    return &raw mut (*intern).std;
}
unsafe extern "C" fn address_info_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct AddressInfo, use socket_addrinfo_lookup() instead\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn address_info_free_obj(mut object: *mut zend_object) {
    let mut address_info: *mut php_addrinfo = address_info_from_obj(object);
    if php_zend_type_core::ptr_is_present((*address_info).addrinfo.ai_canonname.is_null()) {
        _efree((*address_info).addrinfo.ai_canonname as *mut ::core::ffi::c_void);
    }
    _efree((*address_info).addrinfo.ai_addr as *mut ::core::ffi::c_void);
    zend_object_std_dtor(&raw mut (*address_info).std);
}
#[no_mangle]
pub static mut sockets_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"sockets\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_sockets
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_sockets
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: Some(
            zm_deactivate_sockets
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        info_func: Some(
            zm_info_sockets as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_SOCKETS_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_sockets_globals>() as size_t,
        globals_ptr: &raw const sockets_globals as *mut zend_sockets_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_sockets_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_sockets
                    as unsafe extern "C" fn(*mut zend_sockets_globals) -> (),
            ),
        ),
        globals_dtor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_sockets_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_dtor_sockets
                    as unsafe extern "C" fn(*mut zend_sockets_globals) -> (),
            ),
        ),
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn php_open_listen_sock(
    mut sock: *mut php_socket,
    mut port: ::core::ffi::c_ushort,
    mut backlog: ::core::ffi::c_int,
) -> bool {
    let mut la: sockaddr_in = sockaddr_in {
        sin_family: 0 as sa_family_t,
        sin_port: 0,
        sin_addr: in_addr { s_addr: 0 },
        sin_zero: [0; 8],
    };
    let mut hp: *mut hostent = ::core::ptr::null_mut::<hostent>();
    hp = php_network_gethostbyname(
        b"0.0.0.0\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(hp.is_null()) {
        return 0 as ::core::ffi::c_int != 0;
    }
    memcpy(
        &raw mut la.sin_addr as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        *(*hp).h_addr_list.offset(0 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_void,
        (*hp).h_length as size_t,
    );
    la.sin_family = (*hp).h_addrtype as sa_family_t;
    la.sin_port = __bswap_16(port as __uint16_t) as in_port_t;
    (*sock).bsd_socket = socket(
        PF_INET,
        SOCK_STREAM as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ) as PHP_SOCKET;
    (*sock).blocking = 1 as ::core::ffi::c_int;
    if (*sock).bsd_socket < 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to create listening socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    (*sock).type_0 = PF_INET;
    if bind(
        (*sock).bsd_socket as ::core::ffi::c_int,
        __CONST_SOCKADDR_ARG {
            __sockaddr__: &raw mut la as *mut sockaddr,
        },
        ::core::mem::size_of::<sockaddr_in>() as socklen_t,
    ) != 0 as ::core::ffi::c_int
    {
        let mut _err_0: ::core::ffi::c_int = *__errno_location();
        (*sock).error = _err_0;
        sockets_globals.last_error = _err_0;
        if _err_0 != EAGAIN && _err_0 != EWOULDBLOCK && _err_0 != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to bind to given address\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err_0,
                sockets_strerror(_err_0),
            );
        }
        close((*sock).bsd_socket as ::core::ffi::c_int);
        return 0 as ::core::ffi::c_int != 0;
    }
    if listen((*sock).bsd_socket as ::core::ffi::c_int, backlog)
        != 0 as ::core::ffi::c_int
    {
        let mut _err_1: ::core::ffi::c_int = *__errno_location();
        (*sock).error = _err_1;
        sockets_globals.last_error = _err_1;
        if _err_1 != EAGAIN && _err_1 != EWOULDBLOCK && _err_1 != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to listen on socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err_1,
                sockets_strerror(_err_1),
            );
        }
        close((*sock).bsd_socket as ::core::ffi::c_int);
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn php_accept_connect(
    mut in_sock: *mut php_socket,
    mut out_sock: *mut php_socket,
    mut la: *mut sockaddr,
    mut la_len: *mut socklen_t,
) -> bool {
    let mut flags: ::core::ffi::c_int = SOCK_CLOEXEC as ::core::ffi::c_int;
    if php_zend_type_core::value_is_zero((*in_sock).blocking) {
        flags |= SOCK_NONBLOCK as ::core::ffi::c_int;
    }
    (*out_sock).bsd_socket = accept4(
        (*in_sock).bsd_socket as ::core::ffi::c_int,
        __SOCKADDR_ARG { __sockaddr__: la },
        la_len,
        flags,
    ) as PHP_SOCKET;
    if (*out_sock).bsd_socket < 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*out_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to accept incoming connection\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    (*out_sock).blocking = (*in_sock).blocking;
    (*out_sock).error = 0 as ::core::ffi::c_int;
    (*out_sock).type_0 = (*la).sa_family as ::core::ffi::c_int;
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn php_read(
    mut sock: *mut php_socket,
    mut buf: *mut ::core::ffi::c_void,
    mut maxlen: size_t,
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut m: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut n: size_t = 0 as size_t;
    let mut no_read: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut nonblock: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut t: *mut ::core::ffi::c_char = buf as *mut ::core::ffi::c_char;
    m = fcntl((*sock).bsd_socket as ::core::ffi::c_int, F_GETFL);
    if m < 0 as ::core::ffi::c_int {
        return m;
    }
    nonblock = m & O_NONBLOCK;
    m = 0 as ::core::ffi::c_int;
    *__errno_location() = 0 as ::core::ffi::c_int;
    *t = '\0' as i32 as ::core::ffi::c_char;
    while *t as ::core::ffi::c_int != '\n' as i32
        && *t as ::core::ffi::c_int != '\r' as i32 && n < maxlen
    {
        if m > 0 as ::core::ffi::c_int {
            t = t.offset(1);
            n = n.wrapping_add(1);
        } else if m == 0 as ::core::ffi::c_int {
            no_read += 1;
            if php_zend_type_core::value_is_nonzero(nonblock) && no_read >= 2 as ::core::ffi::c_int {
                return n as ::core::ffi::c_int;
            }
            if no_read > 200 as ::core::ffi::c_int {
                *__errno_location() = 104 as ::core::ffi::c_int;
                return -(1 as ::core::ffi::c_int);
            }
        }
        if n < maxlen {
            m = recv(
                (*sock).bsd_socket as ::core::ffi::c_int,
                t as *mut ::core::ffi::c_void,
                1 as size_t,
                flags,
            ) as ::core::ffi::c_int;
        }
        if *__errno_location() != 0 as ::core::ffi::c_int
            && *__errno_location() != ESPIPE && *__errno_location() != EAGAIN
        {
            return -(1 as ::core::ffi::c_int);
        }
        *__errno_location() = 0 as ::core::ffi::c_int;
    }
    if n < maxlen {
        n = n.wrapping_add(1);
    }
    return n as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn sockets_strerror(
    mut error: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut buf: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if error < -(10000 as ::core::ffi::c_int) {
        if error == INT_MIN {
            error = 2147473648 as ::core::ffi::c_int;
        } else {
            error = -error - 10000 as ::core::ffi::c_int;
        }
        buf = hstrerror(error);
    } else {
        buf = strerror(error);
    }
    return (if php_zend_type_core::ptr_is_present(buf.is_null()) {
        buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    }) as *mut ::core::ffi::c_char;
}
pub unsafe extern "C" fn zm_globals_ctor_sockets(
    mut sockets_globals_0: *mut zend_sockets_globals,
) {
    (*sockets_globals_0).last_error = 0 as ::core::ffi::c_int;
    (*sockets_globals_0).strerror_buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn zm_globals_dtor_sockets(
    mut sockets_globals_0: *mut zend_sockets_globals,
) {}
pub unsafe extern "C" fn zm_startup_sockets(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    socket_ce = register_class_Socket();
    (*socket_ce).c2rust_unnamed_0.create_object = Some(
        socket_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*socket_ce).default_object_handlers = &raw mut socket_object_handlers;
    memcpy(
        &raw mut socket_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    socket_object_handlers.offset = 32 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    socket_object_handlers.free_obj = Some(
        socket_free_obj as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    socket_object_handlers.get_constructor = Some(
        socket_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    socket_object_handlers.clone_obj = None;
    socket_object_handlers.get_gc = Some(
        socket_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    socket_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    address_info_ce = register_class_AddressInfo();
    (*address_info_ce).c2rust_unnamed_0.create_object = Some(
        address_info_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*address_info_ce).default_object_handlers = &raw mut address_info_object_handlers;
    memcpy(
        &raw mut address_info_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    address_info_object_handlers.offset = 48 as ::core::ffi::c_ulong
        as ::core::ffi::c_int;
    address_info_object_handlers.free_obj = Some(
        address_info_free_obj as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    address_info_object_handlers.get_constructor = Some(
        address_info_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    address_info_object_handlers.clone_obj = None;
    address_info_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    register_sockets_symbols(module_number);
    php_socket_sendrecvmsg_init(type_0, module_number);
    return SUCCESS;
}
unsafe extern "C" fn zm_shutdown_sockets(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    php_socket_sendrecvmsg_shutdown(type_0, module_number);
    return SUCCESS;
}
unsafe extern "C" fn zm_info_sockets(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Sockets Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
}
pub unsafe extern "C" fn zm_deactivate_sockets(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if php_zend_type_core::ptr_is_present(sockets_globals.strerror_buf.is_null()) {
        _efree(sockets_globals.strerror_buf as *mut ::core::ffi::c_void);
        sockets_globals.strerror_buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    sockets_globals.last_error = 0 as ::core::ffi::c_int;
    return SUCCESS;
}
unsafe extern "C" fn php_sock_array_to_fd_set(
    mut arg_num: uint32_t,
    mut sock_array: *mut zval,
    mut fds: *mut fd_set,
    mut max_fd: *mut PHP_SOCKET,
) -> ::core::ffi::c_int {
    let mut element: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zval_get_type(sock_array) as ::core::ffi::c_int != IS_ARRAY {
        return 0 as ::core::ffi::c_int;
    }
    let mut __ht: *const HashTable = (*sock_array).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            element = _z;
            if (zval_get_type(element) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                element = &raw mut (*(*element).value.ref_0).val as *mut zval;
            }
            if zval_get_type(element) as ::core::ffi::c_int != IS_OBJECT
                || (*(*element).value.obj).ce != socket_ce
            {
                zend_argument_type_error(
                    arg_num,
                    b"must only have elements of type Socket, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    zend_zval_value_name(element),
                );
                return -(1 as ::core::ffi::c_int);
            }
            php_sock = socket_from_obj((*element).value.obj as *mut zend_object);
            if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
                zend_argument_type_error(
                    arg_num,
                    b"contains a closed socket\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*php_sock).bsd_socket < FD_SETSIZE {
                (*fds)
                    .fds_bits[((*php_sock).bsd_socket as ::core::ffi::c_int / __NFDBITS)
                    as usize]
                    |= ((1 as ::core::ffi::c_ulong)
                        << (*php_sock).bsd_socket as ::core::ffi::c_int % __NFDBITS)
                        as __fd_mask;
            }
            if (*php_sock).bsd_socket > *max_fd {
                *max_fd = (*php_sock).bsd_socket;
            }
            num += 1;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return num;
}
unsafe extern "C" fn php_sock_array_from_fd_set(
    mut sock_array: *mut zval,
    mut fds: *mut fd_set,
) {
    let mut element: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dest_element: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut new_hash: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut num_key: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut new_hash;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut __ht: *const HashTable = (*sock_array).value.arr;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while php_zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z_0;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z_0 = __z_0.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z_0 as *mut Bucket;
            __z_0 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            num_key = __h;
            key = __key;
            element = _z;
            if (zval_get_type(element) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                element = &raw mut (*(*element).value.ref_0).val as *mut zval;
            }
            php_sock = socket_from_obj((*element).value.obj as *mut zend_object);
            if (*php_sock).bsd_socket < FD_SETSIZE
                && (*fds)
                    .fds_bits[((*php_sock).bsd_socket as ::core::ffi::c_int / __NFDBITS)
                    as usize]
                    & ((1 as ::core::ffi::c_ulong)
                        << (*php_sock).bsd_socket as ::core::ffi::c_int % __NFDBITS)
                        as __fd_mask != 0 as __fd_mask
            {
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    dest_element = zend_hash_add(
                        new_hash.value.arr as *mut HashTable,
                        key as *mut zend_string,
                        element as *mut zval,
                    ) as *mut zval;
                } else {
                    dest_element = zend_hash_index_update(
                        new_hash.value.arr as *mut HashTable,
                        num_key,
                        element as *mut zval,
                    ) as *mut zval;
                }
                if php_zend_type_core::ptr_is_present(dest_element.is_null()) {
                    zval_addref_p(dest_element as *mut zval);
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    zval_ptr_dtor(sock_array as *mut zval);
    let mut _z1: *mut zval = sock_array;
    let mut _z2: *const zval = &raw mut new_hash;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_select(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut r_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut w_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut e_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut tv_p: *mut timeval = ::core::ptr::null_mut::<timeval>();
    let mut rfds: fd_set = fd_set { fds_bits: [0; 16] };
    let mut wfds: fd_set = fd_set { fds_bits: [0; 16] };
    let mut efds: fd_set = fd_set { fds_bits: [0; 16] };
    let mut max_fd: PHP_SOCKET = 0 as PHP_SOCKET;
    let mut retval: ::core::ffi::c_int = 0;
    let mut max_set_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sec: zend_long = 0;
    let mut usec: zend_long = 0 as zend_long;
    let mut sec_is_null: bool = 0 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 4 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_158: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_158 = 10253503901371725554;
            } else {
                current_block_158 = 18317007320854588510;
            }
        } else {
            current_block_158 = 18317007320854588510;
        }
        match current_block_158 {
            10253503901371725554 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if (zval_get_type(_arg) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    _arg = &raw mut (*(*_arg).value.ref_0).val as *mut zval;
                }
                if !zend_parse_arg_array(
                    _arg,
                    &raw mut r_array,
                    1 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_158 = 10253503901371725554;
                        } else {
                            current_block_158 = 5141539773904409130;
                        }
                    } else {
                        current_block_158 = 5141539773904409130;
                    }
                    match current_block_158 {
                        10253503901371725554 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if (zval_get_type(_arg) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                _arg = &raw mut (*(*_arg).value.ref_0).val as *mut zval;
                            }
                            if !zend_parse_arg_array(
                                _arg,
                                &raw mut w_array,
                                1 as ::core::ffi::c_int != 0,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_158 = 10253503901371725554;
                                    } else {
                                        current_block_158 = 16108440464692313034;
                                    }
                                } else {
                                    current_block_158 = 16108440464692313034;
                                }
                                match current_block_158 {
                                    10253503901371725554 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if (zval_get_type(_arg) as ::core::ffi::c_int
                                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0
                                        {
                                            _arg = &raw mut (*(*_arg).value.ref_0).val as *mut zval;
                                        }
                                        if !zend_parse_arg_array(
                                            _arg,
                                            &raw mut e_array,
                                            1 as ::core::ffi::c_int != 0,
                                            0 as ::core::ffi::c_int != 0,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block_158 = 10253503901371725554;
                                                } else {
                                                    current_block_158 = 4983594971376015098;
                                                }
                                            } else {
                                                current_block_158 = 4983594971376015098;
                                            }
                                            match current_block_158 {
                                                10253503901371725554 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut sec,
                                                        &raw mut sec_is_null,
                                                        1 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                    {
                                                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                            Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        }) as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _optional = 1 as ::core::ffi::c_int != 0;
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args) as ::core::ffi::c_int
                                                                as ::core::ffi::c_long != 0
                                                            {
                                                                current_block_158 = 10253503901371725554;
                                                            } else {
                                                                current_block_158 = 7293850626974290116;
                                                            }
                                                        } else {
                                                            current_block_158 = 7293850626974290116;
                                                        }
                                                        match current_block_158 {
                                                            10253503901371725554 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_long(
                                                                    _arg,
                                                                    &raw mut usec,
                                                                    &raw mut _dummy,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                    _i,
                                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                {
                                                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                    } else {
                                                                        Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                    }) as zend_expected_type;
                                                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __i: ::core::ffi::c_uint = 0;
    let mut __arr_4: *mut fd_set = &raw mut rfds;
    __i = 0 as ::core::ffi::c_uint;
    while (__i as usize)
        < (::core::mem::size_of::<fd_set>() as usize)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as usize)
    {
        (*__arr_4).fds_bits[__i as usize] = 0 as __fd_mask;
        __i = __i.wrapping_add(1);
    }
    let mut __i_0: ::core::ffi::c_uint = 0;
    let mut __arr_5: *mut fd_set = &raw mut wfds;
    __i_0 = 0 as ::core::ffi::c_uint;
    while (__i_0 as usize)
        < (::core::mem::size_of::<fd_set>() as usize)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as usize)
    {
        (*__arr_5).fds_bits[__i_0 as usize] = 0 as __fd_mask;
        __i_0 = __i_0.wrapping_add(1);
    }
    let mut __i_1: ::core::ffi::c_uint = 0;
    let mut __arr_6: *mut fd_set = &raw mut efds;
    __i_1 = 0 as ::core::ffi::c_uint;
    while (__i_1 as usize)
        < (::core::mem::size_of::<fd_set>() as usize)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as usize)
    {
        (*__arr_6).fds_bits[__i_1 as usize] = 0 as __fd_mask;
        __i_1 = __i_1.wrapping_add(1);
    }
    if php_zend_type_core::ptr_is_present(r_array.is_null()) {
        retval = php_sock_array_to_fd_set(
            1 as uint32_t,
            r_array,
            &raw mut rfds,
            &raw mut max_fd,
        );
        if retval == -(1 as ::core::ffi::c_int) {
            return;
        }
        if retval > max_set_count {
            max_set_count = retval;
        }
    }
    if php_zend_type_core::ptr_is_present(w_array.is_null()) {
        retval = php_sock_array_to_fd_set(
            2 as uint32_t,
            w_array,
            &raw mut wfds,
            &raw mut max_fd,
        );
        if retval == -(1 as ::core::ffi::c_int) {
            return;
        }
        if retval > max_set_count {
            max_set_count = retval;
        }
    }
    if php_zend_type_core::ptr_is_present(e_array.is_null()) {
        retval = php_sock_array_to_fd_set(
            3 as uint32_t,
            e_array,
            &raw mut efds,
            &raw mut max_fd,
        );
        if retval == -(1 as ::core::ffi::c_int) {
            return;
        }
        if retval > max_set_count {
            max_set_count = retval;
        }
    }
    if php_zend_type_core::value_is_zero(max_set_count) {
        zend_value_error(
            b"socket_select(): At least one array argument must be passed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !_php_check_fd_setsize(&raw mut max_fd, max_set_count) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !sec_is_null {
        if usec > 999999 as zend_long {
            tv.tv_sec = (sec + usec / 1000000 as zend_long) as __time_t;
            tv.tv_usec = (usec % 1000000 as zend_long) as __suseconds_t;
        } else {
            tv.tv_sec = sec as __time_t;
            tv.tv_usec = usec as __suseconds_t;
        }
        tv_p = &raw mut tv;
    }
    retval = select(
        max_fd as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
        &raw mut rfds,
        &raw mut wfds,
        &raw mut efds,
        tv_p,
    );
    if retval == -(1 as ::core::ffi::c_int) {
        sockets_globals.last_error = *__errno_location();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to select [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
            *__errno_location(),
            sockets_strerror(*__errno_location()),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(r_array.is_null()) {
        php_sock_array_from_fd_set(r_array, &raw mut rfds);
    }
    if php_zend_type_core::ptr_is_present(w_array.is_null()) {
        php_sock_array_from_fd_set(w_array, &raw mut wfds);
    }
    if php_zend_type_core::ptr_is_present(e_array.is_null()) {
        php_sock_array_from_fd_set(e_array, &raw mut efds);
    }
    let mut __z_4: *mut zval = return_value;
    (*__z_4).value.lval = retval as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_create_listen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut port: zend_long = 0;
    let mut backlog: zend_long = SOMAXCONN as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 8834769789432328951;
            } else {
                current_block_71 = 13797916685926291137;
            }
        } else {
            current_block_71 = 13797916685926291137;
        }
        match current_block_71 {
            8834769789432328951 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut port,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_71 = 8834769789432328951;
                        } else {
                            current_block_71 = 13460095289871124136;
                        }
                    } else {
                        current_block_71 = 13460095289871124136;
                    }
                    match current_block_71 {
                        8834769789432328951 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut backlog,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_negative(port) || port > USHRT_MAX as zend_long {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be between 0 and %u\0" as *const u8 as *const ::core::ffi::c_char,
            USHRT_MAX,
        );
        return;
    }
    object_init_ex(return_value, socket_ce);
    php_sock = socket_from_obj((*return_value).value.obj as *mut zend_object);
    if !php_open_listen_sock(
        php_sock,
        port as ::core::ffi::c_ushort,
        backlog as ::core::ffi::c_int,
    ) {
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*php_sock).error = 0 as ::core::ffi::c_int;
    (*php_sock).blocking = 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_accept(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut new_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut sa: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut php_sa_len: socklen_t = ::core::mem::size_of::<php_sockaddr_storage>()
        as socklen_t;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 3689906465960840878;
            } else {
                current_block_43 = 12147880666119273379;
            }
        } else {
            current_block_43 = 12147880666119273379;
        }
        match current_block_43 {
            3689906465960840878 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, socket_ce);
    new_sock = socket_from_obj((*return_value).value.obj as *mut zend_object);
    if !php_accept_connect(
        php_sock,
        new_sock,
        &raw mut sa as *mut sockaddr,
        &raw mut php_sa_len,
    ) {
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_set_nonblock(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 16738040538446813684;
            } else {
                current_block_43 = 13797916685926291137;
            }
        } else {
            current_block_43 = 13797916685926291137;
        }
        match current_block_43 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if !(zval_get_type(&raw mut (*php_sock).zstream) as ::core::ffi::c_int == IS_UNDEF) {
        let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        stream = zend_fetch_resource2_ex(
            &raw mut (*php_sock).zstream,
            ::core::ptr::null::<::core::ffi::c_char>(),
            php_file_le_stream(),
            php_file_le_pstream(),
        ) as *mut php_stream;
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            if _php_stream_set_option(
                stream,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ) != -(1 as ::core::ffi::c_int)
            {
                (*php_sock).blocking = 0 as ::core::ffi::c_int;
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            }
        }
    }
    if php_set_sock_blocking(
        (*php_sock).bsd_socket as php_socket_t,
        0 as ::core::ffi::c_int != 0,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        (*php_sock).blocking = 0 as ::core::ffi::c_int;
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to set nonblocking mode\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_set_block(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 16738040538446813684;
            } else {
                current_block_43 = 13797916685926291137;
            }
        } else {
            current_block_43 = 13797916685926291137;
        }
        match current_block_43 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if !(zval_get_type(&raw mut (*php_sock).zstream) as ::core::ffi::c_int == IS_UNDEF) {
        let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        stream = zend_fetch_resource2_ex(
            &raw mut (*php_sock).zstream,
            ::core::ptr::null::<::core::ffi::c_char>(),
            php_file_le_stream(),
            php_file_le_pstream(),
        ) as *mut php_stream;
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            if _php_stream_set_option(
                stream,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ) != -(1 as ::core::ffi::c_int)
            {
                (*php_sock).blocking = 1 as ::core::ffi::c_int;
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            }
        }
    }
    if php_set_sock_blocking(
        (*php_sock).bsd_socket as php_socket_t,
        1 as ::core::ffi::c_int != 0,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        (*php_sock).blocking = 1 as ::core::ffi::c_int;
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to set blocking mode\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_listen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut backlog: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_73: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_73 = 7318352876044315808;
            } else {
                current_block_73 = 26972500619410423;
            }
        } else {
            current_block_73 = 26972500619410423;
        }
        match current_block_73 {
            7318352876044315808 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_73 = 7318352876044315808;
                        } else {
                            current_block_73 = 13826291924415791078;
                        }
                    } else {
                        current_block_73 = 13826291924415791078;
                    }
                    match current_block_73 {
                        7318352876044315808 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut backlog,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if listen(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        backlog as ::core::ffi::c_int,
    ) != 0 as ::core::ffi::c_int
    {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to listen on socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_socket: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 16738040538446813684;
            } else {
                current_block_43 = 13797916685926291137;
            }
        } else {
            current_block_43 = 13797916685926291137;
        }
        match current_block_43 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_socket = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_socket).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if !(zval_get_type(&raw mut (*php_socket).zstream) as ::core::ffi::c_int == IS_UNDEF)
    {
        let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        stream = zend_fetch_resource2_ex(
            &raw mut (*php_socket).zstream,
            b"stream\0" as *const u8 as *const ::core::ffi::c_char,
            php_file_le_stream(),
            php_file_le_pstream(),
        ) as *mut php_stream;
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            _php_stream_free(
                stream,
                64 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int)
                    | (if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                        1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int
                            | 16 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    }),
            );
        }
    } else if !((*php_socket).bsd_socket < 0 as ::core::ffi::c_int) {
        close((*php_socket).bsd_socket as ::core::ffi::c_int);
    }
    zval_ptr_dtor(&raw mut (*php_socket).zstream);
    (*php_socket).zstream.u1.type_info = IS_UNDEF as uint32_t;
    (*php_socket).bsd_socket = -(1 as ::core::ffi::c_int) as PHP_SOCKET;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_write(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut retval: ::core::ffi::c_int = 0;
    let mut str_len: size_t = 0;
    let mut length: zend_long = 0 as zend_long;
    let mut length_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_102: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_102 = 2432552683059077439;
            } else {
                current_block_102 = 2668756484064249700;
            }
        } else {
            current_block_102 = 2668756484064249700;
        }
        match current_block_102 {
            2432552683059077439 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_102 = 2432552683059077439;
                        } else {
                            current_block_102 = 13281731871476506071;
                        }
                    } else {
                        current_block_102 = 13281731871476506071;
                    }
                    match current_block_102 {
                        2432552683059077439 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut str,
                                &raw mut str_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_102 = 2432552683059077439;
                                    } else {
                                        current_block_102 = 14648606000749551097;
                                    }
                                } else {
                                    current_block_102 = 14648606000749551097;
                                }
                                match current_block_102 {
                                    2432552683059077439 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut length,
                                            &raw mut length_is_null,
                                            1 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(length) {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if length_is_null {
        length = str_len as zend_long;
    }
    retval = write(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        str as *const ::core::ffi::c_void,
        if (length as size_t) < str_len { length as size_t } else { str_len },
    ) as ::core::ffi::c_int;
    if retval < 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to write to socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.lval = retval as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_read(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut tmpbuf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: ::core::ffi::c_int = 0;
    let mut length: zend_long = 0;
    let mut type_0: zend_long = PHP_BINARY_READ as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_102: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_102 = 5697748000427295508;
            } else {
                current_block_102 = 5601891728916014340;
            }
        } else {
            current_block_102 = 5601891728916014340;
        }
        match current_block_102 {
            5697748000427295508 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_102 = 5697748000427295508;
                        } else {
                            current_block_102 = 17747245473264231573;
                        }
                    } else {
                        current_block_102 = 17747245473264231573;
                    }
                    match current_block_102 {
                        5697748000427295508 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut length,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_102 = 5697748000427295508;
                                    } else {
                                        current_block_102 = 6002151390280567665;
                                    }
                                } else {
                                    current_block_102 = 6002151390280567665;
                                }
                                match current_block_102 {
                                    5697748000427295508 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut type_0,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonpositive(length) || length == ZEND_LONG_MAX as zend_long {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    tmpbuf = zend_string_alloc(length as size_t, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    if type_0 == PHP_NORMAL_READ as zend_long {
        retval = php_read(
            php_sock,
            &raw mut (*tmpbuf).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            length as size_t,
            0 as ::core::ffi::c_int,
        );
    } else {
        retval = recv(
            (*php_sock).bsd_socket as ::core::ffi::c_int,
            &raw mut (*tmpbuf).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            length as size_t,
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if retval == -(1 as ::core::ffi::c_int) {
        if *__errno_location() == EAGAIN {
            (*php_sock).error = *__errno_location();
            sockets_globals.last_error = *__errno_location();
        } else {
            let mut _err: ::core::ffi::c_int = *__errno_location();
            (*php_sock).error = _err;
            sockets_globals.last_error = _err;
            if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    b"unable to read from socket\0" as *const u8
                        as *const ::core::ffi::c_char,
                    _err,
                    sockets_strerror(_err),
                );
            }
        }
        zend_string_efree(tmpbuf as *mut zend_string);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else if php_zend_type_core::value_is_zero(retval) {
        zend_string_efree(tmpbuf as *mut zend_string);
        let mut __z_2: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_2).value.str_0 = __s as *mut zend_string;
        (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    tmpbuf = zend_string_truncate(
        tmpbuf as *mut zend_string,
        retval as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*tmpbuf).len = retval as size_t;
    *(&raw mut (*tmpbuf).val as *mut ::core::ffi::c_char)
        .offset((*tmpbuf).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    let mut __z_3: *mut zval = return_value;
    let mut __s_0: *mut zend_string = tmpbuf;
    (*__z_3).value.str_0 = __s_0 as *mut zend_string;
    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_getsockname(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut addr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut objint: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut sa_storage: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0 as sa_family_t,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut sa: *mut sockaddr = ::core::ptr::null_mut::<sockaddr>();
    let mut sin: *mut sockaddr_in = ::core::ptr::null_mut::<sockaddr_in>();
    let mut sin6: *mut sockaddr_in6 = ::core::ptr::null_mut::<sockaddr_in6>();
    let mut sll: *mut sockaddr_ll = ::core::ptr::null_mut::<sockaddr_ll>();
    let mut addrbuf: [::core::ffi::c_char; 46] = [0; 46];
    let mut s_un: *mut sockaddr_un = ::core::ptr::null_mut::<sockaddr_un>();
    let mut addr_string: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut salen: socklen_t = ::core::mem::size_of::<php_sockaddr_storage>()
        as socklen_t;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 2652804691515851435;
            } else {
                current_block_100 = 11298138898191919651;
            }
        } else {
            current_block_100 = 11298138898191919651;
        }
        match current_block_100 {
            2652804691515851435 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_100 = 2652804691515851435;
                        } else {
                            current_block_100 = 12829669402821218572;
                        }
                    } else {
                        current_block_100 = 12829669402821218572;
                    }
                    match current_block_100 {
                        2652804691515851435 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut addr,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_100 = 2652804691515851435;
                                } else {
                                    current_block_100 = 18383263831861166299;
                                }
                            } else {
                                current_block_100 = 18383263831861166299;
                            }
                            match current_block_100 {
                                2652804691515851435 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    zend_parse_arg_zval_deref(
                                        _arg,
                                        &raw mut objint,
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    sa = &raw mut sa_storage as *mut sockaddr;
    if getsockname(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        __SOCKADDR_ARG { __sockaddr__: sa },
        &raw mut salen,
    ) != 0 as ::core::ffi::c_int
    {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to retrieve socket name\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut ifrname: [::core::ffi::c_char; 16] = [0; 16];
    match (*sa).sa_family as ::core::ffi::c_int {
        AF_INET6 => {
            sin6 = sa as *mut sockaddr_in6;
            inet_ntop(
                AF_INET6,
                &raw mut (*sin6).sin6_addr as *const ::core::ffi::c_void,
                &raw mut addrbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
            );
            let mut current_block_150: u64;
            let mut _zv_2: *mut zval = addr;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_2) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_0: *mut zend_reference = (*_zv_2).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(
                        ref_0,
                        &raw mut addrbuf as *mut ::core::ffi::c_char,
                    );
                    current_block_150 = 8880031775101799352;
                } else {
                    _zv_2 = &raw mut (*ref_0).val as *mut zval;
                    current_block_150 = 939350892795860671;
                }
            } else {
                current_block_150 = 939350892795860671;
            }
            match current_block_150 {
                939350892795860671 => {
                    zval_ptr_safe_dtor(_zv_2 as *mut zval);
                    let mut _s: *const ::core::ffi::c_char = &raw mut addrbuf
                        as *mut ::core::ffi::c_char;
                    let mut __z_2: *mut zval = _zv_2;
                    let mut __s: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_2).value.str_0 = __s as *mut zend_string;
                    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            if php_zend_type_core::ptr_is_present(objint.is_null()) {
                let mut current_block_161: u64;
                let mut _zv_3: *mut zval = objint;
                if 1 as ::core::ffi::c_int != 0
                    || (zval_get_type(_zv_3) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    let mut ref_1: *mut zend_reference = (*_zv_3).value.ref_0;
                    if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zend_try_assign_typed_ref_long(
                            ref_1,
                            __bswap_16((*sin6).sin6_port as __uint16_t) as zend_long,
                        );
                        current_block_161 = 16580259026179177070;
                    } else {
                        _zv_3 = &raw mut (*ref_1).val as *mut zval;
                        current_block_161 = 7198204517578597543;
                    }
                } else {
                    current_block_161 = 7198204517578597543;
                }
                match current_block_161 {
                    7198204517578597543 => {
                        zval_ptr_safe_dtor(_zv_3 as *mut zval);
                        let mut __z_3: *mut zval = _zv_3;
                        (*__z_3).value.lval = __bswap_16((*sin6).sin6_port as __uint16_t)
                            as zend_long;
                        (*__z_3).u1.type_info = IS_LONG as uint32_t;
                    }
                    _ => {}
                }
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        AF_INET => {
            sin = sa as *mut sockaddr_in;
            addr_string = inet_ntop(
                AF_INET,
                &raw mut (*sin).sin_addr as *const ::core::ffi::c_void,
                &raw mut addrbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
            );
            let mut current_block_186: u64;
            let mut _zv_4: *mut zval = addr;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_4) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_2: *mut zend_reference = (*_zv_4).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_2).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(ref_2, addr_string);
                    current_block_186 = 1131197912709891142;
                } else {
                    _zv_4 = &raw mut (*ref_2).val as *mut zval;
                    current_block_186 = 6125050927267093382;
                }
            } else {
                current_block_186 = 6125050927267093382;
            }
            match current_block_186 {
                6125050927267093382 => {
                    zval_ptr_safe_dtor(_zv_4 as *mut zval);
                    let mut _s_0: *const ::core::ffi::c_char = addr_string;
                    let mut __z_4: *mut zval = _zv_4;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_4).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            if php_zend_type_core::ptr_is_present(objint.is_null()) {
                let mut current_block_197: u64;
                let mut _zv_5: *mut zval = objint;
                if 1 as ::core::ffi::c_int != 0
                    || (zval_get_type(_zv_5) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    let mut ref_3: *mut zend_reference = (*_zv_5).value.ref_0;
                    if php_zend_type_core::ptr_is_present((*ref_3).sources.ptr.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zend_try_assign_typed_ref_long(
                            ref_3,
                            __bswap_16((*sin).sin_port as __uint16_t) as zend_long,
                        );
                        current_block_197 = 4888879662720751705;
                    } else {
                        _zv_5 = &raw mut (*ref_3).val as *mut zval;
                        current_block_197 = 8190651249203672769;
                    }
                } else {
                    current_block_197 = 8190651249203672769;
                }
                match current_block_197 {
                    8190651249203672769 => {
                        zval_ptr_safe_dtor(_zv_5 as *mut zval);
                        let mut __z_5: *mut zval = _zv_5;
                        (*__z_5).value.lval = __bswap_16((*sin).sin_port as __uint16_t)
                            as zend_long;
                        (*__z_5).u1.type_info = IS_LONG as uint32_t;
                    }
                    _ => {}
                }
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        AF_UNIX => {
            s_un = sa as *mut sockaddr_un;
            let mut current_block_221: u64;
            let mut _zv_6: *mut zval = addr;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_6) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_4: *mut zend_reference = (*_zv_6).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_4).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(
                        ref_4,
                        &raw mut (*s_un).sun_path as *mut ::core::ffi::c_char,
                    );
                    current_block_221 = 15609529146834799275;
                } else {
                    _zv_6 = &raw mut (*ref_4).val as *mut zval;
                    current_block_221 = 17723783950272744135;
                }
            } else {
                current_block_221 = 17723783950272744135;
            }
            match current_block_221 {
                17723783950272744135 => {
                    zval_ptr_safe_dtor(_zv_6 as *mut zval);
                    let mut _s_1: *const ::core::ffi::c_char = &raw mut (*s_un).sun_path
                        as *mut ::core::ffi::c_char;
                    let mut __z_6: *mut zval = _zv_6;
                    let mut __s_1: *mut zend_string = zend_string_init(
                        _s_1,
                        strlen(_s_1),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_6).value.str_0 = __s_1 as *mut zend_string;
                    (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        AF_PACKET => {
            sll = sa as *mut sockaddr_ll;
            ifrname = [0; 16];
            if if_indextoname(
                    (*sll).sll_ifindex as ::core::ffi::c_uint,
                    &raw mut ifrname as *mut ::core::ffi::c_char,
                )
                .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"invalid interface index\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            let mut current_block_251: u64;
            let mut _zv_7: *mut zval = addr;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_7) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_5: *mut zend_reference = (*_zv_7).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_5).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(
                        ref_5,
                        &raw mut ifrname as *mut ::core::ffi::c_char,
                    );
                    current_block_251 = 13291976673896753943;
                } else {
                    _zv_7 = &raw mut (*ref_5).val as *mut zval;
                    current_block_251 = 651423095317721733;
                }
            } else {
                current_block_251 = 651423095317721733;
            }
            match current_block_251 {
                651423095317721733 => {
                    zval_ptr_safe_dtor(_zv_7 as *mut zval);
                    let mut _s_2: *const ::core::ffi::c_char = &raw mut ifrname
                        as *mut ::core::ffi::c_char;
                    let mut __z_7: *mut zval = _zv_7;
                    let mut __s_2: *mut zend_string = zend_string_init(
                        _s_2,
                        strlen(_s_2),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_7).value.str_0 = __s_2 as *mut zend_string;
                    (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            if php_zend_type_core::ptr_is_present(objint.is_null()) {
                let mut current_block_262: u64;
                let mut _zv_8: *mut zval = objint;
                if 1 as ::core::ffi::c_int != 0
                    || (zval_get_type(_zv_8) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    let mut ref_6: *mut zend_reference = (*_zv_8).value.ref_0;
                    if php_zend_type_core::ptr_is_present((*ref_6).sources.ptr.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zend_try_assign_typed_ref_long(
                            ref_6,
                            (*sll).sll_ifindex as zend_long,
                        );
                        current_block_262 = 11603475171617447446;
                    } else {
                        _zv_8 = &raw mut (*ref_6).val as *mut zval;
                        current_block_262 = 5323028055506826224;
                    }
                } else {
                    current_block_262 = 5323028055506826224;
                }
                match current_block_262 {
                    5323028055506826224 => {
                        zval_ptr_safe_dtor(_zv_8 as *mut zval);
                        let mut __z_8: *mut zval = _zv_8;
                        (*__z_8).value.lval = (*sll).sll_ifindex as zend_long;
                        (*__z_8).u1.type_info = IS_LONG as uint32_t;
                    }
                    _ => {}
                }
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        _ => {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be one of AF_UNIX, AF_PACKET, AF_INET, or AF_INET6\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_getpeername(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg2: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg3: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut sa_storage: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0 as sa_family_t,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut sa: *mut sockaddr = ::core::ptr::null_mut::<sockaddr>();
    let mut sin: *mut sockaddr_in = ::core::ptr::null_mut::<sockaddr_in>();
    let mut sin6: *mut sockaddr_in6 = ::core::ptr::null_mut::<sockaddr_in6>();
    let mut addrbuf: [::core::ffi::c_char; 46] = [0; 46];
    let mut s_un: *mut sockaddr_un = ::core::ptr::null_mut::<sockaddr_un>();
    let mut addr_string: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut salen: socklen_t = ::core::mem::size_of::<php_sockaddr_storage>()
        as socklen_t;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 14851765859726653900;
            } else {
                current_block_100 = 5634871135123216486;
            }
        } else {
            current_block_100 = 5634871135123216486;
        }
        match current_block_100 {
            14851765859726653900 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_100 = 14851765859726653900;
                        } else {
                            current_block_100 = 17233182392562552756;
                        }
                    } else {
                        current_block_100 = 17233182392562552756;
                    }
                    match current_block_100 {
                        14851765859726653900 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut arg2,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_100 = 14851765859726653900;
                                } else {
                                    current_block_100 = 6002151390280567665;
                                }
                            } else {
                                current_block_100 = 6002151390280567665;
                            }
                            match current_block_100 {
                                14851765859726653900 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    zend_parse_arg_zval_deref(
                                        _arg,
                                        &raw mut arg3,
                                        0 as ::core::ffi::c_int != 0,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    sa = &raw mut sa_storage as *mut sockaddr;
    if getpeername(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        __SOCKADDR_ARG { __sockaddr__: sa },
        &raw mut salen,
    ) < 0 as ::core::ffi::c_int
    {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to retrieve peer name\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    match (*sa).sa_family as ::core::ffi::c_int {
        AF_INET6 => {
            sin6 = sa as *mut sockaddr_in6;
            inet_ntop(
                AF_INET6,
                &raw mut (*sin6).sin6_addr as *const ::core::ffi::c_void,
                &raw mut addrbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
            );
            let mut current_block_150: u64;
            let mut _zv_2: *mut zval = arg2;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_2) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_0: *mut zend_reference = (*_zv_2).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(
                        ref_0,
                        &raw mut addrbuf as *mut ::core::ffi::c_char,
                    );
                    current_block_150 = 10783567741412653655;
                } else {
                    _zv_2 = &raw mut (*ref_0).val as *mut zval;
                    current_block_150 = 16974974966130203269;
                }
            } else {
                current_block_150 = 16974974966130203269;
            }
            match current_block_150 {
                16974974966130203269 => {
                    zval_ptr_safe_dtor(_zv_2 as *mut zval);
                    let mut _s: *const ::core::ffi::c_char = &raw mut addrbuf
                        as *mut ::core::ffi::c_char;
                    let mut __z_2: *mut zval = _zv_2;
                    let mut __s: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_2).value.str_0 = __s as *mut zend_string;
                    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            if php_zend_type_core::ptr_is_present(arg3.is_null()) {
                let mut current_block_161: u64;
                let mut _zv_3: *mut zval = arg3;
                if 1 as ::core::ffi::c_int != 0
                    || (zval_get_type(_zv_3) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    let mut ref_1: *mut zend_reference = (*_zv_3).value.ref_0;
                    if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zend_try_assign_typed_ref_long(
                            ref_1,
                            __bswap_16((*sin6).sin6_port as __uint16_t) as zend_long,
                        );
                        current_block_161 = 3990161529967994542;
                    } else {
                        _zv_3 = &raw mut (*ref_1).val as *mut zval;
                        current_block_161 = 15893259297948756593;
                    }
                } else {
                    current_block_161 = 15893259297948756593;
                }
                match current_block_161 {
                    15893259297948756593 => {
                        zval_ptr_safe_dtor(_zv_3 as *mut zval);
                        let mut __z_3: *mut zval = _zv_3;
                        (*__z_3).value.lval = __bswap_16((*sin6).sin6_port as __uint16_t)
                            as zend_long;
                        (*__z_3).u1.type_info = IS_LONG as uint32_t;
                    }
                    _ => {}
                }
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        AF_INET => {
            sin = sa as *mut sockaddr_in;
            addr_string = inet_ntop(
                AF_INET,
                &raw mut (*sin).sin_addr as *const ::core::ffi::c_void,
                &raw mut addrbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
            );
            let mut current_block_186: u64;
            let mut _zv_4: *mut zval = arg2;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_4) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_2: *mut zend_reference = (*_zv_4).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_2).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(ref_2, addr_string);
                    current_block_186 = 3620302738604709257;
                } else {
                    _zv_4 = &raw mut (*ref_2).val as *mut zval;
                    current_block_186 = 857031028540284188;
                }
            } else {
                current_block_186 = 857031028540284188;
            }
            match current_block_186 {
                857031028540284188 => {
                    zval_ptr_safe_dtor(_zv_4 as *mut zval);
                    let mut _s_0: *const ::core::ffi::c_char = addr_string;
                    let mut __z_4: *mut zval = _zv_4;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_4).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            if php_zend_type_core::ptr_is_present(arg3.is_null()) {
                let mut current_block_197: u64;
                let mut _zv_5: *mut zval = arg3;
                if 1 as ::core::ffi::c_int != 0
                    || (zval_get_type(_zv_5) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                {
                    let mut ref_3: *mut zend_reference = (*_zv_5).value.ref_0;
                    if php_zend_type_core::ptr_is_present((*ref_3).sources.ptr.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zend_try_assign_typed_ref_long(
                            ref_3,
                            __bswap_16((*sin).sin_port as __uint16_t) as zend_long,
                        );
                        current_block_197 = 16490726044247847113;
                    } else {
                        _zv_5 = &raw mut (*ref_3).val as *mut zval;
                        current_block_197 = 3166194604430448652;
                    }
                } else {
                    current_block_197 = 3166194604430448652;
                }
                match current_block_197 {
                    3166194604430448652 => {
                        zval_ptr_safe_dtor(_zv_5 as *mut zval);
                        let mut __z_5: *mut zval = _zv_5;
                        (*__z_5).value.lval = __bswap_16((*sin).sin_port as __uint16_t)
                            as zend_long;
                        (*__z_5).u1.type_info = IS_LONG as uint32_t;
                    }
                    _ => {}
                }
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        AF_UNIX => {
            s_un = sa as *mut sockaddr_un;
            let mut current_block_221: u64;
            let mut _zv_6: *mut zval = arg2;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_6) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_4: *mut zend_reference = (*_zv_6).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_4).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(
                        ref_4,
                        &raw mut (*s_un).sun_path as *mut ::core::ffi::c_char,
                    );
                    current_block_221 = 1254794021369287194;
                } else {
                    _zv_6 = &raw mut (*ref_4).val as *mut zval;
                    current_block_221 = 12003943868717696208;
                }
            } else {
                current_block_221 = 12003943868717696208;
            }
            match current_block_221 {
                12003943868717696208 => {
                    zval_ptr_safe_dtor(_zv_6 as *mut zval);
                    let mut _s_1: *const ::core::ffi::c_char = &raw mut (*s_un).sun_path
                        as *mut ::core::ffi::c_char;
                    let mut __z_6: *mut zval = _zv_6;
                    let mut __s_1: *mut zend_string = zend_string_init(
                        _s_1,
                        strlen(_s_1),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_6).value.str_0 = __s_1 as *mut zend_string;
                    (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        _ => {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be one of AF_UNIX, AF_INET, or AF_INET6\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_create(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut domain: zend_long = 0;
    let mut type_0: zend_long = 0;
    let mut checktype: zend_long = 0;
    let mut protocol: zend_long = 0;
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_99: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_99 = 3217137713928741134;
            } else {
                current_block_99 = 13797916685926291137;
            }
        } else {
            current_block_99 = 13797916685926291137;
        }
        match current_block_99 {
            3217137713928741134 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut domain,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_99 = 3217137713928741134;
                        } else {
                            current_block_99 = 1924505913685386279;
                        }
                    } else {
                        current_block_99 = 1924505913685386279;
                    }
                    match current_block_99 {
                        3217137713928741134 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut type_0,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_99 = 3217137713928741134;
                                    } else {
                                        current_block_99 = 5658374378798827547;
                                    }
                                } else {
                                    current_block_99 = 5658374378798827547;
                                }
                                match current_block_99 {
                                    3217137713928741134 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut protocol,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if domain != AF_UNIX as zend_long && domain != AF_INET6 as zend_long
        && domain != AF_PACKET as zend_long && domain != AF_INET as zend_long
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be one of AF_UNIX, AF_PACKET, AF_INET6, or AF_INET\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    checktype = type_0;
    checktype
        &= !(SOCK_CLOEXEC as ::core::ffi::c_int | SOCK_NONBLOCK as ::core::ffi::c_int)
            as zend_long;
    if checktype > 10 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be one of SOCK_STREAM, SOCK_DGRAM, SOCK_SEQPACKET, SOCK_RAW, or SOCK_RDM optionally OR'ed with SOCK_CLOEXEC, SOCK_NONBLOCK\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if protocol <= USHRT_MAX as zend_long && domain == AF_PACKET as zend_long {
        protocol = __bswap_16(protocol as __uint16_t) as zend_long;
    }
    object_init_ex(return_value, socket_ce);
    php_sock = socket_from_obj((*return_value).value.obj as *mut zend_object);
    (*php_sock).bsd_socket = socket(
        domain as ::core::ffi::c_int,
        type_0 as ::core::ffi::c_int,
        protocol as ::core::ffi::c_int,
    ) as PHP_SOCKET;
    (*php_sock).type_0 = domain as ::core::ffi::c_int;
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        sockets_globals.last_error = *__errno_location();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to create socket [%d]: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            *__errno_location(),
            sockets_strerror(*__errno_location()),
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*php_sock).error = 0 as ::core::ffi::c_int;
    (*php_sock).blocking = 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_connect(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut resource_socket: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut addr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: ::core::ffi::c_int = 0;
    let mut port: zend_long = 0;
    let mut port_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_102: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_102 = 5409161009579131794;
            } else {
                current_block_102 = 15089075282327824602;
            }
        } else {
            current_block_102 = 15089075282327824602;
        }
        match current_block_102 {
            5409161009579131794 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut resource_socket,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_102 = 5409161009579131794;
                        } else {
                            current_block_102 = 2290177392965769716;
                        }
                    } else {
                        current_block_102 = 2290177392965769716;
                    }
                    match current_block_102 {
                        5409161009579131794 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut addr,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_102 = 5409161009579131794;
                                    } else {
                                        current_block_102 = 18383263831861166299;
                                    }
                                } else {
                                    current_block_102 = 18383263831861166299;
                                }
                                match current_block_102 {
                                    5409161009579131794 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut port,
                                            &raw mut port_is_null,
                                            1 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*resource_socket).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    match (*php_sock).type_0 {
        AF_INET6 => {
            let mut sin6: sockaddr_in6 = sockaddr_in6 {
                sin6_family: 0 as sa_family_t,
                sin6_port: 0,
                sin6_flowinfo: 0,
                sin6_addr: in6_addr {
                    __in6_u: C2RustUnnamed_18 {
                        __u6_addr8: [0; 16],
                    },
                },
                sin6_scope_id: 0,
            };
            if port_is_null {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"cannot be null when the socket type is AF_INET6\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            memset(
                &raw mut sin6 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sockaddr_in6>() as size_t,
            );
            sin6.sin6_family = AF_INET6 as sa_family_t;
            sin6.sin6_port = __bswap_16(port as __uint16_t) as in_port_t;
            if zend_str_has_nul_byte(addr) {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"must not contain any null bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            if php_set_inet6_addr(&raw mut sin6, addr, php_sock) == 0 {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            retval = connect(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: &raw mut sin6 as *mut sockaddr,
                },
                ::core::mem::size_of::<sockaddr_in6>() as socklen_t,
            );
        }
        AF_INET => {
            let mut sin: sockaddr_in = sockaddr_in {
                sin_family: 0 as sa_family_t,
                sin_port: 0,
                sin_addr: in_addr { s_addr: 0 },
                sin_zero: [0; 8],
            };
            if port_is_null {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"cannot be null when the socket type is AF_INET\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            sin.sin_family = AF_INET as sa_family_t;
            sin.sin_port = __bswap_16(port as __uint16_t) as in_port_t;
            if zend_str_has_nul_byte(addr) {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"must not contain any null bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            if php_set_inet_addr(&raw mut sin, addr, php_sock) == 0 {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            retval = connect(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: &raw mut sin as *mut sockaddr,
                },
                ::core::mem::size_of::<sockaddr_in>() as socklen_t,
            );
        }
        AF_UNIX => {
            let mut s_un: sockaddr_un = sockaddr_un {
                sun_family: 0 as sa_family_t,
                sun_path: [0; 108],
            };
            if (*addr).len
                >= ::core::mem::size_of::<[::core::ffi::c_char; 108]>() as usize
            {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"must be less than %d\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 108]>(),
                );
                return;
            }
            s_un.sun_family = AF_UNIX as sa_family_t;
            memcpy(
                &raw mut s_un.sun_path as *mut ::core::ffi::c_void,
                &raw mut (*addr).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*addr).len,
            );
            retval = connect(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: &raw mut s_un as *mut sockaddr,
                },
                (2 as size_t).wrapping_add((*addr).len) as socklen_t,
            );
        }
        _ => {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be one of AF_UNIX, AF_INET, or AF_INET6\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if retval != 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to connect\0" as *const u8 as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_strerror(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut arg1,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if ((arg1 > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (arg1
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be between %d and %d\0" as *const u8 as *const ::core::ffi::c_char,
            INT_MIN,
            INT_MAX,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char = sockets_strerror(
        arg1 as ::core::ffi::c_int,
    );
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_bind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut sa_storage: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0 as sa_family_t,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut sock_type: *mut sockaddr = &raw mut sa_storage as *mut sockaddr;
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut addr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut objint: zend_long = 0 as zend_long;
    let mut retval: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_102: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_102 = 2432552683059077439;
            } else {
                current_block_102 = 2668756484064249700;
            }
        } else {
            current_block_102 = 2668756484064249700;
        }
        match current_block_102 {
            2432552683059077439 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_102 = 2432552683059077439;
                        } else {
                            current_block_102 = 13281731871476506071;
                        }
                    } else {
                        current_block_102 = 13281731871476506071;
                    }
                    match current_block_102 {
                        2432552683059077439 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut addr,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_102 = 2432552683059077439;
                                    } else {
                                        current_block_102 = 14648606000749551097;
                                    }
                                } else {
                                    current_block_102 = 14648606000749551097;
                                }
                                match current_block_102 {
                                    2432552683059077439 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut objint,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(objint) || objint > USHRT_MAX as zend_long {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be between 0 and %u\0" as *const u8 as *const ::core::ffi::c_char,
            USHRT_MAX,
        );
        return;
    }
    match (*php_sock).type_0 {
        AF_UNIX => {
            let mut sa: *mut sockaddr_un = sock_type as *mut sockaddr_un;
            (*sa).sun_family = AF_UNIX as sa_family_t;
            if (*addr).len
                >= ::core::mem::size_of::<[::core::ffi::c_char; 108]>() as usize
            {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"must be less than %d\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 108]>(),
                );
                return;
            }
            memcpy(
                &raw mut (*sa).sun_path as *mut ::core::ffi::c_void,
                &raw mut (*addr).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*addr).len,
            );
            retval = bind(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: sa as *mut sockaddr,
                },
                (2 as size_t).wrapping_add((*addr).len) as socklen_t,
            ) as zend_long;
        }
        AF_INET => {
            let mut sa_0: *mut sockaddr_in = sock_type as *mut sockaddr_in;
            (*sa_0).sin_family = AF_INET as sa_family_t;
            (*sa_0).sin_port = __bswap_16(objint as __uint16_t) as in_port_t;
            if zend_str_has_nul_byte(addr) {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"must not contain any null bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            if php_set_inet_addr(sa_0, addr, php_sock) == 0 {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            retval = bind(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: sa_0 as *mut sockaddr,
                },
                ::core::mem::size_of::<sockaddr_in>() as socklen_t,
            ) as zend_long;
        }
        AF_INET6 => {
            let mut sa_1: *mut sockaddr_in6 = sock_type as *mut sockaddr_in6;
            (*sa_1).sin6_family = AF_INET6 as sa_family_t;
            (*sa_1).sin6_port = __bswap_16(objint as __uint16_t) as in_port_t;
            if zend_str_has_nul_byte(addr) {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"must not contain any null bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            if php_set_inet6_addr(sa_1, addr, php_sock) == 0 {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            retval = bind(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: sa_1 as *mut sockaddr,
                },
                ::core::mem::size_of::<sockaddr_in6>() as socklen_t,
            ) as zend_long;
        }
        AF_PACKET => {
            let mut sa_2: *mut sockaddr_ll = sock_type as *mut sockaddr_ll;
            let mut sa_len: socklen_t = ::core::mem::size_of::<*mut sockaddr_ll>()
                as socklen_t;
            if getsockname(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                __SOCKADDR_ARG {
                    __sockaddr__: sock_type,
                },
                &raw mut sa_len,
            ) < 0 as ::core::ffi::c_int
            {
                zend_value_error(
                    b"invalid AF_PACKET socket\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            (*sa_2).sll_ifindex = if_nametoindex(
                &raw mut (*addr).val as *mut ::core::ffi::c_char,
            ) as ::core::ffi::c_int;
            retval = bind(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: sock_type,
                },
                ::core::mem::size_of::<sockaddr_ll>() as socklen_t,
            ) as zend_long;
        }
        _ => {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be one of AF_UNIX, AF_PACKET, AF_INET, or AF_INET6\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if php_zend_type_core::value_is_nonzero(retval) {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to bind address\0" as *const u8 as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_recv(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut php_sock_res: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut buf: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut recv_buf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut retval: ::core::ffi::c_int = 0;
    let mut len: zend_long = 0;
    let mut flags: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 4 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_129 = 7923086311623215889;
            } else {
                current_block_129 = 5601891728916014340;
            }
        } else {
            current_block_129 = 5601891728916014340;
        }
        match current_block_129 {
            7923086311623215889 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut php_sock_res,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_129 = 7923086311623215889;
                        } else {
                            current_block_129 = 17747245473264231573;
                        }
                    } else {
                        current_block_129 = 17747245473264231573;
                    }
                    match current_block_129 {
                        7923086311623215889 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut buf,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_129 = 7923086311623215889;
                                } else {
                                    current_block_129 = 10007731352114176167;
                                }
                            } else {
                                current_block_129 = 10007731352114176167;
                            }
                            match current_block_129 {
                                7923086311623215889 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_long(
                                        _arg,
                                        &raw mut len,
                                        &raw mut _dummy,
                                        0 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                            Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                        } else {
                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                        }) as zend_expected_type;
                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                    } else {
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_129 = 7923086311623215889;
                                            } else {
                                                current_block_129 = 5409161009579131794;
                                            }
                                        } else {
                                            current_block_129 = 5409161009579131794;
                                        }
                                        match current_block_129 {
                                            7923086311623215889 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if !zend_parse_arg_long(
                                                    _arg,
                                                    &raw mut flags,
                                                    &raw mut _dummy,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i,
                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                {
                                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_LONG as ::core::ffi::c_int
                                                    }) as zend_expected_type;
                                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*php_sock_res).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonpositive(len) || len == ZEND_LONG_MAX as zend_long {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    recv_buf = zend_string_alloc(len as size_t, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    retval = recv(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        &raw mut (*recv_buf).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        len as size_t,
        flags as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
    if retval < 1 as ::core::ffi::c_int {
        zend_string_efree(recv_buf as *mut zend_string);
        let mut current_block_166: u64;
        let mut _zv_3: *mut zval = buf;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv_3) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            let mut ref_0: *mut zend_reference = (*_zv_3).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_try_assign_typed_ref_null(ref_0);
                current_block_166 = 3297745280902459415;
            } else {
                _zv_3 = &raw mut (*ref_0).val as *mut zval;
                current_block_166 = 1606838685604807701;
            }
        } else {
            current_block_166 = 1606838685604807701;
        }
        match current_block_166 {
            1606838685604807701 => {
                zval_ptr_safe_dtor(_zv_3 as *mut zval);
                (*_zv_3).u1.type_info = IS_NULL as uint32_t;
            }
            _ => {}
        }
    } else {
        (*recv_buf).len = retval as size_t;
        *(&raw mut (*recv_buf).val as *mut ::core::ffi::c_char)
            .offset((*recv_buf).len as isize) = '\0' as i32 as ::core::ffi::c_char;
        let mut current_block_180: u64;
        let mut _zv_4: *mut zval = buf;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv_4) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            let mut ref_1: *mut zend_reference = (*_zv_4).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_try_assign_typed_ref_str(ref_1, recv_buf);
                current_block_180 = 3849035140635207932;
            } else {
                _zv_4 = &raw mut (*ref_1).val as *mut zval;
                current_block_180 = 18009804086567542307;
            }
        } else {
            current_block_180 = 18009804086567542307;
        }
        match current_block_180 {
            18009804086567542307 => {
                zval_ptr_safe_dtor(_zv_4 as *mut zval);
                let mut __z_3: *mut zval = _zv_4;
                let mut __s: *mut zend_string = recv_buf;
                (*__z_3).value.str_0 = __s as *mut zend_string;
                (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
            }
            _ => {}
        }
    }
    if retval == -(1 as ::core::ffi::c_int) {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to read from socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_4: *mut zval = return_value;
    (*__z_4).value.lval = retval as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_send(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut buf_len: size_t = 0;
    let mut retval: size_t = 0;
    let mut len: zend_long = 0;
    let mut flags: zend_long = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 4 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_130: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_130 = 11235674318412060590;
            } else {
                current_block_130 = 5601891728916014340;
            }
        } else {
            current_block_130 = 5601891728916014340;
        }
        match current_block_130 {
            11235674318412060590 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_130 = 11235674318412060590;
                        } else {
                            current_block_130 = 17747245473264231573;
                        }
                    } else {
                        current_block_130 = 17747245473264231573;
                    }
                    match current_block_130 {
                        11235674318412060590 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut buf,
                                &raw mut buf_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_130 = 11235674318412060590;
                                    } else {
                                        current_block_130 = 8732226822098929438;
                                    }
                                } else {
                                    current_block_130 = 8732226822098929438;
                                }
                                match current_block_130 {
                                    11235674318412060590 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut len,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block_130 = 11235674318412060590;
                                                } else {
                                                    current_block_130 = 13201766686570145889;
                                                }
                                            } else {
                                                current_block_130 = 13201766686570145889;
                                            }
                                            match current_block_130 {
                                                11235674318412060590 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut flags,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                            Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        }) as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(len) {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    retval = send(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        buf as *const ::core::ffi::c_void,
        if buf_len < len as size_t { buf_len } else { len as size_t },
        flags as ::core::ffi::c_int,
    ) as size_t;
    if retval == -(1 as ::core::ffi::c_int) as size_t {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to write to socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_3: *mut zval = return_value;
    (*__z_3).value.lval = retval as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_recvfrom(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg2: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg5: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg6: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut s_un: sockaddr_un = sockaddr_un {
        sun_family: 0,
        sun_path: [0; 108],
    };
    let mut sin: sockaddr_in = sockaddr_in {
        sin_family: 0,
        sin_port: 0,
        sin_addr: in_addr { s_addr: 0 },
        sin_zero: [0; 8],
    };
    let mut sin6: sockaddr_in6 = sockaddr_in6 {
        sin6_family: 0,
        sin6_port: 0,
        sin6_flowinfo: 0,
        sin6_addr: in6_addr {
            __in6_u: C2RustUnnamed_18 {
                __u6_addr8: [0; 16],
            },
        },
        sin6_scope_id: 0,
    };
    let mut addrbuf: [::core::ffi::c_char; 46] = [0; 46];
    let mut slen: socklen_t = 0;
    let mut retval: ::core::ffi::c_int = 0;
    let mut arg3: zend_long = 0;
    let mut arg4: zend_long = 0;
    let mut address: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut recv_buf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 5 as uint32_t;
    let mut _max_num_args: uint32_t = 6 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_186: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_186 = 13257343756837063659;
            } else {
                current_block_186 = 11298138898191919651;
            }
        } else {
            current_block_186 = 11298138898191919651;
        }
        match current_block_186 {
            13257343756837063659 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_186 = 13257343756837063659;
                        } else {
                            current_block_186 = 12829669402821218572;
                        }
                    } else {
                        current_block_186 = 12829669402821218572;
                    }
                    match current_block_186 {
                        13257343756837063659 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut arg2,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_186 = 13257343756837063659;
                                } else {
                                    current_block_186 = 17167606947040001567;
                                }
                            } else {
                                current_block_186 = 17167606947040001567;
                            }
                            match current_block_186 {
                                13257343756837063659 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_long(
                                        _arg,
                                        &raw mut arg3,
                                        &raw mut _dummy,
                                        0 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                            Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                        } else {
                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                        }) as zend_expected_type;
                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                    } else {
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_186 = 13257343756837063659;
                                            } else {
                                                current_block_186 = 10863493864285401582;
                                            }
                                        } else {
                                            current_block_186 = 10863493864285401582;
                                        }
                                        match current_block_186 {
                                            13257343756837063659 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if !zend_parse_arg_long(
                                                    _arg,
                                                    &raw mut arg4,
                                                    &raw mut _dummy,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i,
                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                {
                                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_LONG as ::core::ffi::c_int
                                                    }) as zend_expected_type;
                                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                                } else {
                                                    _i = _i.wrapping_add(1);
                                                    if _optional {
                                                        if (_i > _num_args) as ::core::ffi::c_int
                                                            as ::core::ffi::c_long != 0
                                                        {
                                                            current_block_186 = 13257343756837063659;
                                                        } else {
                                                            current_block_186 = 92352228884877657;
                                                        }
                                                    } else {
                                                        current_block_186 = 92352228884877657;
                                                    }
                                                    match current_block_186 {
                                                        13257343756837063659 => {}
                                                        _ => {
                                                            _real_arg = _real_arg.offset(1);
                                                            _arg = _real_arg;
                                                            zend_parse_arg_zval_deref(
                                                                _arg,
                                                                &raw mut arg5,
                                                                0 as ::core::ffi::c_int != 0,
                                                            );
                                                            _optional = 1 as ::core::ffi::c_int != 0;
                                                            _i = _i.wrapping_add(1);
                                                            if _optional {
                                                                if (_i > _num_args) as ::core::ffi::c_int
                                                                    as ::core::ffi::c_long != 0
                                                                {
                                                                    current_block_186 = 13257343756837063659;
                                                                } else {
                                                                    current_block_186 = 9657096306311191688;
                                                                }
                                                            } else {
                                                                current_block_186 = 9657096306311191688;
                                                            }
                                                            match current_block_186 {
                                                                13257343756837063659 => {}
                                                                _ => {
                                                                    _real_arg = _real_arg.offset(1);
                                                                    _arg = _real_arg;
                                                                    zend_parse_arg_zval_deref(
                                                                        _arg,
                                                                        &raw mut arg6,
                                                                        0 as ::core::ffi::c_int != 0,
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonpositive(arg3) || arg3 > ZEND_LONG_MAX as zend_long - 1 as zend_long {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    recv_buf = zend_string_alloc(
        (arg3 + 1 as zend_long) as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    match (*php_sock).type_0 {
        AF_UNIX => {
            slen = ::core::mem::size_of::<sockaddr_un>() as socklen_t;
            memset(
                &raw mut s_un as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                slen as size_t,
            );
            s_un.sun_family = AF_UNIX as sa_family_t;
            retval = recvfrom(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                &raw mut (*recv_buf).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                arg3 as size_t,
                arg4 as ::core::ffi::c_int,
                __SOCKADDR_ARG {
                    __sockaddr__: &raw mut s_un as *mut sockaddr,
                },
                &raw mut slen,
            ) as ::core::ffi::c_int;
            if retval < 0 as ::core::ffi::c_int {
                let mut _err: ::core::ffi::c_int = *__errno_location();
                (*php_sock).error = _err;
                sockets_globals.last_error = _err;
                if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Unable to recvfrom\0" as *const u8
                            as *const ::core::ffi::c_char,
                        _err,
                        sockets_strerror(_err),
                    );
                }
                zend_string_efree(recv_buf as *mut zend_string);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            (*recv_buf).len = retval as size_t;
            *(&raw mut (*recv_buf).val as *mut ::core::ffi::c_char)
                .offset((*recv_buf).len as isize) = '\0' as i32 as ::core::ffi::c_char;
            let mut current_block_245: u64;
            let mut _zv_5: *mut zval = arg2;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_5) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_0: *mut zend_reference = (*_zv_5).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_str(ref_0, recv_buf);
                    current_block_245 = 613454377845503748;
                } else {
                    _zv_5 = &raw mut (*ref_0).val as *mut zval;
                    current_block_245 = 1997090137068572327;
                }
            } else {
                current_block_245 = 1997090137068572327;
            }
            match current_block_245 {
                1997090137068572327 => {
                    zval_ptr_safe_dtor(_zv_5 as *mut zval);
                    let mut __z_5: *mut zval = _zv_5;
                    let mut __s: *mut zend_string = recv_buf;
                    (*__z_5).value.str_0 = __s as *mut zend_string;
                    (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            let mut current_block_260: u64;
            let mut _zv_6: *mut zval = arg5;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_6) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_1: *mut zend_reference = (*_zv_6).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(
                        ref_1,
                        &raw mut s_un.sun_path as *mut ::core::ffi::c_char,
                    );
                    current_block_260 = 4001239642700071046;
                } else {
                    _zv_6 = &raw mut (*ref_1).val as *mut zval;
                    current_block_260 = 13267105165099174640;
                }
            } else {
                current_block_260 = 13267105165099174640;
            }
            match current_block_260 {
                13267105165099174640 => {
                    zval_ptr_safe_dtor(_zv_6 as *mut zval);
                    let mut _s: *const ::core::ffi::c_char = &raw mut s_un.sun_path
                        as *mut ::core::ffi::c_char;
                    let mut __z_6: *mut zval = _zv_6;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_6).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
        }
        AF_INET => {
            slen = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
            memset(
                &raw mut sin as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                slen as size_t,
            );
            sin.sin_family = AF_INET as sa_family_t;
            if php_zend_type_core::ptr_is_absent(arg6.is_null()) {
                zend_string_efree(recv_buf as *mut zend_string);
                zend_wrong_param_count();
                return;
            }
            retval = recvfrom(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                &raw mut (*recv_buf).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                arg3 as size_t,
                arg4 as ::core::ffi::c_int,
                __SOCKADDR_ARG {
                    __sockaddr__: &raw mut sin as *mut sockaddr,
                },
                &raw mut slen,
            ) as ::core::ffi::c_int;
            if retval < 0 as ::core::ffi::c_int {
                let mut _err_0: ::core::ffi::c_int = *__errno_location();
                (*php_sock).error = _err_0;
                sockets_globals.last_error = _err_0;
                if _err_0 != EAGAIN && _err_0 != EWOULDBLOCK && _err_0 != EINPROGRESS {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Unable to recvfrom\0" as *const u8
                            as *const ::core::ffi::c_char,
                        _err_0,
                        sockets_strerror(_err_0),
                    );
                }
                zend_string_efree(recv_buf as *mut zend_string);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            (*recv_buf).len = retval as size_t;
            *(&raw mut (*recv_buf).val as *mut ::core::ffi::c_char)
                .offset((*recv_buf).len as isize) = '\0' as i32 as ::core::ffi::c_char;
            address = inet_ntop(
                AF_INET,
                &raw mut sin.sin_addr as *const ::core::ffi::c_void,
                &raw mut addrbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
            );
            let mut current_block_301: u64;
            let mut _zv_7: *mut zval = arg2;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_7) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_2: *mut zend_reference = (*_zv_7).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_2).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_str(ref_2, recv_buf);
                    current_block_301 = 13123766469113069713;
                } else {
                    _zv_7 = &raw mut (*ref_2).val as *mut zval;
                    current_block_301 = 8460857742761360582;
                }
            } else {
                current_block_301 = 8460857742761360582;
            }
            match current_block_301 {
                8460857742761360582 => {
                    zval_ptr_safe_dtor(_zv_7 as *mut zval);
                    let mut __z_7: *mut zval = _zv_7;
                    let mut __s_1: *mut zend_string = recv_buf;
                    (*__z_7).value.str_0 = __s_1 as *mut zend_string;
                    (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            let mut current_block_316: u64;
            let mut _zv_8: *mut zval = arg5;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_8) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_3: *mut zend_reference = (*_zv_8).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_3).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(
                        ref_3,
                        if php_zend_type_core::ptr_is_present(address.is_null()) {
                            address
                        } else {
                            b"0.0.0.0\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                    current_block_316 = 17987097945746840103;
                } else {
                    _zv_8 = &raw mut (*ref_3).val as *mut zval;
                    current_block_316 = 3697244933591009400;
                }
            } else {
                current_block_316 = 3697244933591009400;
            }
            match current_block_316 {
                3697244933591009400 => {
                    zval_ptr_safe_dtor(_zv_8 as *mut zval);
                    let mut _s_0: *const ::core::ffi::c_char = if php_zend_type_core::ptr_is_present(address.is_null()) {
                        address
                    } else {
                        b"0.0.0.0\0" as *const u8 as *const ::core::ffi::c_char
                    };
                    let mut __z_8: *mut zval = _zv_8;
                    let mut __s_2: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_8).value.str_0 = __s_2 as *mut zend_string;
                    (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            let mut current_block_327: u64;
            let mut _zv_9: *mut zval = arg6;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_9) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_4: *mut zend_reference = (*_zv_9).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_4).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_long(
                        ref_4,
                        __bswap_16(sin.sin_port as __uint16_t) as zend_long,
                    );
                    current_block_327 = 778403239630769426;
                } else {
                    _zv_9 = &raw mut (*ref_4).val as *mut zval;
                    current_block_327 = 11271090240167667812;
                }
            } else {
                current_block_327 = 11271090240167667812;
            }
            match current_block_327 {
                11271090240167667812 => {
                    zval_ptr_safe_dtor(_zv_9 as *mut zval);
                    let mut __z_9: *mut zval = _zv_9;
                    (*__z_9).value.lval = __bswap_16(sin.sin_port as __uint16_t)
                        as zend_long;
                    (*__z_9).u1.type_info = IS_LONG as uint32_t;
                }
                _ => {}
            }
        }
        AF_INET6 => {
            slen = ::core::mem::size_of::<sockaddr_in6>() as socklen_t;
            memset(
                &raw mut sin6 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                slen as size_t,
            );
            sin6.sin6_family = AF_INET6 as sa_family_t;
            if php_zend_type_core::ptr_is_absent(arg6.is_null()) {
                zend_string_efree(recv_buf as *mut zend_string);
                zend_wrong_param_count();
                return;
            }
            retval = recvfrom(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                &raw mut (*recv_buf).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                arg3 as size_t,
                arg4 as ::core::ffi::c_int,
                __SOCKADDR_ARG {
                    __sockaddr__: &raw mut sin6 as *mut sockaddr,
                },
                &raw mut slen,
            ) as ::core::ffi::c_int;
            if retval < 0 as ::core::ffi::c_int {
                let mut _err_1: ::core::ffi::c_int = *__errno_location();
                (*php_sock).error = _err_1;
                sockets_globals.last_error = _err_1;
                if _err_1 != EAGAIN && _err_1 != EWOULDBLOCK && _err_1 != EINPROGRESS {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                        b"unable to recvfrom\0" as *const u8
                            as *const ::core::ffi::c_char,
                        _err_1,
                        sockets_strerror(_err_1),
                    );
                }
                zend_string_efree(recv_buf as *mut zend_string);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            (*recv_buf).len = retval as size_t;
            *(&raw mut (*recv_buf).val as *mut ::core::ffi::c_char)
                .offset((*recv_buf).len as isize) = '\0' as i32 as ::core::ffi::c_char;
            memset(
                &raw mut addrbuf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                INET6_ADDRSTRLEN as size_t,
            );
            inet_ntop(
                AF_INET6,
                &raw mut sin6.sin6_addr as *const ::core::ffi::c_void,
                &raw mut addrbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
            );
            let mut current_block_369: u64;
            let mut _zv_10: *mut zval = arg2;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_10) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_5: *mut zend_reference = (*_zv_10).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_5).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_str(ref_5, recv_buf);
                    current_block_369 = 12460648660431330954;
                } else {
                    _zv_10 = &raw mut (*ref_5).val as *mut zval;
                    current_block_369 = 8098702283015542489;
                }
            } else {
                current_block_369 = 8098702283015542489;
            }
            match current_block_369 {
                8098702283015542489 => {
                    zval_ptr_safe_dtor(_zv_10 as *mut zval);
                    let mut __z_10: *mut zval = _zv_10;
                    let mut __s_3: *mut zend_string = recv_buf;
                    (*__z_10).value.str_0 = __s_3 as *mut zend_string;
                    (*__z_10).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            let mut current_block_384: u64;
            let mut _zv_11: *mut zval = arg5;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_11) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_6: *mut zend_reference = (*_zv_11).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_6).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(
                        ref_6,
                        if addrbuf[0 as ::core::ffi::c_int as usize]
                            as ::core::ffi::c_int != 0
                        {
                            &raw mut addrbuf as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_char
                        } else {
                            b"::\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                    current_block_384 = 8577262330622874318;
                } else {
                    _zv_11 = &raw mut (*ref_6).val as *mut zval;
                    current_block_384 = 14706934040029935270;
                }
            } else {
                current_block_384 = 14706934040029935270;
            }
            match current_block_384 {
                14706934040029935270 => {
                    zval_ptr_safe_dtor(_zv_11 as *mut zval);
                    let mut _s_1: *const ::core::ffi::c_char = if addrbuf[0
                        as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 0
                    {
                        &raw mut addrbuf as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"::\0" as *const u8 as *const ::core::ffi::c_char
                    };
                    let mut __z_11: *mut zval = _zv_11;
                    let mut __s_4: *mut zend_string = zend_string_init(
                        _s_1,
                        strlen(_s_1),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_11).value.str_0 = __s_4 as *mut zend_string;
                    (*__z_11).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            let mut current_block_395: u64;
            let mut _zv_12: *mut zval = arg6;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_12) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_7: *mut zend_reference = (*_zv_12).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_7).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_long(
                        ref_7,
                        __bswap_16(sin6.sin6_port as __uint16_t) as zend_long,
                    );
                    current_block_395 = 16903451103323879633;
                } else {
                    _zv_12 = &raw mut (*ref_7).val as *mut zval;
                    current_block_395 = 10850038353899464527;
                }
            } else {
                current_block_395 = 10850038353899464527;
            }
            match current_block_395 {
                10850038353899464527 => {
                    zval_ptr_safe_dtor(_zv_12 as *mut zval);
                    let mut __z_12: *mut zval = _zv_12;
                    (*__z_12).value.lval = __bswap_16(sin6.sin6_port as __uint16_t)
                        as zend_long;
                    (*__z_12).u1.type_info = IS_LONG as uint32_t;
                }
                _ => {}
            }
        }
        _ => {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be one of AF_UNIX, AF_INET, or AF_INET6\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    let mut __z_13: *mut zval = return_value;
    (*__z_13).value.lval = retval as zend_long;
    (*__z_13).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_sendto(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut s_un: sockaddr_un = sockaddr_un {
        sun_family: 0,
        sun_path: [0; 108],
    };
    let mut sin: sockaddr_in = sockaddr_in {
        sin_family: 0,
        sin_port: 0,
        sin_addr: in_addr { s_addr: 0 },
        sin_zero: [0; 8],
    };
    let mut sin6: sockaddr_in6 = sockaddr_in6 {
        sin6_family: 0,
        sin6_port: 0,
        sin6_flowinfo: 0,
        sin6_addr: in6_addr {
            __in6_u: C2RustUnnamed_18 {
                __u6_addr8: [0; 16],
            },
        },
        sin6_scope_id: 0,
    };
    let mut retval: ::core::ffi::c_int = 0;
    let mut buf_len: size_t = 0;
    let mut len: zend_long = 0;
    let mut flags: zend_long = 0;
    let mut port: zend_long = 0 as zend_long;
    let mut port_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut addr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 5 as uint32_t;
    let mut _max_num_args: uint32_t = 6 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_189: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_189 = 10882604075759663216;
            } else {
                current_block_189 = 11298138898191919651;
            }
        } else {
            current_block_189 = 11298138898191919651;
        }
        match current_block_189 {
            10882604075759663216 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_189 = 10882604075759663216;
                        } else {
                            current_block_189 = 12829669402821218572;
                        }
                    } else {
                        current_block_189 = 12829669402821218572;
                    }
                    match current_block_189 {
                        10882604075759663216 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut buf,
                                &raw mut buf_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_189 = 10882604075759663216;
                                    } else {
                                        current_block_189 = 14294131666767243020;
                                    }
                                } else {
                                    current_block_189 = 14294131666767243020;
                                }
                                match current_block_189 {
                                    10882604075759663216 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut len,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block_189 = 10882604075759663216;
                                                } else {
                                                    current_block_189 = 1677945370889843322;
                                                }
                                            } else {
                                                current_block_189 = 1677945370889843322;
                                            }
                                            match current_block_189 {
                                                10882604075759663216 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut flags,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                            Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        }) as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args) as ::core::ffi::c_int
                                                                as ::core::ffi::c_long != 0
                                                            {
                                                                current_block_189 = 10882604075759663216;
                                                            } else {
                                                                current_block_189 = 10661265453436690952;
                                                            }
                                                        } else {
                                                            current_block_189 = 10661265453436690952;
                                                        }
                                                        match current_block_189 {
                                                            10882604075759663216 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_str(
                                                                    _arg,
                                                                    &raw mut addr,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                    _i,
                                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                {
                                                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                                                    } else {
                                                                        Z_EXPECTED_STRING as ::core::ffi::c_int
                                                                    }) as zend_expected_type;
                                                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                                                } else {
                                                                    _optional = 1 as ::core::ffi::c_int != 0;
                                                                    _i = _i.wrapping_add(1);
                                                                    if _optional {
                                                                        if (_i > _num_args) as ::core::ffi::c_int
                                                                            as ::core::ffi::c_long != 0
                                                                        {
                                                                            current_block_189 = 10882604075759663216;
                                                                        } else {
                                                                            current_block_189 = 13918987447127423209;
                                                                        }
                                                                    } else {
                                                                        current_block_189 = 13918987447127423209;
                                                                    }
                                                                    match current_block_189 {
                                                                        10882604075759663216 => {}
                                                                        _ => {
                                                                            _real_arg = _real_arg.offset(1);
                                                                            _arg = _real_arg;
                                                                            if !zend_parse_arg_long(
                                                                                _arg,
                                                                                &raw mut port,
                                                                                &raw mut port_is_null,
                                                                                1 as ::core::ffi::c_int != 0,
                                                                                _i,
                                                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                            {
                                                                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                                                } else {
                                                                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                                                                }) as zend_expected_type;
                                                                                _error_code = ZPP_ERROR_WRONG_ARG;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(port) || port > USHRT_MAX as zend_long {
        zend_argument_value_error(
            6 as uint32_t,
            b"must be between 0 and %u\0" as *const u8 as *const ::core::ffi::c_char,
            USHRT_MAX,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(len) {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    match (*php_sock).type_0 {
        AF_UNIX => {
            memset(
                &raw mut s_un as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sockaddr_un>() as size_t,
            );
            if (*addr).len
                >= ::core::mem::size_of::<[::core::ffi::c_char; 108]>() as usize
            {
                zend_argument_value_error(
                    5 as uint32_t,
                    b"must be less than %d\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 108]>(),
                );
                return;
            }
            s_un.sun_family = AF_UNIX as sa_family_t;
            ap_php_snprintf(
                &raw mut s_un.sun_path as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 108]>() as size_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*addr).val as *mut ::core::ffi::c_char,
            );
            retval = sendto(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                buf as *const ::core::ffi::c_void,
                if len as size_t > buf_len { buf_len } else { len as size_t },
                flags as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: &raw mut s_un as *mut sockaddr,
                },
                (2 as size_t)
                    .wrapping_add(
                        strlen(&raw mut s_un.sun_path as *mut ::core::ffi::c_char),
                    ) as socklen_t,
            ) as ::core::ffi::c_int;
        }
        AF_INET => {
            if port_is_null {
                zend_argument_value_error(
                    6 as uint32_t,
                    b"cannot be null when the socket type is AF_INET\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            memset(
                &raw mut sin as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sockaddr_in>() as size_t,
            );
            sin.sin_family = AF_INET as sa_family_t;
            sin.sin_port = __bswap_16(port as __uint16_t) as in_port_t;
            if zend_str_has_nul_byte(addr) {
                zend_argument_value_error(
                    5 as uint32_t,
                    b"must not contain any null bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            if php_set_inet_addr(&raw mut sin, addr, php_sock) == 0 {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            retval = sendto(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                buf as *const ::core::ffi::c_void,
                if len as size_t > buf_len { buf_len } else { len as size_t },
                flags as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: &raw mut sin as *mut sockaddr,
                },
                ::core::mem::size_of::<sockaddr_in>() as socklen_t,
            ) as ::core::ffi::c_int;
        }
        AF_INET6 => {
            if port_is_null {
                zend_argument_value_error(
                    6 as uint32_t,
                    b"cannot be null when the socket type is AF_INET6\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            memset(
                &raw mut sin6 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sockaddr_in6>() as size_t,
            );
            sin6.sin6_family = AF_INET6 as sa_family_t;
            sin6.sin6_port = __bswap_16(port as __uint16_t) as in_port_t;
            if zend_str_has_nul_byte(addr) {
                zend_argument_value_error(
                    5 as uint32_t,
                    b"must not contain any null bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            if php_set_inet6_addr(&raw mut sin6, addr, php_sock) == 0 {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            retval = sendto(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                buf as *const ::core::ffi::c_void,
                if len as size_t > buf_len { buf_len } else { len as size_t },
                flags as ::core::ffi::c_int,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: &raw mut sin6 as *mut sockaddr,
                },
                ::core::mem::size_of::<sockaddr_in6>() as socklen_t,
            ) as ::core::ffi::c_int;
        }
        _ => {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be one of AF_UNIX, AF_INET, or AF_INET6\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if retval == -(1 as ::core::ffi::c_int) {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to write to socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_5: *mut zval = return_value;
    (*__z_5).value.lval = retval as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_get_option(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut linger_val: linger = linger { l_onoff: 0, l_linger: 0 };
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut timeout: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut optlen: socklen_t = 0;
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut other_val: ::core::ffi::c_int = 0;
    let mut level: zend_long = 0;
    let mut optname: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_101: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_101 = 16593409533420678784;
            } else {
                current_block_101 = 18317007320854588510;
            }
        } else {
            current_block_101 = 18317007320854588510;
        }
        match current_block_101 {
            16593409533420678784 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_101 = 16593409533420678784;
                        } else {
                            current_block_101 = 13763002826403452995;
                        }
                    } else {
                        current_block_101 = 13763002826403452995;
                    }
                    match current_block_101 {
                        16593409533420678784 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut level,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_101 = 16593409533420678784;
                                    } else {
                                        current_block_101 = 3879520548144599102;
                                    }
                                } else {
                                    current_block_101 = 3879520548144599102;
                                }
                                match current_block_101 {
                                    16593409533420678784 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut optname,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if level == IPPROTO_IP as ::core::ffi::c_int as zend_long {
        match optname {
            32 => {
                let mut if_addr: in_addr = in_addr { s_addr: 0 };
                let mut if_index: ::core::ffi::c_uint = 0;
                optlen = ::core::mem::size_of::<in_addr>() as socklen_t;
                if getsockopt(
                    (*php_sock).bsd_socket as ::core::ffi::c_int,
                    level as ::core::ffi::c_int,
                    optname as ::core::ffi::c_int,
                    &raw mut if_addr as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    &raw mut optlen,
                ) != 0 as ::core::ffi::c_int
                {
                    let mut _err: ::core::ffi::c_int = *__errno_location();
                    (*php_sock).error = _err;
                    sockets_globals.last_error = _err;
                    if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                            b"Unable to retrieve socket option\0" as *const u8
                                as *const ::core::ffi::c_char,
                            _err,
                            sockets_strerror(_err),
                        );
                    }
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                if php_add4_to_if_index(&raw mut if_addr, php_sock, &raw mut if_index)
                    as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
                {
                    let mut __z_2: *mut zval = return_value;
                    (*__z_2).value.lval = if_index as zend_long;
                    (*__z_2).u1.type_info = IS_LONG as uint32_t;
                    return;
                } else {
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
            }
            _ => {}
        }
    } else if level == IPPROTO_IPV6 as ::core::ffi::c_int as zend_long {
        let mut ret: ::core::ffi::c_int = php_do_getsockopt_ipv6_rfc3542(
            php_sock,
            level as ::core::ffi::c_int,
            optname as ::core::ffi::c_int,
            return_value,
        );
        if ret == SUCCESS as ::core::ffi::c_int {
            return
        } else if ret == FAILURE as ::core::ffi::c_int {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    if level == IPPROTO_TCP as ::core::ffi::c_int as zend_long {
        match optname {
            13 => {
                let mut name: [::core::ffi::c_char; 16] = [0; 16];
                optlen = ::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                    as socklen_t;
                if getsockopt(
                    (*php_sock).bsd_socket as ::core::ffi::c_int,
                    level as ::core::ffi::c_int,
                    optname as ::core::ffi::c_int,
                    &raw mut name as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    &raw mut optlen,
                ) != 0 as ::core::ffi::c_int
                {
                    let mut _err_0: ::core::ffi::c_int = *__errno_location();
                    (*php_sock).error = _err_0;
                    sockets_globals.last_error = _err_0;
                    if _err_0 != EAGAIN && _err_0 != EWOULDBLOCK && _err_0 != EINPROGRESS
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                            b"Unable to retrieve socket option\0" as *const u8
                                as *const ::core::ffi::c_char,
                            _err_0,
                            sockets_strerror(_err_0),
                        );
                    }
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                } else {
                    let mut __arr_2: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_3: *mut zval = return_value;
                    (*__z_3).value.arr = __arr_2 as *mut zend_array;
                    (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
                    add_assoc_string(
                        return_value,
                        b"name\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut name as *mut ::core::ffi::c_char,
                    );
                    return;
                }
            }
            _ => {}
        }
    }
    if level == SOL_SOCKET as zend_long {
        match optname {
            13 => {
                optlen = ::core::mem::size_of::<linger>() as socklen_t;
                if getsockopt(
                    (*php_sock).bsd_socket as ::core::ffi::c_int,
                    level as ::core::ffi::c_int,
                    optname as ::core::ffi::c_int,
                    &raw mut linger_val as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    &raw mut optlen,
                ) != 0 as ::core::ffi::c_int
                {
                    let mut _err_1: ::core::ffi::c_int = *__errno_location();
                    (*php_sock).error = _err_1;
                    sockets_globals.last_error = _err_1;
                    if _err_1 != EAGAIN && _err_1 != EWOULDBLOCK && _err_1 != EINPROGRESS
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                            b"Unable to retrieve socket option\0" as *const u8
                                as *const ::core::ffi::c_char,
                            _err_1,
                            sockets_strerror(_err_1),
                        );
                    }
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                let mut __arr_3: *mut zend_array = if 0 != 0 {
                    if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(2 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(2 as uint32_t) as *mut zend_array
                };
                let mut __z_4: *mut zval = return_value;
                (*__z_4).value.arr = __arr_3 as *mut zend_array;
                (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
                add_assoc_long(
                    return_value,
                    b"l_onoff\0" as *const u8 as *const ::core::ffi::c_char,
                    linger_val.l_onoff as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"l_linger\0" as *const u8 as *const ::core::ffi::c_char,
                    linger_val.l_linger as zend_long,
                );
                return;
            }
            20 | 21 => {
                optlen = ::core::mem::size_of::<timeval>() as socklen_t;
                if getsockopt(
                    (*php_sock).bsd_socket as ::core::ffi::c_int,
                    level as ::core::ffi::c_int,
                    optname as ::core::ffi::c_int,
                    &raw mut timeout as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    &raw mut optlen,
                ) != 0 as ::core::ffi::c_int
                {
                    let mut _err_2: ::core::ffi::c_int = *__errno_location();
                    (*php_sock).error = _err_2;
                    sockets_globals.last_error = _err_2;
                    if _err_2 != EAGAIN && _err_2 != EWOULDBLOCK && _err_2 != EINPROGRESS
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                            b"Unable to retrieve socket option\0" as *const u8
                                as *const ::core::ffi::c_char,
                            _err_2,
                            sockets_strerror(_err_2),
                        );
                    }
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                tv.tv_sec = timeout.tv_sec;
                tv.tv_usec = timeout.tv_usec;
                let mut __arr_4: *mut zend_array = if 0 != 0 {
                    if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(2 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(2 as uint32_t) as *mut zend_array
                };
                let mut __z_5: *mut zval = return_value;
                (*__z_5).value.arr = __arr_4 as *mut zend_array;
                (*__z_5).u1.type_info = IS_ARRAY_EX as uint32_t;
                add_assoc_long(
                    return_value,
                    b"sec\0" as *const u8 as *const ::core::ffi::c_char,
                    tv.tv_sec as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"usec\0" as *const u8 as *const ::core::ffi::c_char,
                    tv.tv_usec as zend_long,
                );
                return;
            }
            55 => {
                let mut minfo: [uint32_t; 9] = [0; 9];
                optlen = ::core::mem::size_of::<[uint32_t; 9]>() as socklen_t;
                if getsockopt(
                    (*php_sock).bsd_socket as ::core::ffi::c_int,
                    level as ::core::ffi::c_int,
                    optname as ::core::ffi::c_int,
                    &raw mut minfo as *mut uint32_t as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    &raw mut optlen,
                ) != 0 as ::core::ffi::c_int
                {
                    let mut _err_3: ::core::ffi::c_int = *__errno_location();
                    (*php_sock).error = _err_3;
                    sockets_globals.last_error = _err_3;
                    if _err_3 != EAGAIN && _err_3 != EWOULDBLOCK && _err_3 != EINPROGRESS
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                            b"Unable to retrieve socket option\0" as *const u8
                                as *const ::core::ffi::c_char,
                            _err_3,
                            sockets_strerror(_err_3),
                        );
                    }
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                if (optlen as usize != ::core::mem::size_of::<[uint32_t; 9]>() as usize)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Unable to retrieve all socket meminfo data\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                let mut __arr_5: *mut zend_array = if 0 != 0 {
                    if 9 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(9 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(9 as uint32_t) as *mut zend_array
                };
                let mut __z_6: *mut zval = return_value;
                (*__z_6).value.arr = __arr_5 as *mut zend_array;
                (*__z_6).u1.type_info = IS_ARRAY_EX as uint32_t;
                add_assoc_long(
                    return_value,
                    b"rmem_alloc\0" as *const u8 as *const ::core::ffi::c_char,
                    minfo[SK_MEMINFO_RMEM_ALLOC as ::core::ffi::c_int as usize]
                        as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"rcvbuf\0" as *const u8 as *const ::core::ffi::c_char,
                    minfo[SK_MEMINFO_RCVBUF as ::core::ffi::c_int as usize] as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"wmem_alloc\0" as *const u8 as *const ::core::ffi::c_char,
                    minfo[SK_MEMINFO_WMEM_ALLOC as ::core::ffi::c_int as usize]
                        as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"sndbuf\0" as *const u8 as *const ::core::ffi::c_char,
                    minfo[SK_MEMINFO_SNDBUF as ::core::ffi::c_int as usize] as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"fwd_alloc\0" as *const u8 as *const ::core::ffi::c_char,
                    minfo[SK_MEMINFO_FWD_ALLOC as ::core::ffi::c_int as usize]
                        as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"wmem_queued\0" as *const u8 as *const ::core::ffi::c_char,
                    minfo[SK_MEMINFO_WMEM_QUEUED as ::core::ffi::c_int as usize]
                        as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"optmem\0" as *const u8 as *const ::core::ffi::c_char,
                    minfo[SK_MEMINFO_OPTMEM as ::core::ffi::c_int as usize] as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"backlog\0" as *const u8 as *const ::core::ffi::c_char,
                    minfo[SK_MEMINFO_BACKLOG as ::core::ffi::c_int as usize] as zend_long,
                );
                add_assoc_long(
                    return_value,
                    b"drops\0" as *const u8 as *const ::core::ffi::c_char,
                    minfo[SK_MEMINFO_DROPS as ::core::ffi::c_int as usize] as zend_long,
                );
                return;
            }
            _ => {}
        }
    }
    optlen = ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t;
    other_val = 0 as ::core::ffi::c_int;
    if getsockopt(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        level as ::core::ffi::c_int,
        optname as ::core::ffi::c_int,
        &raw mut other_val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut optlen,
    ) != 0 as ::core::ffi::c_int
    {
        let mut _err_4: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err_4;
        sockets_globals.last_error = _err_4;
        if _err_4 != EAGAIN && _err_4 != EWOULDBLOCK && _err_4 != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to retrieve socket option\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err_4,
                sockets_strerror(_err_4),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_one(optlen) {
        other_val = *(&raw mut other_val as *mut ::core::ffi::c_uchar)
            as ::core::ffi::c_int;
    }
    let mut __z_7: *mut zval = return_value;
    (*__z_7).value.lval = other_val as zend_long;
    (*__z_7).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_set_option(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg4: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut lv: linger = linger { l_onoff: 0, l_linger: 0 };
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut ov: ::core::ffi::c_int = 0;
    let mut optlen: ::core::ffi::c_int = 0;
    let mut retval: ::core::ffi::c_int = 0;
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut cbpf: [sock_filter; 8] = [
        sock_filter {
            code: 0 as __u16,
            jt: 0,
            jf: 0,
            k: 0,
        },
        sock_filter {
            code: 0,
            jt: 0,
            jf: 0,
            k: 0,
        },
        sock_filter {
            code: 0,
            jt: 0,
            jf: 0,
            k: 0,
        },
        sock_filter {
            code: 0,
            jt: 0,
            jf: 0,
            k: 0,
        },
        sock_filter {
            code: 0,
            jt: 0,
            jf: 0,
            k: 0,
        },
        sock_filter {
            code: 0,
            jt: 0,
            jf: 0,
            k: 0,
        },
        sock_filter {
            code: 0,
            jt: 0,
            jf: 0,
            k: 0,
        },
        sock_filter {
            code: 0,
            jt: 0,
            jf: 0,
            k: 0,
        },
    ];
    let mut bpfprog: sock_fprog = sock_fprog {
        len: 0,
        filter: ::core::ptr::null_mut::<sock_filter>(),
    };
    let mut level: zend_long = 0;
    let mut optname: zend_long = 0;
    let mut opt_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut opt_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut opt_props: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 4 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_129 = 11235674318412060590;
            } else {
                current_block_129 = 5634871135123216486;
            }
        } else {
            current_block_129 = 5634871135123216486;
        }
        match current_block_129 {
            11235674318412060590 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_129 = 11235674318412060590;
                        } else {
                            current_block_129 = 17233182392562552756;
                        }
                    } else {
                        current_block_129 = 17233182392562552756;
                    }
                    match current_block_129 {
                        11235674318412060590 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut level,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_129 = 11235674318412060590;
                                    } else {
                                        current_block_129 = 8716029205547827362;
                                    }
                                } else {
                                    current_block_129 = 8716029205547827362;
                                }
                                match current_block_129 {
                                    11235674318412060590 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut optname,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block_129 = 11235674318412060590;
                                                } else {
                                                    current_block_129 = 7019009297990327870;
                                                }
                                            } else {
                                                current_block_129 = 7019009297990327870;
                                            }
                                            match current_block_129 {
                                                11235674318412060590 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    zend_parse_arg_zval_deref(
                                                        _arg,
                                                        &raw mut arg4,
                                                        0 as ::core::ffi::c_int != 0,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    *__errno_location() = 0 as ::core::ffi::c_int;
    if level == IPPROTO_IP as ::core::ffi::c_int as zend_long {
        let mut res: ::core::ffi::c_int = php_do_setsockopt_ip_mcast(
            php_sock,
            level as ::core::ffi::c_int,
            optname as ::core::ffi::c_int,
            arg4,
        );
        if res == 1 as ::core::ffi::c_int {
            current_block = 10123181575195918929;
        } else if res == SUCCESS as ::core::ffi::c_int {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        } else {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else if level == IPPROTO_IPV6 as ::core::ffi::c_int as zend_long {
        let mut res_0: ::core::ffi::c_int = php_do_setsockopt_ipv6_mcast(
            php_sock,
            level as ::core::ffi::c_int,
            optname as ::core::ffi::c_int,
            arg4,
        );
        if res_0 == 1 as ::core::ffi::c_int {
            res_0 = php_do_setsockopt_ipv6_rfc3542(
                php_sock,
                level as ::core::ffi::c_int,
                optname as ::core::ffi::c_int,
                arg4,
            );
        }
        if res_0 == 1 as ::core::ffi::c_int {
            current_block = 10123181575195918929;
        } else if res_0 == SUCCESS as ::core::ffi::c_int {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        } else {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        if level == IPPROTO_TCP as ::core::ffi::c_int as zend_long {
            match optname {
                13 => {
                    if zval_get_type(arg4) as ::core::ffi::c_int != IS_STRING {
                        zend_argument_type_error(
                            4 as uint32_t,
                            b"must be of type string when argument #3 ($option) is TCP_CONGESTION, %s given\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            zend_zval_value_name(arg4),
                        );
                        return;
                    }
                    opt_ptr = &raw mut (*(*arg4).value.str_0).val
                        as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
                    optlen = (*(*arg4).value.str_0).len as ::core::ffi::c_int;
                    if setsockopt(
                        (*php_sock).bsd_socket as ::core::ffi::c_int,
                        level as ::core::ffi::c_int,
                        optname as ::core::ffi::c_int,
                        opt_ptr,
                        optlen as socklen_t,
                    ) != 0 as ::core::ffi::c_int
                    {
                        let mut _err: ::core::ffi::c_int = *__errno_location();
                        (*php_sock).error = _err;
                        sockets_globals.last_error = _err;
                        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                                b"Unable to set socket option\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                _err,
                                sockets_strerror(_err),
                            );
                        }
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    (*return_value).u1.type_info = IS_TRUE as uint32_t;
                    return;
                }
                _ => {}
            }
        }
        match optname {
            13 => {
                current_block = 162359820444412279;
                match current_block {
                    13129322016001977996 => {
                        ov = zval_get_long(arg4) as ::core::ffi::c_int;
                        if ov < 0 as ::core::ffi::c_int || ov > USHRT_MAX {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                            as ::core::ffi::c_int;
                        opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                    }
                    162359820444412279 => {
                        let l_onoff_key: [::core::ffi::c_char; 8] = ::core::mem::transmute::<
                            [u8; 8],
                            [::core::ffi::c_char; 8],
                        >(*b"l_onoff\0");
                        let l_linger_key: [::core::ffi::c_char; 9] = ::core::mem::transmute::<
                            [u8; 9],
                            [::core::ffi::c_char; 9],
                        >(*b"l_linger\0");
                        let mut l_onoff: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut l_linger: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is SO_LINGER, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        l_onoff = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_onoff_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_onoff.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        l_linger = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_linger_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_linger.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut val_lonoff: zend_long = zval_get_long(l_onoff);
                        let mut val_linger: zend_long = zval_get_long(l_linger);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        if php_zend_type_core::value_is_negative(val_lonoff)
                            || val_lonoff > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        if php_zend_type_core::value_is_negative(val_linger)
                            || val_linger > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        lv.l_onoff = val_lonoff as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        lv.l_linger = val_linger as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        optlen = ::core::mem::size_of::<linger>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut lv as *mut ::core::ffi::c_void;
                    }
                    12685080625118503836 => {
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_STRING {
                            zend_argument_type_error(
                                4 as uint32_t,
                                b"must be of type string when argument #3 ($option) is SO_BINDTODEVICE, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                zend_zval_value_name(arg4),
                            );
                            return;
                        }
                        opt_ptr = &raw mut (*(*arg4).value.str_0).val
                            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
                        optlen = (*(*arg4).value.str_0).len as ::core::ffi::c_int;
                    }
                    7395669587066523538 => {
                        let mut cbpf_val: zend_long = zval_get_long(arg4);
                        if php_zend_type_core::value_is_zero(cbpf_val) {
                            ov = 1 as ::core::ffi::c_int;
                            optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                            optname = SO_DETACH_BPF as zend_long;
                        } else {
                            let mut k: uint32_t = cbpf_val as uint32_t;
                            match k {
                                36 | 24 => {
                                    cbpf[0 as ::core::ffi::c_int as usize].code = (BPF_LD
                                        | BPF_W | BPF_ABS) as __u16;
                                    cbpf[0 as ::core::ffi::c_int as usize].k = (SKF_AD_OFF
                                        as uint32_t)
                                        .wrapping_add(k) as __u32;
                                    cbpf[1 as ::core::ffi::c_int as usize].code = (BPF_RET
                                        | BPF_A) as __u16;
                                    bpfprog.len = 2 as ::core::ffi::c_ushort;
                                }
                                _ => {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Unsupported CBPF filter\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                    return;
                                }
                            }
                            bpfprog.filter = &raw mut cbpf as *mut sock_filter;
                            optlen = ::core::mem::size_of::<sock_fprog>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut bpfprog as *mut ::core::ffi::c_void;
                        }
                    }
                    _ => {
                        let sec_key: [::core::ffi::c_char; 4] = ::core::mem::transmute::<
                            [u8; 4],
                            [::core::ffi::c_char; 4],
                        >(*b"sec\0");
                        let usec_key: [::core::ffi::c_char; 5] = ::core::mem::transmute::<
                            [u8; 5],
                            [::core::ffi::c_char; 5],
                        >(*b"usec\0");
                        let mut sec: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut usec: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is %s, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    if optname == SO_RCVTIMEO as zend_long {
                                        b"SO_RCVTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"SO_SNDTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        sec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const sec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(sec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const sec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        usec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const usec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(usec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const usec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut valsec: zend_long = zval_get_long(sec);
                        let mut valusec: zend_long = zval_get_long(usec);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        tv.tv_sec = valsec as __time_t;
                        tv.tv_usec = valusec as __suseconds_t;
                        optlen = ::core::mem::size_of::<timeval>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut tv as *mut ::core::ffi::c_void;
                    }
                }
                current_block = 15806463703875399666;
            }
            20 | 21 => {
                current_block = 12910424172428147174;
                match current_block {
                    13129322016001977996 => {
                        ov = zval_get_long(arg4) as ::core::ffi::c_int;
                        if ov < 0 as ::core::ffi::c_int || ov > USHRT_MAX {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                            as ::core::ffi::c_int;
                        opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                    }
                    162359820444412279 => {
                        let l_onoff_key: [::core::ffi::c_char; 8] = ::core::mem::transmute::<
                            [u8; 8],
                            [::core::ffi::c_char; 8],
                        >(*b"l_onoff\0");
                        let l_linger_key: [::core::ffi::c_char; 9] = ::core::mem::transmute::<
                            [u8; 9],
                            [::core::ffi::c_char; 9],
                        >(*b"l_linger\0");
                        let mut l_onoff: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut l_linger: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is SO_LINGER, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        l_onoff = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_onoff_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_onoff.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        l_linger = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_linger_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_linger.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut val_lonoff: zend_long = zval_get_long(l_onoff);
                        let mut val_linger: zend_long = zval_get_long(l_linger);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        if php_zend_type_core::value_is_negative(val_lonoff)
                            || val_lonoff > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        if php_zend_type_core::value_is_negative(val_linger)
                            || val_linger > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        lv.l_onoff = val_lonoff as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        lv.l_linger = val_linger as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        optlen = ::core::mem::size_of::<linger>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut lv as *mut ::core::ffi::c_void;
                    }
                    12685080625118503836 => {
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_STRING {
                            zend_argument_type_error(
                                4 as uint32_t,
                                b"must be of type string when argument #3 ($option) is SO_BINDTODEVICE, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                zend_zval_value_name(arg4),
                            );
                            return;
                        }
                        opt_ptr = &raw mut (*(*arg4).value.str_0).val
                            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
                        optlen = (*(*arg4).value.str_0).len as ::core::ffi::c_int;
                    }
                    7395669587066523538 => {
                        let mut cbpf_val: zend_long = zval_get_long(arg4);
                        if php_zend_type_core::value_is_zero(cbpf_val) {
                            ov = 1 as ::core::ffi::c_int;
                            optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                            optname = SO_DETACH_BPF as zend_long;
                        } else {
                            let mut k: uint32_t = cbpf_val as uint32_t;
                            match k {
                                36 | 24 => {
                                    cbpf[0 as ::core::ffi::c_int as usize].code = (BPF_LD
                                        | BPF_W | BPF_ABS) as __u16;
                                    cbpf[0 as ::core::ffi::c_int as usize].k = (SKF_AD_OFF
                                        as uint32_t)
                                        .wrapping_add(k) as __u32;
                                    cbpf[1 as ::core::ffi::c_int as usize].code = (BPF_RET
                                        | BPF_A) as __u16;
                                    bpfprog.len = 2 as ::core::ffi::c_ushort;
                                }
                                _ => {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Unsupported CBPF filter\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                    return;
                                }
                            }
                            bpfprog.filter = &raw mut cbpf as *mut sock_filter;
                            optlen = ::core::mem::size_of::<sock_fprog>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut bpfprog as *mut ::core::ffi::c_void;
                        }
                    }
                    _ => {
                        let sec_key: [::core::ffi::c_char; 4] = ::core::mem::transmute::<
                            [u8; 4],
                            [::core::ffi::c_char; 4],
                        >(*b"sec\0");
                        let usec_key: [::core::ffi::c_char; 5] = ::core::mem::transmute::<
                            [u8; 5],
                            [::core::ffi::c_char; 5],
                        >(*b"usec\0");
                        let mut sec: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut usec: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is %s, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    if optname == SO_RCVTIMEO as zend_long {
                                        b"SO_RCVTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"SO_SNDTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        sec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const sec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(sec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const sec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        usec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const usec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(usec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const usec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut valsec: zend_long = zval_get_long(sec);
                        let mut valusec: zend_long = zval_get_long(usec);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        tv.tv_sec = valsec as __time_t;
                        tv.tv_usec = valusec as __suseconds_t;
                        optlen = ::core::mem::size_of::<timeval>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut tv as *mut ::core::ffi::c_void;
                    }
                }
                current_block = 15806463703875399666;
            }
            25 => {
                current_block = 12685080625118503836;
                match current_block {
                    13129322016001977996 => {
                        ov = zval_get_long(arg4) as ::core::ffi::c_int;
                        if ov < 0 as ::core::ffi::c_int || ov > USHRT_MAX {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                            as ::core::ffi::c_int;
                        opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                    }
                    162359820444412279 => {
                        let l_onoff_key: [::core::ffi::c_char; 8] = ::core::mem::transmute::<
                            [u8; 8],
                            [::core::ffi::c_char; 8],
                        >(*b"l_onoff\0");
                        let l_linger_key: [::core::ffi::c_char; 9] = ::core::mem::transmute::<
                            [u8; 9],
                            [::core::ffi::c_char; 9],
                        >(*b"l_linger\0");
                        let mut l_onoff: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut l_linger: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is SO_LINGER, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        l_onoff = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_onoff_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_onoff.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        l_linger = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_linger_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_linger.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut val_lonoff: zend_long = zval_get_long(l_onoff);
                        let mut val_linger: zend_long = zval_get_long(l_linger);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        if php_zend_type_core::value_is_negative(val_lonoff)
                            || val_lonoff > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        if php_zend_type_core::value_is_negative(val_linger)
                            || val_linger > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        lv.l_onoff = val_lonoff as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        lv.l_linger = val_linger as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        optlen = ::core::mem::size_of::<linger>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut lv as *mut ::core::ffi::c_void;
                    }
                    12685080625118503836 => {
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_STRING {
                            zend_argument_type_error(
                                4 as uint32_t,
                                b"must be of type string when argument #3 ($option) is SO_BINDTODEVICE, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                zend_zval_value_name(arg4),
                            );
                            return;
                        }
                        opt_ptr = &raw mut (*(*arg4).value.str_0).val
                            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
                        optlen = (*(*arg4).value.str_0).len as ::core::ffi::c_int;
                    }
                    7395669587066523538 => {
                        let mut cbpf_val: zend_long = zval_get_long(arg4);
                        if php_zend_type_core::value_is_zero(cbpf_val) {
                            ov = 1 as ::core::ffi::c_int;
                            optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                            optname = SO_DETACH_BPF as zend_long;
                        } else {
                            let mut k: uint32_t = cbpf_val as uint32_t;
                            match k {
                                36 | 24 => {
                                    cbpf[0 as ::core::ffi::c_int as usize].code = (BPF_LD
                                        | BPF_W | BPF_ABS) as __u16;
                                    cbpf[0 as ::core::ffi::c_int as usize].k = (SKF_AD_OFF
                                        as uint32_t)
                                        .wrapping_add(k) as __u32;
                                    cbpf[1 as ::core::ffi::c_int as usize].code = (BPF_RET
                                        | BPF_A) as __u16;
                                    bpfprog.len = 2 as ::core::ffi::c_ushort;
                                }
                                _ => {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Unsupported CBPF filter\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                    return;
                                }
                            }
                            bpfprog.filter = &raw mut cbpf as *mut sock_filter;
                            optlen = ::core::mem::size_of::<sock_fprog>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut bpfprog as *mut ::core::ffi::c_void;
                        }
                    }
                    _ => {
                        let sec_key: [::core::ffi::c_char; 4] = ::core::mem::transmute::<
                            [u8; 4],
                            [::core::ffi::c_char; 4],
                        >(*b"sec\0");
                        let usec_key: [::core::ffi::c_char; 5] = ::core::mem::transmute::<
                            [u8; 5],
                            [::core::ffi::c_char; 5],
                        >(*b"usec\0");
                        let mut sec: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut usec: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is %s, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    if optname == SO_RCVTIMEO as zend_long {
                                        b"SO_RCVTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"SO_SNDTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        sec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const sec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(sec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const sec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        usec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const usec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(usec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const usec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut valsec: zend_long = zval_get_long(sec);
                        let mut valusec: zend_long = zval_get_long(usec);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        tv.tv_sec = valsec as __time_t;
                        tv.tv_usec = valusec as __suseconds_t;
                        optlen = ::core::mem::size_of::<timeval>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut tv as *mut ::core::ffi::c_void;
                    }
                }
                current_block = 15806463703875399666;
            }
            51 => {
                current_block = 7395669587066523538;
                match current_block {
                    13129322016001977996 => {
                        ov = zval_get_long(arg4) as ::core::ffi::c_int;
                        if ov < 0 as ::core::ffi::c_int || ov > USHRT_MAX {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                            as ::core::ffi::c_int;
                        opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                    }
                    162359820444412279 => {
                        let l_onoff_key: [::core::ffi::c_char; 8] = ::core::mem::transmute::<
                            [u8; 8],
                            [::core::ffi::c_char; 8],
                        >(*b"l_onoff\0");
                        let l_linger_key: [::core::ffi::c_char; 9] = ::core::mem::transmute::<
                            [u8; 9],
                            [::core::ffi::c_char; 9],
                        >(*b"l_linger\0");
                        let mut l_onoff: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut l_linger: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is SO_LINGER, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        l_onoff = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_onoff_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_onoff.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        l_linger = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_linger_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_linger.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut val_lonoff: zend_long = zval_get_long(l_onoff);
                        let mut val_linger: zend_long = zval_get_long(l_linger);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        if php_zend_type_core::value_is_negative(val_lonoff)
                            || val_lonoff > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        if php_zend_type_core::value_is_negative(val_linger)
                            || val_linger > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        lv.l_onoff = val_lonoff as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        lv.l_linger = val_linger as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        optlen = ::core::mem::size_of::<linger>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut lv as *mut ::core::ffi::c_void;
                    }
                    12685080625118503836 => {
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_STRING {
                            zend_argument_type_error(
                                4 as uint32_t,
                                b"must be of type string when argument #3 ($option) is SO_BINDTODEVICE, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                zend_zval_value_name(arg4),
                            );
                            return;
                        }
                        opt_ptr = &raw mut (*(*arg4).value.str_0).val
                            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
                        optlen = (*(*arg4).value.str_0).len as ::core::ffi::c_int;
                    }
                    7395669587066523538 => {
                        let mut cbpf_val: zend_long = zval_get_long(arg4);
                        if php_zend_type_core::value_is_zero(cbpf_val) {
                            ov = 1 as ::core::ffi::c_int;
                            optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                            optname = SO_DETACH_BPF as zend_long;
                        } else {
                            let mut k: uint32_t = cbpf_val as uint32_t;
                            match k {
                                36 | 24 => {
                                    cbpf[0 as ::core::ffi::c_int as usize].code = (BPF_LD
                                        | BPF_W | BPF_ABS) as __u16;
                                    cbpf[0 as ::core::ffi::c_int as usize].k = (SKF_AD_OFF
                                        as uint32_t)
                                        .wrapping_add(k) as __u32;
                                    cbpf[1 as ::core::ffi::c_int as usize].code = (BPF_RET
                                        | BPF_A) as __u16;
                                    bpfprog.len = 2 as ::core::ffi::c_ushort;
                                }
                                _ => {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Unsupported CBPF filter\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                    return;
                                }
                            }
                            bpfprog.filter = &raw mut cbpf as *mut sock_filter;
                            optlen = ::core::mem::size_of::<sock_fprog>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut bpfprog as *mut ::core::ffi::c_void;
                        }
                    }
                    _ => {
                        let sec_key: [::core::ffi::c_char; 4] = ::core::mem::transmute::<
                            [u8; 4],
                            [::core::ffi::c_char; 4],
                        >(*b"sec\0");
                        let usec_key: [::core::ffi::c_char; 5] = ::core::mem::transmute::<
                            [u8; 5],
                            [::core::ffi::c_char; 5],
                        >(*b"usec\0");
                        let mut sec: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut usec: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is %s, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    if optname == SO_RCVTIMEO as zend_long {
                                        b"SO_RCVTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"SO_SNDTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        sec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const sec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(sec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const sec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        usec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const usec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(usec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const usec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut valsec: zend_long = zval_get_long(sec);
                        let mut valusec: zend_long = zval_get_long(usec);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        tv.tv_sec = valsec as __time_t;
                        tv.tv_usec = valusec as __suseconds_t;
                        optlen = ::core::mem::size_of::<timeval>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut tv as *mut ::core::ffi::c_void;
                    }
                }
                current_block = 15806463703875399666;
            }
            103 => {
                current_block = 13129322016001977996;
                match current_block {
                    13129322016001977996 => {
                        ov = zval_get_long(arg4) as ::core::ffi::c_int;
                        if ov < 0 as ::core::ffi::c_int || ov > USHRT_MAX {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                            as ::core::ffi::c_int;
                        opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                    }
                    162359820444412279 => {
                        let l_onoff_key: [::core::ffi::c_char; 8] = ::core::mem::transmute::<
                            [u8; 8],
                            [::core::ffi::c_char; 8],
                        >(*b"l_onoff\0");
                        let l_linger_key: [::core::ffi::c_char; 9] = ::core::mem::transmute::<
                            [u8; 9],
                            [::core::ffi::c_char; 9],
                        >(*b"l_linger\0");
                        let mut l_onoff: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut l_linger: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is SO_LINGER, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        l_onoff = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_onoff_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_onoff.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        l_linger = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const l_linger_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(l_linger.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut val_lonoff: zend_long = zval_get_long(l_onoff);
                        let mut val_linger: zend_long = zval_get_long(l_linger);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        if php_zend_type_core::value_is_negative(val_lonoff)
                            || val_lonoff > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_onoff_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        if php_zend_type_core::value_is_negative(val_linger)
                            || val_linger > USHRT_MAX as zend_long
                        {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"\"%s\" must be between 0 and %u\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const l_linger_key as *const ::core::ffi::c_char,
                                USHRT_MAX,
                            );
                            return;
                        }
                        lv.l_onoff = val_lonoff as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        lv.l_linger = val_linger as ::core::ffi::c_ushort
                            as ::core::ffi::c_int;
                        optlen = ::core::mem::size_of::<linger>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut lv as *mut ::core::ffi::c_void;
                    }
                    12685080625118503836 => {
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_STRING {
                            zend_argument_type_error(
                                4 as uint32_t,
                                b"must be of type string when argument #3 ($option) is SO_BINDTODEVICE, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                zend_zval_value_name(arg4),
                            );
                            return;
                        }
                        opt_ptr = &raw mut (*(*arg4).value.str_0).val
                            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
                        optlen = (*(*arg4).value.str_0).len as ::core::ffi::c_int;
                    }
                    7395669587066523538 => {
                        let mut cbpf_val: zend_long = zval_get_long(arg4);
                        if php_zend_type_core::value_is_zero(cbpf_val) {
                            ov = 1 as ::core::ffi::c_int;
                            optlen = ::core::mem::size_of::<::core::ffi::c_int>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
                            optname = SO_DETACH_BPF as zend_long;
                        } else {
                            let mut k: uint32_t = cbpf_val as uint32_t;
                            match k {
                                36 | 24 => {
                                    cbpf[0 as ::core::ffi::c_int as usize].code = (BPF_LD
                                        | BPF_W | BPF_ABS) as __u16;
                                    cbpf[0 as ::core::ffi::c_int as usize].k = (SKF_AD_OFF
                                        as uint32_t)
                                        .wrapping_add(k) as __u32;
                                    cbpf[1 as ::core::ffi::c_int as usize].code = (BPF_RET
                                        | BPF_A) as __u16;
                                    bpfprog.len = 2 as ::core::ffi::c_ushort;
                                }
                                _ => {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Unsupported CBPF filter\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                    return;
                                }
                            }
                            bpfprog.filter = &raw mut cbpf as *mut sock_filter;
                            optlen = ::core::mem::size_of::<sock_fprog>()
                                as ::core::ffi::c_int;
                            opt_ptr = &raw mut bpfprog as *mut ::core::ffi::c_void;
                        }
                    }
                    _ => {
                        let sec_key: [::core::ffi::c_char; 4] = ::core::mem::transmute::<
                            [u8; 4],
                            [::core::ffi::c_char; 4],
                        >(*b"sec\0");
                        let usec_key: [::core::ffi::c_char; 5] = ::core::mem::transmute::<
                            [u8; 5],
                            [::core::ffi::c_char; 5],
                        >(*b"usec\0");
                        let mut sec: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut usec: *mut zval = ::core::ptr::null_mut::<zval>();
                        if zval_get_type(arg4) as ::core::ffi::c_int != IS_ARRAY {
                            if (zval_get_type(arg4) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_argument_type_error(
                                    4 as uint32_t,
                                    b"must be of type array when argument #3 ($option) is %s, %s given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    if optname == SO_RCVTIMEO as zend_long {
                                        b"SO_RCVTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    } else {
                                        b"SO_SNDTIMEO\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                    zend_zval_value_name(arg4),
                                );
                                return;
                            } else {
                                opt_props = zend_get_properties_for(
                                    arg4 as *mut zval,
                                    ZEND_PROP_PURPOSE_ARRAY_CAST,
                                );
                                opt_ht = if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                    opt_props
                                } else {
                                    &raw const zend_empty_array as *mut HashTable
                                };
                            }
                        } else {
                            opt_ht = (*arg4).value.arr as *mut HashTable;
                        }
                        sec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const sec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(sec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const sec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        usec = zend_hash_str_find_ind(
                            opt_ht,
                            &raw const usec_key as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(usec.is_null()) {
                            if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                                zend_array_release(opt_props as *mut zend_array);
                            }
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must have key \"%s\"\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw const usec_key as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        let mut valsec: zend_long = zval_get_long(sec);
                        let mut valusec: zend_long = zval_get_long(usec);
                        if php_zend_type_core::ptr_is_present(opt_props.is_null()) {
                            zend_array_release(opt_props as *mut zend_array);
                        }
                        tv.tv_sec = valsec as __time_t;
                        tv.tv_usec = valusec as __suseconds_t;
                        optlen = ::core::mem::size_of::<timeval>() as ::core::ffi::c_int;
                        opt_ptr = &raw mut tv as *mut ::core::ffi::c_void;
                    }
                }
                current_block = 15806463703875399666;
            }
            _ => {
                current_block = 10123181575195918929;
            }
        }
    }
    match current_block {
        10123181575195918929 => {
            ov = zval_get_long(arg4) as ::core::ffi::c_int;
            optlen = ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_int;
            opt_ptr = &raw mut ov as *mut ::core::ffi::c_void;
        }
        _ => {}
    }
    retval = setsockopt(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        level as ::core::ffi::c_int,
        optname as ::core::ffi::c_int,
        opt_ptr,
        optlen as socklen_t,
    );
    if retval != 0 as ::core::ffi::c_int {
        let mut _err_0: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err_0;
        sockets_globals.last_error = _err_0;
        if _err_0 != EAGAIN && _err_0 != EWOULDBLOCK && _err_0 != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to set socket option\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err_0,
                sockets_strerror(_err_0),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_create_pair(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut retval: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut fds_array_zval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: [*mut php_socket; 2] = [::core::ptr::null_mut::<php_socket>(); 2];
    let mut fds_array: [PHP_SOCKET; 2] = [0; 2];
    let mut domain: zend_long = 0;
    let mut type_0: zend_long = 0;
    let mut checktype: zend_long = 0;
    let mut protocol: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 4 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_127: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_127 = 1966075811433896587;
            } else {
                current_block_127 = 12147880666119273379;
            }
        } else {
            current_block_127 = 12147880666119273379;
        }
        match current_block_127 {
            1966075811433896587 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut domain,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_127 = 1966075811433896587;
                        } else {
                            current_block_127 = 14220266465818359136;
                        }
                    } else {
                        current_block_127 = 14220266465818359136;
                    }
                    match current_block_127 {
                        1966075811433896587 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut type_0,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_127 = 1966075811433896587;
                                    } else {
                                        current_block_127 = 15514718523126015390;
                                    }
                                } else {
                                    current_block_127 = 15514718523126015390;
                                }
                                match current_block_127 {
                                    1966075811433896587 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut protocol,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block_127 = 1966075811433896587;
                                                } else {
                                                    current_block_127 = 15586796709793571329;
                                                }
                                            } else {
                                                current_block_127 = 15586796709793571329;
                                            }
                                            match current_block_127 {
                                                1966075811433896587 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    zend_parse_arg_zval_deref(
                                                        _arg,
                                                        &raw mut fds_array_zval,
                                                        0 as ::core::ffi::c_int != 0,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if domain != AF_INET as zend_long && domain != AF_INET6 as zend_long
        && domain != AF_UNIX as zend_long
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be one of AF_UNIX, AF_INET6, or AF_INET\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    checktype = type_0;
    checktype
        &= !(SOCK_CLOEXEC as ::core::ffi::c_int | SOCK_NONBLOCK as ::core::ffi::c_int)
            as zend_long;
    if checktype > 10 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be one of SOCK_STREAM, SOCK_DGRAM, SOCK_SEQPACKET, SOCK_RAW, or SOCK_RDM optionally OR'ed with SOCK_CLOEXEC, SOCK_NONBLOCK\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if socketpair(
        domain as ::core::ffi::c_int,
        type_0 as ::core::ffi::c_int,
        protocol as ::core::ffi::c_int,
        &raw mut fds_array as *mut ::core::ffi::c_int,
    ) != 0 as ::core::ffi::c_int
    {
        sockets_globals.last_error = *__errno_location();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to create socket pair [%d]: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            *__errno_location(),
            sockets_strerror(*__errno_location()),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    fds_array_zval = zend_try_array_init_size(fds_array_zval, 2 as uint32_t);
    if php_zend_type_core::ptr_is_absent(fds_array_zval.is_null()) {
        return;
    }
    object_init_ex(
        (&raw mut retval as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
        socket_ce,
    );
    php_sock[0 as ::core::ffi::c_int as usize] = socket_from_obj(
        retval[0 as ::core::ffi::c_int as usize].value.obj as *mut zend_object,
    );
    object_init_ex(
        (&raw mut retval as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
        socket_ce,
    );
    php_sock[1 as ::core::ffi::c_int as usize] = socket_from_obj(
        retval[1 as ::core::ffi::c_int as usize].value.obj as *mut zend_object,
    );
    (*php_sock[0 as ::core::ffi::c_int as usize]).bsd_socket = fds_array[0
        as ::core::ffi::c_int as usize];
    (*php_sock[1 as ::core::ffi::c_int as usize]).bsd_socket = fds_array[1
        as ::core::ffi::c_int as usize];
    (*php_sock[0 as ::core::ffi::c_int as usize]).type_0 = domain as ::core::ffi::c_int;
    (*php_sock[1 as ::core::ffi::c_int as usize]).type_0 = domain as ::core::ffi::c_int;
    (*php_sock[0 as ::core::ffi::c_int as usize]).error = 0 as ::core::ffi::c_int;
    (*php_sock[1 as ::core::ffi::c_int as usize]).error = 0 as ::core::ffi::c_int;
    (*php_sock[0 as ::core::ffi::c_int as usize]).blocking = 1 as ::core::ffi::c_int;
    (*php_sock[1 as ::core::ffi::c_int as usize]).blocking = 1 as ::core::ffi::c_int;
    add_index_zval(
        fds_array_zval,
        0 as zend_ulong,
        (&raw mut retval as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    add_index_zval(
        fds_array_zval,
        1 as zend_ulong,
        (&raw mut retval as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_shutdown(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut how_shutdown: zend_long = 2 as zend_long;
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_73: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_73 = 7318352876044315808;
            } else {
                current_block_73 = 26972500619410423;
            }
        } else {
            current_block_73 = 26972500619410423;
        }
        match current_block_73 {
            7318352876044315808 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_73 = 7318352876044315808;
                        } else {
                            current_block_73 = 13826291924415791078;
                        }
                    } else {
                        current_block_73 = 13826291924415791078;
                    }
                    match current_block_73 {
                        7318352876044315808 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut how_shutdown,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if how_shutdown < SHUT_RD as ::core::ffi::c_int as zend_long
        || how_shutdown > SHUT_RDWR as ::core::ffi::c_int as zend_long
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be one of SHUT_RD, SHUT_WR or SHUT_RDWR\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if shutdown(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        how_shutdown as ::core::ffi::c_int,
    ) != 0 as ::core::ffi::c_int
    {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to shutdown socket\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_atmark(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut r: ::core::ffi::c_int = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14220266465818359136;
            } else {
                current_block_43 = 26972500619410423;
            }
        } else {
            current_block_43 = 26972500619410423;
        }
        match current_block_43 {
            14220266465818359136 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    r = sockatmark((*php_sock).bsd_socket as ::core::ffi::c_int);
    if r < 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to apply sockmark\0" as *const u8 as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else if r == 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_last_error(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 13619784596304402172;
            } else {
                current_block_44 = 11584701595673473500;
            }
        } else {
            current_block_44 = 11584701595673473500;
        }
        match current_block_44 {
            13619784596304402172 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 1 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(arg1.is_null()) {
        php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
        if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
            zend_argument_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                1 as uint32_t,
                b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.lval = (*php_sock).error as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
    } else {
        let mut __z_1: *mut zval = return_value;
        (*__z_1).value.lval = sockets_globals.last_error as zend_long;
        (*__z_1).u1.type_info = IS_LONG as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_clear_error(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 13619784596304402172;
            } else {
                current_block_44 = 11584701595673473500;
            }
        } else {
            current_block_44 = 11584701595673473500;
        }
        match current_block_44 {
            13619784596304402172 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    socket_ce,
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 1 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(arg1.is_null()) {
        php_sock = socket_from_obj((*arg1).value.obj as *mut zend_object);
        if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
            zend_argument_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                1 as uint32_t,
                b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        (*php_sock).error = 0 as ::core::ffi::c_int;
    } else {
        sockets_globals.last_error = 0 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn socket_import_file_descriptor(
    mut socket_0: PHP_SOCKET,
    mut retsock: *mut php_socket,
) -> bool {
    let mut type_0: ::core::ffi::c_int = 0;
    let mut type_len: socklen_t = ::core::mem::size_of::<::core::ffi::c_int>()
        as socklen_t;
    let mut addr: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut addr_len: socklen_t = ::core::mem::size_of::<php_sockaddr_storage>()
        as socklen_t;
    let mut t: ::core::ffi::c_int = 0;
    (*retsock).bsd_socket = socket_0;
    if getsockopt(
        socket_0 as ::core::ffi::c_int,
        SOL_SOCKET,
        SO_DOMAIN,
        &raw mut type_0 as *mut ::core::ffi::c_void,
        &raw mut type_len,
    ) == 0 as ::core::ffi::c_int
    {
        (*retsock).type_0 = type_0;
    } else if getsockname(
        socket_0 as ::core::ffi::c_int,
        __SOCKADDR_ARG {
            __sockaddr__: &raw mut addr as *mut sockaddr,
        },
        &raw mut addr_len,
    ) == 0 as ::core::ffi::c_int
    {
        (*retsock).type_0 = addr.ss_family as ::core::ffi::c_int;
    } else {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*retsock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to obtain socket family\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    t = fcntl(socket_0 as ::core::ffi::c_int, F_GETFL);
    if t == -(1 as ::core::ffi::c_int) {
        let mut _err_0: ::core::ffi::c_int = *__errno_location();
        (*retsock).error = _err_0;
        sockets_globals.last_error = _err_0;
        if _err_0 != EAGAIN && _err_0 != EWOULDBLOCK && _err_0 != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to obtain blocking state\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err_0,
                sockets_strerror(_err_0),
            );
        }
        return 0 as ::core::ffi::c_int != 0;
    } else {
        (*retsock).blocking = (php_zend_type_core::flags_are_clear(t, O_NONBLOCK)) as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_import_stream(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zstream: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut retsock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut socket_0: PHP_SOCKET = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 1434579379687443766;
            } else {
                current_block_41 = 12147880666119273379;
            }
        } else {
            current_block_41 = 12147880666119273379;
        }
        match current_block_41 {
            1434579379687443766 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_resource(
                    _arg,
                    &raw mut zstream,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    stream = zend_fetch_resource2_ex(
        zstream,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        php_file_le_stream(),
        php_file_le_pstream(),
    ) as *mut php_stream;
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return;
    }
    if _php_stream_cast(
        stream,
        2 as ::core::ffi::c_int,
        &raw mut socket_0 as *mut *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    object_init_ex(return_value, socket_ce);
    retsock = socket_from_obj((*return_value).value.obj as *mut zend_object);
    if !socket_import_file_descriptor(socket_0, retsock) {
        (*retsock).bsd_socket = -(1 as ::core::ffi::c_int) as PHP_SOCKET;
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _z1: *mut zval = &raw mut (*retsock).zstream;
    let mut _z2: *const zval = zstream;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    _php_stream_set_option(
        stream,
        2 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_export_stream(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zsocket: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut socket_0: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut stream_data: *mut php_netstream_data_t = ::core::ptr::null_mut::<
        php_netstream_data_t,
    >();
    let mut protocol: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut protocollen: size_t = 0 as size_t;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 5891011138178424807;
            } else {
                current_block_43 = 15089075282327824602;
            }
        } else {
            current_block_43 = 15089075282327824602;
        }
        match current_block_43 {
            5891011138178424807 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut zsocket,
                    socket_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(socket_ce.is_null()) {
                        _error = &raw mut (*(*socket_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    socket_0 = socket_from_obj((*zsocket).value.obj as *mut zend_object);
    if (*socket_0).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if !(zval_get_type(&raw mut (*socket_0).zstream) as ::core::ffi::c_int == IS_UNDEF) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut (*socket_0).zstream;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        return;
    }
    if (*socket_0).type_0 == PF_INET || (*socket_0).type_0 == PF_INET6 {
        let mut protoid: ::core::ffi::c_int = 0;
        let mut protoidlen: socklen_t = ::core::mem::size_of::<::core::ffi::c_int>()
            as socklen_t;
        getsockopt(
            (*socket_0).bsd_socket as ::core::ffi::c_int,
            SOL_SOCKET,
            SO_TYPE,
            &raw mut protoid as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut protoidlen,
        );
        if protoid == SOCK_STREAM as ::core::ffi::c_int {
            protoidlen = ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t;
            getsockopt(
                (*socket_0).bsd_socket as ::core::ffi::c_int,
                SOL_SOCKET,
                SO_PROTOCOL,
                &raw mut protoid as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                &raw mut protoidlen,
            );
            if protoid == IPPROTO_TCP as ::core::ffi::c_int {
                protocol = b"tcp://\0" as *const u8 as *const ::core::ffi::c_char;
                protocollen = (::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                    as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
        } else if protoid == SOCK_DGRAM as ::core::ffi::c_int {
            protocol = b"udp://\0" as *const u8 as *const ::core::ffi::c_char;
            protocollen = (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as size_t;
        }
    } else if (*socket_0).type_0 == PF_UNIX {
        let mut type_0: ::core::ffi::c_int = 0;
        let mut typelen: socklen_t = ::core::mem::size_of::<::core::ffi::c_int>()
            as socklen_t;
        getsockopt(
            (*socket_0).bsd_socket as ::core::ffi::c_int,
            SOL_SOCKET,
            SO_TYPE,
            &raw mut type_0 as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut typelen,
        );
        if type_0 == SOCK_STREAM as ::core::ffi::c_int {
            protocol = b"unix://\0" as *const u8 as *const ::core::ffi::c_char;
            protocollen = (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as size_t;
        } else if type_0 == SOCK_DGRAM as ::core::ffi::c_int {
            protocol = b"udg://\0" as *const u8 as *const ::core::ffi::c_char;
            protocollen = (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as size_t;
        }
    }
    if php_zend_type_core::ptr_is_present(protocol.is_null()) {
        stream = _php_stream_xport_create(
            protocol,
            protocollen,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<timeval>(),
            ::core::ptr::null_mut::<php_stream_context>(),
            ::core::ptr::null_mut::<*mut zend_string>(),
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        );
    }
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        stream = _php_stream_sock_open_from_socket(
            (*socket_0).bsd_socket as php_socket_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to create stream\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    stream_data = (*stream).abstract_0 as *mut php_netstream_data_t;
    (*stream_data).socket = (*socket_0).bsd_socket as php_socket_t;
    (*stream_data).is_blocked = php_zend_type_core::value_is_nonzero((*socket_0).blocking);
    (*stream_data).timeout.tv_sec = file_globals.default_socket_timeout as __time_t;
    (*stream_data).timeout.tv_usec = 0 as __suseconds_t;
    let mut __z_0: *mut zval = &raw mut (*socket_0).zstream;
    (*__z_0).value.res = (*stream).res;
    (*__z_0).u1.type_info = IS_RESOURCE_EX as uint32_t;
    (*stream).set___exposed(1 as uint16_t as uint16_t);
    let mut _z1_0: *mut zval = return_value;
    let mut _z2_0: *const zval = &raw mut (*socket_0).zstream;
    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
    (*_z1_0).value.counted = _gc_0;
    (*_z1_0).u1.type_info = _t_0;
    if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc_0).gc);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_addrinfo_lookup(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut service: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut service_len: size_t = 0 as size_t;
    let mut hostname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut hint: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zhints: *mut zval = ::core::ptr::null_mut::<zval>();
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
    let mut result: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut rp: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut res: *mut php_addrinfo = ::core::ptr::null_mut::<php_addrinfo>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 9521147444787763968;
            } else {
                current_block_100 = 15089075282327824602;
            }
        } else {
            current_block_100 = 15089075282327824602;
        }
        match current_block_100 {
            9521147444787763968 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path_str(
                    _arg,
                    &raw mut hostname,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_100 = 9521147444787763968;
                        } else {
                            current_block_100 = 11793792312832361944;
                        }
                    } else {
                        current_block_100 = 11793792312832361944;
                    }
                    match current_block_100 {
                        9521147444787763968 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_path(
                                _arg,
                                &raw mut service,
                                &raw mut service_len,
                                1 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_PATH as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_100 = 9521147444787763968;
                                    } else {
                                        current_block_100 = 851619935621435220;
                                    }
                                } else {
                                    current_block_100 = 851619935621435220;
                                }
                                match current_block_100 {
                                    9521147444787763968 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_array(
                                            _arg,
                                            &raw mut zhints,
                                            0 as ::core::ffi::c_int != 0,
                                            0 as ::core::ffi::c_int != 0,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    memset(
        &raw mut hints as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<addrinfo>() as size_t,
    );
    if php_zend_type_core::ptr_is_present(zhints.is_null()) && zend_hash_num_elements((*zhints).value.arr) > 0 as uint32_t {
        if ((*(*zhints).value.arr).u.flags
            & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
            != 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_argument_value_error(
                3 as uint32_t,
                b"must only contain array keys \"ai_flags\", \"ai_socktype\", \"ai_protocol\", or \"ai_family\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        let mut __ht: *const HashTable = (*zhints).value.arr;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = (*_p).key as *mut zend_string;
                hint = _z;
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    let mut failed: bool = false_0 != 0;
                    if zend_string_equals_cstr(
                        key,
                        b"ai_flags\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) {
                        let mut val: zend_long = zval_try_get_long(
                            hint,
                            &raw mut failed,
                        );
                        if failed {
                            zend_argument_type_error(
                                3 as uint32_t,
                                b"\"ai_flags\" key must be of type int, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                zend_zval_type_name(hint),
                            );
                            return;
                        }
                        if php_zend_type_core::value_is_negative(val) || val > INT_MAX as zend_long {
                            zend_argument_value_error(
                                3 as uint32_t,
                                b"\"ai_flags\" key must be between 0 and %d\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                INT_MAX,
                            );
                            return;
                        }
                        hints.ai_flags = val as ::core::ffi::c_int;
                    } else if zend_string_equals_cstr(
                        key,
                        b"ai_socktype\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) {
                        let mut val_0: zend_long = zval_try_get_long(
                            hint,
                            &raw mut failed,
                        );
                        if failed {
                            zend_argument_type_error(
                                3 as uint32_t,
                                b"\"ai_socktype\" key must be of type int, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                zend_zval_type_name(hint),
                            );
                            return;
                        }
                        if php_zend_type_core::value_is_negative(val_0) || val_0 > INT_MAX as zend_long {
                            zend_argument_value_error(
                                3 as uint32_t,
                                b"\"ai_socktype\" key must be between 0 and %d\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                INT_MAX,
                            );
                            return;
                        }
                        hints.ai_socktype = val_0 as ::core::ffi::c_int;
                    } else if zend_string_equals_cstr(
                        key,
                        b"ai_protocol\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) {
                        let mut val_1: zend_long = zval_try_get_long(
                            hint,
                            &raw mut failed,
                        );
                        if failed {
                            zend_argument_type_error(
                                3 as uint32_t,
                                b"\"ai_protocol\" key must be of type int, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                zend_zval_type_name(hint),
                            );
                            return;
                        }
                        if php_zend_type_core::value_is_negative(val_1) || val_1 > INT_MAX as zend_long {
                            zend_argument_value_error(
                                3 as uint32_t,
                                b"\"ai_protocol\" key must be between 0 and %d\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                INT_MAX,
                            );
                            return;
                        }
                        hints.ai_protocol = val_1 as ::core::ffi::c_int;
                    } else if zend_string_equals_cstr(
                        key,
                        b"ai_family\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) {
                        let mut val_2: zend_long = zval_try_get_long(
                            hint,
                            &raw mut failed,
                        );
                        if failed {
                            zend_argument_type_error(
                                3 as uint32_t,
                                b"\"ai_family\" key must be of type int, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                zend_zval_type_name(hint),
                            );
                            return;
                        }
                        if val_2 != AF_INET as zend_long
                            && val_2 != AF_INET6 as zend_long
                        {
                            zend_argument_value_error(
                                3 as uint32_t,
                                b"\"ai_family\" key must be AF_INET or AF_INET6\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                        hints.ai_family = val_2 as ::core::ffi::c_int;
                    } else {
                        zend_argument_value_error(
                            3 as uint32_t,
                            b"must only contain array keys \"ai_flags\", \"ai_socktype\", \"ai_protocol\", or \"ai_family\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        return;
                    }
                } else {
                    zend_argument_value_error(
                        3 as uint32_t,
                        b"must only contain array keys \"ai_flags\", \"ai_socktype\", \"ai_protocol\", or \"ai_family\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
            }
            _p = _p.offset(1);
        }
    }
    if getaddrinfo(
        &raw mut (*hostname).val as *mut ::core::ffi::c_char,
        service,
        &raw mut hints,
        &raw mut result,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __arr_2: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.arr = __arr_2 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    zend_hash_real_init_packed((*return_value).value.arr as *mut HashTable);
    rp = result;
    while php_zend_type_core::ptr_is_present(rp.is_null()) {
        if (*rp).ai_family != AF_UNSPEC {
            let mut zaddr: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            object_init_ex(&raw mut zaddr, address_info_ce);
            res = address_info_from_obj(zaddr.value.obj as *mut zend_object);
            memcpy(
                &raw mut (*res).addrinfo as *mut ::core::ffi::c_void,
                rp as *const ::core::ffi::c_void,
                ::core::mem::size_of::<addrinfo>() as size_t,
            );
            (*res).addrinfo.ai_addr = (if 0 != 0 {
                if (*rp).ai_addrlen <= 8 as socklen_t {
                    _emalloc_8()
                } else if (*rp).ai_addrlen <= 16 as socklen_t {
                    _emalloc_16()
                } else if (*rp).ai_addrlen <= 24 as socklen_t {
                    _emalloc_24()
                } else if (*rp).ai_addrlen <= 32 as socklen_t {
                    _emalloc_32()
                } else if (*rp).ai_addrlen <= 40 as socklen_t {
                    _emalloc_40()
                } else if (*rp).ai_addrlen <= 48 as socklen_t {
                    _emalloc_48()
                } else if (*rp).ai_addrlen <= 56 as socklen_t {
                    _emalloc_56()
                } else if (*rp).ai_addrlen <= 64 as socklen_t {
                    _emalloc_64()
                } else if (*rp).ai_addrlen <= 80 as socklen_t {
                    _emalloc_80()
                } else if (*rp).ai_addrlen <= 96 as socklen_t {
                    _emalloc_96()
                } else if (*rp).ai_addrlen <= 112 as socklen_t {
                    _emalloc_112()
                } else if (*rp).ai_addrlen <= 128 as socklen_t {
                    _emalloc_128()
                } else if (*rp).ai_addrlen <= 160 as socklen_t {
                    _emalloc_160()
                } else if (*rp).ai_addrlen <= 192 as socklen_t {
                    _emalloc_192()
                } else if (*rp).ai_addrlen <= 224 as socklen_t {
                    _emalloc_224()
                } else if (*rp).ai_addrlen <= 256 as socklen_t {
                    _emalloc_256()
                } else if (*rp).ai_addrlen <= 320 as socklen_t {
                    _emalloc_320()
                } else if (*rp).ai_addrlen <= 384 as socklen_t {
                    _emalloc_384()
                } else if (*rp).ai_addrlen <= 448 as socklen_t {
                    _emalloc_448()
                } else if (*rp).ai_addrlen <= 512 as socklen_t {
                    _emalloc_512()
                } else if (*rp).ai_addrlen <= 640 as socklen_t {
                    _emalloc_640()
                } else if (*rp).ai_addrlen <= 768 as socklen_t {
                    _emalloc_768()
                } else if (*rp).ai_addrlen <= 896 as socklen_t {
                    _emalloc_896()
                } else if (*rp).ai_addrlen <= 1024 as socklen_t {
                    _emalloc_1024()
                } else if (*rp).ai_addrlen <= 1280 as socklen_t {
                    _emalloc_1280()
                } else if (*rp).ai_addrlen <= 1536 as socklen_t {
                    _emalloc_1536()
                } else if (*rp).ai_addrlen <= 1792 as socklen_t {
                    _emalloc_1792()
                } else if (*rp).ai_addrlen <= 2048 as socklen_t {
                    _emalloc_2048()
                } else if (*rp).ai_addrlen <= 2560 as socklen_t {
                    _emalloc_2560()
                } else if (*rp).ai_addrlen <= 3072 as socklen_t {
                    _emalloc_3072()
                } else if (*rp).ai_addrlen as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large((*rp).ai_addrlen as size_t)
                } else {
                    _emalloc_huge((*rp).ai_addrlen as size_t)
                }
            } else {
                _emalloc((*rp).ai_addrlen as size_t)
            }) as *mut sockaddr;
            memcpy(
                (*res).addrinfo.ai_addr as *mut ::core::ffi::c_void,
                (*rp).ai_addr as *const ::core::ffi::c_void,
                (*rp).ai_addrlen as size_t,
            );
            if php_zend_type_core::ptr_is_present((*rp).ai_canonname.is_null()) {
                (*res).addrinfo.ai_canonname = _estrdup((*rp).ai_canonname);
            }
            add_next_index_zval(return_value, &raw mut zaddr);
        }
        rp = (*rp).ai_next;
    }
    freeaddrinfo(result);
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_addrinfo_bind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ai: *mut php_addrinfo = ::core::ptr::null_mut::<php_addrinfo>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14220266465818359136;
            } else {
                current_block_43 = 26972500619410423;
            }
        } else {
            current_block_43 = 26972500619410423;
        }
        match current_block_43 {
            14220266465818359136 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    address_info_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(address_info_ce.is_null()) {
                        _error = &raw mut (*(*address_info_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    ai = address_info_from_obj((*arg1).value.obj as *mut zend_object);
    if (*ai).addrinfo.ai_protocol <= USHRT_MAX && (*ai).addrinfo.ai_family == AF_PACKET {
        (*ai).addrinfo.ai_protocol = __bswap_16((*ai).addrinfo.ai_protocol as __uint16_t)
            as ::core::ffi::c_int;
    }
    object_init_ex(return_value, socket_ce);
    php_sock = socket_from_obj((*return_value).value.obj as *mut zend_object);
    (*php_sock).bsd_socket = socket(
        (*ai).addrinfo.ai_family,
        (*ai).addrinfo.ai_socktype,
        (*ai).addrinfo.ai_protocol,
    ) as PHP_SOCKET;
    (*php_sock).type_0 = (*ai).addrinfo.ai_family;
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        sockets_globals.last_error = *__errno_location();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to create socket [%d]: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            *__errno_location(),
            sockets_strerror(*__errno_location()),
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*php_sock).error = 0 as ::core::ffi::c_int;
    (*php_sock).blocking = 1 as ::core::ffi::c_int;
    if bind(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        __CONST_SOCKADDR_ARG {
            __sockaddr__: (*ai).addrinfo.ai_addr,
        },
        (*ai).addrinfo.ai_addrlen,
    ) != 0 as ::core::ffi::c_int
    {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to bind address\0" as *const u8 as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        close((*php_sock).bsd_socket as ::core::ffi::c_int);
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_addrinfo_connect(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ai: *mut php_addrinfo = ::core::ptr::null_mut::<php_addrinfo>();
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14220266465818359136;
            } else {
                current_block_43 = 26972500619410423;
            }
        } else {
            current_block_43 = 26972500619410423;
        }
        match current_block_43 {
            14220266465818359136 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    address_info_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(address_info_ce.is_null()) {
                        _error = &raw mut (*(*address_info_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    ai = address_info_from_obj((*arg1).value.obj as *mut zend_object);
    if (*ai).addrinfo.ai_protocol <= USHRT_MAX && (*ai).addrinfo.ai_family == AF_PACKET {
        (*ai).addrinfo.ai_protocol = __bswap_16((*ai).addrinfo.ai_protocol as __uint16_t)
            as ::core::ffi::c_int;
    }
    object_init_ex(return_value, socket_ce);
    php_sock = socket_from_obj((*return_value).value.obj as *mut zend_object);
    (*php_sock).bsd_socket = socket(
        (*ai).addrinfo.ai_family,
        (*ai).addrinfo.ai_socktype,
        (*ai).addrinfo.ai_protocol,
    ) as PHP_SOCKET;
    (*php_sock).type_0 = (*ai).addrinfo.ai_family;
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        sockets_globals.last_error = *__errno_location();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to create socket [%d]: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            *__errno_location(),
            sockets_strerror(*__errno_location()),
        );
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*php_sock).error = 0 as ::core::ffi::c_int;
    (*php_sock).blocking = 1 as ::core::ffi::c_int;
    if connect(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        __CONST_SOCKADDR_ARG {
            __sockaddr__: (*ai).addrinfo.ai_addr,
        },
        (*ai).addrinfo.ai_addrlen,
    ) != 0 as ::core::ffi::c_int
    {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Unable to connect address\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        close((*php_sock).bsd_socket as ::core::ffi::c_int);
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_addrinfo_explain(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut sockaddr: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ai: *mut php_addrinfo = ::core::ptr::null_mut::<php_addrinfo>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 16738040538446813684;
            } else {
                current_block_43 = 13797916685926291137;
            }
        } else {
            current_block_43 = 13797916685926291137;
        }
        match current_block_43 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut arg1,
                    address_info_ce,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_present(address_info_ce.is_null()) {
                        _error = &raw mut (*(*address_info_ce).name).val
                            as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    ai = address_info_from_obj((*arg1).value.obj as *mut zend_object);
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"ai_flags\0" as *const u8 as *const ::core::ffi::c_char,
        (*ai).addrinfo.ai_flags as zend_long,
    );
    add_assoc_long(
        return_value,
        b"ai_family\0" as *const u8 as *const ::core::ffi::c_char,
        (*ai).addrinfo.ai_family as zend_long,
    );
    add_assoc_long(
        return_value,
        b"ai_socktype\0" as *const u8 as *const ::core::ffi::c_char,
        (*ai).addrinfo.ai_socktype as zend_long,
    );
    add_assoc_long(
        return_value,
        b"ai_protocol\0" as *const u8 as *const ::core::ffi::c_char,
        (*ai).addrinfo.ai_protocol as zend_long,
    );
    if php_zend_type_core::ptr_is_present((*ai).addrinfo.ai_canonname.is_null()) {
        add_assoc_string(
            return_value,
            b"ai_canonname\0" as *const u8 as *const ::core::ffi::c_char,
            (*ai).addrinfo.ai_canonname,
        );
    }
    let mut __arr_1: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_1: *mut zval = &raw mut sockaddr;
    (*__z_1).value.arr = __arr_1 as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    match (*ai).addrinfo.ai_family {
        AF_INET => {
            let mut sa: *mut sockaddr_in = (*ai).addrinfo.ai_addr as *mut sockaddr_in;
            let mut addr: [::core::ffi::c_char; 16] = [0; 16];
            add_assoc_long(
                &raw mut sockaddr,
                b"sin_port\0" as *const u8 as *const ::core::ffi::c_char,
                __bswap_16((*sa).sin_port) as zend_long,
            );
            inet_ntop(
                (*ai).addrinfo.ai_family,
                &raw mut (*sa).sin_addr as *const ::core::ffi::c_void,
                &raw mut addr as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as socklen_t,
            );
            add_assoc_string(
                &raw mut sockaddr,
                b"sin_addr\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut addr as *mut ::core::ffi::c_char,
            );
        }
        AF_INET6 => {
            let mut sa_0: *mut sockaddr_in6 = (*ai).addrinfo.ai_addr
                as *mut sockaddr_in6;
            let mut addr_0: [::core::ffi::c_char; 46] = [0; 46];
            add_assoc_long(
                &raw mut sockaddr,
                b"sin6_port\0" as *const u8 as *const ::core::ffi::c_char,
                __bswap_16((*sa_0).sin6_port) as zend_long,
            );
            inet_ntop(
                (*ai).addrinfo.ai_family,
                &raw mut (*sa_0).sin6_addr as *const ::core::ffi::c_void,
                &raw mut addr_0 as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
            );
            add_assoc_string(
                &raw mut sockaddr,
                b"sin6_addr\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut addr_0 as *mut ::core::ffi::c_char,
            );
        }
        _ => {}
    }
    add_assoc_zval(
        return_value,
        b"ai_addr\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut sockaddr,
    );
}
pub const PHP_SOCKETS_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
#[inline]
unsafe extern "C" fn socket_from_obj(mut obj: *mut zend_object) -> *mut php_socket {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut php_socket;
}
pub const PHP_NORMAL_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_BINARY_READ: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const TCP_CONGESTION: zend_long = 13 as zend_long;
pub const BPF_A: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const SKF_AD_OFF: ::core::ffi::c_int = -(0x1000 as ::core::ffi::c_int);
pub const SKF_AD_QUEUE: uint32_t = 24 as uint32_t;
pub const SKF_AD_CPU: uint32_t = 36 as uint32_t;
#[inline]
unsafe extern "C" fn _php_check_fd_setsize(
    mut max_fd: *mut php_socket_t,
    mut setsize: ::core::ffi::c_int,
) -> bool {
    if *max_fd >= FD_SETSIZE {
        _php_emit_fd_setsize_warning(*max_fd);
        *max_fd = (FD_SETSIZE - 1 as ::core::ffi::c_int) as php_socket_t;
        return false_0 != 0;
    }
    return true_0 != 0;
}
pub const UDP_SEGMENT: zend_long = 103 as zend_long;
static mut arginfo_socket_select: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_socket_create_listen: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_socket_accept: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_set_nonblock: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_listen: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_socket_close: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_write: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_read: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_getsockname: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_create: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_connect: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_strerror: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_bind: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_recv: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_socket_send: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_socket_recvfrom: [zend_internal_arg_info; 7] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut arginfo_socket_sendto: [zend_internal_arg_info; 7] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut arginfo_socket_get_option: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_set_option: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_socket_create_pair: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_socket_shutdown: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_socket_atmark: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_last_error: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_clear_error: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_import_stream: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_export_stream: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_sendmsg: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_recvmsg: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_cmsg_space: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_addrinfo_lookup: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_socket_addrinfo_connect: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_socket_addrinfo_explain: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
pub static mut ext_functions: [zend_function_entry; 38] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 38];
unsafe extern "C" fn register_sockets_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"AF_UNIX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AF_INET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AF_INET6\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AF_PACKET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        17 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCK_STREAM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        SOCK_STREAM as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCK_DGRAM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        SOCK_DGRAM as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCK_RAW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        SOCK_RAW as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCK_SEQPACKET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        SOCK_SEQPACKET as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCK_RDM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        SOCK_RDM as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCK_DCCP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        SOCK_DCCP as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCK_CLOEXEC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        SOCK_CLOEXEC as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCK_NONBLOCK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        SOCK_NONBLOCK as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_OOB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_OOB as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_WAITALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_WAITALL as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_CTRUNC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_CTRUNC as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_TRUNC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_TRUNC as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_PEEK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_PEEK as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_DONTROUTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_DONTROUTE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_EOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_EOR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_EOF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_FIN as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_CONFIRM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_CONFIRM as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_ERRQUEUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_ERRQUEUE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_NOSIGNAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_NOSIGNAL as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_DONTWAIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_DONTWAIT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_MORE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_MORE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_WAITFORONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_WAITFORONE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_CMSG_CLOEXEC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_CMSG_CLOEXEC as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MSG_ZEROCOPY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        MSG_ZEROCOPY as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_DEBUG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_REUSEADDR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_REUSEPORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        15 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_KEEPALIVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        9 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_DONTROUTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_LINGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        13 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_BROADCAST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_OOBINLINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_SNDBUF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        7 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_RCVBUF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_SNDLOWAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        19 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_RCVLOWAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        18 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_SNDTIMEO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        21 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_RCVTIMEO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        20 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_BINDTODEVICE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        25 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_BINDTOIFINDEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        62 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOL_SOCKET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOMAXCONN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        4096 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_MARK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        36 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_INCOMING_CPU\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        49 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_MEMINFO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        55 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_BPF_EXTENSIONS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        48 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_BUSY_POLL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        46 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_OFF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        -(0x1000 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_PROTOCOL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_PKTTYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_IFINDEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_NLATTR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        12 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_NLATTR_NEST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        16 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_MARK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        20 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_QUEUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        24 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_HATYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        28 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_RXHASH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        32 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_CPU\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        36 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_ALU_XOR_X\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        40 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_VLAN_TAG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        44 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_VLAN_TAG_PRESENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        48 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_PAY_OFFSET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        52 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_RANDOM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        56 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_VLAN_TPID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        60 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SKF_AD_MAX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        64 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_CONGESTION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        13 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_SYNCNT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        7 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_ZEROCOPY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        60 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_NODELAY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_NOTSENT_LOWAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        25 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_DEFER_ACCEPT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        9 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_KEEPIDLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_KEEPINTVL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_KEEPCNT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_NORMAL_READ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_BINARY_READ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MCAST_JOIN_GROUP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        42 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MCAST_LEAVE_GROUP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        45 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MCAST_BLOCK_SOURCE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        43 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MCAST_UNBLOCK_SOURCE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        44 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MCAST_JOIN_SOURCE_GROUP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        46 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"MCAST_LEAVE_SOURCE_GROUP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        47 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_MULTICAST_IF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        32 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_MULTICAST_TTL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        33 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_MULTICAST_LOOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        34 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_BIND_ADDRESS_NO_PORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        24 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_MULTICAST_IF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        17 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_MULTICAST_HOPS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        18 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_MULTICAST_LOOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        19 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_V6ONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        26 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EPERM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EINTR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EIO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENXIO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_E2BIG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        7 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EBADF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        9 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EAGAIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        11 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOMEM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        12 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EACCES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        13 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EFAULT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        14 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOTBLK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        15 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EBUSY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        16 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EEXIST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        17 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EXDEV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        18 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENODEV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        19 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOTDIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        20 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EISDIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        21 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EINVAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        22 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENFILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        23 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EMFILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        24 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOTTY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        25 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOSPC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        28 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ESPIPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        29 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EROFS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        30 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EMLINK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        31 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EPIPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        32 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENAMETOOLONG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        36 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOLCK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        37 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOSYS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        38 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOTEMPTY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        39 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ELOOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        40 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EWOULDBLOCK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        11 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOMSG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        42 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EIDRM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        43 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ECHRNG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        44 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EL2NSYNC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        45 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EL3HLT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        46 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EL3RST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        47 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ELNRNG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        48 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EUNATCH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        49 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOCSI\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        50 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EL2HLT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        51 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EBADE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        52 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EBADR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        53 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EXFULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        54 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOANO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        55 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EBADRQC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        56 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EBADSLT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        57 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOSTR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        60 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENODATA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        61 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ETIME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        62 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOSR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        63 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENONET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        64 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EREMOTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        66 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOLINK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        67 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EADV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        68 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ESRMNT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        69 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ECOMM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        70 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EPROTO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        71 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EMULTIHOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        72 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EBADMSG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        74 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOTUNIQ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        76 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EBADFD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        77 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EREMCHG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        78 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ERESTART\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        85 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ESTRPIPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        86 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EUSERS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        87 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOTSOCK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        88 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EDESTADDRREQ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        89 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EMSGSIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        90 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EPROTOTYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        91 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOPROTOOPT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        92 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EPROTONOSUPPORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        93 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ESOCKTNOSUPPORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        94 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EOPNOTSUPP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        95 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EPFNOSUPPORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        96 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EAFNOSUPPORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        97 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EADDRINUSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        98 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EADDRNOTAVAIL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        99 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENETDOWN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        100 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENETUNREACH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        101 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENETRESET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        102 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ECONNABORTED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        103 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ECONNRESET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        104 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOBUFS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        105 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EISCONN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        106 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOTCONN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        107 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ESHUTDOWN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        108 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ETOOMANYREFS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        109 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ETIMEDOUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        110 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ECONNREFUSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        111 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EHOSTDOWN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        112 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EHOSTUNREACH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        113 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EALREADY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        114 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EINPROGRESS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        115 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EISNAM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        120 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EREMOTEIO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        121 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EDQUOT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        122 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_ENOMEDIUM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        123 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOCKET_EMEDIUMTYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        124 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPPROTO_IP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        IPPROTO_IP as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPPROTO_IPV6\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        IPPROTO_IPV6 as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOL_TCP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        IPPROTO_TCP as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOL_UDP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        IPPROTO_UDP as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SOL_UDPLITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        IPPROTO_UDPLITE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPPROTO_ICMP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        IPPROTO_ICMP as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPPROTO_ICMPV6\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        IPPROTO_ICMPV6 as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_UNICAST_HOPS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        16 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AI_PASSIVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AI_CANONNAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AI_NUMERICHOST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AI_V4MAPPED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AI_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AI_ADDRCONFIG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x20 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AI_IDN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x40 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AI_CANONIDN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x80 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"AI_NUMERICSERV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x400 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_RECVPKTINFO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        49 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_PKTINFO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        50 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_RECVHOPLIMIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        51 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_HOPLIMIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        52 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_RECVTCLASS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        66 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IPV6_TCLASS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        67 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SCM_RIGHTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        SCM_RIGHTS as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SCM_CREDENTIALS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        SCM_CREDENTIALS as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_PASSCRED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        16 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_ATTACH_REUSEPORT_CBPF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        51 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_DETACH_FILTER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        27 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SO_DETACH_BPF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        27 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_QUICKACK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        12 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"TCP_REPAIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        19 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_MTU_DISCOVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_PMTUDISC_DO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_PMTUDISC_DONT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_PMTUDISC_WANT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_PMTUDISC_PROBE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_PMTUDISC_INTERFACE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"IP_PMTUDISC_OMIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ETH_P_IP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x800 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ETH_P_IPV6\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x86dd as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ETH_P_LOOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x60 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"ETH_P_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"UDP_SEGMENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        103 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SHUT_RD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        SHUT_RD as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SHUT_WR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        SHUT_WR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SHUT_RDWR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        SHUT_RDWR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
unsafe extern "C" fn register_class_Socket() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"Socket\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Socket\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE)
            as uint32_t,
    );
    return class_entry;
}
unsafe extern "C" fn register_class_AddressInfo() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        properties_info: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        constants_table: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"AddressInfo\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"AddressInfo\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE)
            as uint32_t,
    );
    return class_entry;
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub const USHRT_MAX: ::core::ffi::c_int = __SHRT_MAX__ * 2 as ::core::ffi::c_int
    + 1 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __SHRT_MAX__: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EINPROGRESS: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    ext_functions = [
        _zend_function_entry {
            fname: b"socket_select\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_select
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_select as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_create_listen\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_create_listen
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_create_listen
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_accept\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_accept
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_accept as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_set_nonblock\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_set_nonblock
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_set_nonblock
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_set_block\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_set_block
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_set_nonblock
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_listen\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_listen
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_listen as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_close as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_write\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_write
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_write as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_read\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_read
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_read as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_getsockname\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_getsockname
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_getsockname
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_getpeername\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_getpeername
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_getsockname
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_create\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_create
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_create as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_connect\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_connect
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_connect
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_strerror\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_strerror
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_strerror
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_bind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_bind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_bind as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_recv\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_recv
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_recv as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_send\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_send
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_send as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_recvfrom\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_recvfrom
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_recvfrom
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_sendto\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_sendto
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_sendto as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_get_option\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_get_option
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_get_option
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_getopt\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_get_option
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_get_option
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_set_option\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_set_option
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_set_option
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_setopt\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_set_option
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_set_option
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_create_pair\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_create_pair
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_create_pair
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_shutdown\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_shutdown
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_shutdown
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_atmark\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_atmark
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_atmark as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_last_error\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_last_error
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_last_error
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_clear_error\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_clear_error
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_clear_error
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_import_stream\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_import_stream
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_import_stream
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_export_stream\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_export_stream
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_export_stream
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_sendmsg\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_sendmsg
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_sendmsg
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_recvmsg\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_recvmsg
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_recvmsg
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_cmsg_space\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_cmsg_space
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_cmsg_space
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_addrinfo_lookup\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_addrinfo_lookup
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_addrinfo_lookup
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_addrinfo_connect\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_addrinfo_connect
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_addrinfo_connect
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_addrinfo_bind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_addrinfo_bind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_addrinfo_connect
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"socket_addrinfo_explain\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_socket_addrinfo_explain
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_socket_addrinfo_explain
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_addrinfo_explain = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"address\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"AddressInfo\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_addrinfo_connect = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"address\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"AddressInfo\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_addrinfo_lookup = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"host\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"service\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"hints\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"[]\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_cmsg_space = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"level\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_recvmsg = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"message\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_sendmsg = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"message\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_export_stream = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_import_stream = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"stream\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_clear_error = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_last_error = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_atmark = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_shutdown = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"2\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_create_pair = [
        _zend_internal_arg_info {
            name: 4 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"domain\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"protocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pair\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_set_option = [
        _zend_internal_arg_info {
            name: 4 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"level\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"option\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_get_option = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"level\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"option\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_sendto = [
        _zend_internal_arg_info {
            name: 5 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"address\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"port\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_recvfrom = [
        _zend_internal_arg_info {
            name: 5 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"address\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"port\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_send = [
        _zend_internal_arg_info {
            name: 4 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_recv = [
        _zend_internal_arg_info {
            name: 4 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_bind = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"address\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"port\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_strerror = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"error_code\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_connect = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"address\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"port\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_create = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"domain\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"protocol\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_getsockname = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"address\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"port\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_read = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"PHP_BINARY_READ\0" as *const u8
                as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_write = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_close = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_listen = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"backlog\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_set_nonblock = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_accept = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"socket\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_socket_create_listen = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Socket\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"port\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"backlog\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"SOMAXCONN\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_socket_select = [
        _zend_internal_arg_info {
            name: 4 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"read\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"write\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"except\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"seconds\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"microseconds\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
