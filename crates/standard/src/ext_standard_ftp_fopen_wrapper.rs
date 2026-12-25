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

extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoul(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulong;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn php_stream_context_get_option(
        context: *const php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
    ) -> *mut zval;
    fn php_stream_context_get_uri_parser(
        wrappername: *const ::core::ffi::c_char,
        context: *mut php_stream_context,
    ) -> *const php_uri_parser;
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
    fn php_stream_context_set(
        stream: *mut php_stream,
        context: *mut php_stream_context,
    ) -> *mut php_stream_context;
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_printf(stream: *mut php_stream, fmt: *const ::core::ffi::c_char, ...)
        -> ssize_t;
    fn _php_stream_eof(stream: *mut php_stream) -> bool;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn php_stream_wrapper_log_error(
        wrapper: *const php_stream_wrapper,
        options: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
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
    fn php_stream_xport_crypto_setup(
        stream: *mut php_stream,
        crypto_method: php_stream_xport_crypt_method_t,
        session_stream: *mut php_stream,
    ) -> ::core::ffi::c_int;
    fn php_stream_xport_crypto_enable(
        stream: *mut php_stream,
        activate: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn time(__timer: *mut time_t) -> time_t;
    fn mktime(__tp: *mut tm) -> time_t;
    fn gmtime_r(__timer: *const time_t, __tp: *mut tm) -> *mut tm;
    fn php_basename(
        s: *const ::core::ffi::c_char,
        len: size_t,
        suffix: *const ::core::ffi::c_char,
        sufflen: size_t,
    ) -> *mut zend_string;
    static mut file_globals: php_file_globals;
    fn php_raw_url_decode_ex(
        dest: *mut ::core::ffi::c_char,
        src: *const ::core::ffi::c_char,
        src_len: size_t,
    ) -> size_t;
    fn php_uri_parse_to_struct(
        uri_parser: *const php_uri_parser,
        uri_str: *const ::core::ffi::c_char,
        uri_str_len: size_t,
        read_mode: php_uri_component_read_mode,
        silent: bool,
    ) -> *mut php_uri;
    fn php_uri_struct_free(uri: *mut php_uri);
    fn php_stream_url_wrap_http(
        wrapper: *mut php_stream_wrapper,
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn _php_stream_sock_open_host(
        host: *const ::core::ffi::c_char,
        port: ::core::ffi::c_ushort,
        socktype: ::core::ffi::c_int,
        timeout: *mut timeval,
        persistent_id: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
}
pub type size_t = usize;
pub type __int8_t = i8;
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
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int8_t = __int8_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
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
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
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

// Hand-written bitfield accessors (round 11): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_streams.h; the storage field holds the u16
// little-endian.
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_parser {
    pub name: *const ::core::ffi::c_char,
    pub parse: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
            *const ::core::ffi::c_void,
            *mut zval,
            bool,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub clone: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>,
    pub to_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            php_uri_recomposition_mode,
            bool,
        ) -> *mut zend_string,
    >,
    pub destroy: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub property_handler: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub scheme: php_uri_property_handler,
    pub username: php_uri_property_handler,
    pub password: php_uri_property_handler,
    pub host: php_uri_property_handler,
    pub port: php_uri_property_handler,
    pub path: php_uri_property_handler,
    pub query: php_uri_property_handler,
    pub fragment: php_uri_property_handler,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_property_handler {
    pub read: php_uri_property_handler_read,
    pub write: php_uri_property_handler_write,
}
pub type php_uri_property_handler_write =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut zval, *mut zval) -> zend_result>;
pub type php_uri_property_handler_read = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        php_uri_component_read_mode,
        *mut zval,
    ) -> zend_result,
>;
pub type php_uri_component_read_mode = ::core::ffi::c_uint;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_UNICODE: php_uri_component_read_mode = 2;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII: php_uri_component_read_mode = 1;
pub const PHP_URI_COMPONENT_READ_MODE_RAW: php_uri_component_read_mode = 0;
pub type php_uri_recomposition_mode = ::core::ffi::c_uint;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_UNICODE: php_uri_recomposition_mode = 3;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_ASCII: php_uri_recomposition_mode = 2;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_UNICODE: php_uri_recomposition_mode = 1;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_ASCII: php_uri_recomposition_mode = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_dirent {
    pub d_name: [::core::ffi::c_char; 4096],
    pub d_type: ::core::ffi::c_uchar,
}
pub type php_stream_dirent = _php_stream_dirent;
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
pub type php_stream_xport_crypt_method_t = ::core::ffi::c_uint;
pub const STREAM_CRYPTO_METHOD_ANY_SERVER: php_stream_xport_crypt_method_t = 126;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_TLS_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_SERVER: php_stream_xport_crypt_method_t = 64;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_SERVER: php_stream_xport_crypt_method_t = 32;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_SERVER: php_stream_xport_crypt_method_t = 16;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_SERVER: php_stream_xport_crypt_method_t = 8;
pub const STREAM_CRYPTO_METHOD_SSLv23_SERVER: php_stream_xport_crypt_method_t = 120;
pub const STREAM_CRYPTO_METHOD_SSLv3_SERVER: php_stream_xport_crypt_method_t = 4;
pub const STREAM_CRYPTO_METHOD_SSLv2_SERVER: php_stream_xport_crypt_method_t = 2;
pub const STREAM_CRYPTO_METHOD_ANY_CLIENT: php_stream_xport_crypt_method_t = 127;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_CLIENT: php_stream_xport_crypt_method_t = 121;
pub const STREAM_CRYPTO_METHOD_TLS_CLIENT: php_stream_xport_crypt_method_t = 121;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_CLIENT: php_stream_xport_crypt_method_t = 65;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_CLIENT: php_stream_xport_crypt_method_t = 33;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_CLIENT: php_stream_xport_crypt_method_t = 17;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_CLIENT: php_stream_xport_crypt_method_t = 9;
pub const STREAM_CRYPTO_METHOD_SSLv23_CLIENT: php_stream_xport_crypt_method_t = 57;
pub const STREAM_CRYPTO_METHOD_SSLv3_CLIENT: php_stream_xport_crypt_method_t = 5;
pub const STREAM_CRYPTO_METHOD_SSLv2_CLIENT: php_stream_xport_crypt_method_t = 3;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const DT_WHT: C2RustUnnamed_17 = 14;
pub const DT_SOCK: C2RustUnnamed_17 = 12;
pub const DT_LNK: C2RustUnnamed_17 = 10;
pub const DT_REG: C2RustUnnamed_17 = 8;
pub const DT_BLK: C2RustUnnamed_17 = 6;
pub const DT_DIR: C2RustUnnamed_17 = 4;
pub const DT_CHR: C2RustUnnamed_17 = 2;
pub const DT_FIFO: C2RustUnnamed_17 = 1;
pub const DT_UNKNOWN: C2RustUnnamed_17 = 0;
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
pub struct php_uri {
    pub scheme: *mut zend_string,
    pub user: *mut zend_string,
    pub password: *mut zend_string,
    pub host: *mut zend_string,
    pub port: zend_long,
    pub path: *mut zend_string,
    pub query: *mut zend_string,
    pub fragment: *mut zend_string,
}
pub type php_ftp_dirstream_data = _php_ftp_dirstream_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_ftp_dirstream_data {
    pub datastream: *mut php_stream,
    pub controlstream: *mut php_stream,
    pub dirstream: *mut php_stream,
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
    return zend_string_falloc(len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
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
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len && php_zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || php_zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
pub const PHP_STREAM_NOTIFIER_PROGRESS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_FILE_SIZE_IS: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_PROGRESS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_SEVERITY_INFO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_NOTIFY_SEVERITY_ERR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_MKDIR_RECURSIVE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const REPORT_ERRORS: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const S_IFDIR: ::core::ffi::c_int = __S_IFDIR;
pub const S_IFREG: ::core::ffi::c_int = __S_IFREG;
pub const S_IXUSR: ::core::ffi::c_int = __S_IEXEC;
pub const S_IXGRP: ::core::ffi::c_int = S_IXUSR >> 3 as ::core::ffi::c_int;
pub const S_IXOTH: ::core::ffi::c_int = S_IXGRP >> 3 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn get_ftp_result(
    mut stream: *mut php_stream,
    mut buffer: *mut ::core::ffi::c_char,
    mut buffer_size: size_t,
) -> ::core::ffi::c_int {
    *buffer.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    while !_php_stream_get_line(
        stream,
        buffer,
        buffer_size.wrapping_sub(1 as size_t),
        ::core::ptr::null_mut::<size_t>(),
    )
    .is_null()
    {
        if *(*__ctype_b_loc()).offset(*buffer.offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            as isize) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
            && *(*__ctype_b_loc()).offset(*buffer.offset(1 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar
                as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
            && *(*__ctype_b_loc()).offset(*buffer.offset(2 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_uchar
                as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
            && *buffer.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == ' ' as i32
        {
            return strtol(
                buffer,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_ftp_stream_stat(
    mut wrapper: *mut php_stream_wrapper,
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_stream_ftp_stream_close(
    mut wrapper: *mut php_stream_wrapper,
    mut stream: *mut php_stream,
) -> ::core::ffi::c_int {
    let mut controlstream: *mut php_stream = (*stream).wrapperthis as *mut php_stream;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(controlstream.is_null()) {
        if !strpbrk(
            &raw mut (*stream).mode as *mut ::core::ffi::c_char,
            b"wa+\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
        {
            let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
            let mut result: ::core::ffi::c_int = 0;
            result = get_ftp_result(
                controlstream,
                &raw mut tmp_line as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
            );
            if result != 226 as ::core::ffi::c_int && result != 250 as ::core::ffi::c_int {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"FTP server error %d:%s\0" as *const u8 as *const ::core::ffi::c_char,
                    result,
                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                );
                ret = EOF;
            }
        }
        _php_stream_write(
            controlstream,
            b"QUIT\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"QUIT\r\n\0" as *const u8 as *const ::core::ffi::c_char),
        );
        _php_stream_free(controlstream, PHP_STREAM_FREE_CLOSE);
        (*stream).wrapperthis = NULL_0;
    }
    return ret;
}
unsafe extern "C" fn php_ftp_url_decode(mut component: *const zend_string) -> *mut zend_string {
    let mut decoded: *mut zend_string =
        zend_string_alloc((*component).len, php_zend_type_core::value_is_nonzero(false_0)) as *mut zend_string;
    (*decoded).len = php_raw_url_decode_ex(
        &raw mut (*decoded).val as *mut ::core::ffi::c_char,
        &raw const (*component).val as *const ::core::ffi::c_char,
        (*component).len,
    );
    return decoded;
}
unsafe extern "C" fn php_ftp_has_cntrl(mut str: *const zend_string) -> bool {
    let mut i: size_t = 0 as size_t;
    while i < (*str).len {
        if *(*__ctype_b_loc()).offset(
            *(&raw const (*str).val as *const ::core::ffi::c_char).offset(i as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
            & _IScntrl as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
        {
            return php_zend_type_core::value_is_nonzero(true_0);
        }
        i = i.wrapping_add(1);
    }
    return php_zend_type_core::value_is_nonzero(false_0);
}
unsafe extern "C" fn php_ftp_fopen_connect(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
    mut preuseid: *mut *mut php_stream,
    mut presource: *mut *mut php_uri,
    mut puse_ssl: *mut ::core::ffi::c_int,
    mut puse_ssl_on_data: *mut ::core::ffi::c_int,
) -> *mut php_stream {
    let mut current_block: u64;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut reuseid: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut resource: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut result: ::core::ffi::c_int = 0;
    let mut use_ssl: ::core::ffi::c_int = 0;
    let mut use_ssl_on_data: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
    let mut transport: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut transport_len: ::core::ffi::c_int = 0;
    let mut uri_parser: *const php_uri_parser = php_stream_context_get_uri_parser(
        b"ftp\0" as *const u8 as *const ::core::ffi::c_char,
        context,
    ) as *const php_uri_parser;
    if php_zend_type_core::ptr_is_absent(uri_parser.is_null()) {
        zend_value_error(
            b"%s(): Provided stream context has invalid value for the \"uri_parser_class\" option\0"
                as *const u8 as *const ::core::ffi::c_char,
            get_active_function_name(),
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    resource = php_uri_parse_to_struct(
        uri_parser,
        path,
        strlen(path),
        PHP_URI_COMPONENT_READ_MODE_RAW,
        php_zend_type_core::value_is_nonzero(true_0),
    );
    if php_zend_type_core::ptr_is_absent(resource.is_null()) || php_zend_type_core::ptr_is_absent((*resource).path.is_null()) {
        if php_zend_type_core::ptr_is_present(resource.is_null()) && php_zend_type_core::ptr_is_present(presource.is_null()) {
            *presource = resource;
        }
        return ::core::ptr::null_mut::<php_stream>();
    }
    use_ssl = (php_zend_type_core::ptr_is_present((*resource).scheme.is_null())
        && ((*(*resource).scheme).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*(*resource).scheme).val as *mut ::core::ffi::c_char,
                (*(*resource).scheme).len,
                b"ftps\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0)) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_zero((*resource).port) {
        (*resource).port = 21 as zend_long;
    }
    transport_len = zend_spprintf(
        &raw mut transport,
        0 as size_t,
        b"tcp://%s:%ld\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char,
        (*resource).port,
    ) as ::core::ffi::c_int;
    stream = _php_stream_xport_create(
        transport,
        transport_len as size_t,
        0x8 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int | 2 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null_mut::<timeval>(),
        context,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    _efree(transport as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        result = 0 as ::core::ffi::c_int;
    } else {
        php_stream_context_set(stream, context);
        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
            php_stream_notification_notify(
                context,
                2 as ::core::ffi::c_int,
                PHP_STREAM_NOTIFY_SEVERITY_INFO,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as ::core::ffi::c_int,
                0 as size_t,
                0 as size_t,
                NULL_0,
            );
        }
        result = get_ftp_result(
            stream,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
        if result > 299 as ::core::ffi::c_int || result < 200 as ::core::ffi::c_int {
            if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                php_stream_notification_notify(
                    context,
                    9 as ::core::ffi::c_int,
                    PHP_STREAM_NOTIFY_SEVERITY_ERR,
                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                    result,
                    0 as size_t,
                    0 as size_t,
                    NULL_0,
                );
            }
        } else {
            if php_zend_type_core::value_is_nonzero(use_ssl) {
                _php_stream_write(
                    stream,
                    b"AUTH TLS\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"AUTH TLS\r\n\0" as *const u8 as *const ::core::ffi::c_char),
                );
                result = get_ftp_result(
                    stream,
                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                );
                if result != 234 as ::core::ffi::c_int {
                    _php_stream_write(
                        stream,
                        b"AUTH SSL\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        strlen(b"AUTH SSL\r\n\0" as *const u8 as *const ::core::ffi::c_char),
                    );
                    result = get_ftp_result(
                        stream,
                        &raw mut tmp_line as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                    );
                    if result != 334 as ::core::ffi::c_int {
                        php_stream_wrapper_log_error(
                            wrapper,
                            options,
                            b"Server doesn't support FTPS.\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 1227294375169982656;
                    } else {
                        reuseid = stream;
                        current_block = 8845338526596852646;
                    }
                } else {
                    current_block = 8845338526596852646;
                }
            } else {
                current_block = 8845338526596852646;
            }
            match current_block {
                1227294375169982656 => {}
                _ => {
                    if php_zend_type_core::value_is_nonzero(use_ssl) {
                        if php_stream_xport_crypto_setup(
                            stream,
                            STREAM_CRYPTO_METHOD_SSLv23_CLIENT,
                            ::core::ptr::null_mut::<php_stream>(),
                        ) < 0 as ::core::ffi::c_int
                            || php_stream_xport_crypto_enable(stream, 1 as ::core::ffi::c_int)
                                < 0 as ::core::ffi::c_int
                        {
                            php_stream_wrapper_log_error(
                                wrapper,
                                options,
                                b"Unable to activate SSL mode\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                            stream = ::core::ptr::null_mut::<php_stream>();
                            current_block = 1227294375169982656;
                        } else {
                            _php_stream_write(
                                stream,
                                b"PBSZ 0\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(b"PBSZ 0\r\n\0" as *const u8 as *const ::core::ffi::c_char),
                            );
                            result = get_ftp_result(
                                stream,
                                &raw mut tmp_line as *mut ::core::ffi::c_char,
                                ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                            );
                            _php_stream_write(
                                stream,
                                b"PROT P\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(b"PROT P\r\n\0" as *const u8 as *const ::core::ffi::c_char),
                            );
                            result = get_ftp_result(
                                stream,
                                &raw mut tmp_line as *mut ::core::ffi::c_char,
                                ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                            );
                            use_ssl_on_data = (result >= 200 as ::core::ffi::c_int
                                && result <= 299 as ::core::ffi::c_int
                                || php_zend_type_core::ptr_is_present(reuseid.is_null()))
                                as ::core::ffi::c_int;
                            current_block = 9441801433784995173;
                        }
                    } else {
                        current_block = 9441801433784995173;
                    }
                    match current_block {
                        1227294375169982656 => {}
                        _ => {
                            if php_zend_type_core::ptr_is_present((*resource).user.is_null()) {
                                let mut user: *mut zend_string =
                                    php_ftp_url_decode((*resource).user);
                                if php_ftp_has_cntrl(user) {
                                    php_stream_wrapper_log_error(
                                        wrapper,
                                        options,
                                        b"Invalid login %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut (*user).val as *mut ::core::ffi::c_char,
                                    );
                                    zend_string_efree(user as *mut zend_string);
                                    current_block = 1227294375169982656;
                                } else {
                                    _php_stream_printf(
                                        stream,
                                        b"USER %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut (*user).val as *mut ::core::ffi::c_char,
                                    );
                                    zend_string_efree(user as *mut zend_string);
                                    current_block = 7420279277351916581;
                                }
                            } else {
                                _php_stream_write(
                                    stream,
                                    b"USER anonymous\r\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    strlen(
                                        b"USER anonymous\r\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    ),
                                );
                                current_block = 7420279277351916581;
                            }
                            match current_block {
                                1227294375169982656 => {}
                                _ => {
                                    result = get_ftp_result(
                                        stream,
                                        &raw mut tmp_line as *mut ::core::ffi::c_char,
                                        ::core::mem::size_of::<[::core::ffi::c_char; 512]>()
                                            as size_t,
                                    );
                                    if result >= 300 as ::core::ffi::c_int
                                        && result <= 399 as ::core::ffi::c_int
                                    {
                                        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                                            php_stream_notification_notify(
                                                context,
                                                3 as ::core::ffi::c_int,
                                                PHP_STREAM_NOTIFY_SEVERITY_INFO,
                                                &raw mut tmp_line as *mut ::core::ffi::c_char,
                                                0 as ::core::ffi::c_int,
                                                0 as size_t,
                                                0 as size_t,
                                                NULL_0,
                                            );
                                        }
                                        if php_zend_type_core::ptr_is_present((*resource).password.is_null()) {
                                            let mut password: *mut zend_string =
                                                php_ftp_url_decode((*resource).password);
                                            if php_ftp_has_cntrl(password) {
                                                php_stream_wrapper_log_error(
                                                    wrapper,
                                                    options,
                                                    b"Invalid password %s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut (*password).val
                                                        as *mut ::core::ffi::c_char,
                                                );
                                                zend_string_efree(password as *mut zend_string);
                                                current_block = 1227294375169982656;
                                            } else {
                                                _php_stream_printf(
                                                    stream,
                                                    b"PASS %s\r\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut (*password).val
                                                        as *mut ::core::ffi::c_char,
                                                );
                                                zend_string_efree(password as *mut zend_string);
                                                current_block = 12264624100856317061;
                                            }
                                        } else {
                                            if php_zend_type_core::ptr_is_present(file_globals.from_address.is_null()) {
                                                _php_stream_printf(
                                                    stream,
                                                    b"PASS %s\r\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    file_globals.from_address,
                                                );
                                            } else {
                                                _php_stream_write(
                                                    stream,
                                                    b"PASS anonymous\r\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    strlen(
                                                        b"PASS anonymous\r\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    ),
                                                );
                                            }
                                            current_block = 12264624100856317061;
                                        }
                                        match current_block {
                                            1227294375169982656 => {}
                                            _ => {
                                                result = get_ftp_result(
                                                    stream,
                                                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                                                    ::core::mem::size_of::<[::core::ffi::c_char; 512]>(
                                                    )
                                                        as size_t,
                                                );
                                                if result > 299 as ::core::ffi::c_int
                                                    || result < 200 as ::core::ffi::c_int
                                                {
                                                    if php_zend_type_core::ptr_is_present(context.is_null())
                                                        && php_zend_type_core::ptr_is_present((*context).notifier.is_null())
                                                    {
                                                        php_stream_notification_notify(
                                                            context,
                                                            10 as ::core::ffi::c_int,
                                                            PHP_STREAM_NOTIFY_SEVERITY_ERR,
                                                            &raw mut tmp_line
                                                                as *mut ::core::ffi::c_char,
                                                            result,
                                                            0 as size_t,
                                                            0 as size_t,
                                                            NULL_0,
                                                        );
                                                    }
                                                } else if php_zend_type_core::ptr_is_present(context.is_null())
                                                    && php_zend_type_core::ptr_is_present((*context).notifier.is_null())
                                                {
                                                    php_stream_notification_notify(
                                                        context,
                                                        10 as ::core::ffi::c_int,
                                                        PHP_STREAM_NOTIFY_SEVERITY_INFO,
                                                        &raw mut tmp_line
                                                            as *mut ::core::ffi::c_char,
                                                        result,
                                                        0 as size_t,
                                                        0 as size_t,
                                                        NULL_0,
                                                    );
                                                }
                                                current_block = 2472048668343472511;
                                            }
                                        }
                                    } else {
                                        current_block = 2472048668343472511;
                                    }
                                    match current_block {
                                        1227294375169982656 => {}
                                        _ => {
                                            if !(result > 299 as ::core::ffi::c_int
                                                || result < 200 as ::core::ffi::c_int)
                                            {
                                                if php_zend_type_core::ptr_is_present(puse_ssl.is_null()) {
                                                    *puse_ssl = use_ssl;
                                                }
                                                if php_zend_type_core::ptr_is_present(puse_ssl_on_data.is_null()) {
                                                    *puse_ssl_on_data = use_ssl_on_data;
                                                }
                                                if php_zend_type_core::ptr_is_present(preuseid.is_null()) {
                                                    *preuseid = reuseid;
                                                }
                                                if php_zend_type_core::ptr_is_present(presource.is_null()) {
                                                    *presource = resource;
                                                }
                                                return stream;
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
    php_uri_struct_free(resource);
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
    return ::core::ptr::null_mut::<php_stream>();
}
unsafe extern "C" fn php_fopen_do_pasv(
    mut stream: *mut php_stream,
    mut ip: *mut ::core::ffi::c_char,
    mut ip_size: size_t,
    mut phoststart: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_ushort {
    let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
    let mut result: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut portno: ::core::ffi::c_ushort = 0;
    let mut tpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ttpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hoststart: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    _php_stream_write(
        stream,
        b"EPSV\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"EPSV\r\n\0" as *const u8 as *const ::core::ffi::c_char),
    );
    result = get_ftp_result(
        stream,
        &raw mut tmp_line as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
    );
    if result != 229 as ::core::ffi::c_int {
        _php_stream_write(
            stream,
            b"PASV\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"PASV\r\n\0" as *const u8 as *const ::core::ffi::c_char),
        );
        result = get_ftp_result(
            stream,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
        if result != 227 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_ushort;
        }
        tpath = &raw mut tmp_line as *mut ::core::ffi::c_char;
        tpath = tpath.offset(4 as ::core::ffi::c_int as isize);
        while php_zend_type_core::value_is_nonzero(*tpath as ::core::ffi::c_int)
            && *(*__ctype_b_loc())
                .offset(*tpath as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0
        {
            tpath = tpath.offset(1);
        }
        if *tpath == 0 {
            return 0 as ::core::ffi::c_ushort;
        }
        hoststart = tpath;
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            while *(*__ctype_b_loc())
                .offset(*tpath as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
            {
                tpath = tpath.offset(1);
            }
            if *tpath as ::core::ffi::c_int != ',' as i32 {
                return 0 as ::core::ffi::c_ushort;
            }
            *tpath = '.' as i32 as ::core::ffi::c_char;
            tpath = tpath.offset(1);
            i += 1;
        }
        *tpath.offset(-(1 as ::core::ffi::c_int) as isize) = '\0' as i32 as ::core::ffi::c_char;
        if tpath.offset_from(hoststart) as ::core::ffi::c_long as size_t > ip_size {
            return 0 as ::core::ffi::c_ushort;
        }
        memcpy(
            ip as *mut ::core::ffi::c_void,
            hoststart as *const ::core::ffi::c_void,
            tpath.offset_from(hoststart) as ::core::ffi::c_long as size_t,
        );
        hoststart = ip;
        portno = (strtoul(tpath, &raw mut ttpath, 10 as ::core::ffi::c_int) as ::core::ffi::c_ushort
            as ::core::ffi::c_int
            * 256 as ::core::ffi::c_int) as ::core::ffi::c_ushort;
        if php_zend_type_core::ptr_is_absent(ttpath.is_null()) {
            return 0 as ::core::ffi::c_ushort;
        }
        tpath = ttpath;
        if *tpath as ::core::ffi::c_int != ',' as i32 {
            return 0 as ::core::ffi::c_ushort;
        }
        tpath = tpath.offset(1);
        portno = (portno as ::core::ffi::c_int
            + strtoul(tpath, &raw mut ttpath, 10 as ::core::ffi::c_int) as ::core::ffi::c_ushort
                as ::core::ffi::c_int) as ::core::ffi::c_ushort;
    } else {
        i = 0 as ::core::ffi::c_int;
        tpath = (&raw mut tmp_line as *mut ::core::ffi::c_char)
            .offset(4 as ::core::ffi::c_int as isize);
        while *tpath != 0 {
            if *tpath as ::core::ffi::c_int == '|' as i32 {
                i += 1;
                if i == 3 as ::core::ffi::c_int {
                    break;
                }
            }
            tpath = tpath.offset(1);
        }
        if i < 3 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_ushort;
        }
        portno = strtoul(
            tpath.offset(1 as ::core::ffi::c_int as isize),
            &raw mut ttpath,
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_ushort;
    }
    if php_zend_type_core::ptr_is_absent(ttpath.is_null()) {
        return 0 as ::core::ffi::c_ushort;
    }
    if php_zend_type_core::ptr_is_present(phoststart.is_null()) {
        *phoststart = hoststart;
    }
    return portno;
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_url_wrap_ftp(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut current_block: u64;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut datastream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut resource: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
    let mut ip: [::core::ffi::c_char; 16] = [0; 16];
    let mut portno: ::core::ffi::c_ushort = 0;
    let mut hoststart: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut use_ssl: ::core::ffi::c_int = 0;
    let mut use_ssl_on_data: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut reuseid: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut file_size: size_t = 0 as size_t;
    let mut tmpzval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut allow_overwrite: bool = 0 as ::core::ffi::c_int != 0;
    let mut read_write: int8_t = 0 as int8_t;
    let mut transport: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut transport_len: ::core::ffi::c_int = 0;
    let mut error_message: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    tmp_line[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    if !strpbrk(mode, b"r+\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        read_write = 1 as int8_t;
    }
    if !strpbrk(mode, b"wa+\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        if php_zend_type_core::value_is_nonzero(read_write) {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"FTP does not support simultaneous read/write connections\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<php_stream>();
        }
        if !strchr(mode, 'a' as i32).is_null() {
            read_write = 3 as int8_t;
        } else {
            read_write = 2 as int8_t;
        }
    }
    if php_zend_type_core::value_is_zero(read_write) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"Unknown file open mode\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::ptr_is_present(context.is_null()) && {
        tmpzval = php_stream_context_get_option(
            context,
            b"ftp\0" as *const u8 as *const ::core::ffi::c_char,
            b"proxy\0" as *const u8 as *const ::core::ffi::c_char,
        );
        php_zend_type_core::ptr_is_present(tmpzval.is_null())
    } {
        if php_zend_type_core::value_is_one(read_write as ::core::ffi::c_int) {
            return php_stream_url_wrap_http(wrapper, path, mode, options, opened_path, context);
        } else {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"FTP proxy may only be used in read mode\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<php_stream>();
        }
    }
    stream = php_ftp_fopen_connect(
        wrapper,
        path,
        mode,
        options,
        opened_path,
        context,
        &raw mut reuseid,
        &raw mut resource,
        &raw mut use_ssl,
        &raw mut use_ssl_on_data,
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _php_stream_write(
            stream,
            b"TYPE I\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"TYPE I\r\n\0" as *const u8 as *const ::core::ffi::c_char),
        );
        result = get_ftp_result(
            stream,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
        if !(result > 299 as ::core::ffi::c_int || result < 200 as ::core::ffi::c_int) {
            _php_stream_printf(
                stream,
                b"SIZE %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char,
            );
            result = get_ftp_result(
                stream,
                &raw mut tmp_line as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
            );
            if php_zend_type_core::value_is_one(read_write as ::core::ffi::c_int) {
                let mut sizestr: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                if result > 299 as ::core::ffi::c_int || result < 200 as ::core::ffi::c_int {
                    *__errno_location() = ENOENT;
                    current_block = 11799016085098763093;
                } else {
                    sizestr = strchr(&raw mut tmp_line as *mut ::core::ffi::c_char, ' ' as i32);
                    if php_zend_type_core::ptr_is_present(sizestr.is_null()) {
                        sizestr = sizestr.offset(1);
                        file_size = atoi(sizestr) as size_t;
                        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                            php_stream_notification_notify(
                                context,
                                PHP_STREAM_NOTIFY_FILE_SIZE_IS,
                                PHP_STREAM_NOTIFY_SEVERITY_INFO,
                                &raw mut tmp_line as *mut ::core::ffi::c_char,
                                result,
                                0 as size_t,
                                file_size,
                                NULL_0,
                            );
                        }
                    }
                    current_block = 2290177392965769716;
                }
            } else if read_write as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
                if php_zend_type_core::ptr_is_present(context.is_null()) && {
                    tmpzval = php_stream_context_get_option(
                        context,
                        b"ftp\0" as *const u8 as *const ::core::ffi::c_char,
                        b"overwrite\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    php_zend_type_core::ptr_is_present(tmpzval.is_null())
                } {
                    allow_overwrite = zend_is_true(tmpzval);
                }
                if result <= 299 as ::core::ffi::c_int && result >= 200 as ::core::ffi::c_int {
                    if allow_overwrite {
                        _php_stream_printf(
                            stream,
                            b"DELE %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char,
                        );
                        result = get_ftp_result(
                            stream,
                            &raw mut tmp_line as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                        );
                        if result >= 300 as ::core::ffi::c_int
                            || result <= 199 as ::core::ffi::c_int
                        {
                            current_block = 11799016085098763093;
                        } else {
                            current_block = 2290177392965769716;
                        }
                    } else {
                        php_stream_wrapper_log_error(
                            wrapper,
                            options,
                            b"Remote file already exists and overwrite context option not specified\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        *__errno_location() = EEXIST;
                        current_block = 11799016085098763093;
                    }
                } else {
                    current_block = 2290177392965769716;
                }
            } else {
                current_block = 2290177392965769716;
            }
            match current_block {
                11799016085098763093 => {}
                _ => {
                    portno = php_fopen_do_pasv(
                        stream,
                        &raw mut ip as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
                        &raw mut hoststart,
                    );
                    if !(php_zend_type_core::value_is_zero(portno)) {
                        if php_zend_type_core::value_is_one(read_write as ::core::ffi::c_int) {
                            if php_zend_type_core::ptr_is_present(context.is_null())
                                && {
                                    tmpzval = php_stream_context_get_option(
                                        context,
                                        b"ftp\0" as *const u8 as *const ::core::ffi::c_char,
                                        b"resume_pos\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    php_zend_type_core::ptr_is_present(tmpzval.is_null())
                                }
                                && zval_get_type(tmpzval) as ::core::ffi::c_int == IS_LONG
                                && php_zend_type_core::value_is_positive((*tmpzval).value.lval)
                            {
                                _php_stream_printf(
                                    stream,
                                    b"REST %ld\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*tmpzval).value.lval,
                                );
                                result = get_ftp_result(
                                    stream,
                                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                                );
                                if result < 300 as ::core::ffi::c_int
                                    || result > 399 as ::core::ffi::c_int
                                {
                                    php_stream_wrapper_log_error(
                                        wrapper,
                                        options,
                                        b"Unable to resume from offset %ld\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*tmpzval).value.lval,
                                    );
                                    current_block = 11799016085098763093;
                                } else {
                                    current_block = 7252614138838059896;
                                }
                            } else {
                                current_block = 7252614138838059896;
                            }
                            match current_block {
                                11799016085098763093 => {}
                                _ => {
                                    memcpy(
                                        &raw mut tmp_line as *mut ::core::ffi::c_char
                                            as *mut ::core::ffi::c_void,
                                        b"RETR\0" as *const u8 as *const ::core::ffi::c_char
                                            as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                            as size_t,
                                    );
                                    current_block = 8869332144787829186;
                                }
                            }
                        } else {
                            if read_write as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
                                memcpy(
                                    &raw mut tmp_line as *mut ::core::ffi::c_char
                                        as *mut ::core::ffi::c_void,
                                    b"STOR\0" as *const u8 as *const ::core::ffi::c_char
                                        as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
                                );
                            } else {
                                memcpy(
                                    &raw mut tmp_line as *mut ::core::ffi::c_char
                                        as *mut ::core::ffi::c_void,
                                    b"APPE\0" as *const u8 as *const ::core::ffi::c_char
                                        as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
                                );
                            }
                            current_block = 8869332144787829186;
                        }
                        match current_block {
                            11799016085098763093 => {}
                            _ => {
                                _php_stream_printf(
                                    stream,
                                    b"%s %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                                    if php_zend_type_core::ptr_is_present((*resource).path.is_null()) {
                                        &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char
                                            as *const ::core::ffi::c_char
                                    } else {
                                        b"/\0" as *const u8 as *const ::core::ffi::c_char
                                    },
                                );
                                if php_zend_type_core::ptr_is_absent(hoststart.is_null()) {
                                    hoststart = &raw mut (*(*resource).host).val
                                        as *mut ::core::ffi::c_char;
                                }
                                transport_len = zend_spprintf(
                                    &raw mut transport,
                                    0 as size_t,
                                    b"tcp://%s:%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    hoststart,
                                    portno as ::core::ffi::c_int,
                                )
                                    as ::core::ffi::c_int;
                                datastream = _php_stream_xport_create(
                                    transport,
                                    transport_len as size_t,
                                    0x8 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int | 2 as ::core::ffi::c_int,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    ::core::ptr::null_mut::<timeval>(),
                                    context,
                                    &raw mut error_message,
                                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                                );
                                _efree(transport as *mut ::core::ffi::c_void);
                                if php_zend_type_core::ptr_is_absent(datastream.is_null()) {
                                    tmp_line[0 as ::core::ffi::c_int as usize] =
                                        '\0' as i32 as ::core::ffi::c_char;
                                } else {
                                    result = get_ftp_result(
                                        stream,
                                        &raw mut tmp_line as *mut ::core::ffi::c_char,
                                        ::core::mem::size_of::<[::core::ffi::c_char; 512]>()
                                            as size_t,
                                    );
                                    if result != 150 as ::core::ffi::c_int
                                        && result != 125 as ::core::ffi::c_int
                                    {
                                        _php_stream_free(datastream, PHP_STREAM_FREE_CLOSE);
                                        datastream = ::core::ptr::null_mut::<php_stream>();
                                    } else {
                                        php_stream_context_set(datastream, context);
                                        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
                                            (*(*context).notifier).progress = 0 as size_t;
                                            (*(*context).notifier).progress_max = file_size;
                                            (*(*context).notifier).mask |=
                                                PHP_STREAM_NOTIFIER_PROGRESS;
                                            if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null())
                                            {
                                                php_stream_notification_notify(
                                                    context,
                                                    PHP_STREAM_NOTIFY_PROGRESS,
                                                    PHP_STREAM_NOTIFY_SEVERITY_INFO,
                                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                    0 as ::core::ffi::c_int,
                                                    0 as size_t,
                                                    file_size,
                                                    NULL_0,
                                                );
                                            }
                                        }
                                        if php_zend_type_core::value_is_nonzero(use_ssl_on_data)
                                            && (php_stream_xport_crypto_setup(
                                                datastream,
                                                STREAM_CRYPTO_METHOD_SSLv23_CLIENT,
                                                ::core::ptr::null_mut::<php_stream>(),
                                            ) < 0 as ::core::ffi::c_int
                                                || php_stream_xport_crypto_enable(
                                                    datastream,
                                                    1 as ::core::ffi::c_int,
                                                ) < 0 as ::core::ffi::c_int)
                                        {
                                            php_stream_wrapper_log_error(
                                                wrapper,
                                                options,
                                                b"Unable to activate SSL mode\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            _php_stream_free(datastream, PHP_STREAM_FREE_CLOSE);
                                            datastream = ::core::ptr::null_mut::<php_stream>();
                                            tmp_line[0 as ::core::ffi::c_int as usize] =
                                                '\0' as i32 as ::core::ffi::c_char;
                                        } else {
                                            (*datastream).wrapperthis =
                                                stream as *mut ::core::ffi::c_void;
                                            php_uri_struct_free(resource);
                                            return datastream;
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
    if php_zend_type_core::ptr_is_present(resource.is_null()) {
        php_uri_struct_free(resource);
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
            php_stream_notification_notify(
                context,
                9 as ::core::ffi::c_int,
                PHP_STREAM_NOTIFY_SEVERITY_ERR,
                &raw mut tmp_line as *mut ::core::ffi::c_char,
                result,
                0 as size_t,
                0 as size_t,
                NULL_0,
            );
        }
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
    if tmp_line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != '\0' as i32 {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"FTP server reports %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(error_message.is_null()) {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"Failed to set up data channel: %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*error_message).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(error_message as *mut zend_string);
    }
    return ::core::ptr::null_mut::<php_stream>();
}
unsafe extern "C" fn php_ftp_dirstream_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut ent: *mut php_stream_dirent = buf as *mut php_stream_dirent;
    let mut innerstream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut tmp_len: size_t = 0;
    let mut basename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    innerstream = (*((*stream).abstract_0 as *mut php_ftp_dirstream_data)).datastream;
    if count != ::core::mem::size_of::<php_stream_dirent>() as usize {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    if _php_stream_eof(innerstream) {
        return 0 as ssize_t;
    }
    if _php_stream_get_line(
        innerstream,
        &raw mut (*ent).d_name as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
        &raw mut tmp_len,
    )
    .is_null()
    {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    basename = php_basename(
        &raw mut (*ent).d_name as *mut ::core::ffi::c_char,
        tmp_len,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
    tmp_len = (if (::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize)
        .wrapping_sub(1 as usize)
        < (*basename).len
    {
        (::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize).wrapping_sub(1 as usize)
    } else {
        (*basename).len as usize
    }) as size_t;
    memcpy(
        &raw mut (*ent).d_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*basename).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        tmp_len,
    );
    (*ent).d_name[tmp_len as usize] = '\0' as i32 as ::core::ffi::c_char;
    zend_string_release_ex(basename as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    (*ent).d_type = DT_UNKNOWN as ::core::ffi::c_int as ::core::ffi::c_uchar;
    while php_zend_type_core::value_is_positive(tmp_len)
        && ((*ent).d_name[tmp_len.wrapping_sub(1 as size_t) as usize] as ::core::ffi::c_int
            == '\n' as i32
            || (*ent).d_name[tmp_len.wrapping_sub(1 as size_t) as usize] as ::core::ffi::c_int
                == '\r' as i32
            || (*ent).d_name[tmp_len.wrapping_sub(1 as size_t) as usize] as ::core::ffi::c_int
                == '\t' as i32
            || (*ent).d_name[tmp_len.wrapping_sub(1 as size_t) as usize] as ::core::ffi::c_int
                == ' ' as i32)
    {
        tmp_len = tmp_len.wrapping_sub(1);
        (*ent).d_name[tmp_len as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    return ::core::mem::size_of::<php_stream_dirent>() as ssize_t;
}
unsafe extern "C" fn php_ftp_dirstream_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut data: *mut php_ftp_dirstream_data = (*stream).abstract_0 as *mut php_ftp_dirstream_data;
    if php_zend_type_core::ptr_is_present((*data).controlstream.is_null()) {
        _php_stream_free((*data).controlstream, PHP_STREAM_FREE_CLOSE);
        (*data).controlstream = ::core::ptr::null_mut::<php_stream>();
    }
    _php_stream_free((*data).datastream, PHP_STREAM_FREE_CLOSE);
    (*data).datastream = ::core::ptr::null_mut::<php_stream>();
    _efree(data as *mut ::core::ffi::c_void);
    (*stream).abstract_0 = NULL_0;
    return 0 as ::core::ffi::c_int;
}
static mut php_ftp_dirstream_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: None,
        read: Some(
            php_ftp_dirstream_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_ftp_dirstream_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: None,
        label: b"ftpdir\0" as *const u8 as *const ::core::ffi::c_char,
        seek: None,
        cast: None,
        stat: None,
        set_option: None,
    }
};
unsafe extern "C" fn php_stream_ftp_opendir(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut reuseid: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut datastream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut dirsdata: *mut php_ftp_dirstream_data =
        ::core::ptr::null_mut::<php_ftp_dirstream_data>();
    let mut resource: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut use_ssl: ::core::ffi::c_int = 0;
    let mut use_ssl_on_data: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut hoststart: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
    let mut ip: [::core::ffi::c_char; 16] = [0; 16];
    let mut portno: ::core::ffi::c_ushort = 0;
    tmp_line[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    stream = php_ftp_fopen_connect(
        wrapper,
        path,
        mode,
        options,
        opened_path,
        context,
        &raw mut reuseid,
        &raw mut resource,
        &raw mut use_ssl,
        &raw mut use_ssl_on_data,
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _php_stream_write(
            stream,
            b"TYPE A\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"TYPE A\r\n\0" as *const u8 as *const ::core::ffi::c_char),
        );
        result = get_ftp_result(
            stream,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
        if !(result > 299 as ::core::ffi::c_int || result < 200 as ::core::ffi::c_int) {
            tmp_line[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
            portno = php_fopen_do_pasv(
                stream,
                &raw mut ip as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
                &raw mut hoststart,
            );
            if !(php_zend_type_core::value_is_zero(portno)) {
                if php_zend_type_core::ptr_is_absent(hoststart.is_null()) {
                    hoststart = &raw mut (*(*resource).host).val as *mut ::core::ffi::c_char;
                }
                datastream = _php_stream_sock_open_host(
                    hoststart,
                    portno,
                    SOCK_STREAM as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<timeval>(),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(datastream.is_null()) {
                    _php_stream_printf(
                        stream,
                        b"NLST %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        if php_zend_type_core::ptr_is_present((*resource).path.is_null()) {
                            &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_char
                        } else {
                            b"/\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                    result = get_ftp_result(
                        stream,
                        &raw mut tmp_line as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                    );
                    if result != 150 as ::core::ffi::c_int && result != 125 as ::core::ffi::c_int {
                        _php_stream_free(datastream, PHP_STREAM_FREE_CLOSE);
                        datastream = ::core::ptr::null_mut::<php_stream>();
                    } else {
                        php_stream_context_set(datastream, context);
                        if php_zend_type_core::value_is_nonzero(use_ssl_on_data)
                            && (php_stream_xport_crypto_setup(
                                datastream,
                                STREAM_CRYPTO_METHOD_SSLv23_CLIENT,
                                ::core::ptr::null_mut::<php_stream>(),
                            ) < 0 as ::core::ffi::c_int
                                || php_stream_xport_crypto_enable(
                                    datastream,
                                    1 as ::core::ffi::c_int,
                                ) < 0 as ::core::ffi::c_int)
                        {
                            php_stream_wrapper_log_error(
                                wrapper,
                                options,
                                b"Unable to activate SSL mode\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            _php_stream_free(datastream, PHP_STREAM_FREE_CLOSE);
                            datastream = ::core::ptr::null_mut::<php_stream>();
                        } else {
                            php_uri_struct_free(resource);
                            dirsdata = (if 0 != 0 {
                                if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 8 as usize
                                {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<php_ftp_dirstream_data>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        ::core::mem::size_of::<php_ftp_dirstream_data>() as size_t
                                    )
                                } else {
                                    _emalloc_huge(
                                        ::core::mem::size_of::<php_ftp_dirstream_data>() as size_t
                                    )
                                }
                            } else {
                                _emalloc(::core::mem::size_of::<php_ftp_dirstream_data>() as size_t)
                            })
                                as *mut php_ftp_dirstream_data;
                            (*dirsdata).datastream = datastream;
                            (*dirsdata).controlstream = stream;
                            (*dirsdata).dirstream = _php_stream_alloc(
                                &raw const php_ftp_dirstream_ops,
                                dirsdata as *mut ::core::ffi::c_void,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                mode,
                            );
                            return (*dirsdata).dirstream;
                        }
                    }
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(resource.is_null()) {
        php_uri_struct_free(resource);
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        if php_zend_type_core::ptr_is_present(context.is_null()) && php_zend_type_core::ptr_is_present((*context).notifier.is_null()) {
            php_stream_notification_notify(
                context,
                9 as ::core::ffi::c_int,
                PHP_STREAM_NOTIFY_SEVERITY_ERR,
                &raw mut tmp_line as *mut ::core::ffi::c_char,
                result,
                0 as size_t,
                0 as size_t,
                NULL_0,
            );
        }
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
    if tmp_line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != '\0' as i32 {
        php_stream_wrapper_log_error(
            wrapper,
            options,
            b"FTP server reports %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
        );
    }
    return ::core::ptr::null_mut::<php_stream>();
}
unsafe extern "C" fn php_stream_ftp_url_stat(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
    mut ssb: *mut php_stream_statbuf,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut resource: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut result: ::core::ffi::c_int = 0;
    let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
    if php_zend_type_core::ptr_is_absent(ssb.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    stream = php_ftp_fopen_connect(
        wrapper,
        url,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
        ::core::ptr::null_mut::<*mut php_stream>(),
        &raw mut resource,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        (*ssb).sb.st_mode = 0o644 as __mode_t;
        _php_stream_printf(
            stream,
            b"CWD %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::ptr_is_present((*resource).path.is_null()) {
                &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_char
            } else {
                b"/\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        result = get_ftp_result(
            stream,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
        if result < 200 as ::core::ffi::c_int || result > 299 as ::core::ffi::c_int {
            (*ssb).sb.st_mode |= S_IFREG as __mode_t;
        } else {
            (*ssb).sb.st_mode |= (S_IFDIR | S_IXUSR | S_IXGRP | S_IXOTH) as __mode_t;
        }
        _php_stream_write(
            stream,
            b"TYPE I\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"TYPE I\r\n\0" as *const u8 as *const ::core::ffi::c_char),
        );
        result = get_ftp_result(
            stream,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
        if !(result < 200 as ::core::ffi::c_int || result > 299 as ::core::ffi::c_int) {
            _php_stream_printf(
                stream,
                b"SIZE %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present((*resource).path.is_null()) {
                    &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"/\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            result = get_ftp_result(
                stream,
                &raw mut tmp_line as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
            );
            if result < 200 as ::core::ffi::c_int || result > 299 as ::core::ffi::c_int {
                if php_zend_type_core::flags_any_set((*ssb).sb.st_mode, S_IFDIR as __mode_t) {
                    (*ssb).sb.st_size = 0 as __off_t;
                    current_block = 26972500619410423;
                } else {
                    current_block = 13984784110127001327;
                }
            } else {
                (*ssb).sb.st_size = atoi(
                    (&raw mut tmp_line as *mut ::core::ffi::c_char)
                        .offset(4 as ::core::ffi::c_int as isize),
                ) as __off_t;
                current_block = 26972500619410423;
            }
            match current_block {
                13984784110127001327 => {}
                _ => {
                    _php_stream_printf(
                        stream,
                        b"MDTM %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        if php_zend_type_core::ptr_is_present((*resource).path.is_null()) {
                            &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_char
                        } else {
                            b"/\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                    result = get_ftp_result(
                        stream,
                        &raw mut tmp_line as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                    );
                    if result == 213 as ::core::ffi::c_int {
                        let mut p: *mut ::core::ffi::c_char = (&raw mut tmp_line
                            as *mut ::core::ffi::c_char)
                            .offset(4 as ::core::ffi::c_int as isize);
                        let mut n: ::core::ffi::c_int = 0;
                        let mut tm: tm = tm {
                            tm_sec: 0,
                            tm_min: 0,
                            tm_hour: 0,
                            tm_mday: 0,
                            tm_mon: 0,
                            tm_year: 0,
                            tm_wday: 0,
                            tm_yday: 0,
                            tm_isdst: 0,
                            tm_gmtoff: 0,
                            tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
                        };
                        let mut tmbuf: tm = tm {
                            tm_sec: 0,
                            tm_min: 0,
                            tm_hour: 0,
                            tm_mday: 0,
                            tm_mon: 0,
                            tm_year: 0,
                            tm_wday: 0,
                            tm_yday: 0,
                            tm_isdst: 0,
                            tm_gmtoff: 0,
                            tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
                        };
                        let mut gmt: *mut tm = ::core::ptr::null_mut::<tm>();
                        let mut stamp: time_t = 0;
                        while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
                            && *(*__ctype_b_loc())
                                .offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                    as ::core::ffi::c_int
                                == 0
                        {
                            p = p.offset(1);
                        }
                        if *p == 0 {
                            current_block = 5151193947068836992;
                        } else {
                            n = sscanf(
                                p,
                                b"%4d%2d%2d%2d%2d%2d\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut tm.tm_year,
                                &raw mut tm.tm_mon,
                                &raw mut tm.tm_mday,
                                &raw mut tm.tm_hour,
                                &raw mut tm.tm_min,
                                &raw mut tm.tm_sec,
                            );
                            if n != 6 as ::core::ffi::c_int {
                                current_block = 5151193947068836992;
                            } else {
                                tm.tm_year -= 1900 as ::core::ffi::c_int;
                                tm.tm_mon -= 1;
                                tm.tm_isdst = -(1 as ::core::ffi::c_int);
                                stamp = time(::core::ptr::null_mut::<time_t>());
                                gmt = gmtime_r(&raw mut stamp, &raw mut tmbuf);
                                if php_zend_type_core::ptr_is_absent(gmt.is_null()) {
                                    current_block = 5151193947068836992;
                                } else {
                                    (*gmt).tm_isdst = -(1 as ::core::ffi::c_int);
                                    tm.tm_sec = (tm.tm_sec as ::core::ffi::c_long
                                        + (stamp - mktime(gmt)))
                                        as ::core::ffi::c_int;
                                    tm.tm_isdst = (*gmt).tm_isdst;
                                    (*ssb).sb.st_mtim.tv_sec = mktime(&raw mut tm) as __time_t;
                                    current_block = 13131896068329595644;
                                }
                            }
                        }
                    } else {
                        current_block = 5151193947068836992;
                    }
                    match current_block {
                        5151193947068836992 => {
                            (*ssb).sb.st_mtim.tv_sec = -(1 as ::core::ffi::c_int) as __time_t;
                        }
                        _ => {}
                    }
                    (*ssb).sb.st_ino = 0 as __ino_t;
                    (*ssb).sb.st_dev = 0 as __dev_t;
                    (*ssb).sb.st_uid = 0 as __uid_t;
                    (*ssb).sb.st_gid = 0 as __gid_t;
                    (*ssb).sb.st_atim.tv_sec = -(1 as ::core::ffi::c_int) as __time_t;
                    (*ssb).sb.st_ctim.tv_sec = -(1 as ::core::ffi::c_int) as __time_t;
                    (*ssb).sb.st_nlink = 1 as __nlink_t;
                    (*ssb).sb.st_rdev = -(1 as ::core::ffi::c_int) as __dev_t;
                    (*ssb).sb.st_blksize = 4096 as __blksize_t;
                    (*ssb).sb.st_blocks = ((4095 as __blksize_t + (*ssb).sb.st_size as __blksize_t)
                        / (*ssb).sb.st_blksize)
                        as ::core::ffi::c_int
                        as __blkcnt_t;
                    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                    php_uri_struct_free(resource);
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(resource.is_null()) {
        php_uri_struct_free(resource);
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_stream_ftp_unlink(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut resource: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut result: ::core::ffi::c_int = 0;
    let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
    stream = php_ftp_fopen_connect(
        wrapper,
        url,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
        ::core::ptr::null_mut::<*mut php_stream>(),
        &raw mut resource,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to connect to %s\0" as *const u8 as *const ::core::ffi::c_char,
                url,
            );
        }
    } else if php_zend_type_core::ptr_is_absent((*resource).path.is_null()) {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Invalid path provided in %s\0" as *const u8 as *const ::core::ffi::c_char,
                url,
            );
        }
    } else {
        _php_stream_printf(
            stream,
            b"DELE %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char,
        );
        result = get_ftp_result(
            stream,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
        if result < 200 as ::core::ffi::c_int || result > 299 as ::core::ffi::c_int {
            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Error Deleting file: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                );
            }
        } else {
            php_uri_struct_free(resource);
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            return 1 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present(resource.is_null()) {
        php_uri_struct_free(resource);
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_ftp_rename(
    mut wrapper: *mut php_stream_wrapper,
    mut url_from: *const ::core::ffi::c_char,
    mut url_to: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut resource_from: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut resource_to: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut result: ::core::ffi::c_int = 0;
    let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
    let mut uri_parser: *const php_uri_parser = php_stream_context_get_uri_parser(
        b"ftp\0" as *const u8 as *const ::core::ffi::c_char,
        context,
    ) as *const php_uri_parser;
    if php_zend_type_core::ptr_is_absent(uri_parser.is_null()) {
        zend_value_error(
            b"%s(): Provided stream context has invalid value for the \"uri_parser_class\" option\0"
                as *const u8 as *const ::core::ffi::c_char,
            get_active_function_name(),
        );
        return 0 as ::core::ffi::c_int;
    }
    resource_from = php_uri_parse_to_struct(
        uri_parser,
        url_from,
        strlen(url_from),
        PHP_URI_COMPONENT_READ_MODE_RAW,
        php_zend_type_core::value_is_nonzero(true_0),
    );
    if php_zend_type_core::ptr_is_absent(resource_from.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    resource_to = php_uri_parse_to_struct(
        uri_parser,
        url_to,
        strlen(url_to),
        PHP_URI_COMPONENT_READ_MODE_RAW,
        php_zend_type_core::value_is_nonzero(true_0),
    );
    if php_zend_type_core::ptr_is_present(resource_to.is_null()) {
        if !(php_zend_type_core::ptr_is_absent((*resource_from).scheme.is_null())
            || php_zend_type_core::ptr_is_absent((*resource_to).scheme.is_null())
            || !zend_string_equals((*resource_from).scheme, (*resource_to).scheme)
            || php_zend_type_core::ptr_is_absent((*resource_from).host.is_null())
            || php_zend_type_core::ptr_is_absent((*resource_to).host.is_null())
            || !zend_string_equals((*resource_from).host, (*resource_to).host)
            || (*resource_from).port != (*resource_to).port
                && (*resource_from).port * (*resource_to).port != 0 as zend_long
                && (*resource_from).port + (*resource_to).port != 21 as zend_long
            || php_zend_type_core::ptr_is_absent((*resource_from).path.is_null())
            || php_zend_type_core::ptr_is_absent((*resource_to).path.is_null()))
        {
            stream = php_ftp_fopen_connect(
                wrapper,
                url_from,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<*mut zend_string>(),
                context,
                ::core::ptr::null_mut::<*mut php_stream>(),
                ::core::ptr::null_mut::<*mut php_uri>(),
                ::core::ptr::null_mut::<::core::ffi::c_int>(),
                ::core::ptr::null_mut::<::core::ffi::c_int>(),
            );
            if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Unable to connect to %s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*resource_from).host).val as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                _php_stream_printf(
                    stream,
                    b"RNFR %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*resource_from).path).val as *mut ::core::ffi::c_char,
                );
                result = get_ftp_result(
                    stream,
                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                );
                if result < 300 as ::core::ffi::c_int || result > 399 as ::core::ffi::c_int {
                    if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Error Renaming file: %s\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut tmp_line as *mut ::core::ffi::c_char,
                        );
                    }
                } else {
                    _php_stream_printf(
                        stream,
                        b"RNTO %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*resource_to).path).val as *mut ::core::ffi::c_char,
                    );
                    result = get_ftp_result(
                        stream,
                        &raw mut tmp_line as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                    );
                    if result < 200 as ::core::ffi::c_int || result > 299 as ::core::ffi::c_int {
                        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Error Renaming file: %s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut tmp_line as *mut ::core::ffi::c_char,
                            );
                        }
                    } else {
                        php_uri_struct_free(resource_from);
                        php_uri_struct_free(resource_to);
                        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                        return 1 as ::core::ffi::c_int;
                    }
                }
            }
        }
    }
    php_uri_struct_free(resource_from);
    if php_zend_type_core::ptr_is_present(resource_to.is_null()) {
        php_uri_struct_free(resource_to);
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_ftp_mkdir(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut mode: ::core::ffi::c_int,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut resource: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut result: ::core::ffi::c_int = 0;
    let mut recursive: ::core::ffi::c_int = options & PHP_STREAM_MKDIR_RECURSIVE;
    let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
    stream = php_ftp_fopen_connect(
        wrapper,
        url,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
        ::core::ptr::null_mut::<*mut php_stream>(),
        &raw mut resource,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to connect to %s\0" as *const u8 as *const ::core::ffi::c_char,
                url,
            );
        }
    } else if php_zend_type_core::ptr_is_absent((*resource).path.is_null()) {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Invalid path provided in %s\0" as *const u8 as *const ::core::ffi::c_char,
                url,
            );
        }
    } else {
        if php_zend_type_core::value_is_zero(recursive) {
            _php_stream_printf(
                stream,
                b"MKD %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char,
            );
            result = get_ftp_result(
                stream,
                &raw mut tmp_line as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
            );
        } else {
            let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut e: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            buf = _estrndup(
                &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char,
                (*(*resource).path).len,
            );
            e = buf.offset((*(*resource).path).len as isize);
            loop {
                p = strrchr(buf, '/' as i32);
                if php_zend_type_core::ptr_is_absent(p.is_null()) {
                    break;
                }
                *p = '\0' as i32 as ::core::ffi::c_char;
                _php_stream_printf(
                    stream,
                    b"CWD %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    if strlen(buf) != 0 {
                        buf as *const ::core::ffi::c_char
                    } else {
                        b"/\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                result = get_ftp_result(
                    stream,
                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                );
                if !(result >= 200 as ::core::ffi::c_int && result <= 299 as ::core::ffi::c_int) {
                    continue;
                }
                *p = '/' as i32 as ::core::ffi::c_char;
                break;
            }
            _php_stream_printf(
                stream,
                b"MKD %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                if strlen(buf) != 0 {
                    buf as *const ::core::ffi::c_char
                } else {
                    b"/\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            result = get_ftp_result(
                stream,
                &raw mut tmp_line as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
            );
            if result >= 200 as ::core::ffi::c_int && result <= 299 as ::core::ffi::c_int {
                if php_zend_type_core::ptr_is_absent(p.is_null()) {
                    p = buf;
                }
                while p != e {
                    if *p as ::core::ffi::c_int == '\0' as i32
                        && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            != '\0' as i32
                    {
                        *p = '/' as i32 as ::core::ffi::c_char;
                        _php_stream_printf(
                            stream,
                            b"MKD %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                            buf,
                        );
                        result = get_ftp_result(
                            stream,
                            &raw mut tmp_line as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
                        );
                        if result < 200 as ::core::ffi::c_int || result > 299 as ::core::ffi::c_int
                        {
                            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                                );
                            }
                            break;
                        }
                    }
                    p = p.offset(1);
                }
            }
            _efree(buf as *mut ::core::ffi::c_void);
        }
        php_uri_struct_free(resource);
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        if result < 200 as ::core::ffi::c_int || result > 299 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(resource.is_null()) {
        php_uri_struct_free(resource);
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_ftp_rmdir(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut resource: *mut php_uri = ::core::ptr::null_mut::<php_uri>();
    let mut result: ::core::ffi::c_int = 0;
    let mut tmp_line: [::core::ffi::c_char; 512] = [0; 512];
    stream = php_ftp_fopen_connect(
        wrapper,
        url,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
        ::core::ptr::null_mut::<*mut php_stream>(),
        &raw mut resource,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Unable to connect to %s\0" as *const u8 as *const ::core::ffi::c_char,
                url,
            );
        }
    } else if php_zend_type_core::ptr_is_absent((*resource).path.is_null()) {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Invalid path provided in %s\0" as *const u8 as *const ::core::ffi::c_char,
                url,
            );
        }
    } else {
        _php_stream_printf(
            stream,
            b"RMD %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*resource).path).val as *mut ::core::ffi::c_char,
        );
        result = get_ftp_result(
            stream,
            &raw mut tmp_line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
        );
        if result < 200 as ::core::ffi::c_int || result > 299 as ::core::ffi::c_int {
            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut tmp_line as *mut ::core::ffi::c_char,
                );
            }
        } else {
            php_uri_struct_free(resource);
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            return 1 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present(resource.is_null()) {
        php_uri_struct_free(resource);
    }
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    }
    return 0 as ::core::ffi::c_int;
}
static mut ftp_stream_wops: php_stream_wrapper_ops = unsafe {
    _php_stream_wrapper_ops {
        stream_opener: Some(
            php_stream_url_wrap_ftp
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut *mut zend_string,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
        stream_closer: Some(
            php_stream_ftp_stream_close
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *mut php_stream,
                ) -> ::core::ffi::c_int,
        ),
        stream_stat: Some(
            php_stream_ftp_stream_stat
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        url_stat: Some(
            php_stream_ftp_url_stat
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_statbuf,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        dir_opener: Some(
            php_stream_ftp_opendir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut *mut zend_string,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
        label: b"ftp\0" as *const u8 as *const ::core::ffi::c_char,
        unlink: Some(
            php_stream_ftp_unlink
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        rename: Some(
            php_stream_ftp_rename
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_mkdir: Some(
            php_stream_ftp_mkdir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_rmdir: Some(
            php_stream_ftp_rmdir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_metadata: None,
    }
};
#[no_mangle]
pub static mut php_stream_ftp_wrapper: php_stream_wrapper = unsafe {
    _php_stream_wrapper {
        wops: &raw const ftp_stream_wops,
        abstract_0: NULL_0,
        is_url: 1 as ::core::ffi::c_int,
    }
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFDIR: ::core::ffi::c_int = 0o40000 as ::core::ffi::c_int;
pub const __S_IFREG: ::core::ffi::c_int = 0o100000 as ::core::ffi::c_int;
pub const __S_IEXEC: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
pub const ENOENT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const EEXIST: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
