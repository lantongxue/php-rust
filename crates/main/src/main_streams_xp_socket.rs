// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_x25 {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_ns {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_iso {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_ipx {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_inarp {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_eon {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_dl {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_ax25 {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct sockaddr_at {
    _private: [u8; 0],
}

extern "C" {
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn fdopen(__fd: ::core::ffi::c_int, __modes: *const ::core::ffi::c_char) -> *mut FILE;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn add_assoc_bool_ex(arg: *mut zval, key: *const ::core::ffi::c_char, key_len: size_t, b: bool);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    static mut zend_empty_string: *mut zend_string;
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_is_true(op: *const zval) -> bool;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_stream_context_get_option(
        context: *const php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
    ) -> *mut zval;
    fn php_stream_notification_notify(
        context: *mut php_stream_context,
        notifycode: ::core::ffi::c_int,
        severity: ::core::ffi::c_int,
        xmsg: *mut ::core::ffi::c_char,
        xcode: ::core::ffi::c_int,
        bytes_sofar: size_t,
        bytes_max: size_t,
        ptr: *mut ::core::ffi::c_void,
    );
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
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
    fn listen(__fd: ::core::ffi::c_int, __n: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn shutdown(__fd: ::core::ffi::c_int, __how: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn php_socket_strerror(
        err: ::core::ffi::c_long,
        buf: *mut ::core::ffi::c_char,
        bufsize: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn php_network_connect_socket_to_host(
        host: *const ::core::ffi::c_char,
        port: ::core::ffi::c_ushort,
        socktype: ::core::ffi::c_int,
        asynchronous: ::core::ffi::c_int,
        timeout: *mut timeval,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
        bindto: *const ::core::ffi::c_char,
        bindport: ::core::ffi::c_ushort,
        sockopts: ::core::ffi::c_long,
    ) -> php_socket_t;
    fn php_network_connect_socket(
        sockfd: php_socket_t,
        addr: *const sockaddr,
        addrlen: socklen_t,
        asynchronous: ::core::ffi::c_int,
        timeout: *mut timeval,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_network_bind_socket_to_local_addr(
        host: *const ::core::ffi::c_char,
        port: ::core::ffi::c_uint,
        socktype: ::core::ffi::c_int,
        sockopts: ::core::ffi::c_long,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
    ) -> php_socket_t;
    fn php_network_accept_incoming(
        srvsock: php_socket_t,
        textaddr: *mut *mut zend_string,
        addr: *mut *mut sockaddr,
        addrlen: *mut socklen_t,
        timeout: *mut timeval,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
        tcp_nodelay: ::core::ffi::c_int,
    ) -> php_socket_t;
    fn php_network_get_sock_name(
        sock: php_socket_t,
        textaddr: *mut *mut zend_string,
        addr: *mut *mut sockaddr,
        addrlen: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn php_network_get_peer_name(
        sock: php_socket_t,
        textaddr: *mut *mut zend_string,
        addr: *mut *mut sockaddr,
        addrlen: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn php_network_populate_name_from_sockaddr(
        sa: *mut sockaddr,
        sl: socklen_t,
        textaddr: *mut *mut zend_string,
        addr: *mut *mut sockaddr,
        addrlen: *mut socklen_t,
    );
    fn php_set_sock_blocking(socketd: php_socket_t, block: bool) -> zend_result;
    fn poll(
        __fds: *mut pollfd,
        __nfds: nfds_t,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut file_globals: php_file_globals;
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
pub type zend_object_get_properties_for_t =
    Option<unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array>;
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
    pub module_startup_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub module_shutdown_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub request_startup_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub request_shutdown_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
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
pub type zif_handler = Option<unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> ()>;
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
    pub get_static_method:
        Option<unsafe extern "C" fn(*mut zend_class_entry, *mut zend_string) -> *mut zend_function>,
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
    pub get_current_data: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval>,
    pub get_current_key: Option<unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> ()>,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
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
    pub create_object: Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(*mut zend_class_entry, *mut zend_class_entry) -> ::core::ffi::c_int,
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
pub type zend_object_compare_t =
    Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type zend_object_do_operation_t =
    Option<unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result>;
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
pub type zend_object_get_debug_info_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable>;
pub type zend_object_count_elements_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result>;
pub type zend_object_cast_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result>;
pub type zend_object_get_class_name_t =
    Option<unsafe extern "C" fn(*const zend_object) -> *mut zend_string>;
pub type zend_object_get_constructor_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_function>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut HashTable>;
pub type zend_object_unset_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval) -> ()>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_string, *mut *mut ::core::ffi::c_void) -> (),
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
pub type zend_object_write_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ()>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int, *mut zval) -> *mut zval,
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
pub type zend_object_clone_obj_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_object>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type socklen_t = __socklen_t;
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
pub type zend_stat_t = stat;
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
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error:
        [u8; 2],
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

// Hand-written bitfield accessors (round 8): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_streams.h; the storage field holds the u16
// little-endian.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
    pub fn eof(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1
    }
    pub fn set_eof(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1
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
        unsafe extern "C" fn(*mut php_stream_wrapper, *mut php_stream) -> ::core::ffi::c_int,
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
        unsafe extern "C" fn(*mut php_stream, *const ::core::ffi::c_char, size_t) -> ssize_t,
    >,
    pub read:
        Option<unsafe extern "C" fn(*mut php_stream, *mut ::core::ffi::c_char, size_t) -> ssize_t>,
    pub close:
        Option<unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int>,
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
        unsafe extern "C" fn(*mut php_stream, *mut php_stream_statbuf) -> ::core::ffi::c_int,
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
pub const SHUT_RDWR: C2RustUnnamed_16 = 2;
pub const SHUT_WR: C2RustUnnamed_16 = 1;
pub const SHUT_RD: C2RustUnnamed_16 = 0;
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
    pub __in6_u: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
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
pub type php_stream_transport_factory_func = unsafe extern "C" fn(
    *const ::core::ffi::c_char,
    size_t,
    *const ::core::ffi::c_char,
    size_t,
    *const ::core::ffi::c_char,
    ::core::ffi::c_int,
    ::core::ffi::c_int,
    *mut timeval,
    *mut php_stream_context,
) -> *mut php_stream;
pub type php_stream_xport_send_recv_flags = ::core::ffi::c_uint;
pub const STREAM_PEEK: php_stream_xport_send_recv_flags = 2;
pub const STREAM_OOB: php_stream_xport_send_recv_flags = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_xport_param {
    pub op: C2RustUnnamed_20,
    pub want_addr_want_textaddr_want_errortext_how: [u8; 1],
    pub c2rust_padding: [u8; 3],
    pub inputs: C2RustUnnamed_19,
    pub outputs: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub client: *mut php_stream,
    pub addr: *mut sockaddr,
    pub addrlen: socklen_t,
    pub textaddr: *mut zend_string,
    pub error_text: *mut zend_string,
    pub returncode: ::core::ffi::c_int,
    pub error_code: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub name: *mut ::core::ffi::c_char,
    pub namelen: size_t,
    pub timeout: *mut timeval,
    pub addr: *mut sockaddr,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub addrlen: socklen_t,
    pub backlog: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
}
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const STREAM_XPORT_OP_SHUTDOWN: C2RustUnnamed_20 = 9;
pub const STREAM_XPORT_OP_SEND: C2RustUnnamed_20 = 8;
pub const STREAM_XPORT_OP_RECV: C2RustUnnamed_20 = 7;
pub const STREAM_XPORT_OP_GET_PEER_NAME: C2RustUnnamed_20 = 6;
pub const STREAM_XPORT_OP_GET_NAME: C2RustUnnamed_20 = 5;
pub const STREAM_XPORT_OP_CONNECT_ASYNC: C2RustUnnamed_20 = 4;
pub const STREAM_XPORT_OP_ACCEPT: C2RustUnnamed_20 = 3;
pub const STREAM_XPORT_OP_LISTEN: C2RustUnnamed_20 = 2;
pub const STREAM_XPORT_OP_CONNECT: C2RustUnnamed_20 = 1;
pub const STREAM_XPORT_OP_BIND: C2RustUnnamed_20 = 0;

// Hand-written bitfield getters (round 8): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Only getters
// are called in this TU; no setters are hand-written.
impl _php_stream_xport_param {
    pub fn want_addr(&self) -> ::core::ffi::c_uint {
        ((self.want_addr_want_textaddr_want_errortext_how[0] >> 0) & 1) as ::core::ffi::c_uint
    }
    pub fn want_textaddr(&self) -> ::core::ffi::c_uint {
        ((self.want_addr_want_textaddr_want_errortext_how[0] >> 1) & 1) as ::core::ffi::c_uint
    }
    pub fn want_errortext(&self) -> ::core::ffi::c_uint {
        ((self.want_addr_want_textaddr_want_errortext_how[0] >> 2) & 1) as ::core::ffi::c_uint
    }
    pub fn how(&self) -> ::core::ffi::c_uint {
        ((self.want_addr_want_textaddr_want_errortext_how[0] >> 3) & 3) as ::core::ffi::c_uint
    }
}
pub type php_stream_xport_param = _php_stream_xport_param;
pub type php_netstream_data_t = _php_netstream_data_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_netstream_data_t {
    pub socket: php_socket_t,
    pub is_blocked: bool,
    pub timeout_event: bool,
    pub timeout: timeval,
    pub ownsize: size_t,
}
pub type php_socket_t = ::core::ffi::c_int;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
pub type php_sockaddr_storage = sockaddr_storage;
pub type php_pollfd = pollfd;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pollfd {
    pub fd: ::core::ffi::c_int,
    pub events: ::core::ffi::c_short,
    pub revents: ::core::ffi::c_short,
}
pub type nfds_t = ::core::ffi::c_ulong;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
unsafe extern "C" fn add_assoc_bool(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut b: bool,
) {
    add_assoc_bool_ex(arg, key, strlen(key), b);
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
pub const PHP_STREAM_NOTIFIER_PROGRESS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_PROGRESS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_SEVERITY_INFO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_SUPPRESS_ERRORS: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_IO: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_BLOCKING: ::core::ffi::c_int = 1;
pub const PHP_STREAM_OPTION_READ_TIMEOUT: ::core::ffi::c_int = 4;
pub const PHP_STREAM_OPTION_XPORT_API: ::core::ffi::c_int = 7;
pub const PHP_STREAM_OPTION_META_DATA_API: ::core::ffi::c_int = 11;
pub const PHP_STREAM_OPTION_CHECK_LIVENESS: ::core::ffi::c_int = 12;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_RETURN_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_STREAM_OPTION_RETURN_NOTIMPL: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const PHP_STREAM_AS_STDIO: ::core::ffi::c_int = 0;
pub const PHP_STREAM_AS_FD: ::core::ffi::c_int = 1;
pub const PHP_STREAM_AS_SOCKETD: ::core::ffi::c_int = 2;
pub const PHP_STREAM_AS_FD_FOR_SELECT: ::core::ffi::c_int = 3;
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
#[no_mangle]
pub static mut php_stream_generic_socket_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_sockop_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_sockop_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_sockop_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_sockop_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"generic_socket\0" as *const u8 as *const ::core::ffi::c_char,
        seek: None,
        cast: Some(
            php_sockop_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_sockop_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_sockop_set_option
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    }
};
#[no_mangle]
pub static mut php_stream_socket_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_sockop_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_sockop_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_sockop_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_sockop_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"tcp_socket\0" as *const u8 as *const ::core::ffi::c_char,
        seek: None,
        cast: Some(
            php_sockop_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_sockop_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_tcp_sockop_set_option
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    }
};
unsafe extern "C" fn php_sockop_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut estr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut err: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut sock: *mut php_netstream_data_t = (*stream).abstract_0 as *mut php_netstream_data_t;
    let mut didwrite: ssize_t = 0;
    let mut ptimeout: *mut timeval = ::core::ptr::null_mut::<timeval>();
    if php_zend_type_core::ptr_is_absent(sock.is_null()) || (*sock).socket == -(1 as ::core::ffi::c_int) {
        return 0 as ssize_t;
    }
    if (*sock).timeout.tv_sec == -(1 as ::core::ffi::c_int) as __time_t {
        ptimeout = ::core::ptr::null_mut::<timeval>();
    } else {
        ptimeout = &raw mut (*sock).timeout;
    }
    '_retry: loop {
        didwrite = send(
            (*sock).socket as ::core::ffi::c_int,
            buf as *const ::core::ffi::c_void,
            count,
            if php_zend_type_core::value_is_nonzero((*sock).is_blocked as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(ptimeout.is_null()) {
                MSG_DONTWAIT as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            },
        );
        if !(php_zend_type_core::value_is_nonpositive(didwrite)) {
            current_block = 11307063007268554308;
            break;
        }
        estr = ::core::ptr::null_mut::<::core::ffi::c_char>();
        err = *__errno_location();
        if !(err == EAGAIN) {
            current_block = 2370887241019905314;
            break;
        }
        if (*sock).is_blocked {
            let mut retval: ::core::ffi::c_int = 0;
            (*sock).timeout_event = false_0 != 0;
            loop {
                retval = php_pollfd_for((*sock).socket, POLLOUT, ptimeout);
                if retval == 0 as ::core::ffi::c_int {
                    (*sock).timeout_event = true_0 != 0;
                    current_block = 2370887241019905314;
                    break '_retry;
                } else {
                    if retval > 0 as ::core::ffi::c_int {
                        break;
                    }
                    err = *__errno_location();
                    if !(err == EINTR) {
                        current_block = 2370887241019905314;
                        break '_retry;
                    }
                }
            }
        } else {
            return 0 as ssize_t;
        }
    }
    match current_block {
        2370887241019905314 => {
            if php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_SUPPRESS_ERRORS as uint32_t) {
                estr = php_socket_strerror(
                    err as ::core::ffi::c_long,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as size_t,
                );
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"Send of %zu bytes failed with errno=%d %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    count,
                    err,
                    estr,
                );
                _efree(estr as *mut ::core::ffi::c_void);
            }
        }
        _ => {}
    }
    if php_zend_type_core::value_is_positive(didwrite) {
        if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
            (*(*stream).ctx).ptr
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_void>()
        }) as *mut php_stream_context)
            .is_null()
            && !(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context))
                .notifier
                .is_null()
            && (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context)).notifier).mask & PHP_STREAM_NOTIFIER_PROGRESS != 0
        {
            let ref mut fresh3 = (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context))
                .notifier)
                .progress;
            *fresh3 = (*fresh3).wrapping_add(didwrite as size_t);
            let ref mut fresh4 = (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context))
                .notifier)
                .progress_max;
            *fresh4 = (*fresh4).wrapping_add(0 as size_t);
            if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context)
                .is_null()
                && !(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context))
                    .notifier
                    .is_null()
            {
                php_stream_notification_notify(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context,
                    PHP_STREAM_NOTIFY_PROGRESS,
                    PHP_STREAM_NOTIFY_SEVERITY_INFO,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                    (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context))
                        .notifier)
                        .progress,
                    (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context))
                        .notifier)
                        .progress_max,
                    NULL,
                );
            }
        }
    }
    return didwrite;
}
unsafe extern "C" fn php_sock_stream_wait_for_data(
    mut stream: *mut php_stream,
    mut sock: *mut php_netstream_data_t,
    mut has_buffered_data: bool,
) {
    let mut retval: ::core::ffi::c_int = 0;
    let mut ptimeout: *mut timeval = ::core::ptr::null_mut::<timeval>();
    let mut zero_timeout: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    if php_zend_type_core::ptr_is_absent(sock.is_null()) || (*sock).socket == -(1 as ::core::ffi::c_int) {
        return;
    }
    (*sock).timeout_event = false_0 != 0;
    if has_buffered_data {
        zero_timeout.tv_sec = 0 as __time_t;
        zero_timeout.tv_usec = 0 as __suseconds_t;
        ptimeout = &raw mut zero_timeout;
    } else if (*sock).timeout.tv_sec == -(1 as ::core::ffi::c_int) as __time_t {
        ptimeout = ::core::ptr::null_mut::<timeval>();
    } else {
        ptimeout = &raw mut (*sock).timeout;
    }
    loop {
        retval = php_pollfd_for((*sock).socket, PHP_POLLREADABLE, ptimeout);
        if retval == 0 as ::core::ffi::c_int {
            (*sock).timeout_event = true_0 != 0;
        }
        if retval >= 0 as ::core::ffi::c_int {
            break;
        }
        if *__errno_location() != EINTR {
            break;
        }
    }
}
unsafe extern "C" fn php_sockop_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut sock: *mut php_netstream_data_t = (*stream).abstract_0 as *mut php_netstream_data_t;
    if php_zend_type_core::ptr_is_absent(sock.is_null()) || (*sock).socket == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    let mut recv_flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*sock).is_blocked {
        let mut has_buffered_data: bool = (*stream).has_buffered_data() != 0;
        let mut dont_wait: bool = php_zend_type_core::value_is_nonzero(has_buffered_data as ::core::ffi::c_int)
            || php_zend_type_core::value_is_zero((*sock).timeout.tv_sec)
                && php_zend_type_core::value_is_zero((*sock).timeout.tv_usec);
        if php_zend_type_core::value_is_nonzero(dont_wait as ::core::ffi::c_int)
            || (*sock).timeout.tv_sec != -(1 as ::core::ffi::c_int) as __time_t
        {
            recv_flags = MSG_DONTWAIT as ::core::ffi::c_int;
        }
        if !dont_wait || php_zend_type_core::value_is_zero(MSG_DONTWAIT as ::core::ffi::c_int) {
            php_sock_stream_wait_for_data(stream, sock, has_buffered_data);
            if (*sock).timeout_event {
                return (if php_zend_type_core::value_is_nonzero(has_buffered_data as ::core::ffi::c_int) {
                    0 as ::core::ffi::c_int
                } else {
                    -(1 as ::core::ffi::c_int)
                }) as ssize_t;
            }
        }
    }
    let mut nr_bytes: ssize_t = recv(
        (*sock).socket as ::core::ffi::c_int,
        buf as *mut ::core::ffi::c_void,
        count,
        recv_flags,
    );
    let mut err: ::core::ffi::c_int = *__errno_location();
    if php_zend_type_core::value_is_negative(nr_bytes) {
        if err == EAGAIN {
            nr_bytes = 0 as ssize_t;
        } else {
            (*stream).set_eof(1 as uint16_t as uint16_t);
        }
    } else if php_zend_type_core::value_is_zero(nr_bytes) {
        (*stream).set_eof(1 as uint16_t as uint16_t);
    }
    if php_zend_type_core::value_is_positive(nr_bytes) {
        if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
            (*(*stream).ctx).ptr
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_void>()
        }) as *mut php_stream_context)
            .is_null()
            && !(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context))
                .notifier
                .is_null()
            && (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context)).notifier).mask & PHP_STREAM_NOTIFIER_PROGRESS != 0
        {
            let ref mut fresh1 = (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context))
                .notifier)
                .progress;
            *fresh1 = (*fresh1).wrapping_add(nr_bytes as size_t);
            let ref mut fresh2 = (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context))
                .notifier)
                .progress_max;
            *fresh2 = (*fresh2).wrapping_add(0 as size_t);
            if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_void>()
            }) as *mut php_stream_context)
                .is_null()
                && !(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    ::core::ptr::null_mut::<::core::ffi::c_void>()
                }) as *mut php_stream_context))
                    .notifier
                    .is_null()
            {
                php_stream_notification_notify(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context,
                    PHP_STREAM_NOTIFY_PROGRESS,
                    PHP_STREAM_NOTIFY_SEVERITY_INFO,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                    (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context))
                        .notifier)
                        .progress,
                    (*(*((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_void>()
                    }) as *mut php_stream_context))
                        .notifier)
                        .progress_max,
                    NULL,
                );
            }
        }
    }
    return nr_bytes;
}
unsafe extern "C" fn php_sockop_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut sock: *mut php_netstream_data_t = (*stream).abstract_0 as *mut php_netstream_data_t;
    if php_zend_type_core::ptr_is_absent(sock.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(close_handle) {
        if (*sock).socket != SOCK_ERR {
            close((*sock).socket as ::core::ffi::c_int);
            (*sock).socket = SOCK_ERR as php_socket_t;
        }
    }
    if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
        free(sock as *mut ::core::ffi::c_void);
    } else {
        _efree(sock as *mut ::core::ffi::c_void);
    };
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sockop_flush(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sockop_stat(
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    let mut sock: *mut php_netstream_data_t = (*stream).abstract_0 as *mut php_netstream_data_t;
    return fstat((*sock).socket as ::core::ffi::c_int, &raw mut (*ssb).sb);
}
#[inline]
unsafe extern "C" fn sock_sendto(
    mut sock: *mut php_netstream_data_t,
    mut buf: *const ::core::ffi::c_char,
    mut buflen: size_t,
    mut flags: ::core::ffi::c_int,
    mut addr: *mut sockaddr,
    mut addrlen: socklen_t,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present(addr.is_null()) {
        ret = sendto(
            (*sock).socket as ::core::ffi::c_int,
            buf as *const ::core::ffi::c_void,
            buflen,
            flags,
            __CONST_SOCKADDR_ARG { __sockaddr__: addr },
            addrlen,
        ) as ::core::ffi::c_int;
        return if ret == SOCK_CONN_ERR {
            -(1 as ::core::ffi::c_int)
        } else {
            ret
        };
    }
    ret = send(
        (*sock).socket as ::core::ffi::c_int,
        buf as *const ::core::ffi::c_void,
        buflen,
        flags,
    ) as ::core::ffi::c_int;
    return if ret == SOCK_CONN_ERR {
        -(1 as ::core::ffi::c_int)
    } else {
        ret
    };
}
#[inline]
unsafe extern "C" fn sock_recvfrom(
    mut sock: *mut php_netstream_data_t,
    mut buf: *mut ::core::ffi::c_char,
    mut buflen: size_t,
    mut flags: ::core::ffi::c_int,
    mut textaddr: *mut *mut zend_string,
    mut addr: *mut *mut sockaddr,
    mut addrlen: *mut socklen_t,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut want_addr: ::core::ffi::c_int =
        (php_zend_type_core::ptr_is_present(textaddr.is_null()) || php_zend_type_core::ptr_is_present(addr.is_null())) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(want_addr) {
        let mut sa: php_sockaddr_storage = sockaddr_storage {
            ss_family: 0,
            __ss_padding: [0; 118],
            __ss_align: 0,
        };
        let mut sl: socklen_t = ::core::mem::size_of::<php_sockaddr_storage>() as socklen_t;
        ret = recvfrom(
            (*sock).socket as ::core::ffi::c_int,
            buf as *mut ::core::ffi::c_void,
            buflen,
            flags,
            __SOCKADDR_ARG {
                __sockaddr__: &raw mut sa as *mut sockaddr,
            },
            &raw mut sl,
        ) as ::core::ffi::c_int;
        ret = if ret == SOCK_CONN_ERR {
            -(1 as ::core::ffi::c_int)
        } else {
            ret
        };
        if php_zend_type_core::value_is_nonzero(sl) {
            php_network_populate_name_from_sockaddr(
                &raw mut sa as *mut sockaddr,
                sl,
                textaddr,
                addr,
                addrlen,
            );
        } else {
            if php_zend_type_core::ptr_is_present(textaddr.is_null()) {
                *textaddr = zend_empty_string as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present(addr.is_null()) {
                *addr = ::core::ptr::null_mut::<sockaddr>();
                *addrlen = 0 as socklen_t;
            }
        }
    } else {
        ret = recv(
            (*sock).socket as ::core::ffi::c_int,
            buf as *mut ::core::ffi::c_void,
            buflen,
            flags,
        ) as ::core::ffi::c_int;
        ret = if ret == SOCK_CONN_ERR {
            -(1 as ::core::ffi::c_int)
        } else {
            ret
        };
    }
    return ret;
}
unsafe extern "C" fn php_sockop_set_option(
    mut stream: *mut php_stream,
    mut option: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut oldmode: ::core::ffi::c_int = 0;
    let mut flags: ::core::ffi::c_int = 0;
    let mut sock: *mut php_netstream_data_t = (*stream).abstract_0 as *mut php_netstream_data_t;
    let mut xparam: *mut php_stream_xport_param = ::core::ptr::null_mut::<php_stream_xport_param>();
    if php_zend_type_core::ptr_is_absent(sock.is_null()) {
        return PHP_STREAM_OPTION_RETURN_NOTIMPL;
    }
    match option {
        PHP_STREAM_OPTION_CHECK_LIVENESS => {
            let mut tv: timeval = timeval {
                tv_sec: 0,
                tv_usec: 0,
            };
            let mut buf: ::core::ffi::c_char = 0;
            let mut alive: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            if value == -(1 as ::core::ffi::c_int) {
                if (*sock).timeout.tv_sec == -(1 as ::core::ffi::c_int) as __time_t {
                    tv.tv_sec = file_globals.default_socket_timeout as __time_t;
                    tv.tv_usec = 0 as __suseconds_t;
                } else {
                    tv = (*sock).timeout;
                }
            } else {
                tv.tv_sec = value as __time_t;
                tv.tv_usec = 0 as __suseconds_t;
            }
            if (*sock).socket == -(1 as ::core::ffi::c_int) {
                alive = 0 as ::core::ffi::c_int;
            } else if value == 0 as ::core::ffi::c_int
                && php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_NO_IO as uint32_t)
                && (php_zend_type_core::value_is_nonzero(MSG_DONTWAIT as ::core::ffi::c_int)
                    || !(*sock).is_blocked)
                || php_pollfd_for((*sock).socket, PHP_POLLREADABLE | POLLPRI, &raw mut tv)
                    > 0 as ::core::ffi::c_int
            {
                let mut ret: ssize_t = 0;
                ret = recv(
                    (*sock).socket as ::core::ffi::c_int,
                    &raw mut buf as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                    MSG_PEEK as ::core::ffi::c_int | MSG_DONTWAIT as ::core::ffi::c_int,
                );
                if 0 as ssize_t == ret {
                    alive = 0 as ::core::ffi::c_int;
                } else if 0 as ssize_t > ret {
                    let mut err: ::core::ffi::c_int = *__errno_location();
                    if err != EWOULDBLOCK && err != EMSGSIZE && err != EAGAIN {
                        alive = 0 as ::core::ffi::c_int;
                    }
                }
            }
            return if php_zend_type_core::value_is_nonzero(alive) {
                PHP_STREAM_OPTION_RETURN_OK
            } else {
                PHP_STREAM_OPTION_RETURN_ERR
            };
        }
        PHP_STREAM_OPTION_BLOCKING => {
            oldmode = (*sock).is_blocked as ::core::ffi::c_int;
            if SUCCESS as ::core::ffi::c_int
                == php_set_sock_blocking((*sock).socket, php_zend_type_core::value_is_nonzero(value)) as ::core::ffi::c_int
            {
                (*sock).is_blocked = php_zend_type_core::value_is_nonzero(value);
                return oldmode;
            }
            return PHP_STREAM_OPTION_RETURN_ERR;
        }
        PHP_STREAM_OPTION_READ_TIMEOUT => {
            (*sock).timeout = *(ptrparam as *mut timeval);
            (*sock).timeout_event = false_0 != 0;
            return PHP_STREAM_OPTION_RETURN_OK;
        }
        PHP_STREAM_OPTION_META_DATA_API => {
            add_assoc_bool(
                ptrparam as *mut zval,
                b"timed_out\0" as *const u8 as *const ::core::ffi::c_char,
                (*sock).timeout_event,
            );
            add_assoc_bool(
                ptrparam as *mut zval,
                b"blocked\0" as *const u8 as *const ::core::ffi::c_char,
                (*sock).is_blocked,
            );
            add_assoc_bool(
                ptrparam as *mut zval,
                b"eof\0" as *const u8 as *const ::core::ffi::c_char,
                (*stream).eof() != 0,
            );
            return PHP_STREAM_OPTION_RETURN_OK;
        }
        PHP_STREAM_OPTION_XPORT_API => {
            xparam = ptrparam as *mut php_stream_xport_param;
            match (*xparam).op as ::core::ffi::c_uint {
                2 => {
                    (*xparam).outputs.returncode = if listen(
                        (*sock).socket as ::core::ffi::c_int,
                        (*xparam).inputs.backlog,
                    ) == 0 as ::core::ffi::c_int
                    {
                        0 as ::core::ffi::c_int
                    } else {
                        -(1 as ::core::ffi::c_int)
                    };
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                5 => {
                    (*xparam).outputs.returncode = php_network_get_sock_name(
                        (*sock).socket,
                        if php_zend_type_core::value_is_nonzero((*xparam).want_textaddr() as ::core::ffi::c_int) {
                            &raw mut (*xparam).outputs.textaddr
                        } else {
                            ::core::ptr::null_mut::<*mut zend_string>()
                        },
                        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
                            &raw mut (*xparam).outputs.addr
                        } else {
                            ::core::ptr::null_mut::<*mut sockaddr>()
                        },
                        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
                            &raw mut (*xparam).outputs.addrlen
                        } else {
                            ::core::ptr::null_mut::<socklen_t>()
                        },
                    );
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                6 => {
                    (*xparam).outputs.returncode = php_network_get_peer_name(
                        (*sock).socket,
                        if php_zend_type_core::value_is_nonzero((*xparam).want_textaddr() as ::core::ffi::c_int) {
                            &raw mut (*xparam).outputs.textaddr
                        } else {
                            ::core::ptr::null_mut::<*mut zend_string>()
                        },
                        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
                            &raw mut (*xparam).outputs.addr
                        } else {
                            ::core::ptr::null_mut::<*mut sockaddr>()
                        },
                        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
                            &raw mut (*xparam).outputs.addrlen
                        } else {
                            ::core::ptr::null_mut::<socklen_t>()
                        },
                    );
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                8 => {
                    flags = 0 as ::core::ffi::c_int;
                    if (*xparam).inputs.flags & STREAM_OOB as ::core::ffi::c_int
                        == STREAM_OOB as ::core::ffi::c_int
                    {
                        flags |= MSG_OOB as ::core::ffi::c_int;
                    }
                    (*xparam).outputs.returncode = sock_sendto(
                        sock,
                        (*xparam).inputs.buf,
                        (*xparam).inputs.buflen,
                        flags,
                        (*xparam).inputs.addr,
                        (*xparam).inputs.addrlen,
                    );
                    if (*xparam).outputs.returncode == -(1 as ::core::ffi::c_int) {
                        let mut err_0: *mut ::core::ffi::c_char = php_socket_strerror(
                            *__errno_location() as ::core::ffi::c_long,
                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            0 as size_t,
                        );
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            err_0,
                        );
                        _efree(err_0 as *mut ::core::ffi::c_void);
                    }
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                7 => {
                    flags = 0 as ::core::ffi::c_int;
                    if (*xparam).inputs.flags & STREAM_OOB as ::core::ffi::c_int
                        == STREAM_OOB as ::core::ffi::c_int
                    {
                        flags |= MSG_OOB as ::core::ffi::c_int;
                    }
                    if (*xparam).inputs.flags & STREAM_PEEK as ::core::ffi::c_int
                        == STREAM_PEEK as ::core::ffi::c_int
                    {
                        flags |= MSG_PEEK as ::core::ffi::c_int;
                    }
                    (*xparam).outputs.returncode = sock_recvfrom(
                        sock,
                        (*xparam).inputs.buf,
                        (*xparam).inputs.buflen,
                        flags,
                        if php_zend_type_core::value_is_nonzero((*xparam).want_textaddr() as ::core::ffi::c_int) {
                            &raw mut (*xparam).outputs.textaddr
                        } else {
                            ::core::ptr::null_mut::<*mut zend_string>()
                        },
                        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
                            &raw mut (*xparam).outputs.addr
                        } else {
                            ::core::ptr::null_mut::<*mut sockaddr>()
                        },
                        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
                            &raw mut (*xparam).outputs.addrlen
                        } else {
                            ::core::ptr::null_mut::<socklen_t>()
                        },
                    );
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                9 => {
                    static mut shutdown_how: [::core::ffi::c_int; 3] = [
                        SHUT_RD as ::core::ffi::c_int,
                        SHUT_WR as ::core::ffi::c_int,
                        SHUT_RDWR as ::core::ffi::c_int,
                    ];
                    (*xparam).outputs.returncode = shutdown(
                        (*sock).socket as ::core::ffi::c_int,
                        shutdown_how[(*xparam).how() as usize],
                    );
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                _ => {}
            }
        }
        _ => {}
    }
    return PHP_STREAM_OPTION_RETURN_NOTIMPL;
}
unsafe extern "C" fn php_sockop_cast(
    mut stream: *mut php_stream,
    mut castas: ::core::ffi::c_int,
    mut ret: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut sock: *mut php_netstream_data_t = (*stream).abstract_0 as *mut php_netstream_data_t;
    if php_zend_type_core::ptr_is_absent(sock.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    match castas {
        PHP_STREAM_AS_STDIO => {
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                let ref mut fresh0 = *(ret as *mut *mut FILE);
                *fresh0 = fdopen(
                    (*sock).socket as ::core::ffi::c_int,
                    &raw mut (*stream).mode as *mut ::core::ffi::c_char,
                );
                if php_zend_type_core::ptr_is_present((*ret).is_null()) {
                    return SUCCESS as ::core::ffi::c_int;
                }
                return FAILURE as ::core::ffi::c_int;
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        PHP_STREAM_AS_FD_FOR_SELECT | PHP_STREAM_AS_FD | PHP_STREAM_AS_SOCKETD => {
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                *(ret as *mut php_socket_t) = (*sock).socket;
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        _ => return FAILURE as ::core::ffi::c_int,
    };
}
static mut php_stream_udp_socket_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_sockop_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_sockop_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_sockop_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_sockop_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"udp_socket\0" as *const u8 as *const ::core::ffi::c_char,
        seek: None,
        cast: Some(
            php_sockop_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_sockop_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_tcp_sockop_set_option
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    }
};
static mut php_stream_unix_socket_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_sockop_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_sockop_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_sockop_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_sockop_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"unix_socket\0" as *const u8 as *const ::core::ffi::c_char,
        seek: None,
        cast: Some(
            php_sockop_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_sockop_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_tcp_sockop_set_option
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    }
};
static mut php_stream_unixdg_socket_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_sockop_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_sockop_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_sockop_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_sockop_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"udg_socket\0" as *const u8 as *const ::core::ffi::c_char,
        seek: None,
        cast: Some(
            php_sockop_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_sockop_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_tcp_sockop_set_option
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    }
};
#[inline]
unsafe extern "C" fn parse_unix_address(
    mut xparam: *mut php_stream_xport_param,
    mut unix_addr: *mut sockaddr_un,
) -> ::core::ffi::c_int {
    memset(
        unix_addr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sockaddr_un>() as size_t,
    );
    (*unix_addr).sun_family = AF_UNIX as sa_family_t;
    let mut is_abstract_ns: bool = php_zend_type_core::value_is_positive((*xparam).inputs.namelen)
        && *(*xparam)
            .inputs
            .name
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32;
    let mut max_length: ::core::ffi::c_ulong = if php_zend_type_core::value_is_nonzero(is_abstract_ns as ::core::ffi::c_int) {
        ::core::mem::size_of::<[::core::ffi::c_char; 108]>() as ::core::ffi::c_ulong
    } else {
        (::core::mem::size_of::<[::core::ffi::c_char; 108]>() as ::core::ffi::c_ulong)
            .wrapping_sub(1 as ::core::ffi::c_ulong)
    };
    if (*xparam).inputs.namelen > max_length as size_t {
        (*xparam).inputs.namelen = max_length as size_t;
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"socket path exceeded the maximum allowed length of %lu bytes and was truncated\0"
                as *const u8 as *const ::core::ffi::c_char,
            max_length,
        );
    }
    memcpy(
        &raw mut (*unix_addr).sun_path as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        (*xparam).inputs.name as *const ::core::ffi::c_void,
        (*xparam).inputs.namelen,
    );
    return 1 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn parse_port(
    mut str: *const ::core::ffi::c_char,
    mut portno: *mut ::core::ffi::c_int,
) -> bool {
    let mut port: zend_long = strtoll(
        str,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    ) as zend_long;
    if php_zend_type_core::value_is_negative(port) || port > 65535 as zend_long {
        return false_0 != 0;
    }
    *portno = port as ::core::ffi::c_int;
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn parse_ip_address_ex(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut portno: *mut ::core::ffi::c_int,
    mut get_err: ::core::ffi::c_int,
    mut err: *mut *mut zend_string,
) -> *mut ::core::ffi::c_char {
    let mut colon: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut host: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !memchr(str as *const ::core::ffi::c_void, '\0' as i32, str_len).is_null() {
        *err = zend_string_init(
            b"The hostname must not contain null bytes\0" as *const u8
                as *const ::core::ffi::c_char,
            strlen(
                b"The hostname must not contain null bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
            ),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if *str as ::core::ffi::c_int == '[' as i32 && str_len > 1 as size_t {
        let mut p: *const ::core::ffi::c_char = memchr(
            str.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            ']' as i32,
            str_len.wrapping_sub(2 as size_t),
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(p.is_null())
            || *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != ':' as i32
        {
            if php_zend_type_core::value_is_nonzero(get_err) {
                *err = zend_strpprintf(
                    0 as size_t,
                    b"Failed to parse IPv6 address \"%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    str,
                );
            }
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if !parse_port(p.offset(2 as ::core::ffi::c_int as isize), portno) {
            if php_zend_type_core::value_is_nonzero(get_err) {
                *err = zend_strpprintf(
                    0 as size_t,
                    b"Failed to parse port of address \"%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    str,
                );
            }
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return _estrndup(
            str.offset(1 as ::core::ffi::c_int as isize),
            (p.offset_from(str) as ::core::ffi::c_long - 1 as ::core::ffi::c_long) as size_t,
        );
    }
    if php_zend_type_core::value_is_nonzero(str_len) {
        colon = memchr(
            str as *const ::core::ffi::c_void,
            ':' as i32,
            str_len.wrapping_sub(1 as size_t),
        ) as *const ::core::ffi::c_char;
    } else {
        colon = ::core::ptr::null::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(colon.is_null()) {
        if !parse_port(colon.offset(1 as ::core::ffi::c_int as isize), portno) {
            if php_zend_type_core::value_is_nonzero(get_err) {
                *err = zend_strpprintf(
                    0 as size_t,
                    b"Failed to parse port of address \"%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    str,
                );
            }
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        host = _estrndup(str, colon.offset_from(str) as ::core::ffi::c_long as size_t);
    } else {
        if php_zend_type_core::value_is_nonzero(get_err) {
            *err = zend_strpprintf(
                0 as size_t,
                b"Failed to parse address \"%s\"\0" as *const u8 as *const ::core::ffi::c_char,
                str,
            );
        }
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return host;
}
#[inline]
unsafe extern "C" fn parse_ip_address(
    mut xparam: *mut php_stream_xport_param,
    mut portno: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    return parse_ip_address_ex(
        (*xparam).inputs.name,
        (*xparam).inputs.namelen,
        portno,
        (*xparam).want_errortext() as ::core::ffi::c_int,
        &raw mut (*xparam).outputs.error_text,
    );
}
#[inline]
unsafe extern "C" fn php_tcp_sockop_bind(
    mut stream: *mut php_stream,
    mut sock: *mut php_netstream_data_t,
    mut xparam: *mut php_stream_xport_param,
) -> ::core::ffi::c_int {
    let mut host: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut portno: ::core::ffi::c_int = 0;
    let mut err: ::core::ffi::c_int = 0;
    let mut sockopts: ::core::ffi::c_long = STREAM_SOCKOP_NONE as ::core::ffi::c_long;
    let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
    if (*stream).ops == &raw const php_stream_unix_socket_ops
        || (*stream).ops == &raw const php_stream_unixdg_socket_ops
    {
        let mut unix_addr: sockaddr_un = sockaddr_un {
            sun_family: 0,
            sun_path: [0; 108],
        };
        (*sock).socket = socket(
            PF_UNIX,
            if (*stream).ops == &raw const php_stream_unix_socket_ops {
                SOCK_STREAM as ::core::ffi::c_int
            } else {
                SOCK_DGRAM as ::core::ffi::c_int
            },
            0 as ::core::ffi::c_int,
        ) as php_socket_t;
        if (*sock).socket == SOCK_ERR {
            if (*xparam).want_errortext() != 0 {
                let mut errstr: [::core::ffi::c_char; 256] = [0; 256];
                (*xparam).outputs.error_text = zend_strpprintf(
                    0 as size_t,
                    b"Failed to create unix%s socket %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if (*stream).ops == &raw const php_stream_unix_socket_ops {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"datagram\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    php_socket_strerror(
                        *__errno_location() as ::core::ffi::c_long,
                        &raw mut errstr as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                    ),
                );
            }
            return -(1 as ::core::ffi::c_int);
        }
        parse_unix_address(xparam, &raw mut unix_addr);
        return bind(
            (*sock).socket as ::core::ffi::c_int,
            __CONST_SOCKADDR_ARG {
                __sockaddr__: &raw mut unix_addr as *const sockaddr,
            },
            (2 as ::core::ffi::c_ulong as socklen_t as size_t)
                .wrapping_add((*xparam).inputs.namelen) as socklen_t,
        );
    }
    host = parse_ip_address(xparam, &raw mut portno);
    if php_zend_type_core::ptr_is_absent(host.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
        (*(*stream).ctx).ptr
    } else {
        NULL
    }) as *mut php_stream_context)
        .is_null()
        && {
            tmpzval = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    NULL
                }) as *mut php_stream_context,
                b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                b"ipv6_v6only\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        }
        && zval_get_type(tmpzval) as ::core::ffi::c_int != IS_NULL
    {
        sockopts |= STREAM_SOCKOP_IPV6_V6ONLY as ::core::ffi::c_long;
        sockopts |= (STREAM_SOCKOP_IPV6_V6ONLY_ENABLED
            * zend_is_true(tmpzval) as ::core::ffi::c_int)
            as ::core::ffi::c_long;
    }
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
        (*(*stream).ctx).ptr
    } else {
        NULL
    }) as *mut php_stream_context)
        .is_null()
        && {
            tmpzval = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    NULL
                }) as *mut php_stream_context,
                b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                b"so_reuseport\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        }
        && php_zend_type_core::value_is_nonzero(zend_is_true(tmpzval) as ::core::ffi::c_int)
    {
        sockopts |= STREAM_SOCKOP_SO_REUSEPORT as ::core::ffi::c_long;
    }
    if (*stream).ops == &raw const php_stream_udp_socket_ops
        && !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
            (*(*stream).ctx).ptr
        } else {
            NULL
        }) as *mut php_stream_context)
            .is_null()
        && {
            tmpzval = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    NULL
                }) as *mut php_stream_context,
                b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                b"so_broadcast\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        }
        && php_zend_type_core::value_is_nonzero(zend_is_true(tmpzval) as ::core::ffi::c_int)
    {
        sockopts |= STREAM_SOCKOP_SO_BROADCAST as ::core::ffi::c_long;
    }
    (*sock).socket = php_network_bind_socket_to_local_addr(
        host,
        portno as ::core::ffi::c_uint,
        if (*stream).ops == &raw const php_stream_udp_socket_ops {
            SOCK_DGRAM as ::core::ffi::c_int
        } else {
            SOCK_STREAM as ::core::ffi::c_int
        },
        sockopts,
        if php_zend_type_core::value_is_nonzero((*xparam).want_errortext() as ::core::ffi::c_int) {
            &raw mut (*xparam).outputs.error_text
        } else {
            ::core::ptr::null_mut::<*mut zend_string>()
        },
        &raw mut err,
    );
    if php_zend_type_core::ptr_is_present(host.is_null()) {
        _efree(host as *mut ::core::ffi::c_void);
    }
    return if (*sock).socket == -(1 as ::core::ffi::c_int) {
        -(1 as ::core::ffi::c_int)
    } else {
        0 as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn php_tcp_sockop_connect(
    mut stream: *mut php_stream,
    mut sock: *mut php_netstream_data_t,
    mut xparam: *mut php_stream_xport_param,
) -> ::core::ffi::c_int {
    let mut host: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut bindto: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut portno: ::core::ffi::c_int = 0;
    let mut bindport: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut err: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ret: ::core::ffi::c_int = 0;
    let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut sockopts: ::core::ffi::c_long = STREAM_SOCKOP_NONE as ::core::ffi::c_long;
    if (*stream).ops == &raw const php_stream_unix_socket_ops
        || (*stream).ops == &raw const php_stream_unixdg_socket_ops
    {
        let mut unix_addr: sockaddr_un = sockaddr_un {
            sun_family: 0,
            sun_path: [0; 108],
        };
        (*sock).socket = socket(
            PF_UNIX,
            if (*stream).ops == &raw const php_stream_unix_socket_ops {
                SOCK_STREAM as ::core::ffi::c_int
            } else {
                SOCK_DGRAM as ::core::ffi::c_int
            },
            0 as ::core::ffi::c_int,
        ) as php_socket_t;
        if (*sock).socket == SOCK_ERR {
            if (*xparam).want_errortext() != 0 {
                (*xparam).outputs.error_text = zend_strpprintf(
                    0 as size_t,
                    b"Failed to create unix socket\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return -(1 as ::core::ffi::c_int);
        }
        parse_unix_address(xparam, &raw mut unix_addr);
        ret = php_network_connect_socket(
            (*sock).socket,
            &raw mut unix_addr as *const sockaddr,
            (2 as ::core::ffi::c_ulong as socklen_t as size_t)
                .wrapping_add((*xparam).inputs.namelen) as socklen_t,
            ((*xparam).op as ::core::ffi::c_uint
                == STREAM_XPORT_OP_CONNECT_ASYNC as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int,
            (*xparam).inputs.timeout,
            if php_zend_type_core::value_is_nonzero((*xparam).want_errortext() as ::core::ffi::c_int) {
                &raw mut (*xparam).outputs.error_text
            } else {
                ::core::ptr::null_mut::<*mut zend_string>()
            },
            &raw mut err,
        );
        (*xparam).outputs.error_code = err;
    } else {
        host = parse_ip_address(xparam, &raw mut portno);
        if php_zend_type_core::ptr_is_absent(host.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
            (*(*stream).ctx).ptr
        } else {
            NULL
        }) as *mut php_stream_context)
            .is_null()
            && {
                tmpzval = php_stream_context_get_option(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        NULL
                    }) as *mut php_stream_context,
                    b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                    b"bindto\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(tmpzval.is_null())
            }
        {
            if zval_get_type(tmpzval) as ::core::ffi::c_int != IS_STRING {
                if (*xparam).want_errortext() != 0 {
                    (*xparam).outputs.error_text = zend_strpprintf(
                        0 as size_t,
                        b"local_addr context option is not a string.\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                _efree(host as *mut ::core::ffi::c_void);
                return -(1 as ::core::ffi::c_int);
            }
            bindto = parse_ip_address_ex(
                &raw mut (*(*tmpzval).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*tmpzval).value.str_0).len,
                &raw mut bindport,
                (*xparam).want_errortext() as ::core::ffi::c_int,
                &raw mut (*xparam).outputs.error_text,
            );
        }
        if (*stream).ops == &raw const php_stream_udp_socket_ops
            && !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                NULL
            }) as *mut php_stream_context)
                .is_null()
            && {
                tmpzval = php_stream_context_get_option(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        NULL
                    }) as *mut php_stream_context,
                    b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                    b"so_broadcast\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(tmpzval.is_null())
            }
            && php_zend_type_core::value_is_nonzero(zend_is_true(tmpzval) as ::core::ffi::c_int)
        {
            sockopts |= STREAM_SOCKOP_SO_BROADCAST as ::core::ffi::c_long;
        }
        if (*stream).ops != &raw const php_stream_udp_socket_ops
            && (*stream).ops != &raw const php_stream_unix_socket_ops
            && (*stream).ops != &raw const php_stream_unixdg_socket_ops
            && !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                (*(*stream).ctx).ptr
            } else {
                NULL
            }) as *mut php_stream_context)
                .is_null()
            && {
                tmpzval = php_stream_context_get_option(
                    (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                        (*(*stream).ctx).ptr
                    } else {
                        NULL
                    }) as *mut php_stream_context,
                    b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                    b"tcp_nodelay\0" as *const u8 as *const ::core::ffi::c_char,
                );
                php_zend_type_core::ptr_is_present(tmpzval.is_null())
            }
            && php_zend_type_core::value_is_nonzero(zend_is_true(tmpzval) as ::core::ffi::c_int)
        {
            sockopts |= STREAM_SOCKOP_TCP_NODELAY as ::core::ffi::c_long;
        }
        (*sock).socket = php_network_connect_socket_to_host(
            host,
            portno as ::core::ffi::c_ushort,
            if (*stream).ops == &raw const php_stream_udp_socket_ops {
                SOCK_DGRAM as ::core::ffi::c_int
            } else {
                SOCK_STREAM as ::core::ffi::c_int
            },
            ((*xparam).op as ::core::ffi::c_uint
                == STREAM_XPORT_OP_CONNECT_ASYNC as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int,
            (*xparam).inputs.timeout,
            if php_zend_type_core::value_is_nonzero((*xparam).want_errortext() as ::core::ffi::c_int) {
                &raw mut (*xparam).outputs.error_text
            } else {
                ::core::ptr::null_mut::<*mut zend_string>()
            },
            &raw mut err,
            bindto,
            bindport as ::core::ffi::c_ushort,
            sockopts,
        );
        ret = if (*sock).socket == -(1 as ::core::ffi::c_int) {
            -(1 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        };
        (*xparam).outputs.error_code = err;
        if php_zend_type_core::ptr_is_present(host.is_null()) {
            _efree(host as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(bindto.is_null()) {
            _efree(bindto as *mut ::core::ffi::c_void);
        }
    }
    if ret >= 0 as ::core::ffi::c_int
        && (*xparam).op as ::core::ffi::c_uint
            == STREAM_XPORT_OP_CONNECT_ASYNC as ::core::ffi::c_int as ::core::ffi::c_uint
        && err == EINPROGRESS
    {
        return 1 as ::core::ffi::c_int;
    }
    return ret;
}
#[inline]
unsafe extern "C" fn php_tcp_sockop_accept(
    mut stream: *mut php_stream,
    mut sock: *mut php_netstream_data_t,
    mut xparam: *mut php_stream_xport_param,
) -> ::core::ffi::c_int {
    let mut nodelay: bool = 0 as ::core::ffi::c_int != 0;
    let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
    (*xparam).outputs.client = ::core::ptr::null_mut::<php_stream>();
    if !((if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
        (*(*stream).ctx).ptr
    } else {
        NULL
    }) as *mut php_stream_context)
        .is_null()
        && {
            tmpzval = php_stream_context_get_option(
                (if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                    (*(*stream).ctx).ptr
                } else {
                    NULL
                }) as *mut php_stream_context,
                b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                b"tcp_nodelay\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(tmpzval.is_null())
        }
        && php_zend_type_core::value_is_nonzero(zend_is_true(tmpzval) as ::core::ffi::c_int)
    {
        nodelay = 1 as ::core::ffi::c_int != 0;
    }
    let mut clisock: php_socket_t = php_network_accept_incoming(
        (*sock).socket,
        if php_zend_type_core::value_is_nonzero((*xparam).want_textaddr() as ::core::ffi::c_int) {
            &raw mut (*xparam).outputs.textaddr
        } else {
            ::core::ptr::null_mut::<*mut zend_string>()
        },
        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
            &raw mut (*xparam).outputs.addr
        } else {
            ::core::ptr::null_mut::<*mut sockaddr>()
        },
        if php_zend_type_core::value_is_nonzero((*xparam).want_addr() as ::core::ffi::c_int) {
            &raw mut (*xparam).outputs.addrlen
        } else {
            ::core::ptr::null_mut::<socklen_t>()
        },
        (*xparam).inputs.timeout,
        if php_zend_type_core::value_is_nonzero((*xparam).want_errortext() as ::core::ffi::c_int) {
            &raw mut (*xparam).outputs.error_text
        } else {
            ::core::ptr::null_mut::<*mut zend_string>()
        },
        &raw mut (*xparam).outputs.error_code,
        nodelay as ::core::ffi::c_int,
    );
    if clisock != SOCK_ERR {
        let mut clisockdata: *mut php_netstream_data_t = (if 0 != 0 {
            if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<php_netstream_data_t>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<php_netstream_data_t>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<php_netstream_data_t>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<php_netstream_data_t>() as size_t)
        }) as *mut php_netstream_data_t;
        memcpy(
            clisockdata as *mut ::core::ffi::c_void,
            sock as *const ::core::ffi::c_void,
            ::core::mem::size_of::<php_netstream_data_t>() as size_t,
        );
        (*clisockdata).socket = clisock;
        (*clisockdata).is_blocked = true_0 != 0;
        (*xparam).outputs.client = _php_stream_alloc(
            (*stream).ops,
            clisockdata as *mut ::core::ffi::c_void,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"r+\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present((*xparam).outputs.client.is_null()) {
            (*(*xparam).outputs.client).ctx = (*stream).ctx;
            if php_zend_type_core::ptr_is_present((*stream).ctx.is_null()) {
                zend_gc_addref(&raw mut (*(*stream).ctx).gc);
            }
        }
    }
    return if php_zend_type_core::ptr_is_absent((*xparam).outputs.client.is_null()) {
        -(1 as ::core::ffi::c_int)
    } else {
        0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn php_tcp_sockop_set_option(
    mut stream: *mut php_stream,
    mut option: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut sock: *mut php_netstream_data_t = (*stream).abstract_0 as *mut php_netstream_data_t;
    let mut xparam: *mut php_stream_xport_param = ::core::ptr::null_mut::<php_stream_xport_param>();
    match option {
        PHP_STREAM_OPTION_XPORT_API => {
            xparam = ptrparam as *mut php_stream_xport_param;
            match (*xparam).op as ::core::ffi::c_uint {
                1 | 4 => {
                    (*xparam).outputs.returncode = php_tcp_sockop_connect(stream, sock, xparam);
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                0 => {
                    (*xparam).outputs.returncode = php_tcp_sockop_bind(stream, sock, xparam);
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                3 => {
                    (*xparam).outputs.returncode = php_tcp_sockop_accept(stream, sock, xparam);
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                _ => {}
            }
        }
        _ => {}
    }
    return php_sockop_set_option(stream, option, value, ptrparam);
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_generic_socket_factory(
    mut proto: *const ::core::ffi::c_char,
    mut protolen: size_t,
    mut resourcename: *const ::core::ffi::c_char,
    mut resourcenamelen: size_t,
    mut persistent_id: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_int,
    mut timeout: *mut timeval,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut sock: *mut php_netstream_data_t = ::core::ptr::null_mut::<php_netstream_data_t>();
    let mut ops: *const php_stream_ops = ::core::ptr::null::<php_stream_ops>();
    if strncmp(
        proto,
        b"tcp\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        ops = &raw const php_stream_socket_ops;
    } else if strncmp(
        proto,
        b"udp\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        ops = &raw const php_stream_udp_socket_ops;
    } else if strncmp(
        proto,
        b"unix\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        ops = &raw const php_stream_unix_socket_ops;
    } else if strncmp(
        proto,
        b"udg\0" as *const u8 as *const ::core::ffi::c_char,
        protolen,
    ) == 0 as ::core::ffi::c_int
    {
        ops = &raw const php_stream_unixdg_socket_ops;
    } else {
        return ::core::ptr::null_mut::<php_stream>();
    }
    sock = (if if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        __zend_malloc(::core::mem::size_of::<php_netstream_data_t>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_netstream_data_t>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_netstream_data_t>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_netstream_data_t>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_netstream_data_t>() as size_t)
    }) as *mut php_netstream_data_t;
    memset(
        sock as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_netstream_data_t>() as size_t,
    );
    (*sock).is_blocked = true_0 != 0;
    (*sock).timeout.tv_sec = file_globals.default_socket_timeout as __time_t;
    (*sock).timeout.tv_usec = 0 as __suseconds_t;
    (*sock).socket = -(1 as ::core::ffi::c_int) as php_socket_t;
    stream = _php_stream_alloc(
        ops,
        sock as *mut ::core::ffi::c_void,
        persistent_id,
        b"r+\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        if if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0
        {
            free(sock as *mut ::core::ffi::c_void);
        } else {
            _efree(sock as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<php_stream>();
    }
    return stream;
}
pub const SOCK_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SOCK_CONN_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const STREAM_SOCKOP_NONE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const STREAM_SOCKOP_SO_REUSEPORT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const STREAM_SOCKOP_SO_BROADCAST: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const STREAM_SOCKOP_IPV6_V6ONLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const STREAM_SOCKOP_IPV6_V6ONLY_ENABLED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const STREAM_SOCKOP_TCP_NODELAY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const PHP_POLLREADABLE: ::core::ffi::c_int = POLLIN | POLLERR | POLLHUP;
#[inline]
unsafe extern "C" fn php_tvtoto(mut timeouttv: *mut timeval) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(timeouttv.is_null())
        && php_zend_type_core::value_is_nonnegative((*timeouttv).tv_sec)
        && (*timeouttv).tv_sec
            <= ((INT_MAX - 1000 as ::core::ffi::c_int) / 1000 as ::core::ffi::c_int) as __time_t
    {
        return ((*timeouttv).tv_sec as __suseconds_t * 1000 as __suseconds_t
            + (*timeouttv).tv_usec / 1000 as __suseconds_t) as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
#[inline]
unsafe extern "C" fn php_pollfd_for(
    mut fd: php_socket_t,
    mut events: ::core::ffi::c_int,
    mut timeouttv: *mut timeval,
) -> ::core::ffi::c_int {
    let mut p: php_pollfd = pollfd {
        fd: 0,
        events: 0,
        revents: 0,
    };
    let mut n: ::core::ffi::c_int = 0;
    p.fd = fd as ::core::ffi::c_int;
    p.events = events as ::core::ffi::c_short;
    p.revents = 0 as ::core::ffi::c_short;
    n = poll(&raw mut p, 1 as nfds_t, php_tvtoto(timeouttv));
    if n > 0 as ::core::ffi::c_int {
        return p.revents as ::core::ffi::c_int;
    }
    return n;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EMSGSIZE: ::core::ffi::c_int = 90 as ::core::ffi::c_int;
pub const EINPROGRESS: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const POLLPRI: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const POLLOUT: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const POLLERR: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const POLLHUP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
