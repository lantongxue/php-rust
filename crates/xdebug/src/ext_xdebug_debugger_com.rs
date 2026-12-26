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
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_ini_get_value(name: *mut zend_string) -> *mut zend_string;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn _convert_to_string(op: *mut zval);
    static mut executor_globals: zend_executor_globals;
    fn zend_set_timeout(seconds: zend_long, reset_signals: bool);
    fn zend_unset_timeout();
    fn socket(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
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
    fn setsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *const ::core::ffi::c_void,
        __optlen: socklen_t,
    ) -> ::core::ffi::c_int;
    static mut core_globals: _php_core_globals;
    fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const ::core::ffi::c_char, ...);
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_get_pid() -> zend_ulong;
    fn xdebug_setcookie(
        name: *const ::core::ffi::c_char,
        name_len: ::core::ffi::c_int,
        value: *mut ::core::ffi::c_char,
        value_len: ::core::ffi::c_int,
        expires: time_t,
        path: *const ::core::ffi::c_char,
        path_len: ::core::ffi::c_int,
        domain: *const ::core::ffi::c_char,
        domain_len: ::core::ffi::c_int,
        secure: ::core::ffi::c_int,
        url_encode: ::core::ffi::c_int,
        httponly: ::core::ffi::c_int,
    );
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_lib_start_with_request(for_mode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xdebug_lib_start_with_trigger(
        for_mode: ::core::ffi::c_int,
        found_trigger_value: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xdebug_lib_start_if_mode_is_trigger(
        for_mode: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xdebug_lib_never_start_with_request() -> ::core::ffi::c_int;
    fn xdebug_lib_has_shared_secret() -> ::core::ffi::c_int;
    fn xdebug_lib_find_in_globals(
        element: *const ::core::ffi::c_char,
        found_in_global: *mut *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn xdebug_lib_start_upon_error() -> ::core::ffi::c_int;
    static mut xdebug_globals: zend_xdebug_globals;
    static mut sapi_globals: sapi_globals_struct;
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn poll(
        __fds: *mut pollfd,
        __nfds: nfds_t,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn getaddrinfo(
        __name: *const ::core::ffi::c_char,
        __service: *const ::core::ffi::c_char,
        __req: *const addrinfo,
        __pai: *mut *mut addrinfo,
    ) -> ::core::ffi::c_int;
    fn freeaddrinfo(__ai: *mut addrinfo);
    static mut zend_extensions: zend_llist;
    static mut xdebug_handler_dbgp: xdebug_remote_handler;
    fn xdebug_get_gateway_ip() -> *mut ::core::ffi::c_char;
    fn xdebug_get_private_nameserver() -> *mut ::core::ffi::c_char;
    fn xdebug_crc32(
        string: *const ::core::ffi::c_char,
        str_len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn xdebug_arg_ctor() -> *mut xdebug_arg;
    fn xdebug_arg_dtor(arg: *mut xdebug_arg);
    fn xdebug_explode(
        delim: *const ::core::ffi::c_char,
        str: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        limit: ::core::ffi::c_int,
    );
    fn xdebug_trim(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn xdebug_log_ex(
        channel: ::core::ffi::c_int,
        log_level: ::core::ffi::c_int,
        error_code: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        ...
    );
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
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
pub type off64_t = __off64_t;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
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
pub type HashPosition = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _HashTableIterator {
    pub ht: *mut HashTable,
    pub pos: HashPosition,
    pub next_copy: uint32_t,
}
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oom_info {
    pub state: zend_oom_state,
    pub lineno: uint32_t,
    pub message: *mut zend_string,
    pub filename: *mut zend_string,
}
pub type zend_oom_info = _zend_oom_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist {
    pub head: *mut zend_llist_element,
    pub tail: *mut zend_llist_element,
    pub count: size_t,
    pub size: size_t,
    pub dtor: llist_dtor_func_t,
    pub persistent: ::core::ffi::c_uchar,
    pub traverse_ptr: *mut zend_llist_element,
}
pub type zend_llist = _zend_llist;
pub type socklen_t = __socklen_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_executor_globals {
    pub uninitialized_zval: zval,
    pub error_zval: zval,
    pub symtable_cache: [*mut zend_array; 32],
    pub symtable_cache_limit: *mut *mut zend_array,
    pub symtable_cache_ptr: *mut *mut zend_array,
    pub symbol_table: zend_array,
    pub included_files: HashTable,
    pub bailout: *mut sigjmp_buf,
    pub error_reporting: ::core::ffi::c_int,
    pub fatal_error_backtrace_on: bool,
    pub last_fatal_error_backtrace: zval,
    pub exit_status: ::core::ffi::c_int,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub zend_constants: *mut HashTable,
    pub vm_stack_top: *mut zval,
    pub vm_stack_end: *mut zval,
    pub vm_stack: zend_vm_stack,
    pub vm_stack_page_size: size_t,
    pub current_execute_data: *mut _zend_execute_data,
    pub fake_scope: *const zend_class_entry,
    pub jit_trace_num: uint32_t,
    pub current_observed_frame: *mut zend_execute_data,
    pub ticks_count: ::core::ffi::c_int,
    pub precision: zend_long,
    pub persistent_constants_count: uint32_t,
    pub persistent_functions_count: uint32_t,
    pub persistent_classes_count: uint32_t,
    pub no_extensions: bool,
    pub full_tables_cleanup: bool,
    pub vm_interrupt: zend_atomic_bool,
    pub timed_out: zend_atomic_bool,
    pub in_autoload: *mut HashTable,
    pub hard_timeout: zend_long,
    pub stack_base: *mut ::core::ffi::c_void,
    pub stack_limit: *mut ::core::ffi::c_void,
    pub regular_list: HashTable,
    pub persistent_list: HashTable,
    pub user_error_handler_error_reporting: ::core::ffi::c_int,
    pub exception_ignore_args: bool,
    pub user_error_handler: zval,
    pub user_exception_handler: zval,
    pub user_error_handlers_error_reporting: zend_stack,
    pub user_error_handlers: zend_stack,
    pub user_exception_handlers: zend_stack,
    pub exception_class: *mut zend_class_entry,
    pub error_handling: zend_error_handling_t,
    pub capture_warnings_during_sccp: ::core::ffi::c_int,
    pub timeout_seconds: zend_long,
    pub ini_directives: *mut HashTable,
    pub modified_ini_directives: *mut HashTable,
    pub error_reporting_ini_entry: *mut zend_ini_entry,
    pub objects_store: zend_objects_store,
    pub lazy_objects_store: zend_lazy_objects_store,
    pub exception: *mut zend_object,
    pub prev_exception: *mut zend_object,
    pub opline_before_exception: *const zend_op,
    pub exception_op: [zend_op; 3],
    pub current_module: *mut _zend_module_entry,
    pub active: bool,
    pub flags: uint8_t,
    pub assertions: zend_long,
    pub ht_iterators_count: uint32_t,
    pub ht_iterators_used: uint32_t,
    pub ht_iterators: *mut HashTableIterator,
    pub ht_iterators_slots: [HashTableIterator; 16],
    pub saved_fpu_cw_ptr: *mut ::core::ffi::c_void,
    pub trampoline: zend_function,
    pub call_trampoline_op: zend_op,
    pub weakrefs: HashTable,
    pub exception_string_param_max_len: zend_long,
    pub get_gc_buffer: zend_get_gc_buffer,
    pub main_fiber_context: *mut zend_fiber_context,
    pub current_fiber_context: *mut zend_fiber_context,
    pub active_fiber: *mut zend_fiber,
    pub fiber_stack_size: size_t,
    pub record_errors: bool,
    pub num_errors: uint32_t,
    pub errors: *mut *mut zend_error_info,
    pub filename_override: *mut zend_string,
    pub lineno_override: zend_long,
    pub call_stack: zend_call_stack,
    pub max_allowed_stack_size: zend_long,
    pub reserved_stack_size: zend_ulong,
    pub strtod_state: zend_strtod_state,
    pub reserved: [*mut ::core::ffi::c_void; 6],
    pub delayed_oom: zend_oom_info,
}
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_core_globals {
    pub output_buffering: zend_long,
    pub implicit_flush: bool,
    pub enable_dl: bool,
    pub display_errors: uint8_t,
    pub display_startup_errors: bool,
    pub log_errors: bool,
    pub ignore_repeated_errors: bool,
    pub ignore_repeated_source: bool,
    pub report_memleaks: bool,
    pub output_handler: *mut ::core::ffi::c_char,
    pub unserialize_callback_func: *mut ::core::ffi::c_char,
    pub serialize_precision: zend_long,
    pub memory_limit: zend_long,
    pub max_memory_limit: zend_long,
    pub max_input_time: zend_long,
    pub error_log: *mut ::core::ffi::c_char,
    pub doc_root: *mut ::core::ffi::c_char,
    pub user_dir: *mut ::core::ffi::c_char,
    pub include_path: *mut ::core::ffi::c_char,
    pub open_basedir: *mut ::core::ffi::c_char,
    pub open_basedir_modified: bool,
    pub extension_dir: *mut ::core::ffi::c_char,
    pub php_binary: *mut ::core::ffi::c_char,
    pub sys_temp_dir: *mut ::core::ffi::c_char,
    pub upload_tmp_dir: *mut ::core::ffi::c_char,
    pub upload_max_filesize: zend_long,
    pub error_append_string: *mut ::core::ffi::c_char,
    pub error_prepend_string: *mut ::core::ffi::c_char,
    pub auto_prepend_file: *mut ::core::ffi::c_char,
    pub auto_append_file: *mut ::core::ffi::c_char,
    pub input_encoding: *mut ::core::ffi::c_char,
    pub internal_encoding: *mut ::core::ffi::c_char,
    pub output_encoding: *mut ::core::ffi::c_char,
    pub arg_separator: arg_separators,
    pub variables_order: *mut ::core::ffi::c_char,
    pub rfc1867_protected_variables: HashTable,
    pub connection_status: ::core::ffi::c_short,
    pub ignore_user_abort: bool,
    pub header_is_being_sent: ::core::ffi::c_uchar,
    pub tick_functions: zend_llist,
    pub http_globals: [zval; 6],
    pub expose_php: bool,
    pub register_argc_argv: bool,
    pub auto_globals_jit: bool,
    pub html_errors: bool,
    pub xmlrpc_errors: bool,
    pub docref_root: *mut ::core::ffi::c_char,
    pub docref_ext: *mut ::core::ffi::c_char,
    pub xmlrpc_error_number: zend_long,
    pub activated_auto_globals: [bool; 8],
    pub modules_activated: bool,
    pub file_uploads: bool,
    pub during_request_startup: bool,
    pub allow_url_fopen: bool,
    pub enable_post_data_reading: bool,
    pub report_zend_debug: bool,
    pub last_error_type: ::core::ffi::c_int,
    pub last_error_lineno: ::core::ffi::c_int,
    pub last_error_message: *mut zend_string,
    pub last_error_file: *mut zend_string,
    pub php_sys_temp_dir: *mut ::core::ffi::c_char,
    pub max_input_nesting_level: zend_long,
    pub max_input_vars: zend_long,
    pub user_ini_filename: *mut ::core::ffi::c_char,
    pub user_ini_cache_ttl: zend_long,
    pub request_order: *mut ::core::ffi::c_char,
    pub mail_log: *mut ::core::ffi::c_char,
    pub mail_cr_lf_mode: *mut zend_string,
    pub mail_x_header: bool,
    pub mail_mixed_lf_and_crlf: bool,
    pub in_error_log: bool,
    pub allow_url_include: bool,
    pub in_user_include: bool,
    pub have_called_openlog: bool,
    pub syslog_facility: zend_long,
    pub syslog_ident: *mut ::core::ffi::c_char,
    pub syslog_filter: zend_long,
    pub error_log_mode: zend_long,
}
pub type arg_separators = _arg_separators;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _arg_separators {
    pub output: *mut zend_string,
    pub input: *mut zend_string,
}
pub type zend_bool = bool;
pub type xdebug_llist_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub prev: *mut _xdebug_llist_element,
    pub next: *mut _xdebug_llist_element,
}
pub type xdebug_llist_element = _xdebug_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist {
    pub head: *mut xdebug_llist_element,
    pub tail: *mut xdebug_llist_element,
    pub dtor: xdebug_llist_dtor,
    pub size: size_t,
}
pub type xdebug_llist = _xdebug_llist;
pub type xdebug_hash_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type xdebug_hash_apply_sorter_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash {
    pub table: *mut *mut xdebug_llist,
    pub dtor: xdebug_hash_dtor_t,
    pub sorter: xdebug_hash_apply_sorter_t,
    pub slots: ::core::ffi::c_int,
    pub size: size_t,
}
pub type xdebug_hash = _xdebug_hash;
pub type xdebug_vector_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_vector {
    pub capacity: size_t,
    pub count: size_t,
    pub element_size: size_t,
    pub data: *mut ::core::ffi::c_void,
    pub dtor: xdebug_vector_dtor,
}
pub type xdebug_vector = _xdebug_vector;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_nanotime_context {
    pub start_abs: uint64_t,
    pub last_abs: uint64_t,
    pub start_rel: uint64_t,
    pub last_rel: uint64_t,
    pub use_rel_time: ::core::ffi::c_int,
}
pub type xdebug_nanotime_context = _xdebug_nanotime_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_globals_t {
    pub stack: *mut xdebug_vector,
    pub fiber_stacks: *mut xdebug_hash,
    pub nanotime_context: xdebug_nanotime_context,
    pub start_nanotime: uint64_t,
    pub working_tsc_clock: ::core::ffi::c_uint,
    pub prev_memory: ::core::ffi::c_uint,
    pub output_is_tty: ::core::ffi::c_int,
    pub in_debug_info: zend_bool,
    pub error_reporting_override: zend_long,
    pub error_reporting_overridden: zend_bool,
    pub function_count: ::core::ffi::c_uint,
    pub last_eval_statement: *mut zend_string,
    pub last_exception_trace: *mut ::core::ffi::c_char,
    pub in_execution: zend_bool,
    pub in_var_serialisation: zend_bool,
    pub private_tmp: *mut ::core::ffi::c_char,
    pub control_socket_path: *mut ::core::ffi::c_char,
    pub control_socket_last_trigger: zend_long,
    pub control_socket_fd: ::core::ffi::c_int,
    pub filter_type_code_coverage: zend_long,
    pub filter_type_stack: zend_long,
    pub filter_type_tracing: zend_long,
    pub filters_code_coverage: *mut xdebug_llist,
    pub filters_stack: *mut xdebug_llist,
    pub filters_tracing: *mut xdebug_llist,
    pub php_version_compile_time: *const ::core::ffi::c_char,
    pub php_version_run_time: *const ::core::ffi::c_char,
}
pub type xdebug_base_globals_t = _xdebug_base_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_settings_t {
    pub control_socket_granularity: ::core::ffi::c_int,
    pub control_socket_threshold_ms: zend_long,
    pub max_nesting_level: zend_long,
}
pub type xdebug_base_settings_t = _xdebug_base_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_set {
    pub size: ::core::ffi::c_uint,
    pub setinfo: *mut ::core::ffi::c_uchar,
}
pub type xdebug_set = _xdebug_set;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path {
    pub elements_count: ::core::ffi::c_uint,
    pub elements_size: ::core::ffi::c_uint,
    pub elements: *mut ::core::ffi::c_uint,
    pub hit: ::core::ffi::c_uchar,
}
pub type xdebug_path = _xdebug_path;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path_info {
    pub paths_count: ::core::ffi::c_uint,
    pub paths_size: ::core::ffi::c_uint,
    pub paths: *mut *mut xdebug_path,
    pub path_hash: *mut xdebug_hash,
}
pub type xdebug_path_info = _xdebug_path_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_path_maps {
    pub remote_to_local_map: *mut xdebug_hash,
    pub local_to_remote_map: *mut xdebug_hash,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_name {
    pub name: *mut zend_string,
    pub data: zval,
    pub is_variadic: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_func {
    pub object_class: *mut zend_string,
    pub scope_class: *mut zend_string,
    pub function: *mut zend_string,
    pub include_filename: *mut zend_string,
    pub type_0: ::core::ffi::c_int,
    pub internal: ::core::ffi::c_int,
}
pub type xdebug_func = _xdebug_func;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_profile {
    pub nanotime: uint64_t,
    pub nanotime_mark: uint64_t,
    pub memory: ::core::ffi::c_long,
    pub mem_mark: ::core::ffi::c_long,
    pub call_list: *mut xdebug_llist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _function_stack_entry {
    pub function: xdebug_func,
    pub function_nr: ::core::ffi::c_uint,
    pub user_defined_level: [u8; 2],
    pub varc: ::core::ffi::c_ushort,
    pub var: *mut xdebug_var_name,
    pub return_value: *mut zval,
    pub declared_vars: *mut xdebug_llist,
    pub symbol_table: *mut HashTable,
    pub execute_data: *mut zend_execute_data,
    pub is_variadic: ::core::ffi::c_uchar,
    pub is_trampoline: ::core::ffi::c_uchar,
    pub arg_done: ::core::ffi::c_uchar,
    pub has_line_breakpoints: bool,
    pub filtered_code_coverage: ::core::ffi::c_uchar,
    pub filtered_stack: ::core::ffi::c_uchar,
    pub filtered_tracing: ::core::ffi::c_uchar,
    pub code_coverage_init: bool,
    pub code_coverage_function_name: *mut ::core::ffi::c_char,
    pub code_coverage_filename: *mut zend_string,
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub memory: ::core::ffi::c_long,
    pub prev_memory: ::core::ffi::c_long,
    pub nanotime: uint64_t,
    pub function_call_traced: bool,
    pub profile: xdebug_profile,
    pub profiler: C2RustUnnamed_16,
    pub op_array: *mut zend_op_array,
    pub soap_error_cb: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub function: *mut zend_string,
}
pub type function_stack_entry = _function_stack_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_multi_opcode_handler_t {
    pub handler: user_opcode_handler_t,
    pub next: *mut xdebug_multi_opcode_handler_t,
}
pub type xdebug_multi_opcode_handler_t = _xdebug_multi_opcode_handler_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_globals_t {
    pub start_with_request: ::core::ffi::c_int,
    pub start_upon_error: ::core::ffi::c_int,
    pub mode_from_environment: ::core::ffi::c_int,
    pub active_execute_data: *mut zend_execute_data,
    pub active_stack_entry: *mut function_stack_entry,
    pub active_symbol_table: *mut HashTable,
    pub active_object: *mut zval,
    pub headers: *mut xdebug_llist,
    pub dumped: zend_bool,
    pub do_collect_errors: zend_bool,
    pub log_file: *mut FILE,
    pub log_opened_message_sent: zend_bool,
    pub log_open_timestring: *mut ::core::ffi::c_char,
    pub diagnosis_buffer: *mut xdebug_str,
    pub path_mapping_information: *mut xdebug_path_maps,
    pub trait_location_map: *mut xdebug_hash,
    pub original_opcode_handlers: [user_opcode_handler_t; 256],
    pub opcode_multi_handlers: [*mut xdebug_multi_opcode_handler_t; 256],
    pub opcode_handlers_set: *mut xdebug_set,
}
pub type xdebug_library_globals_t = _xdebug_library_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_settings_t {
    pub requested_mode: *mut ::core::ffi::c_char,
    pub output_dir: *mut ::core::ffi::c_char,
    pub trigger_value: *mut ::core::ffi::c_char,
    pub file_link_format: *mut ::core::ffi::c_char,
    pub filename_format: *mut ::core::ffi::c_char,
    pub path_mapping: zend_bool,
    pub use_compression: zend_bool,
    pub display_max_children: zend_long,
    pub display_max_data: zend_long,
    pub display_max_depth: zend_long,
    pub log: *mut ::core::ffi::c_char,
    pub log_level: zend_long,
}
pub type xdebug_library_settings_t = _xdebug_library_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_coverage_file {
    pub name: *mut zend_string,
    pub lines: *mut xdebug_hash,
    pub functions: *mut xdebug_hash,
    pub has_branch_info: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_globals_t {
    pub code_coverage_active: zend_bool,
    pub code_coverage_info: *mut xdebug_hash,
    pub code_coverage_unused: zend_bool,
    pub code_coverage_dead_code_analysis: zend_bool,
    pub code_coverage_branch_check: zend_bool,
    pub dead_code_analysis_tracker_offset: ::core::ffi::c_int,
    pub dead_code_last_start_id: ::core::ffi::c_long,
    pub code_coverage_filter_offset: ::core::ffi::c_long,
    pub prefill_function_count: size_t,
    pub prefill_class_count: size_t,
    pub previous_filename: *mut zend_string,
    pub previous_file: *mut xdebug_coverage_file,
    pub previous_mark_filename: *mut zend_string,
    pub previous_mark_file: *mut xdebug_coverage_file,
    pub paths_stack: *mut xdebug_path_info,
    pub fiber_path_info_stacks: *mut xdebug_hash,
    pub visited_branches: *mut xdebug_hash,
    pub branches: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub size: ::core::ffi::c_uint,
    pub last_branch_nr: *mut ::core::ffi::c_int,
}
pub type xdebug_coverage_globals_t = _xdebug_coverage_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_settings_t {
    pub dummy: ::core::ffi::c_int,
}
pub type xdebug_coverage_settings_t = _xdebug_coverage_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fd_buf {
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: ::core::ffi::c_int,
}
pub type fd_buf = _fd_buf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_brk_info {
    pub id: ::core::ffi::c_int,
    pub brk_type: ::core::ffi::c_int,
    pub resolved: ::core::ffi::c_int,
    pub classname: *mut ::core::ffi::c_char,
    pub functionname: *mut ::core::ffi::c_char,
    pub exceptionname: *mut ::core::ffi::c_char,
    pub function_break_type: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub original_lineno: ::core::ffi::c_int,
    pub resolved_lineno: ::core::ffi::c_int,
    pub condition: *mut ::core::ffi::c_char,
    pub disabled: ::core::ffi::c_int,
    pub temporary: ::core::ffi::c_int,
    pub hit_count: ::core::ffi::c_int,
    pub hit_value: ::core::ffi::c_int,
    pub hit_condition: ::core::ffi::c_int,
}
pub type xdebug_brk_info = _xdebug_brk_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_con {
    pub socket: ::core::ffi::c_int,
    pub host_type: ::core::ffi::c_int,
    pub options: *mut ::core::ffi::c_void,
    pub handler: *mut xdebug_remote_handler,
    pub buffer: *mut fd_buf,
    pub program_name: *mut zend_string,
    pub breakpoint_list: *mut xdebug_hash,
    pub function_breakpoints: *mut xdebug_hash,
    pub eval_id_lookup: *mut xdebug_hash,
    pub eval_id_sequence: ::core::ffi::c_int,
    pub line_breakpoints: *mut xdebug_llist,
    pub exception_breakpoints: *mut xdebug_hash,
    pub list: xdebug_debug_list,
    pub do_break: ::core::ffi::c_int,
    pub pending_breakpoint: *mut xdebug_brk_info,
    pub next_stack: *mut xdebug_vector,
    pub do_step: ::core::ffi::c_int,
    pub do_next: ::core::ffi::c_int,
    pub next_level: ::core::ffi::c_int,
    pub do_finish: ::core::ffi::c_int,
    pub do_connect_to_client: ::core::ffi::c_int,
    pub finish_level: ::core::ffi::c_int,
    pub finish_func_nr: ::core::ffi::c_int,
    pub send_notifications: ::core::ffi::c_int,
    pub inhibit_notifications: ::core::ffi::c_int,
    pub resolved_breakpoints: ::core::ffi::c_int,
    pub breakpoint_details: ::core::ffi::c_int,
    pub breakpoint_include_return_value: ::core::ffi::c_int,
    pub virtual_exception_value: ::core::ffi::c_int,
    pub connected_hostname: *mut ::core::ffi::c_char,
    pub connected_port: ::core::ffi::c_int,
    pub detached_message: *mut ::core::ffi::c_char,
}
pub type xdebug_debug_list = _xdebug_debug_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debug_list {
    pub last_filename: *mut zend_string,
    pub last_line: ::core::ffi::c_int,
}
pub type xdebug_remote_handler = _xdebug_remote_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_remote_handler {
    pub remote_init: Option<
        unsafe extern "C" fn(*mut xdebug_con, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub remote_deinit: Option<
        unsafe extern "C" fn(*mut xdebug_con) -> ::core::ffi::c_int,
    >,
    pub remote_error: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
            *mut xdebug_vector,
        ) -> ::core::ffi::c_int,
    >,
    pub break_on_line: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_brk_info,
            *mut zend_string,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_breakpoint: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_vector,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut xdebug_brk_info,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub resolve_breakpoints: Option<
        unsafe extern "C" fn(*mut xdebug_con, *mut zend_string) -> ::core::ffi::c_int,
    >,
    pub remote_stream_output: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub user_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut zend_string,
            ::core::ffi::c_long,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub register_eval_id: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut function_stack_entry,
        ) -> ::core::ffi::c_int,
    >,
}
pub type xdebug_con = _xdebug_con;
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_globals_t {
    pub status: ::core::ffi::c_int,
    pub reason: ::core::ffi::c_int,
    pub lastcmd: *const ::core::ffi::c_char,
    pub lasttransid: *mut ::core::ffi::c_char,
    pub current_return_value: *mut zval,
    pub remote_connection_enabled: zend_bool,
    pub remote_connection_pid: zend_ulong,
    pub breakpoints_allowed: zend_bool,
    pub suppress_return_value_step: zend_bool,
    pub detached: zend_bool,
    pub context: xdebug_con,
    pub breakpoint_count: ::core::ffi::c_uint,
    pub no_exec: ::core::ffi::c_uint,
    pub ide_key: *mut ::core::ffi::c_char,
    pub function_count: size_t,
    pub class_count: size_t,
    pub breakable_lines_map: *mut xdebug_hash,
    pub stdout_mode: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_globals_t {
    pub trace_handler: *mut xdebug_trace_handler_t,
    pub trace_context: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_trace_handler_t {
    pub init: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_char,
            *mut zend_string,
            ::core::ffi::c_long,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub deinit: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_header: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_footer: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_filename: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_char,
    >,
    pub function_entry: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub function_exit: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zval,
        ) -> (),
    >,
    pub generator_return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zend_generator,
        ) -> (),
    >,
    pub assignment: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut ::core::ffi::c_char,
            *mut zval,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> (),
    >,
}
pub type zend_generator = _zend_generator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator {
    pub std: zend_object,
    pub execute_data: *mut zend_execute_data,
    pub frozen_call_stack: *mut zend_execute_data,
    pub value: zval,
    pub key: zval,
    pub retval: zval,
    pub send_target: *mut zval,
    pub largest_used_integer_key: zend_long,
    pub values: zval,
    pub node: zend_generator_node,
    pub execute_fake: zend_execute_data,
    pub func: *mut zend_function,
    pub flags: uint8_t,
}
pub type zend_generator_node = _zend_generator_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_20,
    pub ptr: C2RustUnnamed_19,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_19 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_globals_t {
    pub active: zend_bool,
    pub profiler_start_nanotime: uint64_t,
    pub profile_file: xdebug_file,
    pub profile_filename_refs: *mut xdebug_hash,
    pub profile_last_filename_ref: ::core::ffi::c_int,
    pub php_internal_seen_before: ::core::ffi::c_int,
    pub profile_functionname_refs: *mut xdebug_hash,
    pub profile_last_functionname_ref: ::core::ffi::c_int,
}
pub type xdebug_file = _xdebug_file;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_file {
    pub type_0: ::core::ffi::c_int,
    pub fp: C2RustUnnamed_21,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type gzFile = *mut gzFile_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct gzFile_s {
    pub have: ::core::ffi::c_uint,
    pub next: *mut ::core::ffi::c_uchar,
    pub pos: off64_t,
}
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_globals_t {
    pub active: zend_bool,
    pub file: *mut FILE,
    pub filename: *mut ::core::ffi::c_char,
}
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_globals_t {
    pub do_monitor_functions: zend_bool,
    pub functions_to_monitor: *mut xdebug_hash,
    pub monitored_functions_found: *mut xdebug_llist,
    pub server: xdebug_llist,
    pub get: xdebug_llist,
    pub post: xdebug_llist,
    pub cookie: xdebug_llist,
    pub files: xdebug_llist,
    pub env: xdebug_llist,
    pub request: xdebug_llist,
    pub session: xdebug_llist,
    pub collected_errors: *mut xdebug_llist,
    pub in_at: zend_bool,
    pub last_exception_trace: C2RustUnnamed_22,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_18,
    pub settings: C2RustUnnamed_23,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_settings_t {
    pub trace_output_name: *mut ::core::ffi::c_char,
    pub trace_options: zend_long,
    pub trace_format: zend_long,
    pub collect_assignments: zend_bool,
    pub collect_params: zend_bool,
    pub collect_return: zend_bool,
}
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_settings_t {
    pub profiler_output_name: *mut ::core::ffi::c_char,
    pub profiler_append: zend_bool,
}
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_settings_t {
    pub output_name: *mut ::core::ffi::c_char,
}
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_settings_t {
    pub max_stack_frames: zend_long,
    pub show_ex_trace: zend_bool,
    pub show_error_trace: zend_bool,
    pub show_local_vars: zend_bool,
    pub force_display_errors: zend_bool,
    pub force_error_reporting: zend_long,
    pub halt_level: zend_long,
    pub cli_color: zend_long,
    pub dump_globals: zend_bool,
    pub dump_once: zend_bool,
    pub dump_undefined: zend_bool,
    pub do_scream: zend_bool,
}
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_settings_t {
    pub cloud_id: *mut ::core::ffi::c_char,
    pub cloud_shared_key: *mut ::core::ffi::c_char,
    pub client_port: zend_long,
    pub client_host: *mut ::core::ffi::c_char,
    pub discover_client_host: zend_bool,
    pub client_discovery_header: *mut ::core::ffi::c_char,
    pub connect_timeout_ms: zend_long,
    pub ide_key_setting: *mut ::core::ffi::c_char,
}
pub const IPPROTO_TCP: C2RustUnnamed_25 = 6;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pollfd {
    pub fd: ::core::ffi::c_int,
    pub events: ::core::ffi::c_short,
    pub revents: ::core::ffi::c_short,
}
pub type nfds_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_arg {
    pub c: ::core::ffi::c_int,
    pub args: *mut *mut ::core::ffi::c_char,
}
pub type zend_extension = _zend_extension;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_extension {
    pub name: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub author: *const ::core::ffi::c_char,
    pub URL: *const ::core::ffi::c_char,
    pub copyright: *const ::core::ffi::c_char,
    pub startup: startup_func_t,
    pub shutdown: shutdown_func_t,
    pub activate: activate_func_t,
    pub deactivate: deactivate_func_t,
    pub message_handler: message_handler_func_t,
    pub op_array_handler: op_array_handler_func_t,
    pub statement_handler: statement_handler_func_t,
    pub fcall_begin_handler: fcall_begin_handler_func_t,
    pub fcall_end_handler: fcall_end_handler_func_t,
    pub op_array_ctor: op_array_ctor_func_t,
    pub op_array_dtor: op_array_dtor_func_t,
    pub api_no_check: Option<
        unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub build_id_check: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
    >,
    pub op_array_persist_calc: op_array_persist_calc_func_t,
    pub op_array_persist: op_array_persist_func_t,
    pub reserved5: *mut ::core::ffi::c_void,
    pub reserved6: *mut ::core::ffi::c_void,
    pub reserved7: *mut ::core::ffi::c_void,
    pub reserved8: *mut ::core::ffi::c_void,
    pub handle: *mut ::core::ffi::c_void,
    pub resource_number: ::core::ffi::c_int,
}
pub type op_array_persist_func_t = Option<
    unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> size_t,
>;
pub type op_array_persist_calc_func_t = Option<
    unsafe extern "C" fn(*mut zend_op_array) -> size_t,
>;
pub type op_array_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type op_array_ctor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type fcall_end_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type fcall_begin_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type statement_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type op_array_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_op_array) -> (),
>;
pub type message_handler_func_t = Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
>;
pub type deactivate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type activate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type shutdown_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ()>;
pub type startup_func_t = Option<
    unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int,
>;
pub type sapi_globals_struct = _sapi_globals_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_globals_struct {
    pub server_context: *mut ::core::ffi::c_void,
    pub request_info: sapi_request_info,
    pub sapi_headers: sapi_headers_struct,
    pub read_post_bytes: int64_t,
    pub post_read: ::core::ffi::c_uchar,
    pub headers_sent: ::core::ffi::c_uchar,
    pub global_stat: zend_stat_t,
    pub default_mimetype: *mut ::core::ffi::c_char,
    pub default_charset: *mut ::core::ffi::c_char,
    pub rfc1867_uploaded_files: *mut HashTable,
    pub post_max_size: zend_long,
    pub options: ::core::ffi::c_int,
    pub sapi_started: bool,
    pub global_request_time: ::core::ffi::c_double,
    pub known_post_content_types: HashTable,
    pub callback_func: zval,
    pub fci_cache: zend_fcall_info_cache,
    pub request_parse_body_context: sapi_request_parse_body_context,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_24; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub set: bool,
    pub value: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_headers_struct {
    pub headers: zend_llist,
    pub http_response_code: ::core::ffi::c_int,
    pub send_default_content_type: ::core::ffi::c_uchar,
    pub mimetype: *mut ::core::ffi::c_char,
    pub http_status_line: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_info {
    pub request_method: *const ::core::ffi::c_char,
    pub query_string: *mut ::core::ffi::c_char,
    pub cookie_data: *mut ::core::ffi::c_char,
    pub content_length: zend_long,
    pub path_translated: *mut ::core::ffi::c_char,
    pub request_uri: *mut ::core::ffi::c_char,
    pub request_body: *mut _php_stream,
    pub content_type: *const ::core::ffi::c_char,
    pub headers_only: bool,
    pub no_headers: bool,
    pub headers_read: bool,
    pub post_entry: *mut sapi_post_entry,
    pub content_type_dup: *mut ::core::ffi::c_char,
    pub auth_user: *mut ::core::ffi::c_char,
    pub auth_password: *mut ::core::ffi::c_char,
    pub auth_digest: *mut ::core::ffi::c_char,
    pub argv0: *mut ::core::ffi::c_char,
    pub current_user: *mut ::core::ffi::c_char,
    pub current_user_length: ::core::ffi::c_int,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub proto_num: ::core::ffi::c_int,
}
pub type sapi_post_entry = _sapi_post_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> (),
    >,
}
pub type C2RustUnnamed_25 = ::core::ffi::c_uint;
pub const IPPROTO_MAX: C2RustUnnamed_25 = 263;
pub const IPPROTO_MPTCP: C2RustUnnamed_25 = 262;
pub const IPPROTO_RAW: C2RustUnnamed_25 = 255;
pub const IPPROTO_ETHERNET: C2RustUnnamed_25 = 143;
pub const IPPROTO_MPLS: C2RustUnnamed_25 = 137;
pub const IPPROTO_UDPLITE: C2RustUnnamed_25 = 136;
pub const IPPROTO_SCTP: C2RustUnnamed_25 = 132;
pub const IPPROTO_L2TP: C2RustUnnamed_25 = 115;
pub const IPPROTO_COMP: C2RustUnnamed_25 = 108;
pub const IPPROTO_PIM: C2RustUnnamed_25 = 103;
pub const IPPROTO_ENCAP: C2RustUnnamed_25 = 98;
pub const IPPROTO_BEETPH: C2RustUnnamed_25 = 94;
pub const IPPROTO_MTP: C2RustUnnamed_25 = 92;
pub const IPPROTO_AH: C2RustUnnamed_25 = 51;
pub const IPPROTO_ESP: C2RustUnnamed_25 = 50;
pub const IPPROTO_GRE: C2RustUnnamed_25 = 47;
pub const IPPROTO_RSVP: C2RustUnnamed_25 = 46;
pub const IPPROTO_IPV6: C2RustUnnamed_25 = 41;
pub const IPPROTO_DCCP: C2RustUnnamed_25 = 33;
pub const IPPROTO_TP: C2RustUnnamed_25 = 29;
pub const IPPROTO_IDP: C2RustUnnamed_25 = 22;
pub const IPPROTO_UDP: C2RustUnnamed_25 = 17;
pub const IPPROTO_PUP: C2RustUnnamed_25 = 12;
pub const IPPROTO_EGP: C2RustUnnamed_25 = 8;
pub const IPPROTO_IPIP: C2RustUnnamed_25 = 4;
pub const IPPROTO_IGMP: C2RustUnnamed_25 = 2;
pub const IPPROTO_ICMP: C2RustUnnamed_25 = 1;
pub const IPPROTO_IP: C2RustUnnamed_25 = 0;
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const POLLPRI: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const POLLOUT: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const POLLERR: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const POLLHUP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const POLLNVAL: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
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
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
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
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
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
pub const PF_UNSPEC: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const AF_UNSPEC: ::core::ffi::c_int = PF_UNSPEC;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
pub const XDEBUG_REQ: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XDEBUG_MODE_STEP_DEBUG: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
unsafe extern "C" fn xdebug_create_socket_unix(
    mut path: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut sa: sockaddr_un = sockaddr_un {
        sun_family: 0,
        sun_path: [0; 108],
    };
    let mut sockfd: ::core::ffi::c_int = 0;
    sockfd = socket(AF_UNIX, SOCK_STREAM as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
    if sockfd == SOCK_ERR {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"UNIX\0" as *const u8 as *const ::core::ffi::c_char,
            b"Creating socket for 'unix://%s', socket: %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
            strerror(*__errno_location()),
        );
        return SOCK_ERR;
    }
    sa.sun_family = AF_UNIX as sa_family_t;
    strncpy(
        &raw mut sa.sun_path as *mut ::core::ffi::c_char,
        path,
        (::core::mem::size_of::<[::core::ffi::c_char; 108]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    if connect(
        sockfd,
        __CONST_SOCKADDR_ARG {
            __sockaddr__: &raw mut sa as *mut sockaddr,
        },
        ::core::mem::size_of::<sockaddr_un>() as socklen_t,
    ) < 0 as ::core::ffi::c_int
    {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"UNIX\0" as *const u8 as *const ::core::ffi::c_char,
            b"Creating socket for 'unix://%s', connect: %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
            strerror(*__errno_location()),
        );
        close(sockfd);
        return if *__errno_location() == EACCES { SOCK_ACCESS_ERR } else { SOCK_ERR };
    }
    if fcntl(sockfd, F_SETFD, FD_CLOEXEC) < 0 as ::core::ffi::c_int {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"UNIX\0" as *const u8 as *const ::core::ffi::c_char,
            b"Creating socket for 'unix://%s', fcntl(FD_CLOEXEC): %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
            strerror(*__errno_location()),
        );
    }
    return sockfd;
}
#[no_mangle]
pub unsafe extern "C" fn set_keepalive_options(mut fd: ::core::ffi::c_int) {
    let mut optval: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut optlen: ::core::ffi::c_int = ::core::mem::size_of::<::core::ffi::c_int>()
        as ::core::ffi::c_int;
    let mut ret: ::core::ffi::c_int = 0;
    ret = setsockopt(
        fd,
        SOL_SOCKET,
        SO_KEEPALIVE,
        &raw mut optval as *const ::core::ffi::c_void,
        optlen as socklen_t,
    );
    if ret != 0 {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"KEEPALIVE\0" as *const u8 as *const ::core::ffi::c_char,
            b"Could not set SO_KEEPALIVE: %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
        return;
    }
    optval = 600 as ::core::ffi::c_int;
    ret = setsockopt(
        fd,
        SOL_TCP,
        TCP_KEEPIDLE,
        &raw mut optval as *const ::core::ffi::c_void,
        optlen as socklen_t,
    );
    if ret != 0 {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"KEEPALIVE\0" as *const u8 as *const ::core::ffi::c_char,
            b"Could not set TCP_KEEPIDLE to %d: %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            optval,
            strerror(*__errno_location()),
        );
        return;
    }
    optval = 20 as ::core::ffi::c_int;
    ret = setsockopt(
        fd,
        SOL_TCP,
        TCP_KEEPCNT,
        &raw mut optval as *const ::core::ffi::c_void,
        optlen as socklen_t,
    );
    if ret != 0 {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"KEEPALIVE\0" as *const u8 as *const ::core::ffi::c_char,
            b"Could not set TCP_KEEPCNT to %d: %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            optval,
            strerror(*__errno_location()),
        );
        return;
    }
    optval = 60 as ::core::ffi::c_int;
    ret = setsockopt(
        fd,
        SOL_TCP,
        TCP_KEEPINTVL,
        &raw mut optval as *const ::core::ffi::c_void,
        optlen as socklen_t,
    );
    if ret != 0 {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"KEEPALIVE\0" as *const u8 as *const ::core::ffi::c_char,
            b"Could not set TCP_KEEPINTVL to %d: %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            optval,
            strerror(*__errno_location()),
        );
        return;
    }
}
unsafe extern "C" fn resolve_pseudo_hosts(
    mut requested_hostname: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if strncmp(
        requested_hostname,
        b"xdebug://\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"xdebug://\0" as *const u8 as *const ::core::ffi::c_char),
    ) != 0 as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if strcmp(
        requested_hostname,
        b"xdebug://gateway\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut gateway: *mut ::core::ffi::c_char = xdebug_get_gateway_ip();
        if gateway.is_null() {
            xdebug_log_ex(
                XLOG_CHAN_DEBUG,
                XLOG_WARN,
                b"GATEWAY\0" as *const u8 as *const ::core::ffi::c_char,
                b"Could not find network gateway to use for 'gateway' pseudo-host.\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"Found 'gateway' pseudo-host, with IP address '%s'.\0" as *const u8
                as *const ::core::ffi::c_char,
            gateway,
        );
        return gateway;
    }
    if strcmp(
        requested_hostname,
        b"xdebug://nameserver\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut gateway_0: *mut ::core::ffi::c_char = xdebug_get_private_nameserver();
        if gateway_0.is_null() {
            xdebug_log_ex(
                XLOG_CHAN_DEBUG,
                XLOG_WARN,
                b"NAMESERVER\0" as *const u8 as *const ::core::ffi::c_char,
                b"Could not find a private network nameserver for 'nameserver' pseudo-host.\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"Found 'nameserver' pseudo-host, with IP address '%s'.\0" as *const u8
                as *const ::core::ffi::c_char,
            gateway_0,
        );
        return gateway_0;
    }
    xdebug_log_ex(
        XLOG_CHAN_DEBUG,
        XLOG_WARN,
        b"PSEUDO-UNKNOWN\0" as *const u8 as *const ::core::ffi::c_char,
        b"Unknown pseudo-host: '%s', only 'gateway' or 'nameserver' are supported.\0"
            as *const u8 as *const ::core::ffi::c_char,
        requested_hostname
            .offset(
                strlen(b"xdebug://\0" as *const u8 as *const ::core::ffi::c_char)
                    as isize,
            ),
    );
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn xdebug_create_socket(
    mut hostname: *const ::core::ffi::c_char,
    mut dport: ::core::ffi::c_int,
    mut timeout: ::core::ffi::c_int,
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
    let mut remote: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut ptr: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut status: ::core::ffi::c_int = 0;
    let mut sockfd: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sockerror: ::core::ffi::c_int = 0;
    let mut sport: [::core::ffi::c_char; 10] = [0; 10];
    let mut actually_connected: ::core::ffi::c_int = 0;
    let mut sa: sockaddr_in6 = sockaddr_in6 {
        sin6_family: 0,
        sin6_port: 0,
        sin6_flowinfo: 0,
        sin6_addr: in6_addr {
            __in6_u: C2RustUnnamed_15 {
                __u6_addr8: [0; 16],
            },
        },
        sin6_scope_id: 0,
    };
    let mut size: socklen_t = ::core::mem::size_of::<sockaddr_in6>() as socklen_t;
    let mut ufds: [pollfd; 1] = [pollfd {
        fd: 0,
        events: 0,
        revents: 0,
    }; 1];
    let mut optval: ::core::ffi::c_long = 1 as ::core::ffi::c_long;
    if strncmp(
        hostname,
        b"unix://\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"unix://\0" as *const u8 as *const ::core::ffi::c_char),
    ) == 0
    {
        return xdebug_create_socket_unix(
            hostname
                .offset(
                    strlen(b"unix://\0" as *const u8 as *const ::core::ffi::c_char)
                        as isize,
                ),
        );
    }
    sprintf(
        &raw mut sport as *mut ::core::ffi::c_char,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        dport,
    );
    memset(
        &raw mut hints as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<addrinfo>() as size_t,
    );
    hints.ai_family = AF_UNSPEC;
    hints.ai_socktype = SOCK_STREAM as ::core::ffi::c_int;
    hints.ai_protocol = IPPROTO_TCP as ::core::ffi::c_int;
    hints.ai_flags = AI_PASSIVE;
    status = getaddrinfo(
        hostname,
        &raw mut sport as *mut ::core::ffi::c_char,
        &raw mut hints,
        &raw mut remote,
    );
    if status != 0 as ::core::ffi::c_int {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"SOCK1\0" as *const u8 as *const ::core::ffi::c_char,
            b"Creating socket for '%s:%d', getaddrinfo: %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            hostname,
            dport,
            strerror(*__errno_location()),
        );
        return SOCK_ERR;
    }
    ptr = remote;
    while !ptr.is_null() {
        sockfd = socket((*ptr).ai_family, (*ptr).ai_socktype, (*ptr).ai_protocol);
        if sockfd == SOCK_ERR {
            xdebug_log_ex(
                XLOG_CHAN_DEBUG,
                XLOG_WARN,
                b"SOCK2\0" as *const u8 as *const ::core::ffi::c_char,
                b"Creating socket for '%s:%d', socket: %s.\0" as *const u8
                    as *const ::core::ffi::c_char,
                hostname,
                dport,
                strerror(*__errno_location()),
            );
        } else {
            fcntl(sockfd, F_SETFL, O_NONBLOCK);
            if fcntl(sockfd, F_SETFD, FD_CLOEXEC) < 0 as ::core::ffi::c_int {
                xdebug_log_ex(
                    XLOG_CHAN_DEBUG,
                    XLOG_WARN,
                    b"SOCK2\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Creating socket for '%s:%d', fcntl(FD_CLOEXEC): %s.\0" as *const u8
                        as *const ::core::ffi::c_char,
                    hostname,
                    dport,
                    strerror(*__errno_location()),
                );
            }
            status = connect(
                sockfd,
                __CONST_SOCKADDR_ARG {
                    __sockaddr__: (*ptr).ai_addr,
                },
                (*ptr).ai_addrlen,
            );
            if !(status < 0 as ::core::ffi::c_int) {
                break;
            }
            if *__errno_location() == EACCES {
                xdebug_log_ex(
                    XLOG_CHAN_DEBUG,
                    XLOG_WARN,
                    b"SOCK3\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Creating socket for '%s:%d', connect: %s.\0" as *const u8
                        as *const ::core::ffi::c_char,
                    hostname,
                    dport,
                    strerror(*__errno_location()),
                );
                close(sockfd);
                sockfd = SOCK_ACCESS_ERR;
            } else if *__errno_location() != EINPROGRESS {
                xdebug_log_ex(
                    XLOG_CHAN_DEBUG,
                    XLOG_WARN,
                    b"SOCK3\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Creating socket for '%s:%d', connect: %s.\0" as *const u8
                        as *const ::core::ffi::c_char,
                    hostname,
                    dport,
                    strerror(*__errno_location()),
                );
                close(sockfd);
                sockfd = SOCK_ERR;
            } else {
                ufds[0 as ::core::ffi::c_int as usize].fd = sockfd;
                ufds[0 as ::core::ffi::c_int as usize].events = (POLLIN | POLLOUT
                    | POLLPRI) as ::core::ffi::c_short;
                sockerror = poll(&raw mut ufds as *mut pollfd, 1 as nfds_t, timeout);
                if sockerror == SOCK_ERR {
                    xdebug_log_ex(
                        XLOG_CHAN_DEBUG,
                        XLOG_WARN,
                        b"SOCK4\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Creating socket for '%s:%d', poll error: %s (%d).\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        hostname,
                        dport,
                        strerror(*__errno_location()),
                        sockerror,
                    );
                    sockerror = SOCK_ERR;
                } else if sockerror == 0 as ::core::ffi::c_int {
                    sockerror = SOCK_TIMEOUT_ERR;
                } else if ufds[0 as ::core::ffi::c_int as usize].revents
                    as ::core::ffi::c_int & (POLLERR | POLLHUP | POLLNVAL) != 0
                {
                    xdebug_log_ex(
                        XLOG_CHAN_DEBUG,
                        XLOG_WARN,
                        b"SOCK4\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Creating socket for '%s:%d', poll success, but error: %s (%d).\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        hostname,
                        dport,
                        strerror(*__errno_location()),
                        ufds[0 as ::core::ffi::c_int as usize].revents
                            as ::core::ffi::c_int,
                    );
                    sockerror = SOCK_ERR;
                } else if ufds[0 as ::core::ffi::c_int as usize].revents
                    as ::core::ffi::c_int & (POLLIN | POLLOUT) != 0
                {
                    sockerror = sockfd;
                } else {
                    xdebug_log_ex(
                        XLOG_CHAN_DEBUG,
                        XLOG_WARN,
                        b"SOCK4\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Creating socket for '%s:%d', poll: %s.\0" as *const u8
                            as *const ::core::ffi::c_char,
                        hostname,
                        dport,
                        strerror(*__errno_location()),
                    );
                    sockerror = SOCK_ERR;
                }
                if sockerror > 0 as ::core::ffi::c_int {
                    actually_connected = getpeername(
                        sockfd,
                        __SOCKADDR_ARG {
                            __sockaddr__: &raw mut sa as *mut sockaddr,
                        },
                        &raw mut size,
                    );
                    if actually_connected == -(1 as ::core::ffi::c_int) {
                        xdebug_log_ex(
                            XLOG_CHAN_DEBUG,
                            XLOG_WARN,
                            b"SOCK5\0" as *const u8 as *const ::core::ffi::c_char,
                            b"Creating socket for '%s:%d', getpeername: %s.\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            hostname,
                            dport,
                            strerror(*__errno_location()),
                        );
                        sockerror = SOCK_ERR;
                    }
                }
                if !(sockerror < 0 as ::core::ffi::c_int) {
                    break;
                }
                close(sockfd);
                sockfd = sockerror;
            }
        }
        ptr = (*ptr).ai_next;
    }
    freeaddrinfo(remote);
    if sockfd > 0 as ::core::ffi::c_int {
        fcntl(sockfd, F_SETFL, 0 as ::core::ffi::c_int);
        setsockopt(
            sockfd,
            IPPROTO_TCP as ::core::ffi::c_int,
            TCP_NODELAY,
            &raw mut optval as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_long>() as socklen_t,
        );
        set_keepalive_options(sockfd);
        if !xdebug_globals.globals.debugger.context.connected_hostname.is_null() {
            free(
                xdebug_globals.globals.debugger.context.connected_hostname
                    as *mut ::core::ffi::c_void,
            );
        }
        xdebug_globals.globals.debugger.context.connected_hostname = strdup(hostname);
        xdebug_globals.globals.debugger.context.connected_port = dport;
    }
    return sockfd;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_close_socket(mut socketfd: ::core::ffi::c_int) {
    close(socketfd);
}
unsafe extern "C" fn get_client_discovery_address(
    mut header: *mut *mut ::core::ffi::c_char,
) -> *mut zval {
    let mut headers: *mut xdebug_arg = ::core::ptr::null_mut::<xdebug_arg>();
    let mut i: ::core::ffi::c_int = 0;
    let mut remote_addr: *mut zval = ::core::ptr::null_mut::<zval>();
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        7 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"Checking for client discovery headers: '%s'.\0" as *const u8
            as *const ::core::ffi::c_char,
        xdebug_globals.settings.debugger.client_discovery_header,
    );
    headers = xdebug_arg_ctor();
    xdebug_explode(
        b",\0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_globals.settings.debugger.client_discovery_header,
        headers,
        -(1 as ::core::ffi::c_int),
    );
    i = 0 as ::core::ffi::c_int;
    while i < (*headers).c {
        let mut header_name: *mut ::core::ffi::c_char = xdebug_trim(
            *(*headers).args.offset(i as isize),
        );
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"Checking header '%s'.\0" as *const u8 as *const ::core::ffi::c_char,
            header_name,
        );
        remote_addr = zend_hash_str_find(
            core_globals.http_globals[3 as ::core::ffi::c_int as usize].value.arr,
            header_name,
            strlen(header_name),
        ) as *mut zval;
        if !remote_addr.is_null() {
            *header = header_name;
            xdebug_arg_dtor(headers);
            return remote_addr;
        }
        free(header_name as *mut ::core::ffi::c_void);
        i += 1;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn xdebug_init_normal_debugger(
    mut connection_attempts: *mut xdebug_str,
) {
    let mut remote_addr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut cp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cp_found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut header: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if !xdebug_globals.settings.debugger.discover_client_host {
        let mut pseudo_hostname: *mut ::core::ffi::c_char = resolve_pseudo_hosts(
            xdebug_globals.settings.debugger.client_host,
        );
        if !pseudo_hostname.is_null() {
            xdebug_str_add_fmt(
                connection_attempts,
                b"%s:%ld (through xdebug.client_host/xdebug.client_port, from %s)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                pseudo_hostname,
                xdebug_globals.settings.debugger.client_port,
                xdebug_globals.settings.debugger.client_host,
            );
            xdebug_log_ex(
                2 as ::core::ffi::c_int,
                7 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"Connecting to resolved address/port: %s:%ld.\0" as *const u8
                    as *const ::core::ffi::c_char,
                pseudo_hostname,
                xdebug_globals.settings.debugger.client_port as ::core::ffi::c_long,
            );
            xdebug_globals.globals.debugger.context.socket = xdebug_create_socket(
                pseudo_hostname,
                xdebug_globals.settings.debugger.client_port as ::core::ffi::c_int,
                xdebug_globals.settings.debugger.connect_timeout_ms as ::core::ffi::c_int,
            );
            free(pseudo_hostname as *mut ::core::ffi::c_void);
            return;
        }
        xdebug_str_add_fmt(
            connection_attempts,
            b"%s:%ld (through xdebug.client_host/xdebug.client_port)\0" as *const u8
                as *const ::core::ffi::c_char,
            xdebug_globals.settings.debugger.client_host,
            xdebug_globals.settings.debugger.client_port,
        );
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"Connecting to configured address/port: %s:%ld.\0" as *const u8
                as *const ::core::ffi::c_char,
            xdebug_globals.settings.debugger.client_host,
            xdebug_globals.settings.debugger.client_port as ::core::ffi::c_long,
        );
        xdebug_globals.globals.debugger.context.socket = xdebug_create_socket(
            xdebug_globals.settings.debugger.client_host,
            xdebug_globals.settings.debugger.client_port as ::core::ffi::c_int,
            xdebug_globals.settings.debugger.connect_timeout_ms as ::core::ffi::c_int,
        );
        return;
    }
    remote_addr = get_client_discovery_address(&raw mut header);
    if !remote_addr.is_null()
        && !strstr(
                &raw mut (*(*remote_addr).value.str_0).val as *mut ::core::ffi::c_char,
                b"://\0" as *const u8 as *const ::core::ffi::c_char,
            )
            .is_null()
    {
        header = ::core::ptr::null_mut::<::core::ffi::c_char>();
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"INVADDR\0" as *const u8 as *const ::core::ffi::c_char,
            b"Invalid remote address provided containing URI spec '%s'.\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*remote_addr).value.str_0).val as *mut ::core::ffi::c_char,
        );
        remote_addr = ::core::ptr::null_mut::<zval>();
    }
    if remote_addr.is_null() {
        xdebug_str_add_fmt(
            connection_attempts,
            b"%s:%ld (fallback through xdebug.client_host/xdebug.client_port)\0"
                as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.settings.debugger.client_host,
            xdebug_globals.settings.debugger.client_port,
        );
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"HDR\0" as *const u8 as *const ::core::ffi::c_char,
            b"Could not discover client host through HTTP headers, connecting to configured address/port: %s:%ld.\0"
                as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.settings.debugger.client_host,
            xdebug_globals.settings.debugger.client_port as ::core::ffi::c_long,
        );
        xdebug_globals.globals.debugger.context.socket = xdebug_create_socket(
            xdebug_globals.settings.debugger.client_host,
            xdebug_globals.settings.debugger.client_port as ::core::ffi::c_int,
            xdebug_globals.settings.debugger.connect_timeout_ms as ::core::ffi::c_int,
        );
        return;
    }
    cp = strchr(
        &raw mut (*(*remote_addr).value.str_0).val as *mut ::core::ffi::c_char,
        ',' as i32,
    );
    if !cp.is_null() {
        *cp = '\0' as i32 as ::core::ffi::c_char;
        cp_found = 1 as ::core::ffi::c_int;
    }
    xdebug_str_add_fmt(
        connection_attempts,
        b"%s:%ld (from %s HTTP header)\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*remote_addr).value.str_0).val as *mut ::core::ffi::c_char,
        xdebug_globals.settings.debugger.client_port,
        header,
    );
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        7 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"Client host discovered through HTTP header, connecting to %s:%ld.\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*remote_addr).value.str_0).val as *mut ::core::ffi::c_char,
        xdebug_globals.settings.debugger.client_port as ::core::ffi::c_long,
    );
    free(header as *mut ::core::ffi::c_void);
    xdebug_globals.globals.debugger.context.socket = xdebug_create_socket(
        &raw mut (*(*remote_addr).value.str_0).val as *mut ::core::ffi::c_char,
        xdebug_globals.settings.debugger.client_port as ::core::ffi::c_int,
        xdebug_globals.settings.debugger.connect_timeout_ms as ::core::ffi::c_int,
    );
    if xdebug_globals.globals.debugger.context.socket < 0 as ::core::ffi::c_int {
        xdebug_str_add_fmt(
            connection_attempts,
            b", %s:%ld (fallback through xdebug.client_host/xdebug.client_port)\0"
                as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.settings.debugger.client_host,
            xdebug_globals.settings.debugger.client_port,
        );
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"CON\0" as *const u8 as *const ::core::ffi::c_char,
            b"Could not connect to client host discovered through HTTP headers, connecting to configured address/port: %s:%ld.\0"
                as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.settings.debugger.client_host,
            xdebug_globals.settings.debugger.client_port as ::core::ffi::c_long,
        );
        xdebug_globals.globals.debugger.context.socket = xdebug_create_socket(
            xdebug_globals.settings.debugger.client_host,
            xdebug_globals.settings.debugger.client_port as ::core::ffi::c_int,
            xdebug_globals.settings.debugger.connect_timeout_ms as ::core::ffi::c_int,
        );
    }
    if cp_found != 0 {
        *cp = ',' as i32 as ::core::ffi::c_char;
    }
}
unsafe extern "C" fn xdebug_init_cloud_debugger(
    mut cloud_id: *const ::core::ffi::c_char,
) {
    let mut crc: ::core::ffi::c_ulong = xdebug_crc32(
        cloud_id,
        strlen(cloud_id) as ::core::ffi::c_int,
    ) as ::core::ffi::c_ulong;
    let mut host: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    host = xdebug_sprintf(
        b"%c.cloud.xdebug.com\0" as *const u8 as *const ::core::ffi::c_char,
        (crc & 0xf as ::core::ffi::c_ulong)
            .wrapping_add('a' as i32 as ::core::ffi::c_ulong),
    );
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        7 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"Connecting to configured address/port: %s:%ld.\0" as *const u8
            as *const ::core::ffi::c_char,
        host,
        XDEBUG_CLOUD_PORT,
    );
    xdebug_globals.globals.debugger.context.socket = xdebug_create_socket(
        host,
        XDEBUG_CLOUD_PORT as ::core::ffi::c_int,
        xdebug_globals.settings.debugger.connect_timeout_ms as ::core::ffi::c_int,
    );
    free(host as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn ide_key_is_cloud_id() -> ::core::ffi::c_int {
    let mut k: *const ::core::ffi::c_char = xdebug_globals.globals.debugger.ide_key;
    if strlen(k) != 36 as size_t {
        return 0 as ::core::ffi::c_int;
    }
    if *k.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '-' as i32
        || *k.offset(13 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '-' as i32
        || *k.offset(18 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '-' as i32
        || *k.offset(23 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '-' as i32
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn is_opcache_enabled() -> bool {
    let mut opcache_enable: *mut zend_string = zend_string_init(
        b"opcache.enable\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"opcache.enable\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut opcache_enable_cli: *mut zend_string = zend_string_init(
        b"opcache.enable_cli\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"opcache.enable_cli\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut opcache_optimization_level: *mut zend_string = zend_string_init(
        b"opcache.optimization_level\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"opcache.optimization_level\0" as *const u8 as *const ::core::ffi::c_char,
        ),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut opcache_enable_v: *mut zend_string = zend_ini_get_value(opcache_enable);
    let mut opcache_enable_cli_v: *mut zend_string = zend_ini_get_value(
        opcache_enable_cli,
    );
    let mut opcache_optimization_level_v: *mut zend_string = zend_ini_get_value(
        opcache_optimization_level,
    );
    zend_string_release(opcache_enable as *mut zend_string);
    zend_string_release(opcache_enable_cli as *mut zend_string);
    zend_string_release(opcache_optimization_level as *mut zend_string);
    if opcache_enable_v.is_null()
        || zend_string_equals_cstr(
            opcache_enable_v,
            b"0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        return false_0 != 0;
    }
    if opcache_enable_cli_v.is_null()
        || zend_string_equals_cstr(
            opcache_enable_cli_v,
            b"0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        return false_0 != 0;
    }
    if opcache_optimization_level_v.is_null()
        || zend_string_equals_cstr(
            opcache_optimization_level_v,
            b"0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn warn_if_opcache_is_loaded_after_xdebug() {
    let mut xdebug_loaded: bool = false_0 != 0;
    let mut ext_ptr: *mut zend_llist_element = zend_extensions.head;
    loop {
        let mut zext: *mut zend_extension = &raw mut (*ext_ptr).data
            as *mut ::core::ffi::c_char as *mut zend_extension;
        if strcmp((*zext).name, b"Xdebug\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
        {
            xdebug_loaded = true_0 != 0;
        }
        if strcmp(
            (*zext).name,
            b"Zend OPcache\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int && is_opcache_enabled() as ::core::ffi::c_int != 0
        {
            if xdebug_loaded {
                xdebug_log_ex(
                    XLOG_CHAN_DEBUG,
                    XLOG_WARN,
                    b"OPCACHE\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Debugger is not working optimally, as Xdebug is loaded before Zend OPcache\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return;
        }
        ext_ptr = (*ext_ptr).next as *mut zend_llist_element;
        if ext_ptr.is_null() {
            break;
        }
    };
}
unsafe extern "C" fn xdebug_init_debugger() {
    let mut connection_attempts: *mut xdebug_str = xdebug_str_new();
    xdebug_globals.globals.debugger.context.handler = &raw mut xdebug_handler_dbgp;
    warn_if_opcache_is_loaded_after_xdebug();
    if strcmp(
        xdebug_globals.settings.debugger.cloud_id,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    ) != 0 as ::core::ffi::c_int
    {
        xdebug_init_cloud_debugger(xdebug_globals.settings.debugger.cloud_id);
        xdebug_globals.globals.debugger.context.host_type = XDEBUG_CLOUD;
    } else if !xdebug_globals.globals.debugger.ide_key.is_null()
        && ide_key_is_cloud_id() != 0
    {
        xdebug_init_cloud_debugger(xdebug_globals.globals.debugger.ide_key);
        xdebug_globals.globals.debugger.context.host_type = XDEBUG_CLOUD_FROM_TRIGGER_VALUE;
    } else {
        xdebug_init_normal_debugger(connection_attempts);
        xdebug_globals.globals.debugger.context.host_type = XDEBUG_NORMAL;
    }
    if xdebug_globals.globals.debugger.context.socket >= 0 as ::core::ffi::c_int {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"Connected to debugging client: %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            (*connection_attempts).d,
        );
        xdebug_mark_debug_connection_pending();
        if (*xdebug_globals.globals.debugger.context.handler)
            .remote_init
            .expect(
                "non-null function pointer",
            )(&raw mut xdebug_globals.globals.debugger.context, XDEBUG_REQ) == 0
        {
            xdebug_log_ex(
                XLOG_CHAN_DEBUG,
                XLOG_ERR,
                b"SES-INIT\0" as *const u8 as *const ::core::ffi::c_char,
                b"The debug session could not be started. Tried: %s.\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*connection_attempts).d,
            );
        } else {
            zend_unset_timeout();
            executor_globals.timeout_seconds = 0 as zend_long;
            zend_set_timeout(
                executor_globals.timeout_seconds,
                0 as ::core::ffi::c_int != 0,
            );
        }
    } else if xdebug_globals.globals.debugger.context.socket
        == -(1 as ::core::ffi::c_int)
    {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_ERR,
            b"NOCON\0" as *const u8 as *const ::core::ffi::c_char,
            b"Could not connect to debugging client. Tried: %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            (*connection_attempts).d,
        );
    } else if xdebug_globals.globals.debugger.context.socket
        == -(2 as ::core::ffi::c_int)
    {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_ERR,
            b"TIMEOUT\0" as *const u8 as *const ::core::ffi::c_char,
            b"Time-out connecting to debugging client, waited: %ld ms. Tried: %s.\0"
                as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.settings.debugger.connect_timeout_ms,
            (*connection_attempts).d,
        );
    } else if xdebug_globals.globals.debugger.context.socket
        == -(3 as ::core::ffi::c_int)
    {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_ERR,
            b"NOPERM\0" as *const u8 as *const ::core::ffi::c_char,
            b"No permission connecting to debugging client (%s). This could be SELinux related.\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*connection_attempts).d,
        );
    }
    xdebug_str_free(connection_attempts);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_abort_debugger() {
    if xdebug_globals.globals.debugger.remote_connection_enabled {
        xdebug_mark_debug_connection_not_active();
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_restart_debugger() {
    xdebug_abort_debugger();
    xdebug_init_debugger();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_mark_debug_connection_active() {
    xdebug_globals.globals.debugger.remote_connection_enabled = 1 as ::core::ffi::c_int
        != 0;
    xdebug_globals.globals.debugger.remote_connection_pid = xdebug_get_pid();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_mark_debug_connection_pending() {
    xdebug_globals.globals.debugger.remote_connection_enabled = 0 as ::core::ffi::c_int
        != 0;
    xdebug_globals.globals.debugger.remote_connection_pid = 0 as zend_ulong;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_mark_debug_connection_not_active() {
    if xdebug_globals.globals.debugger.remote_connection_enabled {
        xdebug_close_socket(xdebug_globals.globals.debugger.context.socket);
    }
    xdebug_globals.globals.debugger.remote_connection_enabled = 0 as ::core::ffi::c_int
        != 0;
    xdebug_globals.globals.debugger.remote_connection_pid = 0 as zend_ulong;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_should_ignore() -> bool {
    let mut ignore_value: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut found_in_global: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    ignore_value = xdebug_lib_find_in_globals(
        b"XDEBUG_IGNORE\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut found_in_global,
    );
    if ignore_value.is_null() {
        return false_0 != 0;
    }
    if strcmp(ignore_value, b"no\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcmp(ignore_value, b"0\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_INFO,
            b"IGN\0" as *const u8 as *const ::core::ffi::c_char,
            b"Not ignoring present 'XDEBUG_IGNORE' %s variable, because the value is '%s'.\0"
                as *const u8 as *const ::core::ffi::c_char,
            found_in_global,
            ignore_value,
        );
        return false_0 != 0;
    }
    xdebug_log_ex(
        XLOG_CHAN_DEBUG,
        XLOG_DEBUG,
        b"IGN\0" as *const u8 as *const ::core::ffi::c_char,
        b"Not activating because an 'XDEBUG_IGNORE' %s variable is present, with value '%s'.\0"
            as *const u8 as *const ::core::ffi::c_char,
        found_in_global,
        ignore_value,
    );
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debug_init_if_requested_on_connect_to_client() {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        return;
    }
    if xdebug_should_ignore() {
        return;
    }
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        xdebug_init_debugger();
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debug_init_if_requested_on_error() {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        return;
    }
    if xdebug_lib_start_upon_error() == 0 {
        return;
    }
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        xdebug_init_debugger();
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debug_init_if_requested_on_xdebug_break() {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        return;
    }
    if xdebug_globals.globals.debugger.remote_connection_enabled {
        return;
    }
    if xdebug_lib_start_if_mode_is_trigger(XDEBUG_MODE_STEP_DEBUG) != 0 {
        xdebug_init_debugger();
    }
}
unsafe extern "C" fn xdebug_update_ide_key(mut new_key: *mut ::core::ffi::c_char) {
    if !xdebug_globals.globals.debugger.ide_key.is_null() {
        free(xdebug_globals.globals.debugger.ide_key as *mut ::core::ffi::c_void);
    }
    xdebug_globals.globals.debugger.ide_key = strdup(new_key);
}
unsafe extern "C" fn xdebug_handle_start_session() -> ::core::ffi::c_int {
    let mut activate_session: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut dummy: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dummy_env: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    dummy = zend_hash_str_find(
        core_globals.http_globals[4 as ::core::ffi::c_int as usize].value.arr,
        b"XDEBUG_SESSION_START\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if (!dummy.is_null()
        || {
            dummy = zend_hash_str_find(
                core_globals.http_globals[1 as ::core::ffi::c_int as usize].value.arr,
                b"XDEBUG_SESSION_START\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            !dummy.is_null()
        }
        || {
            dummy = zend_hash_str_find(
                core_globals.http_globals[0 as ::core::ffi::c_int as usize].value.arr,
                b"XDEBUG_SESSION_START\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            !dummy.is_null()
        }) && sapi_globals.headers_sent == 0
    {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"Found 'XDEBUG_SESSION_START' HTTP variable, with value '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*dummy).value.str_0).val as *mut ::core::ffi::c_char,
        );
        if zval_get_type(dummy) as ::core::ffi::c_int != IS_STRING {
            _convert_to_string(dummy as *mut zval);
        }
        xdebug_update_ide_key(
            &raw mut (*(*dummy).value.str_0).val as *mut ::core::ffi::c_char,
        );
        xdebug_setcookie(
            b"XDEBUG_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            &raw mut (*(*dummy).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*dummy).value.str_0).len as ::core::ffi::c_int,
            0 as time_t,
            b"/\0" as *const u8 as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        activate_session = 1 as ::core::ffi::c_int;
    } else {
        dummy_env = getenv(
            b"XDEBUG_SESSION_START\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !dummy_env.is_null() {
            xdebug_log_ex(
                2 as ::core::ffi::c_int,
                10 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"Found 'XDEBUG_SESSION_START' ENV variable, with value '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                dummy_env,
            );
            xdebug_update_ide_key(dummy_env);
            if sapi_globals.headers_sent == 0 {
                xdebug_setcookie(
                    b"XDEBUG_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    xdebug_globals.globals.debugger.ide_key,
                    strlen(xdebug_globals.globals.debugger.ide_key)
                        as ::core::ffi::c_int,
                    0 as time_t,
                    b"/\0" as *const u8 as *const ::core::ffi::c_char,
                    1 as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            activate_session = 1 as ::core::ffi::c_int;
        } else if !getenv(b"XDEBUG_CONFIG\0" as *const u8 as *const ::core::ffi::c_char)
            .is_null()
        {
            xdebug_log_ex(
                2 as ::core::ffi::c_int,
                10 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"Found 'XDEBUG_CONFIG' ENV variable\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if !xdebug_globals.globals.debugger.ide_key.is_null()
                && *xdebug_globals.globals.debugger.ide_key as ::core::ffi::c_int != 0
                && sapi_globals.headers_sent == 0
            {
                xdebug_setcookie(
                    b"XDEBUG_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    xdebug_globals.globals.debugger.ide_key,
                    strlen(xdebug_globals.globals.debugger.ide_key)
                        as ::core::ffi::c_int,
                    0 as time_t,
                    b"/\0" as *const u8 as *const ::core::ffi::c_char,
                    1 as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                activate_session = 1 as ::core::ffi::c_int;
            }
        }
    }
    if activate_session != 0 && xdebug_lib_has_shared_secret() != 0 {
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_INFO,
            b"TRGSEC-LEGACY\0" as *const u8 as *const ::core::ffi::c_char,
            b"Not activating through legacy method because xdebug.trigger_value is set\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        activate_session = 0 as ::core::ffi::c_int;
    }
    return activate_session;
}
unsafe extern "C" fn xdebug_handle_stop_session() {
    if (!zend_hash_str_find(
            core_globals.http_globals[1 as ::core::ffi::c_int as usize].value.arr,
            b"XDEBUG_SESSION_STOP\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
        .is_null()
        || !zend_hash_str_find(
                core_globals.http_globals[0 as ::core::ffi::c_int as usize].value.arr,
                b"XDEBUG_SESSION_STOP\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
            .is_null()) && sapi_globals.headers_sent == 0
    {
        xdebug_setcookie(
            b"XDEBUG_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
            0 as time_t,
            b"/\0" as *const u8 as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debug_init_if_requested_at_startup() {
    let mut found_trigger_value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if xdebug_globals.globals.debugger.detached {
        return;
    }
    if xdebug_globals.globals.debugger.remote_connection_enabled {
        return;
    }
    if xdebug_should_ignore() {
        return;
    }
    if xdebug_lib_start_with_request(XDEBUG_MODE_STEP_DEBUG) != 0
        || xdebug_lib_never_start_with_request() == 0
            && xdebug_handle_start_session() != 0
        || xdebug_lib_start_with_trigger(
            XDEBUG_MODE_STEP_DEBUG,
            &raw mut found_trigger_value,
        ) != 0
    {
        if !found_trigger_value.is_null() {
            xdebug_update_ide_key(found_trigger_value);
        }
        xdebug_init_debugger();
    }
    if !found_trigger_value.is_null() {
        free(found_trigger_value as *mut ::core::ffi::c_void);
    }
    xdebug_handle_stop_session();
}
pub const XDEBUG_NORMAL: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const XDEBUG_CLOUD: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const XDEBUG_CLOUD_FROM_TRIGGER_VALUE: ::core::ffi::c_int = 0x3
    as ::core::ffi::c_int;
pub const XDEBUG_CLOUD_PORT: ::core::ffi::c_long = 9020 as ::core::ffi::c_long;
pub const SOCK_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SOCK_TIMEOUT_ERR: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const SOCK_ACCESS_ERR: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const TCP_NODELAY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TCP_KEEPIDLE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const TCP_KEEPINTVL: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const TCP_KEEPCNT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SOL_TCP: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const AI_PASSIVE: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const XLOG_ERR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XLOG_WARN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XLOG_INFO: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const XLOG_DEBUG: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const XLOG_CHAN_DEBUG: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const EINPROGRESS: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
pub const EACCES: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const SOL_SOCKET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SO_KEEPALIVE: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const O_NONBLOCK: ::core::ffi::c_int = 0o4000 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const F_SETFL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
