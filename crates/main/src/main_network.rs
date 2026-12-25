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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn strerror_r(
        __errnum: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_char,
        __buflen: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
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
    fn accept(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __addr_len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    static in6addr_any: in6_addr;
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
    fn fcntl(__fd: ::core::ffi::c_int, __cmd: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    fn poll(
        __fds: *mut pollfd,
        __nfds: nfds_t,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn gethostbyname_r(
        __name: *const ::core::ffi::c_char,
        __result_buf: *mut hostent,
        __buf: *mut ::core::ffi::c_char,
        __buflen: size_t,
        __result: *mut *mut hostent,
        __h_errnop: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn getaddrinfo(
        __name: *const ::core::ffi::c_char,
        __service: *const ::core::ffi::c_char,
        __req: *const addrinfo,
        __pai: *mut *mut addrinfo,
    ) -> ::core::ffi::c_int;
    fn freeaddrinfo(__ai: *mut addrinfo);
    fn gai_strerror(__ecode: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn inet_pton(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_char,
        __buf: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    static php_stream_generic_socket_ops: php_stream_ops;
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
    pub __in6_u: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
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
pub type nfds_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pollfd {
    pub fd: ::core::ffi::c_int,
    pub events: ::core::ffi::c_short,
    pub revents: ::core::ffi::c_short,
}
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const IPPROTO_MAX: C2RustUnnamed_16 = 263;
pub const IPPROTO_MPTCP: C2RustUnnamed_16 = 262;
pub const IPPROTO_RAW: C2RustUnnamed_16 = 255;
pub const IPPROTO_ETHERNET: C2RustUnnamed_16 = 143;
pub const IPPROTO_MPLS: C2RustUnnamed_16 = 137;
pub const IPPROTO_UDPLITE: C2RustUnnamed_16 = 136;
pub const IPPROTO_SCTP: C2RustUnnamed_16 = 132;
pub const IPPROTO_L2TP: C2RustUnnamed_16 = 115;
pub const IPPROTO_COMP: C2RustUnnamed_16 = 108;
pub const IPPROTO_PIM: C2RustUnnamed_16 = 103;
pub const IPPROTO_ENCAP: C2RustUnnamed_16 = 98;
pub const IPPROTO_BEETPH: C2RustUnnamed_16 = 94;
pub const IPPROTO_MTP: C2RustUnnamed_16 = 92;
pub const IPPROTO_AH: C2RustUnnamed_16 = 51;
pub const IPPROTO_ESP: C2RustUnnamed_16 = 50;
pub const IPPROTO_GRE: C2RustUnnamed_16 = 47;
pub const IPPROTO_RSVP: C2RustUnnamed_16 = 46;
pub const IPPROTO_IPV6: C2RustUnnamed_16 = 41;
pub const IPPROTO_DCCP: C2RustUnnamed_16 = 33;
pub const IPPROTO_TP: C2RustUnnamed_16 = 29;
pub const IPPROTO_IDP: C2RustUnnamed_16 = 22;
pub const IPPROTO_UDP: C2RustUnnamed_16 = 17;
pub const IPPROTO_PUP: C2RustUnnamed_16 = 12;
pub const IPPROTO_EGP: C2RustUnnamed_16 = 8;
pub const IPPROTO_TCP: C2RustUnnamed_16 = 6;
pub const IPPROTO_IPIP: C2RustUnnamed_16 = 4;
pub const IPPROTO_IGMP: C2RustUnnamed_16 = 2;
pub const IPPROTO_ICMP: C2RustUnnamed_16 = 1;
pub const IPPROTO_IP: C2RustUnnamed_16 = 0;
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
pub type php_pollfd = pollfd;
pub type php_sockaddr_storage = sockaddr_storage;
pub type php_non_blocking_flags_t = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub common: sockaddr,
    pub in4: sockaddr_in,
    pub in6: sockaddr_in6,
}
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
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as __uint16_t;
}
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
pub const FD_SETSIZE: ::core::ffi::c_int = __FD_SETSIZE;
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const POLLOUT: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const POLLERR: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const POLLHUP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
pub const __FD_SETSIZE: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_AVOID_BLOCKING: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PF_UNSPEC: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PF_LOCAL: ::core::ffi::c_int = 1;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_UNSPEC: ::core::ffi::c_int = PF_UNSPEC;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
pub const IP_BIND_ADDRESS_NO_PORT: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const SOL_IP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IPV6_V6ONLY: ::core::ffi::c_int = 26 as ::core::ffi::c_int;
pub const TCP_NODELAY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SOCK_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SOCK_CONN_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_TIMEOUT_ERROR_VALUE: ::core::ffi::c_int = ETIMEDOUT;
#[no_mangle]
pub unsafe extern "C" fn php_network_freeaddresses(mut sal: *mut *mut sockaddr) {
    let mut sap: *mut *mut sockaddr = ::core::ptr::null_mut::<*mut sockaddr>();
    if php_zend_type_core::ptr_is_absent(sal.is_null()) {
        return;
    }
    sap = sal;
    while php_zend_type_core::ptr_is_present((*sap).is_null()) {
        _efree(*sap as *mut ::core::ffi::c_void);
        sap = sap.offset(1);
    }
    _efree(sal as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn php_network_getaddresses(
    mut host: *const ::core::ffi::c_char,
    mut socktype: ::core::ffi::c_int,
    mut sal: *mut *mut *mut sockaddr,
    mut error_string: *mut *mut zend_string,
) -> ::core::ffi::c_int {
    let mut sap: *mut *mut sockaddr = ::core::ptr::null_mut::<*mut sockaddr>();
    let mut n: ::core::ffi::c_int = 0;
    static mut ipv6_borked: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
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
    let mut res: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut sai: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    if php_zend_type_core::ptr_is_absent(host.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    memset(
        &raw mut hints as *mut ::core::ffi::c_void,
        '\0' as i32,
        ::core::mem::size_of::<addrinfo>() as size_t,
    );
    hints.ai_family = AF_INET;
    hints.ai_socktype = socktype;
    if ipv6_borked == -(1 as ::core::ffi::c_int) {
        let mut s: ::core::ffi::c_int = 0;
        s = socket(
            PF_INET6,
            SOCK_DGRAM as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        if s == SOCK_ERR {
            ipv6_borked = 1 as ::core::ffi::c_int;
        } else {
            ipv6_borked = 0 as ::core::ffi::c_int;
            close(s);
        }
    }
    hints.ai_family = if php_zend_type_core::value_is_nonzero(ipv6_borked) { AF_INET } else { AF_UNSPEC };
    n = getaddrinfo(
        host,
        ::core::ptr::null::<::core::ffi::c_char>(),
        &raw mut hints,
        &raw mut res,
    );
    if php_zend_type_core::value_is_nonzero(n) {
        let mut gai_error: *const ::core::ffi::c_char = gai_strerror(n);
        if php_zend_type_core::ptr_is_present(error_string.is_null()) {
            if php_zend_type_core::ptr_is_present((*error_string).is_null()) {
                zend_string_release_ex(*error_string, 0 as ::core::ffi::c_int != 0);
            }
            *error_string = zend_strpprintf(
                0 as size_t,
                b"php_network_getaddresses: getaddrinfo for %s failed: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                host,
                gai_error,
            );
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (**error_string).val as *mut ::core::ffi::c_char,
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"php_network_getaddresses: getaddrinfo for %s failed: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                host,
                gai_error,
            );
        }
        return 0 as ::core::ffi::c_int;
    } else if php_zend_type_core::ptr_is_absent(res.is_null()) {
        if php_zend_type_core::ptr_is_present(error_string.is_null()) {
            if php_zend_type_core::ptr_is_present((*error_string).is_null()) {
                zend_string_release_ex(*error_string, 0 as ::core::ffi::c_int != 0);
            }
            *error_string = zend_strpprintf(
                0 as size_t,
                b"php_network_getaddresses: getaddrinfo for %s failed (null result pointer) errno=%d\0"
                    as *const u8 as *const ::core::ffi::c_char,
                host,
                *__errno_location(),
            );
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (**error_string).val as *mut ::core::ffi::c_char,
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"php_network_getaddresses: getaddrinfo for %s failed (null result pointer)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                host,
            );
        }
        return 0 as ::core::ffi::c_int;
    }
    sai = res;
    n = 1 as ::core::ffi::c_int;
    loop {
        sai = (*sai).ai_next;
        if php_zend_type_core::ptr_is_absent(sai.is_null()) {
            break;
        }
        n += 1;
    }
    *sal = _safe_emalloc(
        (n + 1 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<*mut sockaddr>() as size_t,
        0 as size_t,
    ) as *mut *mut sockaddr;
    sai = res;
    sap = *sal;
    loop {
        *sap = (if 0 != 0 {
            if (*sai).ai_addrlen <= 8 as socklen_t {
                _emalloc_8()
            } else if (*sai).ai_addrlen <= 16 as socklen_t {
                _emalloc_16()
            } else if (*sai).ai_addrlen <= 24 as socklen_t {
                _emalloc_24()
            } else if (*sai).ai_addrlen <= 32 as socklen_t {
                _emalloc_32()
            } else if (*sai).ai_addrlen <= 40 as socklen_t {
                _emalloc_40()
            } else if (*sai).ai_addrlen <= 48 as socklen_t {
                _emalloc_48()
            } else if (*sai).ai_addrlen <= 56 as socklen_t {
                _emalloc_56()
            } else if (*sai).ai_addrlen <= 64 as socklen_t {
                _emalloc_64()
            } else if (*sai).ai_addrlen <= 80 as socklen_t {
                _emalloc_80()
            } else if (*sai).ai_addrlen <= 96 as socklen_t {
                _emalloc_96()
            } else if (*sai).ai_addrlen <= 112 as socklen_t {
                _emalloc_112()
            } else if (*sai).ai_addrlen <= 128 as socklen_t {
                _emalloc_128()
            } else if (*sai).ai_addrlen <= 160 as socklen_t {
                _emalloc_160()
            } else if (*sai).ai_addrlen <= 192 as socklen_t {
                _emalloc_192()
            } else if (*sai).ai_addrlen <= 224 as socklen_t {
                _emalloc_224()
            } else if (*sai).ai_addrlen <= 256 as socklen_t {
                _emalloc_256()
            } else if (*sai).ai_addrlen <= 320 as socklen_t {
                _emalloc_320()
            } else if (*sai).ai_addrlen <= 384 as socklen_t {
                _emalloc_384()
            } else if (*sai).ai_addrlen <= 448 as socklen_t {
                _emalloc_448()
            } else if (*sai).ai_addrlen <= 512 as socklen_t {
                _emalloc_512()
            } else if (*sai).ai_addrlen <= 640 as socklen_t {
                _emalloc_640()
            } else if (*sai).ai_addrlen <= 768 as socklen_t {
                _emalloc_768()
            } else if (*sai).ai_addrlen <= 896 as socklen_t {
                _emalloc_896()
            } else if (*sai).ai_addrlen <= 1024 as socklen_t {
                _emalloc_1024()
            } else if (*sai).ai_addrlen <= 1280 as socklen_t {
                _emalloc_1280()
            } else if (*sai).ai_addrlen <= 1536 as socklen_t {
                _emalloc_1536()
            } else if (*sai).ai_addrlen <= 1792 as socklen_t {
                _emalloc_1792()
            } else if (*sai).ai_addrlen <= 2048 as socklen_t {
                _emalloc_2048()
            } else if (*sai).ai_addrlen <= 2560 as socklen_t {
                _emalloc_2560()
            } else if (*sai).ai_addrlen <= 3072 as socklen_t {
                _emalloc_3072()
            } else if (*sai).ai_addrlen as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large((*sai).ai_addrlen as size_t)
            } else {
                _emalloc_huge((*sai).ai_addrlen as size_t)
            }
        } else {
            _emalloc((*sai).ai_addrlen as size_t)
        }) as *mut sockaddr;
        memcpy(
            *sap as *mut ::core::ffi::c_void,
            (*sai).ai_addr as *const ::core::ffi::c_void,
            (*sai).ai_addrlen as size_t,
        );
        sap = sap.offset(1);
        sai = (*sai).ai_next;
        if php_zend_type_core::ptr_is_absent(sai.is_null()) {
            break;
        }
    }
    freeaddrinfo(res);
    *sap = ::core::ptr::null_mut::<sockaddr>();
    return n;
}
#[inline]
unsafe extern "C" fn sub_times(mut a: timeval, mut b: timeval, mut result: *mut timeval) {
    (*result).tv_usec = a.tv_usec - b.tv_usec;
    if (*result).tv_usec < 0 as ::core::ffi::c_long {
        a.tv_sec -= 1;
        (*result).tv_usec += 1000000 as ::core::ffi::c_long;
    }
    (*result).tv_sec = a.tv_sec - b.tv_sec;
    if (*result).tv_sec < 0 as ::core::ffi::c_long {
        (*result).tv_sec += 1;
        (*result).tv_usec -= 1000000 as ::core::ffi::c_long;
    }
}
#[inline]
unsafe extern "C" fn php_network_set_limit_time(
    mut limit_time: *mut timeval,
    mut timeout: *mut timeval,
) {
    gettimeofday(limit_time, NULL);
    let timeoutmax: ::core::ffi::c_double =
        PHP_TIMEOUT_ULL_MAX as ::core::ffi::c_double / 1000000.0f64;
    (*limit_time).tv_sec += (*timeout).tv_sec;
    (*limit_time).tv_usec += (*timeout).tv_usec;
    if (*limit_time).tv_usec >= 1000000 as __suseconds_t {
        (*limit_time).tv_usec -= 1000000 as __suseconds_t;
        (*limit_time).tv_sec += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_network_connect_socket(
    mut sockfd: php_socket_t,
    mut addr: *const sockaddr,
    mut addrlen: socklen_t,
    mut asynchronous: ::core::ffi::c_int,
    mut timeout: *mut timeval,
    mut error_string: *mut *mut zend_string,
    mut error_code: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut events: ::core::ffi::c_int = 0;
    let mut working_timeout: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut limit_time: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut time_now: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut orig_flags: php_non_blocking_flags_t = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut error: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut len: socklen_t = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    orig_flags = fcntl(
        sockfd as ::core::ffi::c_int,
        F_GETFL,
        0 as ::core::ffi::c_int,
    ) as php_non_blocking_flags_t;
    fcntl(
        sockfd as ::core::ffi::c_int,
        F_SETFL,
        orig_flags as ::core::ffi::c_int | O_NONBLOCK,
    );
    n = connect(
        sockfd as ::core::ffi::c_int,
        __CONST_SOCKADDR_ARG { __sockaddr__: addr },
        addrlen,
    );
    if n != 0 as ::core::ffi::c_int {
        error = *__errno_location();
        if php_zend_type_core::ptr_is_present(error_code.is_null()) {
            *error_code = error;
        }
        if error != EINPROGRESS {
            if php_zend_type_core::ptr_is_present(error_string.is_null()) {
                *error_string = php_socket_error_str(error as ::core::ffi::c_long);
            }
            return -(1 as ::core::ffi::c_int);
        }
        if php_zend_type_core::value_is_nonzero(asynchronous) && error == EINPROGRESS {
            return 0 as ::core::ffi::c_int;
        }
    }
    if !(n == 0 as ::core::ffi::c_int) {
        events = PHP_POLLREADABLE | POLLOUT;
        working_timeout = timeval {
            tv_sec: 0,
            tv_usec: 0,
        };
        limit_time = timeval {
            tv_sec: 0,
            tv_usec: 0,
        };
        time_now = timeval {
            tv_sec: 0,
            tv_usec: 0,
        };
        if php_zend_type_core::ptr_is_present(timeout.is_null()) {
            memcpy(
                &raw mut working_timeout as *mut ::core::ffi::c_void,
                timeout as *const ::core::ffi::c_void,
                ::core::mem::size_of::<timeval>() as size_t,
            );
            php_network_set_limit_time(&raw mut limit_time, &raw mut working_timeout);
        }
        loop {
            n = php_pollfd_for(
                sockfd,
                events,
                if php_zend_type_core::ptr_is_present(timeout.is_null()) {
                    &raw mut working_timeout
                } else {
                    ::core::ptr::null_mut::<timeval>()
                },
            );
            if n < 0 as ::core::ffi::c_int {
                if *__errno_location() == EINTR {
                    if php_zend_type_core::ptr_is_absent(timeout.is_null()) {
                        continue;
                    }
                    gettimeofday(&raw mut time_now, NULL);
                    if if time_now.tv_sec == limit_time.tv_sec {
                        (time_now.tv_usec < limit_time.tv_usec) as ::core::ffi::c_int
                    } else {
                        (time_now.tv_sec < limit_time.tv_sec) as ::core::ffi::c_int
                    } == 0
                    {
                        error = PHP_TIMEOUT_ERROR_VALUE;
                        break;
                    } else {
                        sub_times(limit_time, time_now, &raw mut working_timeout);
                    }
                } else {
                    ret = -(1 as ::core::ffi::c_int);
                    break;
                }
            } else {
                if n == 0 as ::core::ffi::c_int {
                    error = PHP_TIMEOUT_ERROR_VALUE;
                } else {
                    len = ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t;
                    if getsockopt(
                        sockfd as ::core::ffi::c_int,
                        SOL_SOCKET,
                        SO_ERROR,
                        &raw mut error as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                        &raw mut len,
                    ) != 0 as ::core::ffi::c_int
                    {
                        ret = -(1 as ::core::ffi::c_int);
                    }
                }
                break;
            }
        }
    }
    if php_zend_type_core::value_is_zero(asynchronous) {
        fcntl(sockfd as ::core::ffi::c_int, F_SETFL, orig_flags);
    }
    if php_zend_type_core::ptr_is_present(error_code.is_null()) {
        *error_code = error;
    }
    if php_zend_type_core::value_is_nonzero(error) {
        ret = -(1 as ::core::ffi::c_int);
        if php_zend_type_core::ptr_is_present(error_string.is_null()) {
            *error_string = php_socket_error_str(error as ::core::ffi::c_long);
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_network_bind_socket_to_local_addr(
    mut host: *const ::core::ffi::c_char,
    mut port: ::core::ffi::c_uint,
    mut socktype: ::core::ffi::c_int,
    mut sockopts: ::core::ffi::c_long,
    mut error_string: *mut *mut zend_string,
    mut error_code: *mut ::core::ffi::c_int,
) -> php_socket_t {
    let mut current_block: u64;
    let mut num_addrs: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut err: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sock: php_socket_t = 0;
    let mut sal: *mut *mut sockaddr = ::core::ptr::null_mut::<*mut sockaddr>();
    let mut psal: *mut *mut sockaddr = ::core::ptr::null_mut::<*mut sockaddr>();
    let mut sa: *mut sockaddr = ::core::ptr::null_mut::<sockaddr>();
    let mut socklen: socklen_t = 0;
    let mut sockoptval: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    num_addrs = php_network_getaddresses(host, socktype, &raw mut psal, error_string);
    if num_addrs == 0 as ::core::ffi::c_int {
        return -(1 as php_socket_t);
    }
    sal = psal;
    loop {
        if php_zend_type_core::ptr_is_absent((*sal).is_null()) {
            current_block = 16924917904204750491;
            break;
        }
        sa = *sal;
        match (*sa).sa_family as ::core::ffi::c_int {
            AF_INET6 => {
                (*(sa as *mut sockaddr_in6)).sin6_port =
                    __bswap_16(port as __uint16_t) as in_port_t;
                socklen = ::core::mem::size_of::<sockaddr_in6>() as socklen_t;
                current_block = 1841672684692190573;
            }
            AF_INET => {
                (*(sa as *mut sockaddr_in)).sin_port = __bswap_16(port as __uint16_t) as in_port_t;
                socklen = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
                current_block = 1841672684692190573;
            }
            _ => {
                current_block = 7095457783677275021;
            }
        }
        match current_block {
            1841672684692190573 => {
                sock = socket(
                    (*sa).sa_family as ::core::ffi::c_int,
                    socktype,
                    0 as ::core::ffi::c_int,
                ) as php_socket_t;
                if !(sock == SOCK_ERR) {
                    setsockopt(
                        sock as ::core::ffi::c_int,
                        SOL_SOCKET,
                        SO_REUSEADDR,
                        &raw mut sockoptval as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
                    );
                    if php_zend_type_core::flags_any_set(sockopts, STREAM_SOCKOP_IPV6_V6ONLY as ::core::ffi::c_long) {
                        let mut ipv6_val: ::core::ffi::c_int =
                            (php_zend_type_core::flags_any_set(sockopts, STREAM_SOCKOP_IPV6_V6ONLY_ENABLED as ::core::ffi::c_long)) as ::core::ffi::c_int;
                        setsockopt(
                            sock as ::core::ffi::c_int,
                            IPPROTO_IPV6 as ::core::ffi::c_int,
                            IPV6_V6ONLY,
                            &raw mut ipv6_val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
                        );
                    }
                    if php_zend_type_core::flags_any_set(sockopts, STREAM_SOCKOP_SO_REUSEPORT as ::core::ffi::c_long) {
                        setsockopt(
                            sock as ::core::ffi::c_int,
                            SOL_SOCKET,
                            SO_REUSEPORT,
                            &raw mut sockoptval as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
                        );
                    }
                    if php_zend_type_core::flags_any_set(sockopts, STREAM_SOCKOP_SO_BROADCAST as ::core::ffi::c_long) {
                        setsockopt(
                            sock as ::core::ffi::c_int,
                            SOL_SOCKET,
                            SO_BROADCAST,
                            &raw mut sockoptval as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
                        );
                    }
                    if php_zend_type_core::flags_any_set(sockopts, STREAM_SOCKOP_TCP_NODELAY as ::core::ffi::c_long) {
                        setsockopt(
                            sock as ::core::ffi::c_int,
                            IPPROTO_TCP as ::core::ffi::c_int,
                            TCP_NODELAY,
                            &raw mut sockoptval as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
                        );
                    }
                    n = bind(
                        sock as ::core::ffi::c_int,
                        __CONST_SOCKADDR_ARG { __sockaddr__: sa },
                        socklen,
                    );
                    if n != SOCK_CONN_ERR {
                        current_block = 6720143810919351801;
                        break;
                    }
                    err = *__errno_location();
                    close(sock as ::core::ffi::c_int);
                }
            }
            _ => {}
        }
        sal = sal.offset(1);
    }
    match current_block {
        16924917904204750491 => {
            sock = -(1 as ::core::ffi::c_int) as php_socket_t;
            if php_zend_type_core::ptr_is_present(error_code.is_null()) {
                *error_code = err;
            }
            if php_zend_type_core::ptr_is_present(error_string.is_null()) {
                *error_string = php_socket_error_str(err as ::core::ffi::c_long);
            }
        }
        _ => {}
    }
    php_network_freeaddresses(psal);
    return sock;
}
#[no_mangle]
pub unsafe extern "C" fn php_network_parse_network_address_with_port(
    mut addr: *const ::core::ffi::c_char,
    mut addrlen: size_t,
    mut sa: *mut sockaddr,
    mut sl: *mut socklen_t,
) -> zend_result {
    let mut colon: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ret: zend_result = FAILURE;
    let mut port: zend_long = 0;
    let mut in4: *mut sockaddr_in = sa as *mut sockaddr_in;
    let mut psal: *mut *mut sockaddr = ::core::ptr::null_mut::<*mut sockaddr>();
    let mut n: ::core::ffi::c_int = 0;
    let mut errstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut in6: *mut sockaddr_in6 = sa as *mut sockaddr_in6;
    memset(
        in6 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sockaddr_in6>() as size_t,
    );
    if *addr as ::core::ffi::c_int == '[' as i32 {
        colon = memchr(
            addr.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            ']' as i32,
            addrlen.wrapping_sub(1 as size_t),
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(colon.is_null())
            || *colon.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != ':' as i32
        {
            return FAILURE;
        }
        port = strtoll(
            colon.offset(2 as ::core::ffi::c_int as isize),
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as zend_long;
        addr = addr.offset(1);
    } else {
        colon = memchr(addr as *const ::core::ffi::c_void, ':' as i32, addrlen)
            as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(colon.is_null()) {
            return FAILURE;
        }
        port = strtoll(
            colon.offset(1 as ::core::ffi::c_int as isize),
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as zend_long;
    }
    if php_zend_type_core::value_is_negative(port) || port > 65535 as zend_long {
        return FAILURE;
    }
    tmp = _estrndup(
        addr,
        colon.offset_from(addr) as ::core::ffi::c_long as size_t,
    );
    if inet_pton(
        AF_INET6,
        tmp,
        &raw mut (*in6).sin6_addr as *mut ::core::ffi::c_void,
    ) > 0 as ::core::ffi::c_int
    {
        (*in6).sin6_port = __bswap_16(port as __uint16_t) as in_port_t;
        (*in6).sin6_family = AF_INET6 as sa_family_t;
        *sl = ::core::mem::size_of::<sockaddr_in6>() as socklen_t;
        ret = SUCCESS;
    } else if inet_pton(
        AF_INET,
        tmp,
        &raw mut (*in4).sin_addr as *mut ::core::ffi::c_void,
    ) > 0 as ::core::ffi::c_int
    {
        (*in4).sin_port = __bswap_16(port as __uint16_t) as in_port_t;
        (*in4).sin_family = AF_INET as sa_family_t;
        *sl = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
        ret = SUCCESS;
    } else {
        n = php_network_getaddresses(
            tmp,
            SOCK_DGRAM as ::core::ffi::c_int,
            &raw mut psal,
            &raw mut errstr,
        );
        if n == 0 as ::core::ffi::c_int {
            if php_zend_type_core::ptr_is_present(errstr.is_null()) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Failed to resolve `%s': %s\0" as *const u8 as *const ::core::ffi::c_char,
                    tmp,
                    &raw mut (*errstr).val as *mut ::core::ffi::c_char,
                );
                zend_string_release_ex(errstr as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            }
        } else {
            match (**psal).sa_family as ::core::ffi::c_int {
                AF_INET6 => {
                    *in6 = **(psal as *mut *mut sockaddr_in6);
                    (*in6).sin6_port = __bswap_16(port as __uint16_t) as in_port_t;
                    *sl = ::core::mem::size_of::<sockaddr_in6>() as socklen_t;
                    ret = SUCCESS;
                }
                AF_INET => {
                    *in4 = **(psal as *mut *mut sockaddr_in);
                    (*in4).sin_port = __bswap_16(port as __uint16_t) as in_port_t;
                    *sl = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
                    ret = SUCCESS;
                }
                _ => {}
            }
            php_network_freeaddresses(psal);
        }
    }
    _efree(tmp as *mut ::core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_network_populate_name_from_sockaddr(
    mut sa: *mut sockaddr,
    mut sl: socklen_t,
    mut textaddr: *mut *mut zend_string,
    mut addr: *mut *mut sockaddr,
    mut addrlen: *mut socklen_t,
) {
    if php_zend_type_core::ptr_is_present(addr.is_null()) {
        *addr = (if 0 != 0 {
            if sl <= 8 as socklen_t {
                _emalloc_8()
            } else if sl <= 16 as socklen_t {
                _emalloc_16()
            } else if sl <= 24 as socklen_t {
                _emalloc_24()
            } else if sl <= 32 as socklen_t {
                _emalloc_32()
            } else if sl <= 40 as socklen_t {
                _emalloc_40()
            } else if sl <= 48 as socklen_t {
                _emalloc_48()
            } else if sl <= 56 as socklen_t {
                _emalloc_56()
            } else if sl <= 64 as socklen_t {
                _emalloc_64()
            } else if sl <= 80 as socklen_t {
                _emalloc_80()
            } else if sl <= 96 as socklen_t {
                _emalloc_96()
            } else if sl <= 112 as socklen_t {
                _emalloc_112()
            } else if sl <= 128 as socklen_t {
                _emalloc_128()
            } else if sl <= 160 as socklen_t {
                _emalloc_160()
            } else if sl <= 192 as socklen_t {
                _emalloc_192()
            } else if sl <= 224 as socklen_t {
                _emalloc_224()
            } else if sl <= 256 as socklen_t {
                _emalloc_256()
            } else if sl <= 320 as socklen_t {
                _emalloc_320()
            } else if sl <= 384 as socklen_t {
                _emalloc_384()
            } else if sl <= 448 as socklen_t {
                _emalloc_448()
            } else if sl <= 512 as socklen_t {
                _emalloc_512()
            } else if sl <= 640 as socklen_t {
                _emalloc_640()
            } else if sl <= 768 as socklen_t {
                _emalloc_768()
            } else if sl <= 896 as socklen_t {
                _emalloc_896()
            } else if sl <= 1024 as socklen_t {
                _emalloc_1024()
            } else if sl <= 1280 as socklen_t {
                _emalloc_1280()
            } else if sl <= 1536 as socklen_t {
                _emalloc_1536()
            } else if sl <= 1792 as socklen_t {
                _emalloc_1792()
            } else if sl <= 2048 as socklen_t {
                _emalloc_2048()
            } else if sl <= 2560 as socklen_t {
                _emalloc_2560()
            } else if sl <= 3072 as socklen_t {
                _emalloc_3072()
            } else if sl as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(sl as size_t)
            } else {
                _emalloc_huge(sl as size_t)
            }
        } else {
            _emalloc(sl as size_t)
        }) as *mut sockaddr;
        memcpy(
            *addr as *mut ::core::ffi::c_void,
            sa as *const ::core::ffi::c_void,
            sl as size_t,
        );
        *addrlen = sl;
    }
    if php_zend_type_core::ptr_is_present(textaddr.is_null()) {
        let mut abuf: [::core::ffi::c_char; 256] = [0; 256];
        let mut buf: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        match (*sa).sa_family as ::core::ffi::c_int {
            AF_INET => {
                buf = inet_ntop(
                    AF_INET,
                    &raw mut (*(sa as *mut sockaddr_in)).sin_addr as *const ::core::ffi::c_void,
                    &raw mut abuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as socklen_t,
                );
                if php_zend_type_core::ptr_is_present(buf.is_null()) {
                    *textaddr = zend_strpprintf(
                        0 as size_t,
                        b"%s:%d\0" as *const u8 as *const ::core::ffi::c_char,
                        buf,
                        __bswap_16((*(sa as *mut sockaddr_in)).sin_port as __uint16_t)
                            as ::core::ffi::c_int,
                    );
                }
            }
            AF_INET6 => {
                buf = inet_ntop(
                    (*sa).sa_family as ::core::ffi::c_int,
                    &raw mut (*(sa as *mut sockaddr_in6)).sin6_addr as *const ::core::ffi::c_void,
                    &raw mut abuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as socklen_t,
                ) as *mut ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(buf.is_null()) {
                    *textaddr = zend_strpprintf(
                        0 as size_t,
                        b"[%s]:%d\0" as *const u8 as *const ::core::ffi::c_char,
                        buf,
                        __bswap_16((*(sa as *mut sockaddr_in6)).sin6_port as __uint16_t)
                            as ::core::ffi::c_int,
                    );
                }
            }
            AF_UNIX => {
                let mut ua: *mut sockaddr_un = sa as *mut sockaddr_un;
                if (*ua).sun_path[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    == '\0' as i32
                {
                    let mut len: ::core::ffi::c_int = (sl as usize)
                        .wrapping_sub(::core::mem::size_of::<sa_family_t>() as usize)
                        as ::core::ffi::c_int;
                    *textaddr = zend_string_init(
                        &raw mut (*ua).sun_path as *mut ::core::ffi::c_char,
                        len as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                } else {
                    let mut len_0: ::core::ffi::c_int =
                        strlen(&raw mut (*ua).sun_path as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_int;
                    *textaddr = zend_string_init(
                        &raw mut (*ua).sun_path as *mut ::core::ffi::c_char,
                        len_0 as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                }
            }
            _ => {}
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_network_get_peer_name(
    mut sock: php_socket_t,
    mut textaddr: *mut *mut zend_string,
    mut addr: *mut *mut sockaddr,
    mut addrlen: *mut socklen_t,
) -> ::core::ffi::c_int {
    let mut sa: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut sl: socklen_t = ::core::mem::size_of::<php_sockaddr_storage>() as socklen_t;
    memset(
        &raw mut sa as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_sockaddr_storage>() as size_t,
    );
    if getpeername(
        sock as ::core::ffi::c_int,
        __SOCKADDR_ARG {
            __sockaddr__: &raw mut sa as *mut sockaddr,
        },
        &raw mut sl,
    ) == 0 as ::core::ffi::c_int
    {
        php_network_populate_name_from_sockaddr(
            &raw mut sa as *mut sockaddr,
            sl,
            textaddr,
            addr,
            addrlen,
        );
        return 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn php_network_get_sock_name(
    mut sock: php_socket_t,
    mut textaddr: *mut *mut zend_string,
    mut addr: *mut *mut sockaddr,
    mut addrlen: *mut socklen_t,
) -> ::core::ffi::c_int {
    let mut sa: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut sl: socklen_t = ::core::mem::size_of::<php_sockaddr_storage>() as socklen_t;
    memset(
        &raw mut sa as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_sockaddr_storage>() as size_t,
    );
    if getsockname(
        sock as ::core::ffi::c_int,
        __SOCKADDR_ARG {
            __sockaddr__: &raw mut sa as *mut sockaddr,
        },
        &raw mut sl,
    ) == 0 as ::core::ffi::c_int
    {
        php_network_populate_name_from_sockaddr(
            &raw mut sa as *mut sockaddr,
            sl,
            textaddr,
            addr,
            addrlen,
        );
        return 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn php_network_accept_incoming(
    mut srvsock: php_socket_t,
    mut textaddr: *mut *mut zend_string,
    mut addr: *mut *mut sockaddr,
    mut addrlen: *mut socklen_t,
    mut timeout: *mut timeval,
    mut error_string: *mut *mut zend_string,
    mut error_code: *mut ::core::ffi::c_int,
    mut tcp_nodelay: ::core::ffi::c_int,
) -> php_socket_t {
    let mut clisock: php_socket_t = -(1 as php_socket_t);
    let mut error: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut n: ::core::ffi::c_int = 0;
    let mut sa: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut sl: socklen_t = 0;
    n = php_pollfd_for(srvsock, PHP_POLLREADABLE, timeout);
    if n == 0 as ::core::ffi::c_int {
        error = PHP_TIMEOUT_ERROR_VALUE;
    } else if n == -(1 as ::core::ffi::c_int) {
        error = *__errno_location();
    } else {
        sl = ::core::mem::size_of::<php_sockaddr_storage>() as socklen_t;
        clisock = accept(
            srvsock as ::core::ffi::c_int,
            __SOCKADDR_ARG {
                __sockaddr__: &raw mut sa as *mut sockaddr,
            },
            &raw mut sl,
        ) as php_socket_t;
        if clisock != SOCK_ERR {
            php_network_populate_name_from_sockaddr(
                &raw mut sa as *mut sockaddr,
                sl,
                textaddr,
                addr,
                addrlen,
            );
            if php_zend_type_core::value_is_nonzero(tcp_nodelay) {
                setsockopt(
                    clisock as ::core::ffi::c_int,
                    IPPROTO_TCP as ::core::ffi::c_int,
                    TCP_NODELAY,
                    &raw mut tcp_nodelay as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
                );
            }
        } else {
            error = *__errno_location();
        }
    }
    if php_zend_type_core::ptr_is_present(error_code.is_null()) {
        *error_code = error;
    }
    if php_zend_type_core::ptr_is_present(error_string.is_null()) {
        *error_string = php_socket_error_str(error as ::core::ffi::c_long);
    }
    return clisock;
}
#[no_mangle]
pub unsafe extern "C" fn php_network_connect_socket_to_host(
    mut host: *const ::core::ffi::c_char,
    mut port: ::core::ffi::c_ushort,
    mut socktype: ::core::ffi::c_int,
    mut asynchronous: ::core::ffi::c_int,
    mut timeout: *mut timeval,
    mut error_string: *mut *mut zend_string,
    mut error_code: *mut ::core::ffi::c_int,
    mut bindto: *const ::core::ffi::c_char,
    mut bindport: ::core::ffi::c_ushort,
    mut sockopts: ::core::ffi::c_long,
) -> php_socket_t {
    let mut current_block: u64;
    let mut num_addrs: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut fatal: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sock: php_socket_t = 0;
    let mut sal: *mut *mut sockaddr = ::core::ptr::null_mut::<*mut sockaddr>();
    let mut psal: *mut *mut sockaddr = ::core::ptr::null_mut::<*mut sockaddr>();
    let mut sa: *mut sockaddr = ::core::ptr::null_mut::<sockaddr>();
    let mut working_timeout: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut socklen: socklen_t = 0;
    let mut limit_time: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut time_now: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    num_addrs = php_network_getaddresses(host, socktype, &raw mut psal, error_string);
    if num_addrs == 0 as ::core::ffi::c_int {
        return -(1 as php_socket_t);
    }
    if php_zend_type_core::ptr_is_present(timeout.is_null()) {
        memcpy(
            &raw mut working_timeout as *mut ::core::ffi::c_void,
            timeout as *const ::core::ffi::c_void,
            ::core::mem::size_of::<timeval>() as size_t,
        );
        php_network_set_limit_time(&raw mut limit_time, &raw mut working_timeout);
    }
    sal = psal;
    loop {
        if !(php_zend_type_core::value_is_zero(fatal) && php_zend_type_core::ptr_is_present((*sal).is_null())) {
            current_block = 1623252117315916725;
            break;
        }
        sa = *sal;
        match (*sa).sa_family as ::core::ffi::c_int {
            AF_INET6 => {
                if php_zend_type_core::ptr_is_absent(bindto.is_null()) || !strchr(bindto, ':' as i32).is_null() {
                    (*(sa as *mut sockaddr_in6)).sin6_port =
                        __bswap_16(port as __uint16_t) as in_port_t;
                    socklen = ::core::mem::size_of::<sockaddr_in6>() as socklen_t;
                    current_block = 11584701595673473500;
                } else {
                    current_block = 8515828400728868193;
                }
            }
            AF_INET => {
                (*(sa as *mut sockaddr_in)).sin_port = __bswap_16(port as __uint16_t) as in_port_t;
                socklen = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
                if php_zend_type_core::ptr_is_present(bindto.is_null())
                    && (!strchr(bindto, ':' as i32).is_null()
                        || strcmp(bindto, b"0\0" as *const u8 as *const ::core::ffi::c_char) == 0)
                {
                    bindto = ::core::ptr::null::<::core::ffi::c_char>();
                }
                current_block = 11584701595673473500;
            }
            _ => {
                current_block = 8515828400728868193;
            }
        }
        match current_block {
            11584701595673473500 => {
                sock = socket(
                    (*sa).sa_family as ::core::ffi::c_int,
                    socktype,
                    0 as ::core::ffi::c_int,
                ) as php_socket_t;
                if !(sock == SOCK_ERR) {
                    if php_zend_type_core::ptr_is_present(bindto.is_null()) {
                        let mut local_address: C2RustUnnamed_17 = C2RustUnnamed_17 {
                            common: sockaddr {
                                sa_family: 0 as sa_family_t,
                                sa_data: [0; 14],
                            },
                        };
                        let mut local_address_len: size_t = 0 as size_t;
                        if (*sa).sa_family as ::core::ffi::c_int == AF_INET {
                            if inet_pton(
                                AF_INET,
                                bindto,
                                &raw mut local_address.in4.sin_addr as *mut ::core::ffi::c_void,
                            ) == 1 as ::core::ffi::c_int
                            {
                                local_address_len =
                                    ::core::mem::size_of::<sockaddr_in>() as usize as size_t;
                                local_address.in4.sin_family = (*sa).sa_family;
                                local_address.in4.sin_port =
                                    __bswap_16(bindport as __uint16_t) as in_port_t;
                            }
                        } else if inet_pton(
                            AF_INET6,
                            bindto,
                            &raw mut local_address.in6.sin6_addr as *mut ::core::ffi::c_void,
                        ) == 1 as ::core::ffi::c_int
                        {
                            local_address_len =
                                ::core::mem::size_of::<sockaddr_in6>() as usize as size_t;
                            local_address.in6.sin6_family = (*sa).sa_family;
                            local_address.in6.sin6_port =
                                __bswap_16(bindport as __uint16_t) as in_port_t;
                        }
                        let mut val: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                        setsockopt(
                            sock as ::core::ffi::c_int,
                            SOL_IP,
                            IP_BIND_ADDRESS_NO_PORT,
                            &raw mut val as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
                        );
                        if php_zend_type_core::value_is_zero(local_address_len) {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Invalid IP Address: %s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                bindto,
                            );
                        } else if bind(
                            sock as ::core::ffi::c_int,
                            __CONST_SOCKADDR_ARG {
                                __sockaddr__: &raw mut local_address.common,
                            },
                            local_address_len as socklen_t,
                        ) != 0
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Failed to bind to '%s:%d', system said: %s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                bindto,
                                bindport as ::core::ffi::c_int,
                                strerror(*__errno_location()),
                            );
                        }
                    }
                    if php_zend_type_core::ptr_is_present(error_string.is_null()) && php_zend_type_core::ptr_is_present((*error_string).is_null()) {
                        zend_string_release_ex(*error_string, 0 as ::core::ffi::c_int != 0);
                        *error_string = ::core::ptr::null_mut::<zend_string>();
                    }
                    let mut val_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                    if php_zend_type_core::flags_any_set(sockopts, STREAM_SOCKOP_SO_BROADCAST as ::core::ffi::c_long) {
                        setsockopt(
                            sock as ::core::ffi::c_int,
                            SOL_SOCKET,
                            SO_BROADCAST,
                            &raw mut val_0 as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
                        );
                    }
                    let mut val_1: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                    if php_zend_type_core::flags_any_set(sockopts, STREAM_SOCKOP_TCP_NODELAY as ::core::ffi::c_long) {
                        setsockopt(
                            sock as ::core::ffi::c_int,
                            IPPROTO_TCP as ::core::ffi::c_int,
                            TCP_NODELAY,
                            &raw mut val_1 as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
                        );
                    }
                    n = php_network_connect_socket(
                        sock,
                        sa,
                        socklen,
                        asynchronous,
                        if php_zend_type_core::ptr_is_present(timeout.is_null()) {
                            &raw mut working_timeout
                        } else {
                            ::core::ptr::null_mut::<timeval>()
                        },
                        error_string,
                        error_code,
                    );
                    if n != -(1 as ::core::ffi::c_int) {
                        current_block = 11883543716451483542;
                        break;
                    }
                    if php_zend_type_core::ptr_is_present(timeout.is_null()) {
                        gettimeofday(&raw mut time_now, NULL);
                        if if time_now.tv_sec == limit_time.tv_sec {
                            (time_now.tv_usec < limit_time.tv_usec) as ::core::ffi::c_int
                        } else {
                            (time_now.tv_sec < limit_time.tv_sec) as ::core::ffi::c_int
                        } == 0
                        {
                            fatal = 1 as ::core::ffi::c_int;
                        } else {
                            sub_times(limit_time, time_now, &raw mut working_timeout);
                        }
                    }
                    close(sock as ::core::ffi::c_int);
                }
            }
            _ => {}
        }
        sal = sal.offset(1);
    }
    match current_block {
        1623252117315916725 => {
            sock = -(1 as ::core::ffi::c_int) as php_socket_t;
        }
        _ => {}
    }
    php_network_freeaddresses(psal);
    return sock;
}
#[no_mangle]
pub unsafe extern "C" fn php_any_addr(
    mut family: ::core::ffi::c_int,
    mut addr: *mut php_sockaddr_storage,
    mut port: ::core::ffi::c_ushort,
) {
    memset(
        addr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_sockaddr_storage>() as size_t,
    );
    match family {
        AF_INET6 => {
            let mut sin6: *mut sockaddr_in6 = addr as *mut sockaddr_in6;
            (*sin6).sin6_family = AF_INET6 as sa_family_t;
            (*sin6).sin6_port = __bswap_16(port as __uint16_t) as in_port_t;
            (*sin6).sin6_addr = in6addr_any;
        }
        AF_INET => {
            let mut sin: *mut sockaddr_in = addr as *mut sockaddr_in;
            (*sin).sin_family = AF_INET as sa_family_t;
            (*sin).sin_port = __bswap_16(port as __uint16_t) as in_port_t;
            (*sin).sin_addr.s_addr = __bswap_32(0 as ::core::ffi::c_int as __uint32_t) as in_addr_t;
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_sockaddr_size(mut addr: *mut php_sockaddr_storage) -> socklen_t {
    match (*(addr as *mut sockaddr)).sa_family as ::core::ffi::c_int {
        AF_INET => return ::core::mem::size_of::<sockaddr_in>() as socklen_t,
        AF_INET6 => return ::core::mem::size_of::<sockaddr_in6>() as socklen_t,
        AF_UNIX => return ::core::mem::size_of::<sockaddr_un>() as socklen_t,
        _ => return 0 as socklen_t,
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_socket_strerror(
    mut err: ::core::ffi::c_long,
    mut buf: *mut ::core::ffi::c_char,
    mut bufsize: size_t,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
        let mut ebuf: [::core::ffi::c_char; 1024] = [0; 1024];
        let mut errstr: *mut ::core::ffi::c_char = strerror_r(
            err as ::core::ffi::c_int,
            &raw mut ebuf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
        );
        buf = _estrdup(errstr);
    } else {
        buf = strerror_r(err as ::core::ffi::c_int, buf, bufsize);
    }
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn php_socket_error_str(mut err: ::core::ffi::c_long) -> *mut zend_string {
    let mut ebuf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut errstr: *mut ::core::ffi::c_char = strerror_r(
        err as ::core::ffi::c_int,
        &raw mut ebuf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
    );
    return zend_string_init(errstr, strlen(errstr), 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_sock_open_from_socket(
    mut socket_0: php_socket_t,
    mut persistent_id: *const ::core::ffi::c_char,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut sock: *mut php_netstream_data_t = ::core::ptr::null_mut::<php_netstream_data_t>();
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
    (*sock).socket = socket_0;
    stream = _php_stream_alloc(
        &raw const php_stream_generic_socket_ops,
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
    } else {
        (*stream).flags |= PHP_STREAM_FLAG_AVOID_BLOCKING as uint32_t;
    }
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_sock_open_host(
    mut host: *const ::core::ffi::c_char,
    mut port: ::core::ffi::c_ushort,
    mut socktype: ::core::ffi::c_int,
    mut timeout: *mut timeval,
    mut persistent_id: *const ::core::ffi::c_char,
) -> *mut php_stream {
    let mut res: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut reslen: zend_long = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    reslen = zend_spprintf(
        &raw mut res,
        0 as size_t,
        b"tcp://%s:%d\0" as *const u8 as *const ::core::ffi::c_char,
        host,
        port as ::core::ffi::c_int,
    ) as zend_long;
    stream = _php_stream_xport_create(
        res,
        reslen as size_t,
        0x8 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int | 2 as ::core::ffi::c_int,
        persistent_id,
        timeout,
        ::core::ptr::null_mut::<php_stream_context>(),
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    _efree(res as *mut ::core::ffi::c_void);
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn php_set_sock_blocking(
    mut socketd: php_socket_t,
    mut block: bool,
) -> zend_result {
    let mut ret: zend_result = SUCCESS;
    let mut myflag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flags: ::core::ffi::c_int = fcntl(socketd as ::core::ffi::c_int, F_GETFL);
    myflag = O_NONBLOCK;
    if !block {
        flags |= myflag;
    } else {
        flags &= !myflag;
    }
    if fcntl(socketd as ::core::ffi::c_int, F_SETFL, flags) == -(1 as ::core::ffi::c_int) {
        ret = FAILURE;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn _php_emit_fd_setsize_warning(mut max_fd: ::core::ffi::c_int) {
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"You MUST recompile PHP with a larger value of FD_SETSIZE.\nIt is set to %d, but you have descriptors numbered at least as high as %d.\n --enable-fd-setsize=%d is recommended, but you may want to set it\nto equal the maximum number of open files supported by your system,\nin order to avoid seeing this error again at a later date.\0"
            as *const u8 as *const ::core::ffi::c_char,
        FD_SETSIZE,
        max_fd,
        max_fd + 1024 as ::core::ffi::c_int & !(1023 as ::core::ffi::c_int),
    );
}
unsafe extern "C" fn gethostname_re(
    mut host: *const ::core::ffi::c_char,
    mut hostbuf: *mut hostent,
    mut tmphstbuf: *mut *mut ::core::ffi::c_char,
    mut hstbuflen: *mut size_t,
) -> *mut hostent {
    let mut hp: *mut hostent = ::core::ptr::null_mut::<hostent>();
    let mut herr: ::core::ffi::c_int = 0;
    let mut res: ::core::ffi::c_int = 0;
    if *hstbuflen == 0 as size_t {
        *hstbuflen = 1024 as size_t;
        *tmphstbuf = malloc(*hstbuflen) as *mut ::core::ffi::c_char;
    }
    loop {
        res = gethostbyname_r(
            host,
            hostbuf,
            *tmphstbuf,
            *hstbuflen,
            &raw mut hp,
            &raw mut herr,
        );
        if !(php_zend_type_core::value_is_nonzero(res) && *__errno_location() == ERANGE) {
            break;
        }
        *hstbuflen = (*hstbuflen).wrapping_mul(2 as size_t);
        *tmphstbuf =
            realloc(*tmphstbuf as *mut ::core::ffi::c_void, *hstbuflen) as *mut ::core::ffi::c_char;
    }
    if res != 0 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<hostent>();
    }
    return hp;
}
#[no_mangle]
pub unsafe extern "C" fn php_network_gethostbyname(
    mut name: *const ::core::ffi::c_char,
) -> *mut hostent {
    if php_zend_type_core::ptr_is_present(file_globals.tmp_host_buf.is_null()) {
        free(file_globals.tmp_host_buf as *mut ::core::ffi::c_void);
    }
    file_globals.tmp_host_buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
    file_globals.tmp_host_buf_len = 0 as size_t;
    memset(
        &raw mut file_globals.tmp_host_info as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<hostent>() as size_t,
    );
    return gethostname_re(
        name,
        &raw mut file_globals.tmp_host_info,
        &raw mut file_globals.tmp_host_buf,
        &raw mut file_globals.tmp_host_buf_len,
    );
}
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
pub const PHP_TIMEOUT_ULL_MAX: ::core::ffi::c_ulonglong = ULLONG_MAX;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const ULLONG_MAX: ::core::ffi::c_ulonglong = (__LONG_LONG_MAX__ as ::core::ffi::c_ulonglong)
    .wrapping_mul(2 as ::core::ffi::c_ulonglong)
    .wrapping_add(1 as ::core::ffi::c_ulonglong);
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const O_NONBLOCK: ::core::ffi::c_int = 0o4000 as ::core::ffi::c_int;
pub const F_GETFL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const F_SETFL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const __LONG_LONG_MAX__: ::core::ffi::c_longlong =
    9223372036854775807 as ::core::ffi::c_longlong;
pub const ETIMEDOUT: ::core::ffi::c_int = 110 as ::core::ffi::c_int;
pub const EINPROGRESS: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
pub const SOL_SOCKET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SO_REUSEADDR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SO_ERROR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SO_BROADCAST: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SO_REUSEPORT: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
