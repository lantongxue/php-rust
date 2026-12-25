// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct fpm_scoreboard_s {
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
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strtok(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn creat(__file: *const ::core::ffi::c_char, __mode: mode_t) -> ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn write(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ssize_t;
    fn geteuid() -> __uid_t;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_parse_ini_string(
        str: *const ::core::ffi::c_char,
        unbuffered_errors: bool,
        scanner_mode: ::core::ffi::c_int,
        ini_parser_cb: zend_ini_parser_cb_t,
        arg: *mut ::core::ffi::c_void,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_glob(
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: Option<
            unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                ::core::ffi::c_int,
            ) -> ::core::ffi::c_int,
        >,
        _: *mut php_glob_t,
    ) -> ::core::ffi::c_int;
    fn php_globfree(_: *mut php_glob_t);
    static mut fpm_globals: fpm_globals_s;
    fn fpm_worker_pool_alloc() -> *mut fpm_worker_pool_s;
    fn fpm_worker_pool_free(wp: *mut fpm_worker_pool_s);
    static mut fpm_worker_all_pools: *mut fpm_worker_pool_s;
    fn fpm_event_pre_init(mechanism: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fpm_event_mechanism_name() -> *const ::core::ffi::c_char;
    fn fpm_event_support_edge_trigger() -> ::core::ffi::c_int;
    fn fpm_stdio_open_error_log(reopen: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn fpm_stdio_save_original_stderr() -> ::core::ffi::c_int;
    static mut zend_known_strings: *mut *mut zend_string;
    fn fpm_cleanup_add(
        type_0: ::core::ffi::c_int,
        cleanup: Option<
            unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
        >,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn fpm_sockets_domain_from_address(
        addr: *mut ::core::ffi::c_char,
    ) -> fpm_address_domain;
    fn fpm_unix_test_config(wp: *mut fpm_worker_pool_s) -> bool;
    fn fpm_log_write(log_format: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fpm_log_open(reopen: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn zlog_set_level(new_value: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn zlog_set_limit(new_value: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn zlog_set_buffering(buffering: zlog_bool) -> ::core::ffi::c_int;
    fn zlog_get_level_name(log_level: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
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
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type mode_t = __mode_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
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
pub type intptr_t = isize;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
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
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
pub type zend_stat_t = stat;
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [::core::ffi::c_char; 256],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_glob_t {
    pub gl_pathc: size_t,
    pub gl_matchc: size_t,
    pub gl_offs: size_t,
    pub gl_flags: ::core::ffi::c_int,
    pub gl_pathv: *mut *mut ::core::ffi::c_char,
    pub gl_statv: *mut *mut zend_stat_t,
    pub gl_errfunc: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub gl_closedir: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub gl_readdir: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut dirent,
    >,
    pub gl_opendir: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_void,
    >,
    pub gl_lstat: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            *mut zend_stat_t,
        ) -> ::core::ffi::c_int,
    >,
    pub gl_stat: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            *mut zend_stat_t,
        ) -> ::core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_globals_s {
    pub parent_pid: pid_t,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub config: *mut ::core::ffi::c_char,
    pub prefix: *mut ::core::ffi::c_char,
    pub pid: *mut ::core::ffi::c_char,
    pub running_children: ::core::ffi::c_int,
    pub error_log_fd: ::core::ffi::c_int,
    pub log_level: ::core::ffi::c_int,
    pub listening_socket: ::core::ffi::c_int,
    pub max_requests: ::core::ffi::c_int,
    pub is_child: ::core::ffi::c_int,
    pub test_successful: ::core::ffi::c_int,
    pub heartbeat: ::core::ffi::c_int,
    pub run_as_root: ::core::ffi::c_int,
    pub force_stderr: ::core::ffi::c_int,
    pub send_config_pipe: [::core::ffi::c_int; 2],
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
pub struct fpm_global_config_s {
    pub pid_file: *mut ::core::ffi::c_char,
    pub error_log: *mut ::core::ffi::c_char,
    pub syslog_ident: *mut ::core::ffi::c_char,
    pub syslog_facility: ::core::ffi::c_int,
    pub log_level: ::core::ffi::c_int,
    pub log_limit: ::core::ffi::c_int,
    pub log_buffering: ::core::ffi::c_int,
    pub emergency_restart_threshold: ::core::ffi::c_int,
    pub emergency_restart_interval: ::core::ffi::c_int,
    pub process_control_timeout: ::core::ffi::c_int,
    pub process_max: ::core::ffi::c_int,
    pub process_priority: ::core::ffi::c_int,
    pub daemonize: ::core::ffi::c_int,
    pub rlimit_files: ::core::ffi::c_int,
    pub rlimit_core: ::core::ffi::c_int,
    pub events_mechanism: *mut ::core::ffi::c_char,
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
pub struct ini_value_parser_s {
    pub name: *mut ::core::ffi::c_char,
    pub parser: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut *mut ::core::ffi::c_void,
            intptr_t,
        ) -> *mut ::core::ffi::c_char,
    >,
    pub offset: intptr_t,
}
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const PM_STYLE_ONDEMAND: C2RustUnnamed_16 = 3;
pub const PM_STYLE_DYNAMIC: C2RustUnnamed_16 = 2;
pub const PM_STYLE_STATIC: C2RustUnnamed_16 = 1;
pub const FPM_CLEANUP_ALL: C2RustUnnamed_17 = -1;
pub const ZLOG_NOTICE: C2RustUnnamed_18 = 2;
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
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
pub const ZLOG_ERROR: C2RustUnnamed_18 = 4;
pub const ZLOG_WARNING: C2RustUnnamed_18 = 3;
pub const ZLOG_ALERT: C2RustUnnamed_18 = 5;
pub type zlog_bool = ::core::ffi::c_uchar;
pub const ZLOG_DEBUG: C2RustUnnamed_18 = 1;
pub type C2RustUnnamed_17 = ::core::ffi::c_int;
pub const FPM_CLEANUP_PARENT: C2RustUnnamed_17 = 14;
pub const FPM_CLEANUP_PARENT_EXEC: C2RustUnnamed_17 = 8;
pub const FPM_CLEANUP_PARENT_EXIT_MAIN: C2RustUnnamed_17 = 4;
pub const FPM_CLEANUP_PARENT_EXIT: C2RustUnnamed_17 = 2;
pub const FPM_CLEANUP_CHILD: C2RustUnnamed_17 = 1;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const O_WRONLY: ::core::ffi::c_int = 0o1 as ::core::ffi::c_int;
pub const O_CREAT: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
pub const O_APPEND: ::core::ffi::c_int = 0o2000 as ::core::ffi::c_int;
pub const S_IFMT: ::core::ffi::c_int = __S_IFMT;
pub const S_IFDIR: ::core::ffi::c_int = __S_IFDIR;
pub const S_IRUSR: ::core::ffi::c_int = __S_IREAD;
pub const S_IWUSR: ::core::ffi::c_int = __S_IWRITE;
pub const S_IRGRP: ::core::ffi::c_int = S_IRUSR >> 3 as ::core::ffi::c_int;
pub const S_IROTH: ::core::ffi::c_int = S_IRGRP >> 3 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
pub const ZEND_INI_PARSER_ENTRY: ::core::ffi::c_int = 1;
pub const ZEND_INI_PARSER_SECTION: ::core::ffi::c_int = 2;
pub const ZEND_INI_PARSER_POP_ENTRY: ::core::ffi::c_int = 3;
pub const LOG_KERN: ::core::ffi::c_int = (0 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_USER: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_MAIL: ::core::ffi::c_int = (2 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_DAEMON: ::core::ffi::c_int = (3 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_AUTH: ::core::ffi::c_int = (4 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_SYSLOG: ::core::ffi::c_int = (5 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_LPR: ::core::ffi::c_int = (6 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_NEWS: ::core::ffi::c_int = (7 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_UUCP: ::core::ffi::c_int = (8 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_CRON: ::core::ffi::c_int = (9 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_AUTHPRIV: ::core::ffi::c_int = (10 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_FTP: ::core::ffi::c_int = (11 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL0: ::core::ffi::c_int = (16 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL1: ::core::ffi::c_int = (17 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL2: ::core::ffi::c_int = (18 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL3: ::core::ffi::c_int = (19 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL4: ::core::ffi::c_int = (20 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL5: ::core::ffi::c_int = (21 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL6: ::core::ffi::c_int = (22 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL7: ::core::ffi::c_int = (23 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const PHP_GLOB_ERR: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHP_GLOB_MARK: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_GLOB_NOMATCH: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const ZEND_INI_SCANNER_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut fpm_global_config: fpm_global_config_s = fpm_global_config_s {
    pid_file: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    error_log: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    syslog_ident: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    syslog_facility: -(1 as ::core::ffi::c_int),
    log_level: 0,
    log_limit: ZLOG_DEFAULT_LIMIT,
    log_buffering: ZLOG_DEFAULT_BUFFERING,
    emergency_restart_threshold: 0,
    emergency_restart_interval: 0,
    process_control_timeout: 0,
    process_max: 0 as ::core::ffi::c_int,
    process_priority: 64 as ::core::ffi::c_int,
    daemonize: 1 as ::core::ffi::c_int,
    rlimit_files: 0,
    rlimit_core: 0,
    events_mechanism: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
};
static mut current_wp: *mut fpm_worker_pool_s = ::core::ptr::null::<fpm_worker_pool_s>()
    as *mut fpm_worker_pool_s;
static mut ini_recursion: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut ini_filename: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut ini_lineno: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut ini_include: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut ini_fpm_global_options: [ini_value_parser_s; 17] = [
    ini_value_parser_s {
        name: b"pid\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 0 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"error_log\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 8 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"syslog.ident\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 16 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"syslog.facility\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_syslog_facility
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 24 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"log_buffering\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_boolean
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 36 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"log_level\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_log_level
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 28 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"log_limit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 32 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"emergency_restart_threshold\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 40 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"emergency_restart_interval\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_time
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 44 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"process_control_timeout\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_time
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 48 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"process.max\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 52 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"process.priority\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 56 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"daemonize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_boolean
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 60 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"rlimit_files\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 64 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"rlimit_core\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_rlimit_core
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 68 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"events.mechanism\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 72 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        parser: None,
        offset: 0 as intptr_t,
    },
];
static mut ini_fpm_pool_options: [ini_value_parser_s; 39] = [
    ini_value_parser_s {
        name: b"prefix\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 8 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"user\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 16 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"group\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 24 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"listen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 32 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"listen.backlog\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 40 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"listen.owner\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 48 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"listen.group\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 56 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"listen.mode\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 64 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"listen.allowed_clients\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 72 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"process.priority\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 80 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"process.dumpable\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_boolean
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 84 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_pm
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 88 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm.max_children\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 92 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm.start_servers\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 96 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm.min_spare_servers\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 100 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm.max_spare_servers\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 104 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm.max_spawn_rate\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 108 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm.process_idle_timeout\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_time
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 112 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm.max_requests\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 116 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm.status_path\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 120 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"pm.status_listen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 128 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"ping.path\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 136 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"ping.response\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 144 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"access.log\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 152 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"access.format\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 160 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"slowlog\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 176 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"request_slowlog_timeout\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_time
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 184 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"request_slowlog_trace_depth\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 188 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"request_terminate_timeout\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_time
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 192 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"request_terminate_timeout_track_finished\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_boolean
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 196 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"rlimit_files\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_integer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 200 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"rlimit_core\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_rlimit_core
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 204 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"chroot\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 208 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"chdir\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 216 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"catch_workers_output\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_boolean
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 224 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"decorate_workers_output\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_boolean
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 228 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"clear_env\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_boolean
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 232 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: b"security.limit_extensions\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        parser: Some(
            fpm_conf_set_string
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                    intptr_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        offset: 240 as ::core::ffi::c_ulong as intptr_t,
    },
    ini_value_parser_s {
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        parser: None,
        offset: 0 as intptr_t,
    },
];
unsafe extern "C" fn fpm_conf_is_dir(
    mut path: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut sb: stat = stat {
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
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 3],
    };
    if stat(path, &raw mut sb) != 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    return (sb.st_mode & S_IFMT as __mode_t == S_IFDIR as __mode_t)
        as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_conf_expand_pool_name(
    mut value: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(value.is_null()) || php_zend_type_core::ptr_is_absent((*value).is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    while php_zend_type_core::ptr_is_present((*value).is_null())
        && {
            token = strstr(
                *value,
                b"$pool\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(token.is_null())
        }
    {
        let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut p2: *mut ::core::ffi::c_char = token
            .offset(
                strlen(b"$pool\0" as *const u8 as *const ::core::ffi::c_char) as isize,
            );
        if php_zend_type_core::ptr_is_absent(current_wp.is_null()) || php_zend_type_core::ptr_is_absent((*current_wp).config.is_null())
            || (*(*current_wp).config).name.is_null()
        {
            return -(1 as ::core::ffi::c_int);
        }
        *token.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
            as ::core::ffi::c_char;
        zend_spprintf(
            &raw mut buf,
            0 as size_t,
            b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
            *value,
            (*(*current_wp).config).name,
            p2,
        );
        free(*value as *mut ::core::ffi::c_void);
        *value = strdup(buf);
        _efree(buf as *mut ::core::ffi::c_void);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_conf_set_boolean(
    mut value: *mut zval,
    mut config: *mut *mut ::core::ffi::c_void,
    mut offset: intptr_t,
) -> *mut ::core::ffi::c_char {
    let mut val: *mut zend_string = (*value).value.str_0 as *mut zend_string;
    let mut value_y: bool = zend_string_equals_cstr(
        val,
        b"1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            val,
            b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            val,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            val,
            b"on\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0;
    let mut value_n: bool = php_zend_type_core::value_is_nonzero(value_y as ::core::ffi::c_int)
        || php_zend_type_core::value_is_zero((*val).len)
        || zend_string_equals_cstr(
            val,
            b"0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            val,
            b"no\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            val,
            b"none\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            val,
            b"false\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            val,
            b"off\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0;
    if !value_y && !value_n {
        return b"invalid boolean value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    *((*config as *mut ::core::ffi::c_char).offset(offset as isize)
        as *mut ::core::ffi::c_int) = if php_zend_type_core::value_is_nonzero(value_y as ::core::ffi::c_int) {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn fpm_conf_set_string(
    mut value: *mut zval,
    mut config: *mut *mut ::core::ffi::c_void,
    mut offset: intptr_t,
) -> *mut ::core::ffi::c_char {
    let mut config_val: *mut *mut ::core::ffi::c_char = (*config
        as *mut ::core::ffi::c_char)
        .offset(offset as isize) as *mut *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(config_val.is_null()) {
        return b"internal error: NULL value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present((*config_val).is_null()) {
        free(*config_val as *mut ::core::ffi::c_void);
    }
    *config_val = strdup(
        &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent((*config_val).is_null()) {
        return b"fpm_conf_set_string(): strdup() failed\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
    if fpm_conf_expand_pool_name(config_val) == -(1 as ::core::ffi::c_int) {
        return b"Can't use '$pool' when the pool is not defined\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn fpm_conf_set_integer(
    mut value: *mut zval,
    mut config: *mut *mut ::core::ffi::c_void,
    mut offset: intptr_t,
) -> *mut ::core::ffi::c_char {
    let mut val: *mut ::core::ffi::c_char = &raw mut (*(*value).value.str_0).val
        as *mut ::core::ffi::c_char;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    p = val;
    while *p != 0 {
        if !(p == val && *p as ::core::ffi::c_int == '-' as i32) {
            if (*p as ::core::ffi::c_int) < '0' as i32
                || *p as ::core::ffi::c_int > '9' as i32
            {
                return b"is not a valid number (greater or equal than zero)\0"
                    as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        }
        p = p.offset(1);
    }
    *((*config as *mut ::core::ffi::c_char).offset(offset as isize)
        as *mut ::core::ffi::c_int) = atoi(val);
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn fpm_conf_set_time(
    mut value: *mut zval,
    mut config: *mut *mut ::core::ffi::c_void,
    mut offset: intptr_t,
) -> *mut ::core::ffi::c_char {
    let mut val: *mut ::core::ffi::c_char = &raw mut (*(*value).value.str_0).val
        as *mut ::core::ffi::c_char;
    let mut len: ::core::ffi::c_int = strlen(val) as ::core::ffi::c_int;
    let mut suffix: ::core::ffi::c_char = 0;
    let mut seconds: ::core::ffi::c_int = 0;
    if php_zend_type_core::value_is_zero(len) {
        return b"invalid time value\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    suffix = *val.offset((len - 1 as ::core::ffi::c_int) as isize);
    let mut current_block_16: u64;
    match suffix as ::core::ffi::c_int {
        109 => {
            *val.offset((len - 1 as ::core::ffi::c_int) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            seconds = 60 as ::core::ffi::c_int * atoi(val);
            current_block_16 = 12039483399334584727;
        }
        104 => {
            *val.offset((len - 1 as ::core::ffi::c_int) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            seconds = 60 as ::core::ffi::c_int * 60 as ::core::ffi::c_int * atoi(val);
            current_block_16 = 12039483399334584727;
        }
        100 => {
            *val.offset((len - 1 as ::core::ffi::c_int) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            seconds = 24 as ::core::ffi::c_int * 60 as ::core::ffi::c_int
                * 60 as ::core::ffi::c_int * atoi(val);
            current_block_16 = 12039483399334584727;
        }
        115 => {
            *val.offset((len - 1 as ::core::ffi::c_int) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            suffix = '0' as i32 as ::core::ffi::c_char;
            current_block_16 = 3237205812265505598;
        }
        _ => {
            current_block_16 = 3237205812265505598;
        }
    }
    match current_block_16 {
        3237205812265505598 => {
            if (suffix as ::core::ffi::c_int) < '0' as i32
                || suffix as ::core::ffi::c_int > '9' as i32
            {
                return b"unknown suffix used in time value\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            }
            seconds = atoi(val);
        }
        _ => {}
    }
    *((*config as *mut ::core::ffi::c_char).offset(offset as isize)
        as *mut ::core::ffi::c_int) = seconds;
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn fpm_conf_set_log_level(
    mut value: *mut zval,
    mut config: *mut *mut ::core::ffi::c_void,
    mut offset: intptr_t,
) -> *mut ::core::ffi::c_char {
    let mut val: *mut zend_string = (*value).value.str_0 as *mut zend_string;
    let mut log_level: ::core::ffi::c_int = 0;
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"debug\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        log_level = ZLOG_DEBUG as ::core::ffi::c_int;
    } else if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"notice\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        log_level = ZLOG_NOTICE as ::core::ffi::c_int;
    } else if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"warning\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        || (*val).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*val).val as *mut ::core::ffi::c_char,
                (*val).len,
                b"warn\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
    {
        log_level = ZLOG_WARNING as ::core::ffi::c_int;
    } else if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        log_level = ZLOG_ERROR as ::core::ffi::c_int;
    } else if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"alert\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        log_level = ZLOG_ALERT as ::core::ffi::c_int;
    } else {
        return b"invalid value for 'log_level'\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char
    }
    *((*config as *mut ::core::ffi::c_char).offset(offset as isize)
        as *mut ::core::ffi::c_int) = log_level;
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn fpm_conf_set_syslog_facility(
    mut value: *mut zval,
    mut config: *mut *mut ::core::ffi::c_void,
    mut offset: intptr_t,
) -> *mut ::core::ffi::c_char {
    let mut val: *mut zend_string = (*value).value.str_0 as *mut zend_string;
    let mut conf: *mut ::core::ffi::c_int = (*config as *mut ::core::ffi::c_char)
        .offset(offset as isize) as *mut ::core::ffi::c_int;
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"AUTH\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_AUTH;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"AUTHPRIV\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_AUTHPRIV;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"CRON\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_CRON;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"DAEMON\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_DAEMON;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"FTP\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_FTP;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"KERN\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_KERN;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"LPR\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_LPR;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"MAIL\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_MAIL;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"NEWS\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_NEWS;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"SYSLOG\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_SYSLOG;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"USER\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_USER;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"UUCP\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_UUCP;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"LOCAL0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_LOCAL0;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"LOCAL1\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_LOCAL1;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"LOCAL2\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_LOCAL2;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"LOCAL3\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_LOCAL3;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"LOCAL4\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_LOCAL4;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"LOCAL5\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_LOCAL5;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"LOCAL6\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_LOCAL6;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"LOCAL7\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *conf = LOG_LOCAL7;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return b"invalid value\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
}
unsafe extern "C" fn fpm_conf_set_rlimit_core(
    mut value: *mut zval,
    mut config: *mut *mut ::core::ffi::c_void,
    mut offset: intptr_t,
) -> *mut ::core::ffi::c_char {
    let mut val: *mut zend_string = (*value).value.str_0 as *mut zend_string;
    let mut ptr: *mut ::core::ffi::c_int = (*config as *mut ::core::ffi::c_char)
        .offset(offset as isize) as *mut ::core::ffi::c_int;
    if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"unlimited\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        *ptr = -(1 as ::core::ffi::c_int);
    } else {
        let mut int_value: ::core::ffi::c_int = 0;
        let mut subconf: *mut ::core::ffi::c_void = &raw mut int_value
            as *mut ::core::ffi::c_void;
        let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        error = fpm_conf_set_integer(value, &raw mut subconf, 0 as intptr_t);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            return error;
        }
        if int_value < 0 as ::core::ffi::c_int {
            return b"must be greater than zero or 'unlimited'\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        *ptr = int_value;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn fpm_conf_set_pm(
    mut value: *mut zval,
    mut config: *mut *mut ::core::ffi::c_void,
    mut offset: intptr_t,
) -> *mut ::core::ffi::c_char {
    let mut val: *mut zend_string = (*value).value.str_0 as *mut zend_string;
    let mut c: *mut fpm_worker_pool_config_s = *config as *mut fpm_worker_pool_config_s;
    if (*val).len
        == (**zend_known_strings.offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize))
            .len
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            &raw mut (**zend_known_strings
                .offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
            (**zend_known_strings.offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize))
                .len,
        ) == 0
    {
        (*c).pm = PM_STYLE_STATIC as ::core::ffi::c_int;
    } else if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"dynamic\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*c).pm = PM_STYLE_DYNAMIC as ::core::ffi::c_int;
    } else if (*val).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*val).val as *mut ::core::ffi::c_char,
            (*val).len,
            b"ondemand\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*c).pm = PM_STYLE_ONDEMAND as ::core::ffi::c_int;
    } else {
        return b"invalid process manager (static, dynamic or ondemand)\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn fpm_conf_set_array(
    mut key: *mut zval,
    mut value: *mut zval,
    mut config: *mut *mut ::core::ffi::c_void,
    mut convert_to_bool: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut kv: *mut key_value_s = ::core::ptr::null_mut::<key_value_s>();
    let mut parent: *mut *mut *mut key_value_s = config as *mut *mut *mut key_value_s;
    let mut b: ::core::ffi::c_int = 0;
    let mut subconf: *mut ::core::ffi::c_void = &raw mut b as *mut ::core::ffi::c_void;
    kv = malloc(::core::mem::size_of::<key_value_s>() as size_t) as *mut key_value_s;
    if php_zend_type_core::ptr_is_absent(kv.is_null()) {
        return b"malloc() failed\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    memset(
        kv as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<key_value_s>() as size_t,
    );
    if php_zend_type_core::ptr_is_present(key.is_null()) {
        (*kv).key = strdup(
            &raw mut (*(*key).value.str_0).val as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent((*kv).key.is_null()) {
            free(kv as *mut ::core::ffi::c_void);
            return b"fpm_conf_set_array: strdup(key) failed\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
    }
    if php_zend_type_core::value_is_nonzero(convert_to_bool) {
        let mut err: *mut ::core::ffi::c_char = fpm_conf_set_boolean(
            value,
            &raw mut subconf,
            0 as intptr_t,
        );
        if php_zend_type_core::ptr_is_present(err.is_null()) {
            free((*kv).key as *mut ::core::ffi::c_void);
            free(kv as *mut ::core::ffi::c_void);
            return err;
        }
        (*kv).value = strdup(
            if php_zend_type_core::value_is_nonzero(b) {
                b"1\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"0\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        (*kv).value = strdup(
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
        );
        if fpm_conf_expand_pool_name(&raw mut (*kv).value) == -(1 as ::core::ffi::c_int)
        {
            free((*kv).key as *mut ::core::ffi::c_void);
            free(kv as *mut ::core::ffi::c_void);
            return b"Can't use '$pool' when the pool is not defined\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
    }
    if php_zend_type_core::ptr_is_absent((*kv).value.is_null()) {
        free((*kv).key as *mut ::core::ffi::c_void);
        free(kv as *mut ::core::ffi::c_void);
        return b"fpm_conf_set_array: strdup(value) failed\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
    (*kv).next = **parent;
    **parent = kv;
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn fpm_worker_pool_config_alloc() -> *mut ::core::ffi::c_void {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    wp = fpm_worker_pool_alloc();
    if php_zend_type_core::ptr_is_absent(wp.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    (*wp).config = malloc(::core::mem::size_of::<fpm_worker_pool_config_s>() as size_t)
        as *mut fpm_worker_pool_config_s;
    if php_zend_type_core::ptr_is_absent((*wp).config.is_null()) {
        fpm_worker_pool_free(wp);
        return ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    memset(
        (*wp).config as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<fpm_worker_pool_config_s>() as size_t,
    );
    (*(*wp).config).listen_backlog = FPM_BACKLOG_DEFAULT;
    (*(*wp).config).pm_max_spawn_rate = 32 as ::core::ffi::c_int;
    (*(*wp).config).pm_process_idle_timeout = 10 as ::core::ffi::c_int;
    (*(*wp).config).process_priority = 64 as ::core::ffi::c_int;
    (*(*wp).config).process_dumpable = 0 as ::core::ffi::c_int;
    (*(*wp).config).clear_env = 1 as ::core::ffi::c_int;
    (*(*wp).config).decorate_workers_output = 1 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(fpm_worker_all_pools.is_null()) {
        fpm_worker_all_pools = wp;
    } else {
        let mut tmp: *mut fpm_worker_pool_s = fpm_worker_all_pools;
        while php_zend_type_core::ptr_is_present(tmp.is_null()) {
            if php_zend_type_core::ptr_is_absent((*tmp).next.is_null()) {
                (*tmp).next = wp;
                break;
            } else {
                tmp = (*tmp).next;
            }
        }
    }
    current_wp = wp;
    return (*wp).config as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_worker_pool_config_free(
    mut wpc: *mut fpm_worker_pool_config_s,
) -> ::core::ffi::c_int {
    let mut kv: *mut key_value_s = ::core::ptr::null_mut::<key_value_s>();
    let mut kv_next: *mut key_value_s = ::core::ptr::null_mut::<key_value_s>();
    free((*wpc).name as *mut ::core::ffi::c_void);
    free((*wpc).prefix as *mut ::core::ffi::c_void);
    free((*wpc).user as *mut ::core::ffi::c_void);
    free((*wpc).group as *mut ::core::ffi::c_void);
    free((*wpc).listen_address as *mut ::core::ffi::c_void);
    free((*wpc).listen_owner as *mut ::core::ffi::c_void);
    free((*wpc).listen_group as *mut ::core::ffi::c_void);
    free((*wpc).listen_mode as *mut ::core::ffi::c_void);
    free((*wpc).listen_allowed_clients as *mut ::core::ffi::c_void);
    free((*wpc).pm_status_path as *mut ::core::ffi::c_void);
    free((*wpc).ping_path as *mut ::core::ffi::c_void);
    free((*wpc).ping_response as *mut ::core::ffi::c_void);
    free((*wpc).access_log as *mut ::core::ffi::c_void);
    free((*wpc).access_format as *mut ::core::ffi::c_void);
    free((*wpc).slowlog as *mut ::core::ffi::c_void);
    free((*wpc).chroot as *mut ::core::ffi::c_void);
    free((*wpc).chdir as *mut ::core::ffi::c_void);
    free((*wpc).security_limit_extensions as *mut ::core::ffi::c_void);
    kv = (*wpc).access_suppress_paths;
    while php_zend_type_core::ptr_is_present(kv.is_null()) {
        kv_next = (*kv).next;
        free((*kv).value as *mut ::core::ffi::c_void);
        free(kv as *mut ::core::ffi::c_void);
        kv = kv_next;
    }
    kv = (*wpc).php_values;
    while php_zend_type_core::ptr_is_present(kv.is_null()) {
        kv_next = (*kv).next;
        free((*kv).key as *mut ::core::ffi::c_void);
        free((*kv).value as *mut ::core::ffi::c_void);
        free(kv as *mut ::core::ffi::c_void);
        kv = kv_next;
    }
    kv = (*wpc).php_admin_values;
    while php_zend_type_core::ptr_is_present(kv.is_null()) {
        kv_next = (*kv).next;
        free((*kv).key as *mut ::core::ffi::c_void);
        free((*kv).value as *mut ::core::ffi::c_void);
        free(kv as *mut ::core::ffi::c_void);
        kv = kv_next;
    }
    kv = (*wpc).env;
    while php_zend_type_core::ptr_is_present(kv.is_null()) {
        kv_next = (*kv).next;
        free((*kv).key as *mut ::core::ffi::c_void);
        free((*kv).value as *mut ::core::ffi::c_void);
        free(kv as *mut ::core::ffi::c_void);
        kv = kv_next;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_conf_apply_kv_array_to_kv_array(
    mut src: *mut key_value_s,
    mut dest: *mut ::core::ffi::c_void,
) {
    let mut kv: *mut key_value_s = ::core::ptr::null_mut::<key_value_s>();
    kv = src;
    while php_zend_type_core::ptr_is_present(kv.is_null()) {
        let mut k: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut v: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _s: *const ::core::ffi::c_char = (*kv).key;
        let mut __z: *mut zval = &raw mut k;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        let mut _s_0: *const ::core::ffi::c_char = (*kv).value;
        let mut __z_0: *mut zval = &raw mut v;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s_0,
            strlen(_s_0),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        fpm_conf_set_array(
            &raw mut k,
            &raw mut v,
            &raw mut dest,
            0 as ::core::ffi::c_int,
        );
        kv = (*kv).next;
    }
}
unsafe extern "C" fn fpm_worker_pool_shared_status_alloc(
    mut shared_wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    let mut config: *mut fpm_worker_pool_config_s = ::core::ptr::null_mut::<
        fpm_worker_pool_config_s,
    >();
    let mut shared_config: *mut fpm_worker_pool_config_s = ::core::ptr::null_mut::<
        fpm_worker_pool_config_s,
    >();
    config = fpm_worker_pool_config_alloc() as *mut fpm_worker_pool_config_s;
    if php_zend_type_core::ptr_is_absent(config.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    shared_config = (*shared_wp).config;
    (*config).name = malloc(
        strlen((*shared_config).name)
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t),
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent((*config).name.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    strcpy((*config).name, (*shared_config).name);
    strcpy(
        (*config).name.offset(strlen((*shared_config).name) as isize),
        b"_status\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent((*shared_config).pm_status_path.is_null()) {
        (*shared_config).pm_status_path = strdup(
            b"/\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present((*shared_config).pm_status_listen.is_null())
        && {
            (*config).listen_address = strdup((*shared_config).pm_status_listen);
            php_zend_type_core::ptr_is_absent((*config).listen_address.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*shared_config).listen_allowed_clients.is_null())
        && {
            (*config).listen_allowed_clients = strdup(
                (*shared_config).listen_allowed_clients,
            );
            php_zend_type_core::ptr_is_absent((*config).listen_allowed_clients.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*shared_config).listen_group.is_null())
        && {
            (*config).listen_group = strdup((*shared_config).listen_group);
            php_zend_type_core::ptr_is_absent((*config).listen_group.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*shared_config).listen_owner.is_null())
        && {
            (*config).listen_owner = strdup((*shared_config).listen_owner);
            php_zend_type_core::ptr_is_absent((*config).listen_owner.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*shared_config).listen_mode.is_null())
        && {
            (*config).listen_mode = strdup((*shared_config).listen_mode);
            php_zend_type_core::ptr_is_absent((*config).listen_mode.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*shared_config).user.is_null())
        && {
            (*config).user = strdup((*shared_config).user);
            php_zend_type_core::ptr_is_absent((*config).user.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*shared_config).group.is_null())
        && {
            (*config).group = strdup((*shared_config).group);
            php_zend_type_core::ptr_is_absent((*config).group.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*shared_config).pm_status_path.is_null())
        && {
            (*config).pm_status_path = strdup((*shared_config).pm_status_path);
            php_zend_type_core::ptr_is_absent((*config).pm_status_path.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*shared_config).ping_path.is_null())
        && {
            (*config).ping_path = strdup((*shared_config).ping_path);
            php_zend_type_core::ptr_is_absent((*config).ping_path.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*shared_config).ping_response.is_null())
        && {
            (*config).ping_response = strdup((*shared_config).ping_response);
            php_zend_type_core::ptr_is_absent((*config).ping_response.is_null())
        }
    {
        return -(1 as ::core::ffi::c_int);
    }
    fpm_conf_apply_kv_array_to_kv_array(
        (*shared_config).php_values,
        (config as *mut ::core::ffi::c_char).offset(264 as ::core::ffi::c_ulong as isize)
            as *mut ::core::ffi::c_void,
    );
    fpm_conf_apply_kv_array_to_kv_array(
        (*shared_config).php_admin_values,
        (config as *mut ::core::ffi::c_char).offset(256 as ::core::ffi::c_ulong as isize)
            as *mut ::core::ffi::c_void,
    );
    (*config).pm = PM_STYLE_ONDEMAND as ::core::ffi::c_int;
    (*config).pm_max_children = 2 as ::core::ffi::c_int;
    (*current_wp).shared = shared_wp;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_evaluate_full_path(
    mut path: *mut *mut ::core::ffi::c_char,
    mut wp: *mut fpm_worker_pool_s,
    mut default_prefix: *mut ::core::ffi::c_char,
    mut expand: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut full_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(path.is_null()) || php_zend_type_core::ptr_is_absent((*path).is_null()) || **path as ::core::ffi::c_int == '/' as i32
    {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(wp.is_null()) && php_zend_type_core::ptr_is_present((*wp).config.is_null()) {
        prefix = (*(*wp).config).prefix;
    }
    if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
        prefix = fpm_globals.prefix;
    }
    if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
        prefix = (if php_zend_type_core::ptr_is_present(default_prefix.is_null()) {
            default_prefix as *const ::core::ffi::c_char
        } else {
            PHP_PREFIX.as_ptr()
        }) as *mut ::core::ffi::c_char;
    }
    if php_zend_type_core::value_is_nonzero(expand) {
        let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        tmp = strstr(*path, b"$prefix\0" as *const u8 as *const ::core::ffi::c_char);
        if php_zend_type_core::ptr_is_present(tmp.is_null()) {
            if tmp != *path {
                zlog_ex(
                    b"fpm_evaluate_full_path\0" as *const u8
                        as *const ::core::ffi::c_char,
                    808 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"'$prefix' must be use at the beginning of the value\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if strlen(*path)
                > strlen(b"$prefix\0" as *const u8 as *const ::core::ffi::c_char)
            {
                tmp = strdup(
                    (*path)
                        .offset(
                            strlen(
                                b"$prefix\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as isize,
                        ),
                );
                free(*path as *mut ::core::ffi::c_void);
                *path = tmp;
            } else {
                free(*path as *mut ::core::ffi::c_void);
                *path = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*path).is_null()) {
        zend_spprintf(
            &raw mut full_path,
            0 as size_t,
            b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
            prefix,
            *path,
        );
        free(*path as *mut ::core::ffi::c_void);
        *path = strdup(full_path);
        _efree(full_path as *mut ::core::ffi::c_void);
    } else {
        *path = strdup(prefix);
    }
    if **path as ::core::ffi::c_int != '/' as i32 && php_zend_type_core::ptr_is_present(wp.is_null())
        && php_zend_type_core::ptr_is_present((*wp).config.is_null())
    {
        return fpm_evaluate_full_path(
            path,
            ::core::ptr::null_mut::<fpm_worker_pool_s>(),
            default_prefix,
            expand,
        );
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_conf_process_all_pools() -> ::core::ffi::c_int {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut wp2: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    if php_zend_type_core::ptr_is_absent(fpm_worker_all_pools.is_null()) {
        zlog_ex(
            b"fpm_conf_process_all_pools\0" as *const u8 as *const ::core::ffi::c_char,
            844 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"No pool defined. at least one pool section must be specified in config file\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if !(*(*wp).config).prefix.is_null()
            && *(*(*wp).config).prefix as ::core::ffi::c_int != 0
        {
            fpm_evaluate_full_path(
                &raw mut (*(*wp).config).prefix,
                ::core::ptr::null_mut::<fpm_worker_pool_s>(),
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as ::core::ffi::c_int,
            );
            if fpm_conf_is_dir((*(*wp).config).prefix) == 0 {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    855 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the prefix '%s' does not exist or is not a directory\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).prefix,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if (*(*wp).config).user.is_null() && geteuid() == 0
            && php_zend_type_core::value_is_zero(fpm_globals.run_as_root)
        {
            zlog_ex(
                b"fpm_conf_process_all_pools\0" as *const u8
                    as *const ::core::ffi::c_char,
                862 as ::core::ffi::c_int,
                ZLOG_ALERT as ::core::ffi::c_int,
                b"[pool %s] 'user' directive has not been specified when running as a root without --allow-to-run-as-root\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if !(*(*wp).config).listen_address.is_null()
            && *(*(*wp).config).listen_address as ::core::ffi::c_int != 0
        {
            (*wp).listen_address_domain = fpm_sockets_domain_from_address(
                (*(*wp).config).listen_address,
            );
            if (*wp).listen_address_domain as ::core::ffi::c_uint
                == FPM_AF_UNIX as ::core::ffi::c_int as ::core::ffi::c_uint
                && *(*(*wp).config).listen_address as ::core::ffi::c_int != '/' as i32
            {
                fpm_evaluate_full_path(
                    &raw mut (*(*wp).config).listen_address,
                    wp,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                );
            }
        } else {
            zlog_ex(
                b"fpm_conf_process_all_pools\0" as *const u8
                    as *const ::core::ffi::c_char,
                874 as ::core::ffi::c_int,
                ZLOG_ALERT as ::core::ffi::c_int,
                b"[pool %s] no listen address have been defined!\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*(*wp).config).process_priority != 64 as ::core::ffi::c_int
            && ((*(*wp).config).process_priority < -(19 as ::core::ffi::c_int)
                || (*(*wp).config).process_priority > 20 as ::core::ffi::c_int)
        {
            zlog_ex(
                b"fpm_conf_process_all_pools\0" as *const u8
                    as *const ::core::ffi::c_char,
                879 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[pool %s] process.priority must be included into [-19,20]\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*(*wp).config).pm != PM_STYLE_STATIC as ::core::ffi::c_int
            && (*(*wp).config).pm != PM_STYLE_DYNAMIC as ::core::ffi::c_int
            && (*(*wp).config).pm != PM_STYLE_ONDEMAND as ::core::ffi::c_int
        {
            zlog_ex(
                b"fpm_conf_process_all_pools\0" as *const u8
                    as *const ::core::ffi::c_char,
                885 as ::core::ffi::c_int,
                ZLOG_ALERT as ::core::ffi::c_int,
                b"[pool %s] the process manager is missing (static, dynamic or ondemand)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*(*wp).config).pm_max_children < 1 as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_conf_process_all_pools\0" as *const u8
                    as *const ::core::ffi::c_char,
                891 as ::core::ffi::c_int,
                ZLOG_ALERT as ::core::ffi::c_int,
                b"[pool %s] pm.max_children must be a positive value\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*(*wp).config).pm == PM_STYLE_DYNAMIC as ::core::ffi::c_int {
            let mut config: *mut fpm_worker_pool_config_s = (*wp).config;
            if (*config).pm_min_spare_servers <= 0 as ::core::ffi::c_int {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    900 as ::core::ffi::c_int,
                    ZLOG_ALERT as ::core::ffi::c_int,
                    b"[pool %s] pm.min_spare_servers(%d) must be a positive value\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*config).pm_min_spare_servers,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*config).pm_max_spare_servers <= 0 as ::core::ffi::c_int {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    905 as ::core::ffi::c_int,
                    ZLOG_ALERT as ::core::ffi::c_int,
                    b"[pool %s] pm.max_spare_servers(%d) must be a positive value\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*config).pm_max_spare_servers,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*config).pm_min_spare_servers > (*config).pm_max_children
                || (*config).pm_max_spare_servers > (*config).pm_max_children
            {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    911 as ::core::ffi::c_int,
                    ZLOG_ALERT as ::core::ffi::c_int,
                    b"[pool %s] pm.min_spare_servers(%d) and pm.max_spare_servers(%d) cannot be greater than pm.max_children(%d)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*config).pm_min_spare_servers,
                    (*config).pm_max_spare_servers,
                    (*config).pm_max_children,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*config).pm_max_spare_servers < (*config).pm_min_spare_servers {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    916 as ::core::ffi::c_int,
                    ZLOG_ALERT as ::core::ffi::c_int,
                    b"[pool %s] pm.max_spare_servers(%d) must not be less than pm.min_spare_servers(%d)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*config).pm_max_spare_servers,
                    (*config).pm_min_spare_servers,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*config).pm_start_servers <= 0 as ::core::ffi::c_int {
                (*config).pm_start_servers = (*config).pm_min_spare_servers
                    + ((*config).pm_max_spare_servers - (*config).pm_min_spare_servers)
                        / 2 as ::core::ffi::c_int;
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    922 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"[pool %s] pm.start_servers is not set. It's been set to %d.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*config).pm_start_servers,
                );
            } else if (*config).pm_start_servers < (*config).pm_min_spare_servers
                || (*config).pm_start_servers > (*config).pm_max_spare_servers
            {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    925 as ::core::ffi::c_int,
                    ZLOG_ALERT as ::core::ffi::c_int,
                    b"[pool %s] pm.start_servers(%d) must not be less than pm.min_spare_servers(%d) and not greater than pm.max_spare_servers(%d)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*config).pm_start_servers,
                    (*config).pm_min_spare_servers,
                    (*config).pm_max_spare_servers,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*config).pm_max_spawn_rate < 1 as ::core::ffi::c_int {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    930 as ::core::ffi::c_int,
                    ZLOG_ALERT as ::core::ffi::c_int,
                    b"[pool %s] pm.max_spawn_rate must be a positive value\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                );
                return -(1 as ::core::ffi::c_int);
            }
        } else if (*(*wp).config).pm == PM_STYLE_ONDEMAND as ::core::ffi::c_int {
            let mut config_0: *mut fpm_worker_pool_config_s = (*wp).config;
            if fpm_event_support_edge_trigger() == 0 {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    937 as ::core::ffi::c_int,
                    ZLOG_ALERT as ::core::ffi::c_int,
                    b"[pool %s] ondemand process manager can ONLY be used when events.mechanism is either epoll (Linux) or kqueue (*BSD).\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*config_0).pm_process_idle_timeout < 1 as ::core::ffi::c_int {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    942 as ::core::ffi::c_int,
                    ZLOG_ALERT as ::core::ffi::c_int,
                    b"[pool %s] pm.process_idle_timeout(%ds) must be greater than 0s\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*config_0).pm_process_idle_timeout,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*config_0).listen_backlog < FPM_BACKLOG_DEFAULT {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    947 as ::core::ffi::c_int,
                    ZLOG_WARNING as ::core::ffi::c_int,
                    b"[pool %s] listen.backlog(%d) was too low for the ondemand process manager. I updated it for you to %d.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*config_0).listen_backlog,
                    -(1 as ::core::ffi::c_int),
                );
                (*config_0).listen_backlog = FPM_BACKLOG_DEFAULT;
            }
            (*config_0).pm_start_servers = 0 as ::core::ffi::c_int;
            (*config_0).pm_min_spare_servers = 0 as ::core::ffi::c_int;
            (*config_0).pm_max_spare_servers = 0 as ::core::ffi::c_int;
        }
        if !(*(*wp).config).pm_status_listen.is_null()
            && fpm_worker_pool_shared_status_alloc(wp) != 0
        {
            zlog_ex(
                b"fpm_conf_process_all_pools\0" as *const u8
                    as *const ::core::ffi::c_char,
                959 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[pool %s] failed to initialize a status listener pool\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).name,
            );
        }
        if !(*(*wp).config).pm_status_path.is_null()
            && *(*(*wp).config).pm_status_path as ::core::ffi::c_int != 0
        {
            let mut i: size_t = 0;
            let mut status: *mut ::core::ffi::c_char = (*(*wp).config).pm_status_path;
            if *status as ::core::ffi::c_int != '/' as i32 {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    967 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the status path '%s' must start with a '/'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    status,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*(*wp).config).pm_status_listen.is_null() && php_zend_type_core::ptr_is_absent((*wp).shared.is_null())
                && strlen(status) < 2 as size_t
            {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    972 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the status path '%s' is not long enough\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    status,
                );
                return -(1 as ::core::ffi::c_int);
            }
            i = 0 as size_t;
            while i < strlen(status) {
                if *(*__ctype_b_loc())
                    .offset(
                        *status.offset(i as isize) as ::core::ffi::c_uchar
                            as ::core::ffi::c_int as isize,
                    ) as ::core::ffi::c_int
                    & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int == 0
                    && *status.offset(i as isize) as ::core::ffi::c_int != '/' as i32
                    && *status.offset(i as isize) as ::core::ffi::c_int != '-' as i32
                    && *status.offset(i as isize) as ::core::ffi::c_int != '_' as i32
                    && *status.offset(i as isize) as ::core::ffi::c_int != '.' as i32
                    && *status.offset(i as isize) as ::core::ffi::c_int != '~' as i32
                {
                    zlog_ex(
                        b"fpm_conf_process_all_pools\0" as *const u8
                            as *const ::core::ffi::c_char,
                        978 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int,
                        b"[pool %s] the status path '%s' must contain only the following characters '[alphanum]/_-.~'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*(*wp).config).name,
                        status,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
                i = i.wrapping_add(1);
            }
        }
        if !(*(*wp).config).ping_path.is_null()
            && *(*(*wp).config).ping_path as ::core::ffi::c_int != 0
        {
            let mut ping: *mut ::core::ffi::c_char = (*(*wp).config).ping_path;
            let mut i_0: size_t = 0;
            if *ping as ::core::ffi::c_int != '/' as i32 {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    990 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the ping path '%s' must start with a '/'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    ping,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if strlen(ping) < 2 as size_t {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    995 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the ping path '%s' is not long enough\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    ping,
                );
                return -(1 as ::core::ffi::c_int);
            }
            i_0 = 0 as size_t;
            while i_0 < strlen(ping) {
                if *(*__ctype_b_loc())
                    .offset(
                        *ping.offset(i_0 as isize) as ::core::ffi::c_uchar
                            as ::core::ffi::c_int as isize,
                    ) as ::core::ffi::c_int
                    & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int == 0
                    && *ping.offset(i_0 as isize) as ::core::ffi::c_int != '/' as i32
                    && *ping.offset(i_0 as isize) as ::core::ffi::c_int != '-' as i32
                    && *ping.offset(i_0 as isize) as ::core::ffi::c_int != '_' as i32
                    && *ping.offset(i_0 as isize) as ::core::ffi::c_int != '.' as i32
                    && *ping.offset(i_0 as isize) as ::core::ffi::c_int != '~' as i32
                {
                    zlog_ex(
                        b"fpm_conf_process_all_pools\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1001 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int,
                        b"[pool %s] the ping path '%s' must contain only the following characters '[alphanum]/_-.~'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*(*wp).config).name,
                        ping,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
                i_0 = i_0.wrapping_add(1);
            }
            if (*(*wp).config).ping_response.is_null() {
                (*(*wp).config).ping_response = strdup(
                    b"pong\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if strlen((*(*wp).config).ping_response) < 1 as size_t {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1010 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the ping response page '%s' is not long enough\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).ping_response,
                );
                return -(1 as ::core::ffi::c_int);
            }
        } else if !(*(*wp).config).ping_response.is_null() {
            free((*(*wp).config).ping_response as *mut ::core::ffi::c_void);
            (*(*wp).config).ping_response = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
        }
        if !(*(*wp).config).access_log.is_null()
            && *(*(*wp).config).access_log as ::core::ffi::c_int != 0
        {
            fpm_evaluate_full_path(
                &raw mut (*(*wp).config).access_log,
                wp,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as ::core::ffi::c_int,
            );
            if (*(*wp).config).access_format.is_null() {
                (*(*wp).config).access_format = strdup(
                    b"%R - %u %t \"%m %r\" %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
        if (*(*wp).config).request_terminate_timeout != 0 {
            fpm_globals.heartbeat = if php_zend_type_core::value_is_nonzero(fpm_globals.heartbeat) {
                if fpm_globals.heartbeat
                    < (*(*wp).config).request_terminate_timeout
                        * 1000 as ::core::ffi::c_int / 3 as ::core::ffi::c_int
                {
                    fpm_globals.heartbeat
                } else {
                    (*(*wp).config).request_terminate_timeout
                        * 1000 as ::core::ffi::c_int / 3 as ::core::ffi::c_int
                }
            } else {
                (*(*wp).config).request_terminate_timeout * 1000 as ::core::ffi::c_int
                    / 3 as ::core::ffi::c_int
            };
        }
        if !(*(*wp).config).slowlog.is_null()
            && *(*(*wp).config).slowlog as ::core::ffi::c_int != 0
        {
            fpm_evaluate_full_path(
                &raw mut (*(*wp).config).slowlog,
                wp,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as ::core::ffi::c_int,
            );
        }
        if (*(*wp).config).request_slowlog_timeout != 0 {
            if !(!(*(*wp).config).slowlog.is_null()
                && *(*(*wp).config).slowlog as ::core::ffi::c_int != 0)
            {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1042 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] 'slowlog' must be specified for use with 'request_slowlog_timeout'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if !(*(*wp).config).slowlog.is_null()
                && *(*(*wp).config).slowlog as ::core::ffi::c_int != 0
            {
                let mut fd: ::core::ffi::c_int = 0;
                fd = open(
                    (*(*wp).config).slowlog,
                    O_WRONLY | O_APPEND | O_CREAT,
                    S_IRUSR | S_IWUSR,
                );
                if 0 as ::core::ffi::c_int > fd {
                    zlog_ex(
                        b"fpm_conf_process_all_pools\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1062 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                        b"Unable to create or open slowlog(%s)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*(*wp).config).slowlog,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
                close(fd);
            }
            fpm_globals.heartbeat = if php_zend_type_core::value_is_nonzero(fpm_globals.heartbeat) {
                if fpm_globals.heartbeat
                    < (*(*wp).config).request_slowlog_timeout
                        * 1000 as ::core::ffi::c_int / 3 as ::core::ffi::c_int
                {
                    fpm_globals.heartbeat
                } else {
                    (*(*wp).config).request_slowlog_timeout * 1000 as ::core::ffi::c_int
                        / 3 as ::core::ffi::c_int
                }
            } else {
                (*(*wp).config).request_slowlog_timeout * 1000 as ::core::ffi::c_int
                    / 3 as ::core::ffi::c_int
            };
            if (*(*wp).config).request_terminate_timeout != 0
                && (*(*wp).config).request_slowlog_timeout
                    > (*(*wp).config).request_terminate_timeout
            {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1071 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] 'request_slowlog_timeout' (%d) can't be greater than 'request_terminate_timeout' (%d)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).request_slowlog_timeout,
                    (*(*wp).config).request_terminate_timeout,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if (*(*wp).config).request_slowlog_trace_depth != 0 {
            if !(!(*(*wp).config).slowlog.is_null()
                && *(*(*wp).config).slowlog as ::core::ffi::c_int != 0)
            {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1080 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] 'slowlog' must be specified for use with 'request_slowlog_trace_depth'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if (*(*wp).config).request_slowlog_trace_depth <= 0 as ::core::ffi::c_int {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1093 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] 'request_slowlog_trace_depth' (%d) must be a positive value\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).request_slowlog_trace_depth,
                );
                return -(1 as ::core::ffi::c_int);
            }
        } else {
            (*(*wp).config).request_slowlog_trace_depth = 20 as ::core::ffi::c_int;
        }
        if !(*(*wp).config).chroot.is_null()
            && *(*(*wp).config).chroot as ::core::ffi::c_int != 0
        {
            fpm_evaluate_full_path(
                &raw mut (*(*wp).config).chroot,
                wp,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                1 as ::core::ffi::c_int,
            );
            if *(*(*wp).config).chroot as ::core::ffi::c_int != '/' as i32 {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1106 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the chroot path '%s' must start with a '/'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).chroot,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if fpm_conf_is_dir((*(*wp).config).chroot) == 0 {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1111 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the chroot path '%s' does not exist or is not a directory\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).chroot,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if !(*(*wp).config).chdir.is_null()
            && *(*(*wp).config).chdir as ::core::ffi::c_int != 0
        {
            fpm_evaluate_full_path(
                &raw mut (*(*wp).config).chdir,
                wp,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as ::core::ffi::c_int,
            );
            if *(*(*wp).config).chdir as ::core::ffi::c_int != '/' as i32 {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1122 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the chdir path '%s' must start with a '/'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).chdir,
                );
                return -(1 as ::core::ffi::c_int);
            }
            if !(*(*wp).config).chroot.is_null() {
                let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                zend_spprintf(
                    &raw mut buf,
                    0 as size_t,
                    b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).chroot,
                    (*(*wp).config).chdir,
                );
                if fpm_conf_is_dir(buf) == 0 {
                    zlog_ex(
                        b"fpm_conf_process_all_pools\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1132 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int,
                        b"[pool %s] the chdir path '%s' within the chroot path '%s' ('%s') does not exist or is not a directory\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*(*wp).config).name,
                        (*(*wp).config).chdir,
                        (*(*wp).config).chroot,
                        buf,
                    );
                    _efree(buf as *mut ::core::ffi::c_void);
                    return -(1 as ::core::ffi::c_int);
                }
                _efree(buf as *mut ::core::ffi::c_void);
            } else if fpm_conf_is_dir((*(*wp).config).chdir) == 0 {
                zlog_ex(
                    b"fpm_conf_process_all_pools\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1140 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] the chdir path '%s' does not exist or is not a directory\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).chdir,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if (*(*wp).config).security_limit_extensions.is_null() {
            (*(*wp).config).security_limit_extensions = strdup(
                b".php .phar\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if *(*(*wp).config).security_limit_extensions != 0 {
            let mut nb_ext: ::core::ffi::c_int = 0;
            let mut ext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut security_limit_extensions: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut limit_extensions: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            security_limit_extensions = strdup(
                (*(*wp).config).security_limit_extensions,
            );
            limit_extensions = security_limit_extensions;
            nb_ext = 0 as ::core::ffi::c_int;
            while !strtok(
                    limit_extensions,
                    b" \t\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
            {
                limit_extensions = ::core::ptr::null_mut::<::core::ffi::c_char>();
                nb_ext += 1;
            }
            free(security_limit_extensions as *mut ::core::ffi::c_void);
            if nb_ext > 0 as ::core::ffi::c_int {
                (*wp).limit_extensions = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                        .wrapping_mul((nb_ext + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent((*wp).limit_extensions.is_null()) {
                    zlog_ex(
                        b"fpm_conf_process_all_pools\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1176 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int,
                        b"[pool %s] unable to malloc extensions array\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*(*wp).config).name,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
                security_limit_extensions = strdup(
                    (*(*wp).config).security_limit_extensions,
                );
                limit_extensions = security_limit_extensions;
                nb_ext = 0 as ::core::ffi::c_int;
                loop {
                    ext = strtok(
                        limit_extensions,
                        b" \t\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if php_zend_type_core::ptr_is_absent(ext.is_null()) {
                        break;
                    }
                    limit_extensions = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    let fresh0 = nb_ext;
                    nb_ext = nb_ext + 1;
                    let ref mut fresh1 = *(*wp).limit_extensions.offset(fresh0 as isize);
                    *fresh1 = strdup(ext);
                }
                let ref mut fresh2 = *(*wp).limit_extensions.offset(nb_ext as isize);
                *fresh2 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                free(security_limit_extensions as *mut ::core::ffi::c_void);
            }
        }
        if (*(*wp).config).chroot.is_null() {
            let mut kv: *mut key_value_s = ::core::ptr::null_mut::<key_value_s>();
            static mut options: [*const ::core::ffi::c_char; 15] = [
                b"error_log\0" as *const u8 as *const ::core::ffi::c_char,
                b"extension_dir\0" as *const u8 as *const ::core::ffi::c_char,
                b"sendmail_path\0" as *const u8 as *const ::core::ffi::c_char,
                b"session.cookie_path\0" as *const u8 as *const ::core::ffi::c_char,
                b"session_pgsql.sem_file_name\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"soap.wsdl_cache_dir\0" as *const u8 as *const ::core::ffi::c_char,
                b"uploadprogress.file.filename_template\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"xdebug.output_dir\0" as *const u8 as *const ::core::ffi::c_char,
                b"xdebug.profiler_output_dir\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"xdebug.trace_output_dir\0" as *const u8 as *const ::core::ffi::c_char,
                b"xmms.path\0" as *const u8 as *const ::core::ffi::c_char,
                b"axis2.client_home\0" as *const u8 as *const ::core::ffi::c_char,
                b"blenc.key_file\0" as *const u8 as *const ::core::ffi::c_char,
                b"coin_acceptor.device\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ];
            kv = (*(*wp).config).php_values;
            while php_zend_type_core::ptr_is_present(kv.is_null()) {
                let mut p: *const *const ::core::ffi::c_char = &raw const options
                    as *const *const ::core::ffi::c_char;
                while php_zend_type_core::ptr_is_present((*p).is_null()) {
                    if strcasecmp((*kv).key, *p) == 0 {
                        fpm_evaluate_full_path(
                            &raw mut (*kv).value,
                            wp,
                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            0 as ::core::ffi::c_int,
                        );
                    }
                    p = p.offset(1);
                }
                kv = (*kv).next;
            }
            kv = (*(*wp).config).php_admin_values;
            while php_zend_type_core::ptr_is_present(kv.is_null()) {
                if !(strcasecmp(
                    (*kv).key,
                    b"error_log\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0
                    && strcasecmp(
                        (*kv).value,
                        b"syslog\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0)
                {
                    let mut p_0: *const *const ::core::ffi::c_char = &raw const options
                        as *const *const ::core::ffi::c_char;
                    while php_zend_type_core::ptr_is_present((*p_0).is_null()) {
                        if strcasecmp((*kv).key, *p_0) == 0 {
                            fpm_evaluate_full_path(
                                &raw mut (*kv).value,
                                wp,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                0 as ::core::ffi::c_int,
                            );
                        }
                        p_0 = p_0.offset(1);
                    }
                }
                kv = (*kv).next;
            }
        }
        wp = (*wp).next;
    }
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        wp2 = fpm_worker_all_pools;
        while php_zend_type_core::ptr_is_present(wp2.is_null()) {
            if !(wp == wp2) {
                if !(*(*wp).config).listen_address.is_null()
                    && *(*(*wp).config).listen_address as ::core::ffi::c_int != 0
                    && !(*(*wp2).config).listen_address.is_null()
                    && *(*(*wp2).config).listen_address as ::core::ffi::c_int != 0
                    && strcmp(
                        (*(*wp).config).listen_address,
                        (*(*wp2).config).listen_address,
                    ) == 0
                {
                    zlog_ex(
                        b"fpm_conf_process_all_pools\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1230 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int,
                        b"[pool %s] unable to set listen address as it's already used in another pool '%s'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*(*wp2).config).name,
                        (*(*wp).config).name,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
            }
            wp2 = (*wp2).next;
        }
        wp = (*wp).next;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_conf_unlink_pid() -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(fpm_global_config.pid_file.is_null()) {
        if 0 as ::core::ffi::c_int > unlink(fpm_global_config.pid_file) {
            zlog_ex(
                b"fpm_conf_unlink_pid\0" as *const u8 as *const ::core::ffi::c_char,
                1242 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"Unable to remove the PID file (%s).\0" as *const u8
                    as *const ::core::ffi::c_char,
                fpm_global_config.pid_file,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_conf_write_pid() -> ::core::ffi::c_int {
    let mut fd: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present(fpm_global_config.pid_file.is_null()) {
        let mut buf: [::core::ffi::c_char; 64] = [0; 64];
        let mut len: ::core::ffi::c_int = 0;
        unlink(fpm_global_config.pid_file);
        fd = creat(
            fpm_global_config.pid_file,
            (S_IRUSR | S_IWUSR | S_IRGRP | S_IROTH) as mode_t,
        );
        if fd < 0 as ::core::ffi::c_int {
            zlog_ex(
                b"fpm_conf_write_pid\0" as *const u8 as *const ::core::ffi::c_char,
                1261 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"Unable to create the PID file (%s).\0" as *const u8
                    as *const ::core::ffi::c_char,
                fpm_global_config.pid_file,
            );
            return -(1 as ::core::ffi::c_int);
        }
        len = ap_php_snprintf(
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            fpm_globals.parent_pid,
        );
        if len as ssize_t
            != write(
                fd,
                &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                len as size_t,
            )
        {
            zlog_ex(
                b"fpm_conf_write_pid\0" as *const u8 as *const ::core::ffi::c_char,
                1268 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"Unable to write to the PID file.\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            close(fd);
            return -(1 as ::core::ffi::c_int);
        }
        close(fd);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_conf_post_process(
    mut force_daemon: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    if php_zend_type_core::ptr_is_present(fpm_global_config.pid_file.is_null()) {
        fpm_evaluate_full_path(
            &raw mut fpm_global_config.pid_file,
            ::core::ptr::null_mut::<fpm_worker_pool_s>(),
            PHP_LOCALSTATEDIR.as_ptr() as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
    }
    if force_daemon >= 0 as ::core::ffi::c_int {
        fpm_global_config.daemonize = force_daemon;
    }
    fpm_globals.log_level = fpm_global_config.log_level;
    zlog_set_level(fpm_globals.log_level);
    if fpm_global_config.log_limit < ZLOG_MIN_LIMIT {
        zlog_ex(
            b"fpm_conf_post_process\0" as *const u8 as *const ::core::ffi::c_char,
            1293 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"log_limit must be greater than %d\0" as *const u8
                as *const ::core::ffi::c_char,
            512 as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int);
    }
    zlog_set_limit(fpm_global_config.log_limit);
    zlog_set_buffering(fpm_global_config.log_buffering as zlog_bool);
    if fpm_global_config.process_max < 0 as ::core::ffi::c_int {
        zlog_ex(
            b"fpm_conf_post_process\0" as *const u8 as *const ::core::ffi::c_char,
            1300 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"process_max can't be negative\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if fpm_global_config.process_priority != 64 as ::core::ffi::c_int
        && (fpm_global_config.process_priority < -(19 as ::core::ffi::c_int)
            || fpm_global_config.process_priority > 20 as ::core::ffi::c_int)
    {
        zlog_ex(
            b"fpm_conf_post_process\0" as *const u8 as *const ::core::ffi::c_char,
            1305 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"process.priority must be included into [-19,20]\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_absent(fpm_global_config.error_log.is_null()) {
        fpm_global_config.error_log = strdup(
            b"log/php-fpm.log\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent(fpm_global_config.syslog_ident.is_null()) {
        fpm_global_config.syslog_ident = strdup(
            b"php-fpm\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if fpm_global_config.syslog_facility < 0 as ::core::ffi::c_int {
        fpm_global_config.syslog_facility = LOG_DAEMON;
    }
    if strcasecmp(
        fpm_global_config.error_log,
        b"syslog\0" as *const u8 as *const ::core::ffi::c_char,
    ) != 0 as ::core::ffi::c_int
    {
        fpm_evaluate_full_path(
            &raw mut fpm_global_config.error_log,
            ::core::ptr::null_mut::<fpm_worker_pool_s>(),
            PHP_LOCALSTATEDIR.as_ptr() as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
    }
    if php_zend_type_core::value_is_zero(fpm_global_config.daemonize)
        && 0 as ::core::ffi::c_int > fpm_stdio_save_original_stderr()
    {
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int > fpm_stdio_open_error_log(0 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int > fpm_event_pre_init(fpm_global_config.events_mechanism) {
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int > fpm_conf_process_all_pools() {
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int > fpm_log_open(0 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if !((*(*wp).config).access_log.is_null() || *(*(*wp).config).access_log == 0) {
            if 0 as ::core::ffi::c_int > fpm_log_write((*(*wp).config).access_format) {
                zlog_ex(
                    b"fpm_conf_post_process\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1359 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[pool %s] wrong format for access.format '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).name,
                    (*(*wp).config).access_format,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        wp = (*wp).next;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_conf_cleanup(
    mut which: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    free(fpm_global_config.pid_file as *mut ::core::ffi::c_void);
    free(fpm_global_config.error_log as *mut ::core::ffi::c_void);
    free(fpm_global_config.events_mechanism as *mut ::core::ffi::c_void);
    fpm_global_config.pid_file = ::core::ptr::null_mut::<::core::ffi::c_char>();
    fpm_global_config.error_log = ::core::ptr::null_mut::<::core::ffi::c_char>();
    fpm_global_config.log_limit = ZLOG_DEFAULT_LIMIT;
    free(fpm_global_config.syslog_ident as *mut ::core::ffi::c_void);
    fpm_global_config.syslog_ident = ::core::ptr::null_mut::<::core::ffi::c_char>();
    free(fpm_globals.config as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn fpm_conf_ini_parser_include(
    mut inc: *mut ::core::ffi::c_char,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut error: *mut ::core::ffi::c_int = arg as *mut ::core::ffi::c_int;
    let mut g: php_glob_t = php_glob_t {
        gl_pathc: 0,
        gl_matchc: 0,
        gl_offs: 0,
        gl_flags: 0,
        gl_pathv: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        gl_statv: ::core::ptr::null_mut::<*mut zend_stat_t>(),
        gl_errfunc: None,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let mut i: size_t = 0;
    if php_zend_type_core::ptr_is_absent(inc.is_null()) || php_zend_type_core::ptr_is_absent(arg.is_null()) {
        return;
    }
    if *error != 0 {
        return;
    }
    let mut filename: *const ::core::ffi::c_char = ini_filename;
    g.gl_offs = 0 as size_t;
    i = php_glob(inc, PHP_GLOB_ERR | PHP_GLOB_MARK, None, &raw mut g) as size_t;
    if php_zend_type_core::value_is_nonzero(i) {
        if i == PHP_GLOB_NOMATCH as size_t {
            zlog_ex(
                b"fpm_conf_ini_parser_include\0" as *const u8
                    as *const ::core::ffi::c_char,
                1400 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"Nothing matches the include pattern '%s' from %s at line %d.\0"
                    as *const u8 as *const ::core::ffi::c_char,
                inc,
                filename,
                ini_lineno,
            );
            return;
        }
        zlog_ex(
            b"fpm_conf_ini_parser_include\0" as *const u8 as *const ::core::ffi::c_char,
            1404 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"Unable to globalize '%s' (ret=%zd) from %s at line %d.\0" as *const u8
                as *const ::core::ffi::c_char,
            inc,
            i,
            filename,
            ini_lineno,
        );
        *error = 1 as ::core::ffi::c_int;
        return;
    }
    i = 0 as size_t;
    while i < g.gl_pathc {
        let mut len: size_t = strlen(*g.gl_pathv.offset(i as isize));
        if !(len < 1 as size_t) {
            if !(*(*g.gl_pathv.offset(i as isize))
                .offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '/' as i32)
            {
                if 0 as ::core::ffi::c_int
                    > fpm_conf_load_ini_file(*g.gl_pathv.offset(i as isize))
                {
                    zlog_ex(
                        b"fpm_conf_ini_parser_include\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1414 as ::core::ffi::c_int,
                        ZLOG_ERROR as ::core::ffi::c_int,
                        b"Unable to include %s from %s at line %d\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *g.gl_pathv.offset(i as isize),
                        filename,
                        ini_lineno,
                    );
                    *error = 1 as ::core::ffi::c_int;
                    return;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    php_globfree(&raw mut g);
}
unsafe extern "C" fn fpm_conf_ini_parser_section(
    mut section: *mut zval,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut config: *mut fpm_worker_pool_config_s = ::core::ptr::null_mut::<
        fpm_worker_pool_config_s,
    >();
    let mut error: *mut ::core::ffi::c_int = arg as *mut ::core::ffi::c_int;
    if (*(*section).value.str_0).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*(*section).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*section).value.str_0).len,
            b"global\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        current_wp = ::core::ptr::null_mut::<fpm_worker_pool_s>();
        return;
    }
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if php_zend_type_core::ptr_is_present((*wp).config.is_null()) {
            if !(*(*wp).config).name.is_null() {
                if strcasecmp(
                    (*(*wp).config).name,
                    &raw mut (*(*section).value.str_0).val as *mut ::core::ffi::c_char,
                ) == 0
                {
                    current_wp = wp;
                    return;
                }
            }
        }
        wp = (*wp).next;
    }
    config = fpm_worker_pool_config_alloc() as *mut fpm_worker_pool_config_s;
    if php_zend_type_core::ptr_is_absent(current_wp.is_null()) || php_zend_type_core::ptr_is_absent(config.is_null()) {
        zlog_ex(
            b"fpm_conf_ini_parser_section\0" as *const u8 as *const ::core::ffi::c_char,
            1449 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[%s:%d] Unable to alloc a new WorkerPool for worker '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            ini_filename,
            ini_lineno,
            &raw mut (*(*section).value.str_0).val as *mut ::core::ffi::c_char,
        );
        *error = 1 as ::core::ffi::c_int;
        return;
    }
    (*config).name = strdup(
        &raw mut (*(*section).value.str_0).val as *mut ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent((*config).name.is_null()) {
        zlog_ex(
            b"fpm_conf_ini_parser_section\0" as *const u8 as *const ::core::ffi::c_char,
            1455 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[%s:%d] Unable to alloc memory for configuration name for worker '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            ini_filename,
            ini_lineno,
            &raw mut (*(*section).value.str_0).val as *mut ::core::ffi::c_char,
        );
        *error = 1 as ::core::ffi::c_int;
        return;
    }
}
unsafe extern "C" fn fpm_conf_ini_parser_entry(
    mut name: *mut zval,
    mut value: *mut zval,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut parser: *const ini_value_parser_s = ::core::ptr::null::<
        ini_value_parser_s,
    >();
    let mut config: *mut ::core::ffi::c_void = NULL_0;
    let mut error: *mut ::core::ffi::c_int = arg as *mut ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        zlog_ex(
            b"fpm_conf_ini_parser_entry\0" as *const u8 as *const ::core::ffi::c_char,
            1469 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[%s:%d] value is NULL for a ZEND_INI_PARSER_ENTRY\0" as *const u8
                as *const ::core::ffi::c_char,
            ini_filename,
            ini_lineno,
        );
        *error = 1 as ::core::ffi::c_int;
        return;
    }
    if zend_string_equals_cstr(
        (*name).value.str_0,
        b"include\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        if php_zend_type_core::ptr_is_present(ini_include.is_null()) {
            zlog_ex(
                b"fpm_conf_ini_parser_entry\0" as *const u8
                    as *const ::core::ffi::c_char,
                1476 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[%s:%d] two includes at the same time !\0" as *const u8
                    as *const ::core::ffi::c_char,
                ini_filename,
                ini_lineno,
            );
            *error = 1 as ::core::ffi::c_int;
            return;
        }
        ini_include = strdup(
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent(current_wp.is_null()) {
        parser = &raw const ini_fpm_global_options as *const ini_value_parser_s;
        config = &raw mut fpm_global_config as *mut ::core::ffi::c_void;
    } else {
        parser = &raw const ini_fpm_pool_options as *const ini_value_parser_s;
        config = (*current_wp).config as *mut ::core::ffi::c_void;
    }
    while php_zend_type_core::ptr_is_present((*parser).name.is_null()) {
        if strcasecmp(
            (*parser).name,
            &raw mut (*(*name).value.str_0).val as *mut ::core::ffi::c_char,
        ) == 0
        {
            let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            if (*parser).parser.is_none() {
                zlog_ex(
                    b"fpm_conf_ini_parser_entry\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1496 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[%s:%d] the parser for entry '%s' is not defined\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ini_filename,
                    ini_lineno,
                    (*parser).name,
                );
                *error = 1 as ::core::ffi::c_int;
                return;
            }
            ret = (*parser)
                .parser
                .expect(
                    "non-null function pointer",
                )(value, &raw mut config, (*parser).offset);
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                zlog_ex(
                    b"fpm_conf_ini_parser_entry\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1503 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int,
                    b"[%s:%d] unable to parse value for entry '%s': %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ini_filename,
                    ini_lineno,
                    (*parser).name,
                    ret,
                );
                *error = 1 as ::core::ffi::c_int;
                return;
            }
            return;
        }
        parser = parser.offset(1);
    }
    zlog_ex(
        b"fpm_conf_ini_parser_entry\0" as *const u8 as *const ::core::ffi::c_char,
        1514 as ::core::ffi::c_int,
        ZLOG_ERROR as ::core::ffi::c_int,
        b"[%s:%d] unknown entry '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        ini_filename,
        ini_lineno,
        &raw mut (*(*name).value.str_0).val as *mut ::core::ffi::c_char,
    );
    *error = 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_conf_ini_parser_array(
    mut name: *mut zval,
    mut key: *mut zval,
    mut value: *mut zval,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut error: *mut ::core::ffi::c_int = arg as *mut ::core::ffi::c_int;
    let mut err: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut config: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if zend_string_equals_cstr(
        (*name).value.str_0,
        b"access.suppress_path\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        if !(*(&raw mut (*(*key).value.str_0).val as *mut ::core::ffi::c_char)
            as ::core::ffi::c_int == '\0' as i32)
        {
            zlog_ex(
                b"fpm_conf_ini_parser_array\0" as *const u8
                    as *const ::core::ffi::c_char,
                1527 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[%s:%d] Keys provided to field 'access.suppress_path' are ignored\0"
                    as *const u8 as *const ::core::ffi::c_char,
                ini_filename,
                ini_lineno,
            );
            *error = 1 as ::core::ffi::c_int;
        }
        if *(&raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char) == 0
            || *(&raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_int != '/' as i32
        {
            zlog_ex(
                b"fpm_conf_ini_parser_array\0" as *const u8
                    as *const ::core::ffi::c_char,
                1531 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[%s:%d] Values provided to field 'access.suppress_path' must begin with '/'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                ini_filename,
                ini_lineno,
            );
            *error = 1 as ::core::ffi::c_int;
        }
        if *error != 0 {
            return;
        }
    } else if *(&raw mut (*(*key).value.str_0).val as *mut ::core::ffi::c_char) == 0 {
        zlog_ex(
            b"fpm_conf_ini_parser_array\0" as *const u8 as *const ::core::ffi::c_char,
            1538 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[%s:%d] You must provide a key for field '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            ini_filename,
            ini_lineno,
            &raw mut (*(*name).value.str_0).val as *mut ::core::ffi::c_char,
        );
        *error = 1 as ::core::ffi::c_int;
        return;
    }
    if php_zend_type_core::ptr_is_absent(current_wp.is_null()) || php_zend_type_core::ptr_is_absent((*current_wp).config.is_null()) {
        zlog_ex(
            b"fpm_conf_ini_parser_array\0" as *const u8 as *const ::core::ffi::c_char,
            1544 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[%s:%d] Array are not allowed in the global section\0" as *const u8
                as *const ::core::ffi::c_char,
            ini_filename,
            ini_lineno,
        );
        *error = 1 as ::core::ffi::c_int;
        return;
    }
    if zend_string_equals_cstr(
        (*name).value.str_0,
        b"env\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        if *(&raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char) == 0 {
            zlog_ex(
                b"fpm_conf_ini_parser_array\0" as *const u8
                    as *const ::core::ffi::c_char,
                1551 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[%s:%d] empty value\0" as *const u8 as *const ::core::ffi::c_char,
                ini_filename,
                ini_lineno,
            );
            *error = 1 as ::core::ffi::c_int;
            return;
        }
        config = ((*current_wp).config as *mut ::core::ffi::c_char)
            .offset(248 as ::core::ffi::c_ulong as isize) as *mut ::core::ffi::c_void;
        err = fpm_conf_set_array(key, value, &raw mut config, 0 as ::core::ffi::c_int);
    } else if zend_string_equals_cstr(
        (*name).value.str_0,
        b"php_value\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        config = ((*current_wp).config as *mut ::core::ffi::c_char)
            .offset(264 as ::core::ffi::c_ulong as isize) as *mut ::core::ffi::c_void;
        err = fpm_conf_set_array(key, value, &raw mut config, 0 as ::core::ffi::c_int);
    } else if zend_string_equals_cstr(
        (*name).value.str_0,
        b"php_admin_value\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        config = ((*current_wp).config as *mut ::core::ffi::c_char)
            .offset(256 as ::core::ffi::c_ulong as isize) as *mut ::core::ffi::c_void;
        err = fpm_conf_set_array(key, value, &raw mut config, 0 as ::core::ffi::c_int);
    } else if zend_string_equals_cstr(
        (*name).value.str_0,
        b"php_flag\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        config = ((*current_wp).config as *mut ::core::ffi::c_char)
            .offset(264 as ::core::ffi::c_ulong as isize) as *mut ::core::ffi::c_void;
        err = fpm_conf_set_array(key, value, &raw mut config, 1 as ::core::ffi::c_int);
    } else if zend_string_equals_cstr(
        (*name).value.str_0,
        b"php_admin_flag\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        config = ((*current_wp).config as *mut ::core::ffi::c_char)
            .offset(256 as ::core::ffi::c_ulong as isize) as *mut ::core::ffi::c_void;
        err = fpm_conf_set_array(key, value, &raw mut config, 1 as ::core::ffi::c_int);
    } else if zend_string_equals_cstr(
        (*name).value.str_0,
        b"access.suppress_path\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        config = ((*current_wp).config as *mut ::core::ffi::c_char)
            .offset(168 as ::core::ffi::c_ulong as isize) as *mut ::core::ffi::c_void;
        err = fpm_conf_set_array(
            ::core::ptr::null_mut::<zval>(),
            value,
            &raw mut config,
            0 as ::core::ffi::c_int,
        );
    } else {
        zlog_ex(
            b"fpm_conf_ini_parser_array\0" as *const u8 as *const ::core::ffi::c_char,
            1579 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[%s:%d] unknown directive '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            ini_filename,
            ini_lineno,
            &raw mut (*(*name).value.str_0).val as *mut ::core::ffi::c_char,
        );
        *error = 1 as ::core::ffi::c_int;
        return;
    }
    if php_zend_type_core::ptr_is_present(err.is_null()) {
        zlog_ex(
            b"fpm_conf_ini_parser_array\0" as *const u8 as *const ::core::ffi::c_char,
            1585 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"[%s:%d] error while parsing '%s[%s]' : %s\0" as *const u8
                as *const ::core::ffi::c_char,
            ini_filename,
            ini_lineno,
            &raw mut (*(*name).value.str_0).val as *mut ::core::ffi::c_char,
            &raw mut (*(*key).value.str_0).val as *mut ::core::ffi::c_char,
            err,
        );
        *error = 1 as ::core::ffi::c_int;
        return;
    }
}
unsafe extern "C" fn fpm_conf_ini_parser(
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
    mut callback_type: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut error: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    if php_zend_type_core::ptr_is_absent(arg1.is_null()) || php_zend_type_core::ptr_is_absent(arg.is_null()) {
        return;
    }
    error = arg as *mut ::core::ffi::c_int;
    if *error != 0 {
        return;
    }
    match callback_type {
        ZEND_INI_PARSER_ENTRY => {
            fpm_conf_ini_parser_entry(arg1, arg2, error as *mut ::core::ffi::c_void);
        }
        ZEND_INI_PARSER_SECTION => {
            fpm_conf_ini_parser_section(arg1, error as *mut ::core::ffi::c_void);
        }
        ZEND_INI_PARSER_POP_ENTRY => {
            fpm_conf_ini_parser_array(
                arg1,
                arg3,
                arg2,
                error as *mut ::core::ffi::c_void,
            );
        }
        _ => {
            zlog_ex(
                b"fpm_conf_ini_parser\0" as *const u8 as *const ::core::ffi::c_char,
                1611 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[%s:%d] Unknown INI syntax\0" as *const u8
                    as *const ::core::ffi::c_char,
                ini_filename,
                ini_lineno,
            );
            *error = 1 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn fpm_conf_load_ini_file(
    mut filename: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut error: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut newbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut bufsize: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fd: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut nb_read: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut c: ::core::ffi::c_char = '*' as i32 as ::core::ffi::c_char;
    let mut ret: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(filename.is_null()) || *filename.offset(0 as ::core::ffi::c_int as isize) == 0 {
        zlog_ex(
            b"fpm_conf_load_ini_file\0" as *const u8 as *const ::core::ffi::c_char,
            1630 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"configuration filename is empty\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    fd = open(filename, O_RDONLY, 0 as ::core::ffi::c_int);
    if fd < 0 as ::core::ffi::c_int {
        zlog_ex(
            b"fpm_conf_load_ini_file\0" as *const u8 as *const ::core::ffi::c_char,
            1636 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"failed to open configuration file '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let fresh3 = ini_recursion;
    ini_recursion = ini_recursion + 1;
    if fresh3 > 4 as ::core::ffi::c_int {
        zlog_ex(
            b"fpm_conf_load_ini_file\0" as *const u8 as *const ::core::ffi::c_char,
            1641 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"failed to include more than 5 files recursively\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        close(fd);
        return -(1 as ::core::ffi::c_int);
    }
    ini_lineno = 0 as ::core::ffi::c_int;
    while nb_read > 0 as ::core::ffi::c_int {
        let mut tmp: ::core::ffi::c_int = 0;
        ini_lineno += 1;
        ini_filename = filename;
        n = 0 as ::core::ffi::c_int;
        loop {
            nb_read = read(
                fd,
                &raw mut c as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            ) as ::core::ffi::c_int;
            if !(nb_read as usize
                == ::core::mem::size_of::<::core::ffi::c_char>() as usize
                && c as ::core::ffi::c_int != '\n' as i32)
            {
                break;
            }
            if n == bufsize {
                bufsize += 1024 as ::core::ffi::c_int;
                newbuf = realloc(
                    buf as *mut ::core::ffi::c_void,
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul((bufsize + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(newbuf.is_null()) {
                    ini_recursion -= 1;
                    close(fd);
                    free(buf as *mut ::core::ffi::c_void);
                    return -(1 as ::core::ffi::c_int);
                }
                buf = newbuf;
            }
            *buf.offset(n as isize) = c;
            n += 1;
        }
        if n == 0 as ::core::ffi::c_int {
            continue;
        }
        let fresh4 = n;
        n = n + 1;
        *buf.offset(fresh4 as isize) = '\n' as i32 as ::core::ffi::c_char;
        *buf.offset(n as isize) = '\0' as i32 as ::core::ffi::c_char;
        tmp = zend_parse_ini_string(
            buf,
            1 as ::core::ffi::c_int != 0,
            ZEND_INI_SCANNER_NORMAL,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut zval,
                        *mut zval,
                        *mut zval,
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_void,
                    ) -> (),
                >,
                zend_ini_parser_cb_t,
            >(
                Some(
                    fpm_conf_ini_parser
                        as unsafe extern "C" fn(
                            *mut zval,
                            *mut zval,
                            *mut zval,
                            ::core::ffi::c_int,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            ),
            &raw mut error as *mut ::core::ffi::c_void,
        ) as ::core::ffi::c_int;
        ini_filename = filename;
        if php_zend_type_core::value_is_nonzero(error) || tmp == FAILURE as ::core::ffi::c_int {
            if php_zend_type_core::ptr_is_present(ini_include.is_null()) {
                free(ini_include as *mut ::core::ffi::c_void);
                ini_include = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            ini_recursion -= 1;
            close(fd);
            free(buf as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
        if php_zend_type_core::ptr_is_present(ini_include.is_null()) {
            let mut tmp_0: *mut ::core::ffi::c_char = ini_include;
            ini_include = ::core::ptr::null_mut::<::core::ffi::c_char>();
            fpm_evaluate_full_path(
                &raw mut tmp_0,
                ::core::ptr::null_mut::<fpm_worker_pool_s>(),
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as ::core::ffi::c_int,
            );
            fpm_conf_ini_parser_include(
                tmp_0,
                &raw mut error as *mut ::core::ffi::c_void,
            );
            if php_zend_type_core::value_is_nonzero(error) {
                free(tmp_0 as *mut ::core::ffi::c_void);
                ini_recursion -= 1;
                close(fd);
                free(buf as *mut ::core::ffi::c_void);
                return -(1 as ::core::ffi::c_int);
            }
            free(tmp_0 as *mut ::core::ffi::c_void);
        }
    }
    free(buf as *mut ::core::ffi::c_void);
    ini_recursion -= 1;
    close(fd);
    return ret;
}
unsafe extern "C" fn fpm_conf_dump() {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1714 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"[global]\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1715 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tpid = %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(fpm_global_config.pid_file.is_null()) {
            fpm_global_config.pid_file as *const ::core::ffi::c_char
        } else {
            b"undefined\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1716 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\terror_log = %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(fpm_global_config.error_log.is_null()) {
            fpm_global_config.error_log as *const ::core::ffi::c_char
        } else {
            b"undefined\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1718 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tsyslog.ident = %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(fpm_global_config.syslog_ident.is_null()) {
            fpm_global_config.syslog_ident as *const ::core::ffi::c_char
        } else {
            b"undefined\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1719 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tsyslog.facility = %d\0" as *const u8 as *const ::core::ffi::c_char,
        fpm_global_config.syslog_facility,
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1721 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tlog_buffering = %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::value_is_nonzero(fpm_global_config.log_buffering) {
            b"yes\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"no\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1722 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tlog_level = %s\0" as *const u8 as *const ::core::ffi::c_char,
        zlog_get_level_name(fpm_globals.log_level),
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1723 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tlog_limit = %d\0" as *const u8 as *const ::core::ffi::c_char,
        fpm_global_config.log_limit,
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1724 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\temergency_restart_interval = %ds\0" as *const u8
            as *const ::core::ffi::c_char,
        fpm_global_config.emergency_restart_interval,
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1725 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\temergency_restart_threshold = %d\0" as *const u8
            as *const ::core::ffi::c_char,
        fpm_global_config.emergency_restart_threshold,
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1726 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tprocess_control_timeout = %ds\0" as *const u8 as *const ::core::ffi::c_char,
        fpm_global_config.process_control_timeout,
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1727 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tprocess.max = %d\0" as *const u8 as *const ::core::ffi::c_char,
        fpm_global_config.process_max,
    );
    if fpm_global_config.process_priority == 64 as ::core::ffi::c_int {
        zlog_ex(
            b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
            1729 as ::core::ffi::c_int,
            ZLOG_NOTICE as ::core::ffi::c_int,
            b"\tprocess.priority = undefined\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        zlog_ex(
            b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
            1731 as ::core::ffi::c_int,
            ZLOG_NOTICE as ::core::ffi::c_int,
            b"\tprocess.priority = %d\0" as *const u8 as *const ::core::ffi::c_char,
            fpm_global_config.process_priority,
        );
    }
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1733 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tdaemonize = %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::value_is_nonzero(fpm_global_config.daemonize) {
            b"yes\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"no\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1734 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\trlimit_files = %d\0" as *const u8 as *const ::core::ffi::c_char,
        fpm_global_config.rlimit_files,
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1735 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\trlimit_core = %d\0" as *const u8 as *const ::core::ffi::c_char,
        fpm_global_config.rlimit_core,
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1736 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"\tevents.mechanism = %s\0" as *const u8 as *const ::core::ffi::c_char,
        fpm_event_mechanism_name(),
    );
    zlog_ex(
        b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
        1740 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b" \0" as *const u8 as *const ::core::ffi::c_char,
    );
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        let mut kv: *mut key_value_s = ::core::ptr::null_mut::<key_value_s>();
        if !(php_zend_type_core::ptr_is_absent((*wp).config.is_null()) || php_zend_type_core::ptr_is_present((*wp).shared.is_null())) {
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1749 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"[%s]\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).name.is_null() {
                    (*(*wp).config).name as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1750 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tprefix = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).prefix.is_null() {
                    (*(*wp).config).prefix as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1751 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tuser = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).user.is_null() {
                    (*(*wp).config).user as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1752 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tgroup = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).group.is_null() {
                    (*(*wp).config).group as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1753 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tlisten = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).listen_address.is_null() {
                    (*(*wp).config).listen_address as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1754 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tlisten.backlog = %d\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).listen_backlog,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1759 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tlisten.owner = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).listen_owner.is_null() {
                    (*(*wp).config).listen_owner as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1760 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tlisten.group = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).listen_group.is_null() {
                    (*(*wp).config).listen_group as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1761 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tlisten.mode = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).listen_mode.is_null() {
                    (*(*wp).config).listen_mode as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1762 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tlisten.allowed_clients = %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                if !(*(*wp).config).listen_allowed_clients.is_null() {
                    (*(*wp).config).listen_allowed_clients as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            if (*(*wp).config).process_priority == 64 as ::core::ffi::c_int {
                zlog_ex(
                    b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                    1767 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"\tprocess.priority = undefined\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                zlog_ex(
                    b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                    1769 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"\tprocess.priority = %d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).process_priority,
                );
            }
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1771 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tprocess.dumpable = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if (*(*wp).config).process_dumpable != 0 {
                    b"yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"no\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1772 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if (*(*wp).config).pm == PM_STYLE_STATIC as ::core::ffi::c_int {
                    b"static\0" as *const u8 as *const ::core::ffi::c_char
                } else if (*(*wp).config).pm == PM_STYLE_DYNAMIC as ::core::ffi::c_int {
                    b"dynamic\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"ondemand\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1773 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm.max_children = %d\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).pm_max_children,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1774 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm.start_servers = %d\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).pm_start_servers,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1775 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm.min_spare_servers = %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).pm_min_spare_servers,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1776 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm.max_spare_servers = %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).pm_max_spare_servers,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1777 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm.max_spawn_rate = %d\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).pm_max_spawn_rate,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1778 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm.process_idle_timeout = %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).pm_process_idle_timeout,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1779 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm.max_requests = %d\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).pm_max_requests,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1780 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm.status_path = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).pm_status_path.is_null() {
                    (*(*wp).config).pm_status_path as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1781 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tpm.status_listen = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).pm_status_listen.is_null() {
                    (*(*wp).config).pm_status_listen as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1782 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tping.path = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).ping_path.is_null() {
                    (*(*wp).config).ping_path as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1783 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tping.response = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).ping_response.is_null() {
                    (*(*wp).config).ping_response as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1784 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\taccess.log = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).access_log.is_null() {
                    (*(*wp).config).access_log as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1785 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\taccess.format = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).access_format.is_null() {
                    (*(*wp).config).access_format as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            kv = (*(*wp).config).access_suppress_paths;
            while php_zend_type_core::ptr_is_present(kv.is_null()) {
                zlog_ex(
                    b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                    1787 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"\taccess.suppress_path[] = %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*kv).value,
                );
                kv = (*kv).next;
            }
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1789 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tslowlog = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).slowlog.is_null() {
                    (*(*wp).config).slowlog as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1790 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\trequest_slowlog_timeout = %ds\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).request_slowlog_timeout,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1791 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\trequest_slowlog_trace_depth = %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).request_slowlog_trace_depth,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1792 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\trequest_terminate_timeout = %ds\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).request_terminate_timeout,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1793 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\trequest_terminate_timeout_track_finished = %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                if (*(*wp).config).request_terminate_timeout_track_finished != 0 {
                    b"yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"no\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1794 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\trlimit_files = %d\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).rlimit_files,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1795 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\trlimit_core = %d\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).rlimit_core,
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1796 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tchroot = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).chroot.is_null() {
                    (*(*wp).config).chroot as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1797 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tchdir = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if !(*(*wp).config).chdir.is_null() {
                    (*(*wp).config).chdir as *const ::core::ffi::c_char
                } else {
                    b"undefined\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1798 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tcatch_workers_output = %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                if (*(*wp).config).catch_workers_output != 0 {
                    b"yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"no\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1799 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tdecorate_workers_output = %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                if (*(*wp).config).decorate_workers_output != 0 {
                    b"yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"no\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1800 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tclear_env = %s\0" as *const u8 as *const ::core::ffi::c_char,
                if (*(*wp).config).clear_env != 0 {
                    b"yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"no\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1801 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"\tsecurity.limit_extensions = %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*wp).config).security_limit_extensions,
            );
            kv = (*(*wp).config).env;
            while php_zend_type_core::ptr_is_present(kv.is_null()) {
                zlog_ex(
                    b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                    1804 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"\tenv[%s] = %s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*kv).key,
                    (*kv).value,
                );
                kv = (*kv).next;
            }
            kv = (*(*wp).config).php_values;
            while php_zend_type_core::ptr_is_present(kv.is_null()) {
                zlog_ex(
                    b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                    1808 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"\tphp_value[%s] = %s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*kv).key,
                    (*kv).value,
                );
                kv = (*kv).next;
            }
            kv = (*(*wp).config).php_admin_values;
            while php_zend_type_core::ptr_is_present(kv.is_null()) {
                zlog_ex(
                    b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                    1812 as ::core::ffi::c_int,
                    ZLOG_NOTICE as ::core::ffi::c_int,
                    b"\tphp_admin_value[%s] = %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*kv).key,
                    (*kv).value,
                );
                kv = (*kv).next;
            }
            zlog_ex(
                b"fpm_conf_dump\0" as *const u8 as *const ::core::ffi::c_char,
                1814 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b" \0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        wp = (*wp).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn fpm_conf_init_main(
    mut test_conf: ::core::ffi::c_int,
    mut force_daemon: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present(fpm_globals.prefix.is_null()) && php_zend_type_core::value_is_nonzero(*fpm_globals.prefix as ::core::ffi::c_int) {
        if fpm_conf_is_dir(fpm_globals.prefix) == 0 {
            zlog_ex(
                b"fpm_conf_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                1824 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"the global prefix '%s' does not exist or is not a directory\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fpm_globals.prefix,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::ptr_is_present(fpm_globals.pid.is_null()) && php_zend_type_core::value_is_nonzero(*fpm_globals.pid as ::core::ffi::c_int) {
        fpm_global_config.pid_file = strdup(fpm_globals.pid);
    }
    if php_zend_type_core::ptr_is_absent(fpm_globals.config.is_null()) {
        let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        if php_zend_type_core::ptr_is_absent(fpm_globals.prefix.is_null()) {
            zend_spprintf(
                &raw mut tmp,
                0 as size_t,
                b"%s/php-fpm.conf\0" as *const u8 as *const ::core::ffi::c_char,
                PHP_SYSCONFDIR.as_ptr(),
            );
        } else {
            zend_spprintf(
                &raw mut tmp,
                0 as size_t,
                b"%s/etc/php-fpm.conf\0" as *const u8 as *const ::core::ffi::c_char,
                fpm_globals.prefix,
            );
        }
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            zlog_ex(
                b"fpm_conf_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                1843 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"spprintf() failed (tmp for fpm_globals.config)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        fpm_globals.config = strdup(tmp);
        _efree(tmp as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_absent(fpm_globals.config.is_null()) {
            zlog_ex(
                b"fpm_conf_init_main\0" as *const u8 as *const ::core::ffi::c_char,
                1851 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                b"spprintf() failed (fpm_globals.config)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    ret = fpm_conf_load_ini_file(fpm_globals.config);
    if 0 as ::core::ffi::c_int > ret {
        zlog_ex(
            b"fpm_conf_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            1859 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"failed to load configuration file '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            fpm_globals.config,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int > fpm_conf_post_process(force_daemon) {
        zlog_ex(
            b"fpm_conf_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            1864 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"failed to post process the configuration\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_nonzero(test_conf) {
        let mut wp: *mut fpm_worker_pool_s = fpm_worker_all_pools;
        while php_zend_type_core::ptr_is_present(wp.is_null()) {
            if !fpm_unix_test_config(wp) {
                return -(1 as ::core::ffi::c_int);
            }
            wp = (*wp).next;
        }
        if test_conf > 1 as ::core::ffi::c_int {
            fpm_conf_dump();
        }
        zlog_ex(
            b"fpm_conf_init_main\0" as *const u8 as *const ::core::ffi::c_char,
            1878 as ::core::ffi::c_int,
            ZLOG_NOTICE as ::core::ffi::c_int,
            b"configuration file %s test is successful\0" as *const u8
                as *const ::core::ffi::c_char,
            fpm_globals.config,
        );
        fpm_globals.test_successful = 1 as ::core::ffi::c_int;
        return -(1 as ::core::ffi::c_int);
    }
    if 0 as ::core::ffi::c_int
        > fpm_cleanup_add(
            FPM_CLEANUP_ALL as ::core::ffi::c_int,
            Some(
                fpm_conf_cleanup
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
pub const FPM_BACKLOG_DEFAULT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const ZLOG_DEFAULT_LIMIT: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const ZLOG_MIN_LIMIT: ::core::ffi::c_int = 512 as ::core::ffi::c_int;
pub const ZLOG_DEFAULT_BUFFERING: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __S_IFDIR: ::core::ffi::c_int = 0o40000 as ::core::ffi::c_int;
pub const __S_IREAD: ::core::ffi::c_int = 0o400 as ::core::ffi::c_int;
pub const __S_IWRITE: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_PREFIX: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"/usr/local\0")
};
pub const PHP_SYSCONFDIR: [::core::ffi::c_char; 15] = unsafe {
    ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"/usr/local/etc\0")
};
pub const PHP_LOCALSTATEDIR: [::core::ffi::c_char; 15] = unsafe {
    ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"/usr/local/var\0")
};
