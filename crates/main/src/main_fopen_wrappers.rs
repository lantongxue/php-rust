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
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}

extern "C" {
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
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    static mut zend_resolve_path:
        Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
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
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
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
    fn getcwd(__buf: *mut ::core::ffi::c_char, __size: size_t) -> *mut ::core::ffi::c_char;
    fn readlink(
        __path: *const ::core::ffi::c_char,
        __buf: *mut ::core::ffi::c_char,
        __len: size_t,
    ) -> ssize_t;
    static mut zend_empty_string: *mut zend_string;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_stream_init_filename_ex(handle: *mut zend_file_handle, filename: *mut zend_string);
    fn zend_stream_open(handle: *mut zend_file_handle) -> zend_result;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_is_executing() -> bool;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn getpwnam(__name: *const ::core::ffi::c_char) -> *mut passwd;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_stream_locate_url_wrapper(
        path: *const ::core::ffi::c_char,
        path_for_open: *mut *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> *mut php_stream_wrapper;
    static mut php_plain_files_wrapper: php_stream_wrapper;
    static mut core_globals: _php_core_globals;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn virtual_file_ex(
        state: *mut cwd_state,
        path: *const ::core::ffi::c_char,
        verify_path: verify_path_func,
        use_realpath: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    static mut sapi_globals: sapi_globals_struct;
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
pub type ssize_t = isize;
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
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub type zend_stream_fsizer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stream {
    pub handle: *mut ::core::ffi::c_void,
    pub isatty: ::core::ffi::c_int,
    pub reader: zend_stream_reader_t,
    pub fsizer: zend_stream_fsizer_t,
    pub closer: zend_stream_closer_t,
}
pub type zend_stream = _zend_stream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_handle {
    pub handle: C2RustUnnamed_15,
    pub filename: *mut zend_string,
    pub opened_path: *mut zend_string,
    pub type_0: uint8_t,
    pub primary_script: bool,
    pub in_list: bool,
    pub buf: *mut ::core::ffi::c_char,
    pub len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub fp: *mut FILE,
    pub stream: zend_stream,
}
pub type zend_file_handle = _zend_file_handle;
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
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
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_16 = 8;
pub const _ISpunct: C2RustUnnamed_16 = 4;
pub const _IScntrl: C2RustUnnamed_16 = 2;
pub const _ISblank: C2RustUnnamed_16 = 1;
pub const _ISgraph: C2RustUnnamed_16 = 32768;
pub const _ISprint: C2RustUnnamed_16 = 16384;
pub const _ISspace: C2RustUnnamed_16 = 8192;
pub const _ISxdigit: C2RustUnnamed_16 = 4096;
pub const _ISdigit: C2RustUnnamed_16 = 2048;
pub const _ISalpha: C2RustUnnamed_16 = 1024;
pub const _ISlower: C2RustUnnamed_16 = 512;
pub const _ISupper: C2RustUnnamed_16 = 256;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct passwd {
    pub pw_name: *mut ::core::ffi::c_char,
    pub pw_passwd: *mut ::core::ffi::c_char,
    pub pw_uid: __uid_t,
    pub pw_gid: __gid_t,
    pub pw_gecos: *mut ::core::ffi::c_char,
    pub pw_dir: *mut ::core::ffi::c_char,
    pub pw_shell: *mut ::core::ffi::c_char,
}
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
    pub post_handler:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> ()>,
}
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
    pub options_cache: [C2RustUnnamed_17; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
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
pub type cwd_state = _cwd_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _cwd_state {
    pub cwd: *mut ::core::ffi::c_char,
    pub cwd_length: size_t,
}
pub type verify_path_func = Option<unsafe extern "C" fn(*const cwd_state) -> ::core::ffi::c_int>;
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_SHUTDOWN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_ACTIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_DEACTIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_char_has_nul_byte(
    mut s: *const ::core::ffi::c_char,
    mut known_length: size_t,
) -> bool {
    return known_length != strlen(s);
}
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_delref(mut s: *mut zend_string) -> uint32_t {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_delref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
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
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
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
            }) != 0
                && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_realloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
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
pub const PHP_DIR_SEPARATOR: ::core::ffi::c_int = '/' as i32;
pub const PHP_STREAM_URL_STAT_QUIET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const STREAM_OPEN_FOR_INCLUDE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PHP_INI_STAGE_STARTUP: ::core::ffi::c_int = ZEND_INI_STAGE_STARTUP;
pub const PHP_INI_STAGE_SHUTDOWN: ::core::ffi::c_int = ZEND_INI_STAGE_SHUTDOWN;
pub const PHP_INI_STAGE_ACTIVATE: ::core::ffi::c_int = ZEND_INI_STAGE_ACTIVATE;
pub const PHP_INI_STAGE_DEACTIVATE: ::core::ffi::c_int = ZEND_INI_STAGE_DEACTIVATE;
#[no_mangle]
pub unsafe extern "C" fn OnUpdateBaseDir(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut *mut ::core::ffi::c_char = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize)
        as *mut *mut ::core::ffi::c_char;
    let mut pathbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if stage == PHP_INI_STAGE_STARTUP
        || stage == PHP_INI_STAGE_SHUTDOWN
        || stage == PHP_INI_STAGE_ACTIVATE
        || stage == PHP_INI_STAGE_DEACTIVATE
    {
        if core_globals.open_basedir_modified {
            _efree(*p as *mut ::core::ffi::c_void);
        }
        *p = if php_zend_type_core::ptr_is_present(new_value.is_null()) {
            &raw mut (*new_value).val as *mut ::core::ffi::c_char
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        core_globals.open_basedir_modified = false_0 != 0;
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent(new_value.is_null()) || *(&raw mut (*new_value).val as *mut ::core::ffi::c_char) == 0 {
        return FAILURE as ::core::ffi::c_int;
    }
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    pathbuf = _estrdup(&raw mut (*new_value).val as *mut ::core::ffi::c_char);
    ptr = pathbuf;
    while php_zend_type_core::ptr_is_present(ptr.is_null()) && php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int) {
        end = strchr(ptr, DEFAULT_DIR_SEPARATOR);
        if php_zend_type_core::ptr_is_present(end.is_null()) {
            *end = '\0' as i32 as ::core::ffi::c_char;
            end = end.offset(1);
        }
        let mut resolved_name: [::core::ffi::c_char; 4097] = [0; 4097];
        if expand_filepath(ptr, &raw mut resolved_name as *mut ::core::ffi::c_char).is_null() {
            _efree(pathbuf as *mut ::core::ffi::c_void);
            smart_str_free(&raw mut buf);
            return FAILURE as ::core::ffi::c_int;
        }
        if php_check_open_basedir_ex(
            &raw mut resolved_name as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        ) != 0 as ::core::ffi::c_int
        {
            _efree(pathbuf as *mut ::core::ffi::c_void);
            smart_str_free(&raw mut buf);
            return FAILURE as ::core::ffi::c_int;
        }
        if smart_str_get_len(&raw mut buf) != 0 as size_t {
            smart_str_appendc(&raw mut buf, DEFAULT_DIR_SEPARATOR as ::core::ffi::c_char);
        }
        smart_str_appends(
            &raw mut buf,
            &raw mut resolved_name as *mut ::core::ffi::c_char,
        );
        ptr = end;
    }
    _efree(pathbuf as *mut ::core::ffi::c_void);
    let mut tmp: *mut zend_string = smart_str_extract(&raw mut buf);
    let mut result: *mut ::core::ffi::c_char =
        _estrdup(&raw mut (*tmp).val as *mut ::core::ffi::c_char);
    if core_globals.open_basedir_modified {
        _efree(*p as *mut ::core::ffi::c_void);
    }
    *p = result;
    core_globals.open_basedir_modified = true_0 != 0;
    zend_string_release(tmp as *mut zend_string);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_check_specific_open_basedir(
    mut basedir: *const ::core::ffi::c_char,
    mut path: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut resolved_name: [::core::ffi::c_char; 4097] = [0; 4097];
    let mut resolved_basedir: [::core::ffi::c_char; 4097] = [0; 4097];
    let mut local_open_basedir: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut path_tmp: [::core::ffi::c_char; 4097] = [0; 4097];
    let mut path_file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut resolved_basedir_len: size_t = 0;
    let mut resolved_name_len: size_t = 0;
    let mut path_len: size_t = 0;
    let mut nesting_level: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if strcmp(basedir, b".\0" as *const u8 as *const ::core::ffi::c_char) != 0
        || getcwd(
            &raw mut local_open_basedir as *mut ::core::ffi::c_char,
            4096 as size_t,
        )
        .is_null()
    {
        strlcpy(
            &raw mut local_open_basedir as *mut ::core::ffi::c_char,
            basedir,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
        );
    }
    path_len = strlen(path);
    if path_len > (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t {
        return -(1 as ::core::ffi::c_int);
    }
    if expand_filepath(path, &raw mut resolved_name as *mut ::core::ffi::c_char).is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    path_len = strlen(&raw mut resolved_name as *mut ::core::ffi::c_char);
    memcpy(
        &raw mut path_tmp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut resolved_name as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        path_len.wrapping_add(1 as size_t),
    );
    while tsrm_realpath(
        &raw mut path_tmp as *mut ::core::ffi::c_char,
        &raw mut resolved_name as *mut ::core::ffi::c_char,
    )
    .is_null()
    {
        if nesting_level == 0 as ::core::ffi::c_int {
            let mut ret: ssize_t = 0;
            let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
            ret = readlink(
                &raw mut path_tmp as *mut ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
                (4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
            );
            if !(ret == -(1 as ::core::ffi::c_int) as ssize_t) {
                memcpy(
                    &raw mut path_tmp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                    ret as size_t,
                );
                path_tmp[ret as usize] = '\0' as i32 as ::core::ffi::c_char;
            }
        }
        path_file = strrchr(&raw mut path_tmp as *mut ::core::ffi::c_char, DEFAULT_SLASH);
        if php_zend_type_core::ptr_is_absent(path_file.is_null()) {
            return -(1 as ::core::ffi::c_int);
        } else {
            path_len = (path_file.offset_from(&raw mut path_tmp as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long
                + 1 as ::core::ffi::c_long) as size_t;
            path_tmp[path_len.wrapping_sub(1 as size_t) as usize] =
                '\0' as i32 as ::core::ffi::c_char;
        }
        if *(&raw mut path_tmp as *mut ::core::ffi::c_char) as ::core::ffi::c_int == '\0' as i32 {
            break;
        }
        nesting_level += 1;
    }
    if !expand_filepath(
        &raw mut local_open_basedir as *mut ::core::ffi::c_char,
        &raw mut resolved_basedir as *mut ::core::ffi::c_char,
    )
    .is_null()
    {
        let mut basedir_len: size_t = strlen(basedir);
        resolved_basedir_len = strlen(&raw mut resolved_basedir as *mut ::core::ffi::c_char);
        if *basedir.offset(basedir_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
            == PHP_DIR_SEPARATOR
        {
            if resolved_basedir[resolved_basedir_len.wrapping_sub(1 as size_t) as usize]
                as ::core::ffi::c_int
                != PHP_DIR_SEPARATOR
            {
                resolved_basedir[resolved_basedir_len as usize] =
                    PHP_DIR_SEPARATOR as ::core::ffi::c_char;
                resolved_basedir_len = resolved_basedir_len.wrapping_add(1);
                resolved_basedir[resolved_basedir_len as usize] =
                    '\0' as i32 as ::core::ffi::c_char;
            }
        } else {
            let fresh1 = resolved_basedir_len;
            resolved_basedir_len = resolved_basedir_len.wrapping_add(1);
            resolved_basedir[fresh1 as usize] = PHP_DIR_SEPARATOR as ::core::ffi::c_char;
            resolved_basedir[resolved_basedir_len as usize] = '\0' as i32 as ::core::ffi::c_char;
        }
        resolved_name_len = strlen(&raw mut resolved_name as *mut ::core::ffi::c_char);
        if path_tmp[path_len.wrapping_sub(1 as size_t) as usize] as ::core::ffi::c_int
            == PHP_DIR_SEPARATOR
        {
            if resolved_name[resolved_name_len.wrapping_sub(1 as size_t) as usize]
                as ::core::ffi::c_int
                != PHP_DIR_SEPARATOR
            {
                resolved_name[resolved_name_len as usize] =
                    PHP_DIR_SEPARATOR as ::core::ffi::c_char;
                resolved_name_len = resolved_name_len.wrapping_add(1);
                resolved_name[resolved_name_len as usize] = '\0' as i32 as ::core::ffi::c_char;
            }
        }
        if strncmp(
            &raw mut resolved_basedir as *mut ::core::ffi::c_char,
            &raw mut resolved_name as *mut ::core::ffi::c_char,
            resolved_basedir_len,
        ) == 0 as ::core::ffi::c_int
        {
            if resolved_name_len > resolved_basedir_len
                && resolved_name[resolved_basedir_len.wrapping_sub(1 as size_t) as usize]
                    as ::core::ffi::c_int
                    != PHP_DIR_SEPARATOR
            {
                return -(1 as ::core::ffi::c_int);
            } else {
                return 0 as ::core::ffi::c_int;
            }
        } else {
            if resolved_basedir_len == resolved_name_len.wrapping_add(1 as size_t)
                && resolved_basedir[resolved_basedir_len.wrapping_sub(1 as size_t) as usize]
                    as ::core::ffi::c_int
                    == PHP_DIR_SEPARATOR
            {
                if strncmp(
                    &raw mut resolved_basedir as *mut ::core::ffi::c_char,
                    &raw mut resolved_name as *mut ::core::ffi::c_char,
                    resolved_name_len,
                ) == 0 as ::core::ffi::c_int
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        return -(1 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_check_open_basedir(
    mut path: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return php_check_open_basedir_ex(path, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn php_check_open_basedir_ex(
    mut path: *const ::core::ffi::c_char,
    mut warn: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null()) && php_zend_type_core::value_is_nonzero(*core_globals.open_basedir as ::core::ffi::c_int)
    {
        let mut pathbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if strlen(path) > (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"File name is longer than the maximum allowed path length on this platform (%d): %s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                MAXPATHLEN,
                path,
            );
            *__errno_location() = EINVAL;
            return -(1 as ::core::ffi::c_int);
        }
        pathbuf = _estrdup(core_globals.open_basedir);
        ptr = pathbuf;
        while php_zend_type_core::ptr_is_present(ptr.is_null()) && php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int) {
            end = strchr(ptr, DEFAULT_DIR_SEPARATOR);
            if php_zend_type_core::ptr_is_present(end.is_null()) {
                *end = '\0' as i32 as ::core::ffi::c_char;
                end = end.offset(1);
            }
            if php_check_specific_open_basedir(ptr, path) == 0 as ::core::ffi::c_int {
                _efree(pathbuf as *mut ::core::ffi::c_void);
                return 0 as ::core::ffi::c_int;
            }
            ptr = end;
        }
        if php_zend_type_core::value_is_nonzero(warn) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"open_basedir restriction in effect. File(%s) is not within the allowed path(s): (%s)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                path,
                core_globals.open_basedir,
            );
        }
        _efree(pathbuf as *mut ::core::ffi::c_void);
        *__errno_location() = EPERM;
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_fopen_and_set_opened_path(
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut opened_path: *mut *mut zend_string,
) -> *mut FILE {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if php_check_open_basedir(path as *mut ::core::ffi::c_char) != 0 {
        return ::core::ptr::null_mut::<FILE>();
    }
    fp = fopen(path, mode) as *mut FILE;
    if php_zend_type_core::ptr_is_present(fp.is_null()) && php_zend_type_core::ptr_is_present(opened_path.is_null()) {
        let mut tmp: *mut ::core::ffi::c_char = expand_filepath_with_mode(
            path,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            CWD_EXPAND,
        );
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            fclose(fp);
            return ::core::ptr::null_mut::<FILE>();
        }
        *opened_path =
            zend_string_init(tmp, strlen(tmp), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        _efree(tmp as *mut ::core::ffi::c_void);
    }
    return fp;
}
#[no_mangle]
pub unsafe extern "C" fn php_fopen_primary_script(
    mut file_handle: *mut zend_file_handle,
) -> ::core::ffi::c_int {
    let mut path_info: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut resolved_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut length: size_t = 0;
    let mut orig_display_errors: bool = false;
    memset(
        file_handle as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_file_handle>() as size_t,
    );
    path_info = sapi_globals.request_info.request_uri;
    if php_zend_type_core::ptr_is_present(core_globals.user_dir.is_null())
        && php_zend_type_core::value_is_nonzero(*core_globals.user_dir as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(path_info.is_null())
        && '/' as i32 == *path_info.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        && '~' as i32 == *path_info.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
    {
        let mut s: *mut ::core::ffi::c_char = strchr(
            path_info.offset(2 as ::core::ffi::c_int as isize),
            '/' as i32,
        );
        if php_zend_type_core::ptr_is_present(s.is_null()) {
            let mut user: [::core::ffi::c_char; 32] = [0; 32];
            length = s.offset_from(path_info.offset(2 as ::core::ffi::c_int as isize))
                as ::core::ffi::c_long as size_t;
            if length
                > (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                    .wrapping_sub(1 as usize)
            {
                length = (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
            memcpy(
                &raw mut user as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                path_info.offset(2 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                length,
            );
            user[length as usize] = '\0' as i32 as ::core::ffi::c_char;
            let mut pw: *mut passwd = ::core::ptr::null_mut::<passwd>();
            pw = getpwnam(&raw mut user as *mut ::core::ffi::c_char);
            if php_zend_type_core::ptr_is_present(pw.is_null()) && php_zend_type_core::ptr_is_present((*pw).pw_dir.is_null()) {
                filename = zend_strpprintf(
                    0 as size_t,
                    b"%s%c%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*pw).pw_dir,
                    PHP_DIR_SEPARATOR,
                    core_globals.user_dir,
                    PHP_DIR_SEPARATOR,
                    s.offset(1 as ::core::ffi::c_int as isize),
                );
            } else if php_zend_type_core::ptr_is_present(sapi_globals.request_info.path_translated.is_null()) {
                filename = zend_string_init(
                    sapi_globals.request_info.path_translated,
                    strlen(sapi_globals.request_info.path_translated),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            }
        }
    } else if php_zend_type_core::ptr_is_present(core_globals.doc_root.is_null())
        && php_zend_type_core::ptr_is_present(path_info.is_null())
        && {
            length = strlen(core_globals.doc_root);
            php_zend_type_core::value_is_nonzero(length)
        }
        && *core_globals
            .doc_root
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        let mut path_len: size_t = strlen(path_info);
        filename = zend_string_alloc(
            length.wrapping_add(path_len).wrapping_add(2 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        memcpy(
            &raw mut (*filename).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            core_globals.doc_root as *const ::core::ffi::c_void,
            length,
        );
        if !(*(&raw mut (*filename).val as *mut ::core::ffi::c_char)
            .offset(length.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
            == '/' as i32)
        {
            let fresh0 = length;
            length = length.wrapping_add(1);
            *(&raw mut (*filename).val as *mut ::core::ffi::c_char).offset(fresh0 as isize) =
                PHP_DIR_SEPARATOR as ::core::ffi::c_char;
        }
        if *path_info.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32 {
            length = length.wrapping_sub(1);
        }
        strncpy(
            (&raw mut (*filename).val as *mut ::core::ffi::c_char).offset(length as isize),
            path_info,
            path_len.wrapping_add(1 as size_t),
        );
        (*filename).len = length.wrapping_add(path_len);
    } else if php_zend_type_core::ptr_is_present(sapi_globals.request_info.path_translated.is_null()) {
        filename = zend_string_init(
            sapi_globals.request_info.path_translated,
            strlen(sapi_globals.request_info.path_translated),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    if php_zend_type_core::ptr_is_present(filename.is_null()) {
        resolved_path = zend_resolve_path.expect("non-null function pointer")(filename);
    }
    if php_zend_type_core::ptr_is_absent(resolved_path.is_null()) {
        if php_zend_type_core::ptr_is_present(filename.is_null()) {
            zend_string_release(filename as *mut zend_string);
        }
        if php_zend_type_core::ptr_is_present(sapi_globals.request_info.path_translated.is_null()) {
            _efree(sapi_globals.request_info.path_translated as *mut ::core::ffi::c_void);
            sapi_globals.request_info.path_translated =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return FAILURE as ::core::ffi::c_int;
    }
    zend_string_release_ex(
        resolved_path as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
    );
    orig_display_errors = php_zend_type_core::value_is_nonzero(core_globals.display_errors);
    core_globals.display_errors = 0 as uint8_t;
    zend_stream_init_filename_ex(file_handle, filename as *mut zend_string);
    (*file_handle).primary_script = 1 as ::core::ffi::c_int != 0;
    if php_zend_type_core::ptr_is_present(filename.is_null()) {
        zend_string_delref(filename as *mut zend_string);
    }
    if zend_stream_open(file_handle) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        core_globals.display_errors = orig_display_errors as uint8_t;
        if php_zend_type_core::ptr_is_present(sapi_globals.request_info.path_translated.is_null()) {
            _efree(sapi_globals.request_info.path_translated as *mut ::core::ffi::c_void);
            sapi_globals.request_info.path_translated =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return FAILURE as ::core::ffi::c_int;
    }
    core_globals.display_errors = orig_display_errors as uint8_t;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn tsrm_realpath_str(mut path: *const ::core::ffi::c_char) -> *mut zend_string {
    let mut realpath: *mut ::core::ffi::c_char =
        tsrm_realpath(path, ::core::ptr::null_mut::<::core::ffi::c_char>());
    if php_zend_type_core::ptr_is_absent(realpath.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut realpath_str: *mut zend_string =
        zend_string_init(realpath, strlen(realpath), 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
    _efree(realpath as *mut ::core::ffi::c_void);
    return realpath_str;
}
#[no_mangle]
pub unsafe extern "C" fn php_resolve_path(
    mut filename: *const ::core::ffi::c_char,
    mut filename_length: size_t,
    mut path: *const ::core::ffi::c_char,
) -> *mut zend_string {
    let mut resolved_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut trypath: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut actual_path: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    let mut exec_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_absent(filename.is_null())
        || php_zend_type_core::value_is_nonzero(zend_char_has_nul_byte(filename, filename_length) as ::core::ffi::c_int)
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    p = filename;
    while *(*__ctype_b_loc()).offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
        || *p as ::core::ffi::c_int == '+' as i32
        || *p as ::core::ffi::c_int == '-' as i32
        || *p as ::core::ffi::c_int == '.' as i32
    {
        p = p.offset(1);
    }
    if *p as ::core::ffi::c_int == ':' as i32
        && p.offset_from(filename) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
        && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
        && *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
    {
        wrapper =
            php_stream_locate_url_wrapper(filename, &raw mut actual_path, STREAM_OPEN_FOR_INCLUDE);
        if wrapper == &raw mut php_plain_files_wrapper {
            resolved_path = tsrm_realpath_str(actual_path);
            if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
                return resolved_path;
            }
        }
        return ::core::ptr::null_mut::<zend_string>();
    }
    if *filename as ::core::ffi::c_int == '.' as i32
        && (*filename.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
            || *filename.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '.' as i32
                && *filename.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '/' as i32)
        || *filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
        || php_zend_type_core::ptr_is_absent(path.is_null())
        || *path == 0
    {
        return tsrm_realpath_str(filename);
    }
    ptr = path;
    while php_zend_type_core::ptr_is_present(ptr.is_null()) && php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int) {
        let mut is_stream_wrapper: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        p = ptr;
        while *(*__ctype_b_loc()).offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
            || *p as ::core::ffi::c_int == '+' as i32
            || *p as ::core::ffi::c_int == '-' as i32
            || *p as ::core::ffi::c_int == '.' as i32
        {
            p = p.offset(1);
        }
        if *p as ::core::ffi::c_int == ':' as i32
            && p.offset_from(ptr) as ::core::ffi::c_long > 1 as ::core::ffi::c_long
            && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
            && *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
        {
            if *p.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int != '.' as i32
                || *p.offset(-(2 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                    != '.' as i32
                || p.offset(-(2 as ::core::ffi::c_int as isize)) != ptr
            {
                p = p.offset(3 as ::core::ffi::c_int as isize);
                is_stream_wrapper = 1 as ::core::ffi::c_int;
            }
        }
        end = strchr(p, DEFAULT_DIR_SEPARATOR);
        if php_zend_type_core::ptr_is_present(end.is_null()) {
            if filename_length > (MAXPATHLEN - 2 as ::core::ffi::c_int) as size_t
                || end.offset_from(ptr) as ::core::ffi::c_long > MAXPATHLEN as ::core::ffi::c_long
                || ((end.offset_from(ptr) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as size_t)
                    .wrapping_add(filename_length)
                    .wrapping_add(1 as size_t)
                    >= MAXPATHLEN as size_t
            {
                ptr = end.offset(1 as ::core::ffi::c_int as isize);
                continue;
            } else {
                memcpy(
                    &raw mut trypath as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    ptr as *const ::core::ffi::c_void,
                    end.offset_from(ptr) as ::core::ffi::c_long as size_t,
                );
                trypath[end.offset_from(ptr) as ::core::ffi::c_long as usize] =
                    '/' as i32 as ::core::ffi::c_char;
                memcpy(
                    (&raw mut trypath as *mut ::core::ffi::c_char)
                        .offset(end.offset_from(ptr) as ::core::ffi::c_long as isize)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_void,
                    filename as *const ::core::ffi::c_void,
                    filename_length.wrapping_add(1 as size_t),
                );
                ptr = end.offset(1 as ::core::ffi::c_int as isize);
            }
        } else {
            let mut len: size_t = strlen(ptr);
            if filename_length > (MAXPATHLEN - 2 as ::core::ffi::c_int) as size_t
                || len > MAXPATHLEN as size_t
                || len
                    .wrapping_add(1 as size_t)
                    .wrapping_add(filename_length)
                    .wrapping_add(1 as size_t)
                    >= MAXPATHLEN as size_t
            {
                break;
            }
            memcpy(
                &raw mut trypath as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                ptr as *const ::core::ffi::c_void,
                len,
            );
            trypath[len as usize] = '/' as i32 as ::core::ffi::c_char;
            memcpy(
                (&raw mut trypath as *mut ::core::ffi::c_char)
                    .offset(len as isize)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                filename as *const ::core::ffi::c_void,
                filename_length.wrapping_add(1 as size_t),
            );
            ptr = ::core::ptr::null::<::core::ffi::c_char>();
        }
        actual_path = &raw mut trypath as *mut ::core::ffi::c_char;
        if php_zend_type_core::value_is_nonzero(is_stream_wrapper) {
            wrapper = php_stream_locate_url_wrapper(
                &raw mut trypath as *mut ::core::ffi::c_char,
                &raw mut actual_path,
                STREAM_OPEN_FOR_INCLUDE,
            );
            if php_zend_type_core::ptr_is_absent(wrapper.is_null()) {
                continue;
            }
            if wrapper != &raw mut php_plain_files_wrapper {
                if (*(*wrapper).wops).url_stat.is_some() {
                    let mut ssb: php_stream_statbuf = _php_stream_statbuf {
                        sb: stat {
                            st_dev: 0,
                            st_ino: 0,
                            st_nlink: 0,
                            st_mode: 0,
                            st_uid: 0,
                            st_gid: 0,
                            __pad0: 0,
                            st_rdev: 0,
                            st_size: 0,
                            st_blksize: 0,
                            st_blocks: 0,
                            st_atim: timespec {
                                tv_sec: 0,
                                tv_nsec: 0,
                            },
                            st_mtim: timespec {
                                tv_sec: 0,
                                tv_nsec: 0,
                            },
                            st_ctim: timespec {
                                tv_sec: 0,
                                tv_nsec: 0,
                            },
                            __glibc_reserved: [0; 3],
                        },
                    };
                    if SUCCESS as ::core::ffi::c_int
                        == (*(*wrapper).wops)
                            .url_stat
                            .expect("non-null function pointer")(
                            wrapper,
                            &raw mut trypath as *mut ::core::ffi::c_char,
                            PHP_STREAM_URL_STAT_QUIET,
                            &raw mut ssb,
                            ::core::ptr::null_mut::<php_stream_context>(),
                        )
                    {
                        return zend_string_init(
                            &raw mut trypath as *mut ::core::ffi::c_char,
                            strlen(&raw mut trypath as *mut ::core::ffi::c_char),
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                    }
                    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                        return ::core::ptr::null_mut::<zend_string>();
                    }
                }
                continue;
            }
        }
        resolved_path = tsrm_realpath_str(actual_path);
        if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
            return resolved_path;
        }
    }
    if php_zend_type_core::value_is_nonzero(zend_is_executing() as ::core::ffi::c_int) && {
        exec_filename = zend_get_executed_filename_ex();
        php_zend_type_core::ptr_is_present(exec_filename.is_null())
    } {
        let mut exec_fname: *const ::core::ffi::c_char =
            &raw mut (*exec_filename).val as *mut ::core::ffi::c_char;
        let mut exec_fname_length: size_t = (*exec_filename).len;
        while php_zend_type_core::value_is_positive(exec_fname_length) {
            exec_fname_length = exec_fname_length.wrapping_sub(1);
            if *exec_fname.offset(exec_fname_length as isize) as ::core::ffi::c_int == '/' as i32 {
                break;
            }
        }
        if php_zend_type_core::value_is_positive(exec_fname_length)
            && filename_length < (MAXPATHLEN - 2 as ::core::ffi::c_int) as size_t
            && exec_fname_length
                .wrapping_add(1 as size_t)
                .wrapping_add(filename_length)
                .wrapping_add(1 as size_t)
                < MAXPATHLEN as size_t
        {
            memcpy(
                &raw mut trypath as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                exec_fname as *const ::core::ffi::c_void,
                exec_fname_length.wrapping_add(1 as size_t),
            );
            memcpy(
                (&raw mut trypath as *mut ::core::ffi::c_char)
                    .offset(exec_fname_length as isize)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                filename as *const ::core::ffi::c_void,
                filename_length.wrapping_add(1 as size_t),
            );
            actual_path = &raw mut trypath as *mut ::core::ffi::c_char;
            p = &raw mut trypath as *mut ::core::ffi::c_char;
            while *(*__ctype_b_loc())
                .offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
                || *p as ::core::ffi::c_int == '+' as i32
                || *p as ::core::ffi::c_int == '-' as i32
                || *p as ::core::ffi::c_int == '.' as i32
            {
                p = p.offset(1);
            }
            if *p as ::core::ffi::c_int == ':' as i32
                && p.offset_from(&raw mut trypath as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long
                    > 1 as ::core::ffi::c_long
                && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
                && *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
            {
                wrapper = php_stream_locate_url_wrapper(
                    &raw mut trypath as *mut ::core::ffi::c_char,
                    &raw mut actual_path,
                    STREAM_OPEN_FOR_INCLUDE,
                );
                if php_zend_type_core::ptr_is_absent(wrapper.is_null()) {
                    return ::core::ptr::null_mut::<zend_string>();
                } else if wrapper != &raw mut php_plain_files_wrapper {
                    if (*(*wrapper).wops).url_stat.is_some() {
                        let mut ssb_0: php_stream_statbuf = _php_stream_statbuf {
                            sb: stat {
                                st_dev: 0,
                                st_ino: 0,
                                st_nlink: 0,
                                st_mode: 0,
                                st_uid: 0,
                                st_gid: 0,
                                __pad0: 0,
                                st_rdev: 0,
                                st_size: 0,
                                st_blksize: 0,
                                st_blocks: 0,
                                st_atim: timespec {
                                    tv_sec: 0,
                                    tv_nsec: 0,
                                },
                                st_mtim: timespec {
                                    tv_sec: 0,
                                    tv_nsec: 0,
                                },
                                st_ctim: timespec {
                                    tv_sec: 0,
                                    tv_nsec: 0,
                                },
                                __glibc_reserved: [0; 3],
                            },
                        };
                        if SUCCESS as ::core::ffi::c_int
                            == (*(*wrapper).wops)
                                .url_stat
                                .expect("non-null function pointer")(
                                wrapper,
                                &raw mut trypath as *mut ::core::ffi::c_char,
                                PHP_STREAM_URL_STAT_QUIET,
                                &raw mut ssb_0,
                                ::core::ptr::null_mut::<php_stream_context>(),
                            )
                        {
                            return zend_string_init(
                                &raw mut trypath as *mut ::core::ffi::c_char,
                                strlen(&raw mut trypath as *mut ::core::ffi::c_char),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                        }
                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                            return ::core::ptr::null_mut::<zend_string>();
                        }
                    }
                    return ::core::ptr::null_mut::<zend_string>();
                }
            }
            return tsrm_realpath_str(actual_path);
        }
    }
    return ::core::ptr::null_mut::<zend_string>();
}
#[no_mangle]
pub unsafe extern "C" fn php_fopen_with_path(
    mut filename: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut path: *const ::core::ffi::c_char,
    mut opened_path: *mut *mut zend_string,
) -> *mut FILE {
    let mut pathbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut trypath: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut filename_length: size_t = 0;
    let mut exec_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
        *opened_path = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_absent(filename.is_null()) {
        return ::core::ptr::null_mut::<FILE>();
    }
    filename_length = strlen(filename);
    if *filename as ::core::ffi::c_int == '.' as i32
        || *filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
        || (php_zend_type_core::ptr_is_absent(path.is_null()) || *path == 0)
    {
        return php_fopen_and_set_opened_path(filename, mode, opened_path);
    }
    if php_zend_type_core::value_is_nonzero(zend_is_executing() as ::core::ffi::c_int) && {
        exec_filename = zend_get_executed_filename_ex();
        php_zend_type_core::ptr_is_present(exec_filename.is_null())
    } {
        let mut exec_fname: *const ::core::ffi::c_char =
            &raw mut (*exec_filename).val as *mut ::core::ffi::c_char;
        let mut exec_fname_length: size_t = (*exec_filename).len;
        loop {
            exec_fname_length = exec_fname_length.wrapping_sub(1);
            if !(exec_fname_length < SIZE_MAX as size_t
                && !(*exec_fname.offset(exec_fname_length as isize) as ::core::ffi::c_int
                    == '/' as i32))
            {
                break;
            }
        }
        if php_zend_type_core::ptr_is_present(exec_fname.is_null())
            && *exec_fname.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '[' as i32
            || php_zend_type_core::value_is_nonpositive(exec_fname_length)
        {
            pathbuf = _estrdup(path);
        } else {
            let mut path_length: size_t = strlen(path);
            pathbuf = (if 0 != 0 {
                if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 8 as size_t
                {
                    _emalloc_8()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 16 as size_t
                {
                    _emalloc_16()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 24 as size_t
                {
                    _emalloc_24()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 32 as size_t
                {
                    _emalloc_32()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 40 as size_t
                {
                    _emalloc_40()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 48 as size_t
                {
                    _emalloc_48()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 56 as size_t
                {
                    _emalloc_56()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 64 as size_t
                {
                    _emalloc_64()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 80 as size_t
                {
                    _emalloc_80()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 96 as size_t
                {
                    _emalloc_96()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 112 as size_t
                {
                    _emalloc_112()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 128 as size_t
                {
                    _emalloc_128()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 160 as size_t
                {
                    _emalloc_160()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 192 as size_t
                {
                    _emalloc_192()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 224 as size_t
                {
                    _emalloc_224()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 256 as size_t
                {
                    _emalloc_256()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 320 as size_t
                {
                    _emalloc_320()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 384 as size_t
                {
                    _emalloc_384()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 448 as size_t
                {
                    _emalloc_448()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 512 as size_t
                {
                    _emalloc_512()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 640 as size_t
                {
                    _emalloc_640()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 768 as size_t
                {
                    _emalloc_768()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 896 as size_t
                {
                    _emalloc_896()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 1024 as size_t
                {
                    _emalloc_1024()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 1280 as size_t
                {
                    _emalloc_1280()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 1536 as size_t
                {
                    _emalloc_1536()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 1792 as size_t
                {
                    _emalloc_1792()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 2048 as size_t
                {
                    _emalloc_2048()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 2560 as size_t
                {
                    _emalloc_2560()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 3072 as size_t
                {
                    _emalloc_3072()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        exec_fname_length
                            .wrapping_add(path_length)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(1 as size_t),
                    )
                } else {
                    _emalloc_huge(
                        exec_fname_length
                            .wrapping_add(path_length)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(1 as size_t),
                    )
                }
            } else {
                _emalloc(
                    exec_fname_length
                        .wrapping_add(path_length)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(1 as size_t),
                )
            }) as *mut ::core::ffi::c_char;
            memcpy(
                pathbuf as *mut ::core::ffi::c_void,
                path as *const ::core::ffi::c_void,
                path_length,
            );
            *pathbuf.offset(path_length as isize) = DEFAULT_DIR_SEPARATOR as ::core::ffi::c_char;
            memcpy(
                pathbuf
                    .offset(path_length as isize)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                exec_fname as *const ::core::ffi::c_void,
                exec_fname_length,
            );
            *pathbuf.offset(
                path_length
                    .wrapping_add(exec_fname_length)
                    .wrapping_add(1 as size_t) as isize,
            ) = '\0' as i32 as ::core::ffi::c_char;
        }
    } else {
        pathbuf = _estrdup(path);
    }
    ptr = pathbuf;
    while php_zend_type_core::ptr_is_present(ptr.is_null()) && php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int) {
        end = strchr(ptr, DEFAULT_DIR_SEPARATOR);
        if php_zend_type_core::ptr_is_present(end.is_null()) {
            *end = '\0' as i32 as ::core::ffi::c_char;
            end = end.offset(1);
        }
        if ap_php_snprintf(
            &raw mut trypath as *mut ::core::ffi::c_char,
            MAXPATHLEN as size_t,
            b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
            ptr,
            filename,
        ) >= MAXPATHLEN
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"%s/%s path was truncated to %d\0" as *const u8 as *const ::core::ffi::c_char,
                ptr,
                filename,
                MAXPATHLEN,
            );
        }
        fp = php_fopen_and_set_opened_path(
            &raw mut trypath as *mut ::core::ffi::c_char,
            mode,
            opened_path,
        );
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _efree(pathbuf as *mut ::core::ffi::c_void);
            return fp;
        }
        ptr = end;
    }
    _efree(pathbuf as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<FILE>();
}
#[no_mangle]
pub unsafe extern "C" fn php_strip_url_passwd(
    mut url: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut url_start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_absent(url.is_null()) {
        return b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
    p = url;
    while *p != 0 {
        if *p as ::core::ffi::c_int == ':' as i32
            && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
            && *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
        {
            p = p.offset(3 as ::core::ffi::c_int as isize);
            url_start = p;
            while *p != 0 {
                if *p as ::core::ffi::c_int == '@' as i32 {
                    let mut i: ::core::ffi::c_int = 0;
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int && url_start < p {
                        *url_start = '.' as i32 as ::core::ffi::c_char;
                        i += 1;
                        url_start = url_start.offset(1);
                    }
                    while *p != 0 {
                        let fresh2 = url_start;
                        url_start = url_start.offset(1);
                        *fresh2 = *p;
                        p = p.offset(1);
                    }
                    *url_start = 0 as ::core::ffi::c_char;
                    break;
                } else {
                    p = p.offset(1);
                }
            }
            return url;
        }
        p = p.offset(1);
    }
    return url;
}
#[no_mangle]
pub unsafe extern "C" fn expand_filepath(
    mut filepath: *const ::core::ffi::c_char,
    mut real_path: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    return expand_filepath_ex(
        filepath,
        real_path,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn expand_filepath_ex(
    mut filepath: *const ::core::ffi::c_char,
    mut real_path: *mut ::core::ffi::c_char,
    mut relative_to: *const ::core::ffi::c_char,
    mut relative_to_len: size_t,
) -> *mut ::core::ffi::c_char {
    return expand_filepath_with_mode(
        filepath,
        real_path,
        relative_to,
        relative_to_len,
        CWD_FILEPATH,
    );
}
#[no_mangle]
pub unsafe extern "C" fn expand_filepath_with_mode(
    mut filepath: *const ::core::ffi::c_char,
    mut real_path: *mut ::core::ffi::c_char,
    mut relative_to: *const ::core::ffi::c_char,
    mut relative_to_len: size_t,
    mut realpath_mode: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        cwd_length: 0,
    };
    let mut cwd: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut copy_len: size_t = 0;
    let mut path_len: size_t = 0;
    if *filepath.offset(0 as ::core::ffi::c_int as isize) == 0 {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    path_len = strlen(filepath);
    if *filepath.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32 {
        cwd[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    } else {
        let mut iam: *const ::core::ffi::c_char = sapi_globals.request_info.path_translated;
        let mut result: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        if php_zend_type_core::ptr_is_present(relative_to.is_null()) {
            if relative_to_len
                > (MAXPATHLEN as ::core::ffi::c_uint).wrapping_sub(1 as ::core::ffi::c_uint)
                    as size_t
            {
                return ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            result = relative_to;
            memcpy(
                &raw mut cwd as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                relative_to as *const ::core::ffi::c_void,
                relative_to_len.wrapping_add(1 as size_t),
            );
        } else {
            result = getcwd(&raw mut cwd as *mut ::core::ffi::c_char, 4096 as size_t);
        }
        if php_zend_type_core::ptr_is_absent(result.is_null()) && iam != filepath {
            let mut fdtest: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
            fdtest = open(filepath, 0 as ::core::ffi::c_int);
            if fdtest != -(1 as ::core::ffi::c_int) {
                copy_len = if path_len > (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t {
                    (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t
                } else {
                    path_len
                };
                if php_zend_type_core::ptr_is_present(real_path.is_null()) {
                    memcpy(
                        real_path as *mut ::core::ffi::c_void,
                        filepath as *const ::core::ffi::c_void,
                        copy_len,
                    );
                    *real_path.offset(copy_len as isize) = '\0' as i32 as ::core::ffi::c_char;
                } else {
                    real_path = _estrndup(filepath, copy_len);
                }
                close(fdtest);
                return real_path;
            } else {
                cwd[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
            }
        } else if php_zend_type_core::ptr_is_absent(result.is_null()) {
            cwd[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        }
    }
    new_state.cwd = _estrdup(&raw mut cwd as *mut ::core::ffi::c_char);
    new_state.cwd_length = strlen(&raw mut cwd as *mut ::core::ffi::c_char);
    if virtual_file_ex(&raw mut new_state, filepath, None, realpath_mode) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(real_path.is_null()) {
        copy_len = if new_state.cwd_length > (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t {
            (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t
        } else {
            new_state.cwd_length
        };
        memcpy(
            real_path as *mut ::core::ffi::c_void,
            new_state.cwd as *const ::core::ffi::c_void,
            copy_len,
        );
        *real_path.offset(copy_len as isize) = '\0' as i32 as ::core::ffi::c_char;
    } else {
        real_path = _estrndup(new_state.cwd, new_state.cwd_length);
    }
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    return real_path;
}
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const DEFAULT_DIR_SEPARATOR: ::core::ffi::c_int = ':' as i32;
pub const CWD_EXPAND: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CWD_FILEPATH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 6981048012819159658;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 6981048012819159658;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        6981048012819159658 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_get_len(mut str: *mut smart_str) -> size_t {
    return if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        (*(*str).s).len
    } else {
        0 as size_t
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc((*str).s as *mut zend_string, (*(*str).s).len, persistent)
            as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string;
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const EPERM: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
