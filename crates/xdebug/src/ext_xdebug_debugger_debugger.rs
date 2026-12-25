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
pub struct _zend_encoding {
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
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_read_property_ex(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_eval_string(
        str: *const ::core::ffi::c_char,
        retval_ptr: *mut zval,
        string_name: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_get_executed_lineno() -> uint32_t;
    fn php_printf(format: *const ::core::ffi::c_char, ...) -> size_t;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut core_globals: _php_core_globals;
    fn xdebug_hash_alloc(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
    ) -> *mut xdebug_hash;
    fn xdebug_hash_add_or_update(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_extended_find(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_destroy(h: *mut xdebug_hash);
    fn xdebug_set_create(size: ::core::ffi::c_uint) -> *mut xdebug_set;
    fn xdebug_set_add(set: *mut xdebug_set, position: ::core::ffi::c_uint);
    fn xdebug_set_free(set: *mut xdebug_set);
    fn xdebug_str_create(c: *const ::core::ffi::c_char, len: size_t) -> *mut xdebug_str;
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
    fn xdebug_path_maps_remote_to_local(
        remote_path: *const ::core::ffi::c_char,
        remote_line: size_t,
        local_path: *mut *mut xdebug_str,
        local_line: *mut size_t,
    ) -> ::core::ffi::c_int;
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_get_stack_frame(nr: ::core::ffi::c_int) -> *mut function_stack_entry;
    fn xdebug_disable_opcache_optimizer();
    fn xdebug_lib_set_active_symbol_table(symbol_table: *mut HashTable);
    fn xdebug_lib_path_mapping_enabled() -> bool;
    fn xdebug_close_socket(socket: ::core::ffi::c_int);
    fn xdebug_restart_debugger();
    fn xdebug_mark_debug_connection_not_active();
    fn xdebug_debug_init_if_requested_on_connect_to_client();
    fn xdebug_debug_init_if_requested_on_error();
    fn xdebug_debug_init_if_requested_on_xdebug_break();
    static mut xdebug_globals: zend_xdebug_globals;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn php_info_print_table_header(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn zend_get_exception_base(object: *const zend_object) -> *mut zend_class_entry;
    fn zend_clear_exception();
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
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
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
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_context {
    pub declarables: zend_declarables,
    pub current_namespace: *mut zend_string,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut HashTable,
    pub imports_function: *mut HashTable,
    pub imports_const: *mut HashTable,
    pub seen_symbols: HashTable,
}
pub type zend_file_context = _zend_file_context;
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oparray_context {
    pub prev: *mut _zend_oparray_context,
    pub op_array: *mut zend_op_array,
    pub opcodes_size: uint32_t,
    pub vars_size: ::core::ffi::c_int,
    pub literals_size: ::core::ffi::c_int,
    pub fast_call_var: uint32_t,
    pub try_catch_offset: uint32_t,
    pub current_brk_cont: ::core::ffi::c_int,
    pub last_brk_cont: ::core::ffi::c_int,
    pub brk_cont_array: *mut zend_brk_cont_element,
    pub labels: *mut HashTable,
    pub active_property_info_name: *mut zend_string,
    pub active_property_hook_kind: zend_property_hook_kind,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}
pub type zend_oparray_context = _zend_oparray_context;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_compiler_globals {
    pub loop_var_stack: zend_stack,
    pub active_class_entry: *mut zend_class_entry,
    pub compiled_filename: *mut zend_string,
    pub zend_lineno: ::core::ffi::c_int,
    pub active_op_array: *mut zend_op_array,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub auto_globals: *mut HashTable,
    pub parse_error: uint8_t,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: zend_llist,
    pub ini_parser_param: *mut _zend_ini_parser_param,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut zend_string,
    pub extra_fn_flags: uint32_t,
    pub compiler_options: uint32_t,
    pub context: zend_oparray_context,
    pub file_context: zend_file_context,
    pub arena: *mut zend_arena,
    pub interned_strings: HashTable,
    pub script_encoding_list: *mut *const zend_encoding,
    pub script_encoding_list_size: size_t,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut zend_ast,
    pub ast_arena: *mut zend_arena,
    pub delayed_oplines_stack: zend_stack,
    pub memoized_exprs: *mut HashTable,
    pub memoize_mode: zend_memoize_mode,
    pub map_ptr_real_base: *mut ::core::ffi::c_void,
    pub map_ptr_base: *mut ::core::ffi::c_void,
    pub map_ptr_size: size_t,
    pub map_ptr_last: size_t,
    pub delayed_variance_obligations: *mut HashTable,
    pub delayed_autoloads: *mut HashTable,
    pub unlinked_uses: *mut HashTable,
    pub current_linking_class: *mut zend_class_entry,
    pub rtd_key_counter: uint32_t,
    pub internal_run_time_cache: *mut ::core::ffi::c_void,
    pub internal_run_time_cache_size: uint32_t,
    pub short_circuiting_opnums: zend_stack,
}
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_encoding = _zend_encoding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
}
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
pub type zend_function_entry = _zend_function_entry;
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
    pub profiler: C2RustUnnamed_15,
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
pub struct C2RustUnnamed_15 {
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub function: *mut zend_string,
}
pub type function_stack_entry = _function_stack_entry;

// Hand-written replacement for the c2rust BitfieldStruct derive
// removed by cleanup: C `unsigned short user_defined:1; level:15;`
// (lib/lib.h) in the [u8; 2] user_defined_level storage, little-
// endian as on the x86_64 target. Setters mask to field width and
// preserve the sibling field, as the generated methods did.
impl _function_stack_entry {
    pub fn user_defined(&self) -> ::core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) & 1) as ::core::ffi::c_ushort
    }
    pub fn set_user_defined(&mut self, val: ::core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level =
            ((cur & !1u16) | (val as u16 & 1)).to_le_bytes();
    }
    pub fn level(&self) -> ::core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) >> 1) as ::core::ffi::c_ushort
    }
    pub fn set_level(&mut self, val: ::core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level =
            ((cur & 1u16) | ((val as u16 & 0x7fff) << 1)).to_le_bytes();
    }
}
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
    pub branches: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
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
pub struct _xdebug_function_lines_map_item {
    pub line_start: size_t,
    pub line_end: size_t,
    pub line_span: size_t,
    pub lines_breakable: *mut xdebug_set,
}
pub type xdebug_function_lines_map_item = _xdebug_function_lines_map_item;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_lines_list {
    pub count: size_t,
    pub size: size_t,
    pub functions: *mut *mut xdebug_function_lines_map_item,
}
pub type xdebug_lines_list = _xdebug_lines_list;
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
pub struct _xdebug_eval_info {
    pub id: ::core::ffi::c_int,
    pub refcount: ::core::ffi::c_int,
    pub contents: *mut zend_string,
}
pub type xdebug_eval_info = _xdebug_eval_info;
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
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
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
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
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
    pub child: C2RustUnnamed_19,
    pub ptr: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_19 {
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
    pub fp: C2RustUnnamed_20,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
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
    pub last_exception_trace: C2RustUnnamed_21,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_17,
    pub settings: C2RustUnnamed_22,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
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
pub type sapi_module_struct = _sapi_module_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub shutdown: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
        ) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> (),
    >,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<
        unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int,
    >,
    pub send_header: Option<
        unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> (),
    >,
    pub read_post: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> (),
    >,
    pub get_request_time: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result,
    >,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut zval,
        ) -> (),
    >,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub force_http_10: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub get_target_uid: Option<unsafe extern "C" fn(*mut uid_t) -> ::core::ffi::c_int>,
    pub get_target_gid: Option<unsafe extern "C" fn(*mut gid_t) -> ::core::ffi::c_int>,
    pub input_filter: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            *mut *mut ::core::ffi::c_char,
            size_t,
            *mut size_t,
        ) -> ::core::ffi::c_uint,
    >,
    pub ini_defaults: Option<unsafe extern "C" fn(*mut HashTable) -> ()>,
    pub phpinfo_as_text: ::core::ffi::c_int,
    pub ini_entries: *const ::core::ffi::c_char,
    pub additional_functions: *const zend_function_entry,
    pub input_filter_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_uint>,
    pub pre_request_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_struct {
    pub header: *mut ::core::ffi::c_char,
    pub header_len: size_t,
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
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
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
    pub options_cache: [C2RustUnnamed_23; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub set: bool,
    pub value: zend_long,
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
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_PROPERTY_HOOK_COUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_RETURN: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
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
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && zend_string_equal_val(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || zend_string_equal_content(s1, s2) as ::core::ffi::c_int != 0;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline]
unsafe extern "C" fn xdebug_vector_element_get(
    mut v: *mut xdebug_vector,
    mut index: size_t,
) -> *mut ::core::ffi::c_void {
    if v.is_null() || index >= (*v).count {
        return NULL;
    }
    return ((*v).data as *mut ::core::ffi::c_char)
        .offset(index.wrapping_mul((*v).element_size) as isize)
        as *mut ::core::ffi::c_void;
}
pub const XDEBUG_PATH_MAP_TYPE_UNKNOWN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_FLAGS_SKIP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_RESULT_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_RESULT_SKIP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_RESULT_UNKNOWN: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XFUNC_NORMAL: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const XFUNC_STATIC_MEMBER: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const XFUNC_MEMBER: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const XFUNC_INCLUDES: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const XFUNC_EVAL: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const XDEBUG_BREAK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_STEP: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XDEBUG_BUILT_IN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_USER_DEFINED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_BREAKPOINT_TYPE_CALL: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const XDEBUG_BREAKPOINT_TYPE_RETURN: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const XDEBUG_BREAKPOINT_TYPES_MASK: ::core::ffi::c_int = 0x3f as ::core::ffi::c_int;
pub const XDEBUG_HIT_DISABLED: ::core::ffi::c_int = 0;
pub const XDEBUG_HIT_GREATER_EQUAL: ::core::ffi::c_int = 1;
pub const XDEBUG_HIT_EQUAL: ::core::ffi::c_int = 2;
pub const XDEBUG_HIT_MOD: ::core::ffi::c_int = 3;
static mut xdebug_orig_ub_write: Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
> = None;
#[no_mangle]
pub unsafe extern "C" fn xdebug_init_debugger_globals(
    mut xg: *mut xdebug_debugger_globals_t,
) {
    (*xg).breakpoint_count = 0 as ::core::ffi::c_uint;
    (*xg).ide_key = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*xg).stdout_mode = 0 as ::core::ffi::c_int;
    (*xg).no_exec = 0 as ::core::ffi::c_uint;
    (*xg).context.program_name = ::core::ptr::null_mut::<zend_string>();
    (*xg).context.list.last_filename = ::core::ptr::null_mut::<zend_string>();
    (*xg).context.list.last_line = 0 as ::core::ffi::c_int;
    (*xg).context.do_break = 0 as ::core::ffi::c_int;
    (*xg).context.pending_breakpoint = ::core::ptr::null_mut::<xdebug_brk_info>();
    (*xg).context.do_step = 0 as ::core::ffi::c_int;
    (*xg).context.do_next = 0 as ::core::ffi::c_int;
    (*xg).context.do_finish = 0 as ::core::ffi::c_int;
    (*xg).context.do_connect_to_client = 0 as ::core::ffi::c_int;
    (*xg).remote_connection_enabled = 0 as ::core::ffi::c_int != 0;
    (*xg).remote_connection_pid = 0 as zend_ulong;
    (*xg).breakpoints_allowed = 0 as ::core::ffi::c_int != 0;
    (*xg).suppress_return_value_step = 0 as ::core::ffi::c_int != 0;
    if sapi_module.ub_write
        != Some(
            xdebug_ub_write
                as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
        )
    {
        xdebug_orig_ub_write = sapi_module.ub_write;
        sapi_module.ub_write = Some(
            xdebug_ub_write
                as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
        ) as Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
    }
    (*xg).context.connected_hostname = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*xg).context.connected_port = 0 as ::core::ffi::c_int;
    (*xg).context.detached_message = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn xdebug_debugger_get_ide_key() -> *mut ::core::ffi::c_char {
    let mut ide_key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    ide_key = xdebug_globals.settings.debugger.ide_key_setting;
    if !ide_key.is_null() && *ide_key as ::core::ffi::c_int != 0 {
        return ide_key;
    }
    ide_key = getenv(b"DBGP_IDEKEY\0" as *const u8 as *const ::core::ffi::c_char);
    if !ide_key.is_null() && *ide_key as ::core::ffi::c_int != 0 {
        return ide_key;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_reset_ide_key(
    mut envval: *mut ::core::ffi::c_char,
) {
    if !xdebug_globals.globals.debugger.ide_key.is_null() {
        free(xdebug_globals.globals.debugger.ide_key as *mut ::core::ffi::c_void);
    }
    xdebug_globals.globals.debugger.ide_key = strdup(envval);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_bailout_if_no_exec_requested() -> ::core::ffi::c_int {
    if xdebug_globals.globals.debugger.no_exec == 1 as ::core::ffi::c_uint {
        php_printf(b"DEBUG SESSION ENDED\0" as *const u8 as *const ::core::ffi::c_char);
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_set_program_name(
    mut filename: *mut zend_string,
) {
    if xdebug_globals.globals.debugger.context.program_name.is_null() {
        xdebug_globals.globals.debugger.context.program_name = zend_string_copy(
            filename as *mut zend_string,
        ) as *mut zend_string;
    }
}
unsafe extern "C" fn xdebug_handle_hit_value(
    mut brk_info: *mut xdebug_brk_info,
) -> ::core::ffi::c_int {
    if (*brk_info).temporary != 0 {
        (*brk_info).disabled = 1 as ::core::ffi::c_int;
    }
    (*brk_info).hit_count += 1;
    if (*brk_info).hit_value == 0 {
        return 1 as ::core::ffi::c_int;
    }
    match (*brk_info).hit_condition {
        XDEBUG_HIT_GREATER_EQUAL => {
            if (*brk_info).hit_count >= (*brk_info).hit_value {
                return 1 as ::core::ffi::c_int;
            }
        }
        XDEBUG_HIT_EQUAL => {
            if (*brk_info).hit_count == (*brk_info).hit_value {
                return 1 as ::core::ffi::c_int;
            }
        }
        XDEBUG_HIT_MOD => {
            if (*brk_info).hit_count % (*brk_info).hit_value == 0 as ::core::ffi::c_int {
                return 1 as ::core::ffi::c_int;
            }
        }
        XDEBUG_HIT_DISABLED => return 1 as ::core::ffi::c_int,
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_do_eval(
    mut eval_string: *mut ::core::ffi::c_char,
    mut ret_zval: *mut zval,
    mut return_message: *mut *mut zend_string,
) -> ::core::ffi::c_int {
    let mut res: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut original_execute_data: *mut zend_execute_data = executor_globals
        .current_execute_data as *mut zend_execute_data;
    let mut original_no_extensions: ::core::ffi::c_int = executor_globals.no_extensions
        as ::core::ffi::c_int;
    let mut original_exception: *mut zend_object = executor_globals.exception;
    let mut original_bailout: *mut sigjmp_buf = executor_globals.bailout;
    xdebug_globals.globals.base.error_reporting_override = executor_globals
        .error_reporting as zend_long;
    xdebug_globals.globals.base.error_reporting_overridden = 1 as ::core::ffi::c_int
        != 0;
    executor_globals.error_reporting = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.inhibit_notifications = 1
        as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.breakpoints_allowed = 0 as ::core::ffi::c_int != 0;
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
    executor_globals.bailout = ::core::ptr::null_mut::<sigjmp_buf>();
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        ::core::ptr::write_volatile(
            &mut res as *mut ::core::ffi::c_int,
            (zend_eval_string(
                eval_string,
                ret_zval,
                b"xdebug://debug-eval\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int,
        );
    } else {
        executor_globals.bailout = __orig_bailout;
        ::core::ptr::write_volatile(
            &mut res as *mut ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    executor_globals.bailout = __orig_bailout;
    if !executor_globals.exception.is_null() {
        if !return_message.is_null() {
            let mut base_ce: *mut zend_class_entry = ::core::ptr::null_mut::<
                zend_class_entry,
            >();
            let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut rv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            *return_message = ::core::ptr::null_mut::<zend_string>();
            base_ce = zend_get_exception_base(executor_globals.exception);
            if !base_ce.is_null() {
                prop = zend_read_property_ex(
                    base_ce,
                    executor_globals.exception,
                    *zend_known_strings
                        .offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
                        as *mut zend_string,
                    1 as ::core::ffi::c_int != 0,
                    &raw mut rv,
                );
                if !prop.is_null() {
                    *return_message = zval_get_string(prop as *mut zval);
                }
            }
        }
        if res == 0 {
            zend_clear_exception();
        }
        ::core::ptr::write_volatile(
            &mut res as *mut ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    executor_globals.error_reporting = xdebug_globals
        .globals
        .base
        .error_reporting_override as ::core::ffi::c_int;
    xdebug_globals.globals.base.error_reporting_overridden = 0 as ::core::ffi::c_int
        != 0;
    xdebug_globals.globals.debugger.breakpoints_allowed = 1 as ::core::ffi::c_int != 0;
    xdebug_globals.globals.debugger.suppress_return_value_step = 0 as ::core::ffi::c_int
        != 0;
    xdebug_globals.globals.debugger.context.inhibit_notifications = 0
        as ::core::ffi::c_int;
    executor_globals.current_execute_data = original_execute_data
        as *mut _zend_execute_data;
    executor_globals.no_extensions = original_no_extensions != 0;
    executor_globals.exception = original_exception;
    executor_globals.bailout = original_bailout;
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_check_evaled_code_zstr(
    mut filename_in: *mut zend_string,
    mut filename_out: *mut *mut zend_string,
) -> bool {
    let mut end_marker: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ei: *mut xdebug_eval_info = ::core::ptr::null_mut::<xdebug_eval_info>();
    if filename_in.is_null() {
        return false_0 != 0;
    }
    end_marker = (&raw mut (*filename_in).val as *mut ::core::ffi::c_char)
        .offset((*filename_in).len as isize)
        .offset(
            -(strlen(b"eval()'d code\0" as *const u8 as *const ::core::ffi::c_char)
                as isize),
        );
    if end_marker >= &raw mut (*filename_in).val as *mut ::core::ffi::c_char
        && strcmp(
            b"eval()'d code\0" as *const u8 as *const ::core::ffi::c_char,
            end_marker,
        ) == 0 as ::core::ffi::c_int
    {
        if xdebug_hash_extended_find(
            xdebug_globals.globals.debugger.context.eval_id_lookup,
            &raw mut (*filename_in).val as *mut ::core::ffi::c_char,
            (*filename_in).len as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            &raw mut ei as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
        ) != 0
        {
            *filename_out = zend_strpprintf(
                0 as size_t,
                b"dbgp://%u\0" as *const u8 as *const ::core::ffi::c_char,
                (*ei).id,
            );
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_check_evaled_code_xdebug_str(
    mut filename_in: *mut xdebug_str,
    mut filename_out: *mut *mut zend_string,
) -> bool {
    let mut end_marker: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ei: *mut xdebug_eval_info = ::core::ptr::null_mut::<xdebug_eval_info>();
    if filename_in.is_null() {
        return false_0 != 0;
    }
    end_marker = (*filename_in)
        .d
        .offset((*filename_in).l as isize)
        .offset(
            -(strlen(b"eval()'d code\0" as *const u8 as *const ::core::ffi::c_char)
                as isize),
        );
    if end_marker >= (*filename_in).d
        && strcmp(
            b"eval()'d code\0" as *const u8 as *const ::core::ffi::c_char,
            end_marker,
        ) == 0 as ::core::ffi::c_int
    {
        if xdebug_hash_extended_find(
            xdebug_globals.globals.debugger.context.eval_id_lookup,
            (*filename_in).d,
            (*filename_in).l as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            &raw mut ei as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
        ) != 0
        {
            *filename_out = zend_strpprintf(
                0 as size_t,
                b"dbgp://%u\0" as *const u8 as *const ::core::ffi::c_char,
                (*ei).id,
            );
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn next_condition_met(
    mut fse: *mut function_stack_entry,
) -> ::core::ffi::c_int {
    if !xdebug_globals.globals.debugger.context.next_stack.is_null() {
        if xdebug_globals.globals.debugger.context.next_stack
            == xdebug_globals.globals.base.stack
            && xdebug_globals.globals.debugger.context.next_level
                >= (*fse).level() as ::core::ffi::c_int
        {
            return 1 as ::core::ffi::c_int;
        }
    } else if xdebug_globals.globals.debugger.context.next_level
        >= (*fse).level() as ::core::ffi::c_int
    {
        return 1 as ::core::ffi::c_int
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn finish_condition_met(
    mut fse: *mut function_stack_entry,
    mut break_at_return_scope: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if break_at_return_scope == 0
        && ((*fse).level() as ::core::ffi::c_int)
            < xdebug_globals.globals.debugger.context.finish_level
    {
        return 1 as ::core::ffi::c_int;
    }
    if break_at_return_scope != 0
        && (*fse).level() as ::core::ffi::c_int
            <= xdebug_globals.globals.debugger.context.finish_level
    {
        return 1 as ::core::ffi::c_int;
    }
    if (*fse).level() as ::core::ffi::c_int
        == xdebug_globals.globals.debugger.context.finish_level
        && (*fse).function_nr
            > xdebug_globals.globals.debugger.context.finish_func_nr
                as ::core::ffi::c_uint
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn log_map_result(
    mut result: ::core::ffi::c_int,
    mut remote_filename: *const ::core::ffi::c_char,
    mut remote_lineno: ::core::ffi::c_int,
    mut local_path: *mut xdebug_str,
    mut local_line: size_t,
) {
    if result == XDEBUG_PATH_MAP_TYPE_UNKNOWN {
        xdebug_log_ex(
            XLOG_CHAN_PATHMAP,
            XLOG_INFO,
            b"MAP-FAIL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Couldn't map location %s:%d\0" as *const u8 as *const ::core::ffi::c_char,
            remote_filename,
            remote_lineno,
        );
        return;
    }
    if result & XDEBUG_PATH_MAP_FLAGS_SKIP != 0 {
        xdebug_log_ex(
            XLOG_CHAN_PATHMAP,
            XLOG_INFO,
            b"MAP-SKIP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Location %s:%d needs to be skipped\0" as *const u8
                as *const ::core::ffi::c_char,
            remote_filename,
            remote_lineno,
        );
        return;
    }
    xdebug_log_ex(
        XLOG_CHAN_PATHMAP,
        XLOG_INFO,
        b"MAP-OK\0" as *const u8 as *const ::core::ffi::c_char,
        b"Mapped location %s:%d to %s:%zd\0" as *const u8 as *const ::core::ffi::c_char,
        remote_filename,
        remote_lineno,
        (*local_path).d,
        local_line,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_map_remote_to_local(
    mut remote_filename: *mut zend_string,
    mut remote_lineno: ::core::ffi::c_int,
    mut local_path: *mut *mut xdebug_str,
    mut local_line: *mut size_t,
    mut must_free: *mut bool,
) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = 0;
    if xdebug_lib_path_mapping_enabled() {
        xdebug_log_ex(
            XLOG_CHAN_PATHMAP,
            XLOG_INFO,
            b"ENABLED\0" as *const u8 as *const ::core::ffi::c_char,
            b"Mapping remote location %s:%d\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*remote_filename).val as *mut ::core::ffi::c_char,
            remote_lineno,
        );
        result = xdebug_path_maps_remote_to_local(
            &raw mut (*remote_filename).val as *mut ::core::ffi::c_char,
            remote_lineno as size_t,
            local_path,
            local_line,
        );
        log_map_result(
            result,
            &raw mut (*remote_filename).val as *mut ::core::ffi::c_char,
            remote_lineno,
            *local_path,
            *local_line,
        );
        if !(result == XDEBUG_PATH_MAP_TYPE_UNKNOWN) {
            if result & XDEBUG_PATH_MAP_FLAGS_SKIP != 0 {
                *local_path = xdebug_str_create(
                    &raw mut (*remote_filename).val as *mut ::core::ffi::c_char,
                    (*remote_filename).len,
                );
                *local_line = remote_lineno as size_t;
                *must_free = true_0 != 0;
                return XDEBUG_PATH_MAP_RESULT_SKIP;
            }
            *must_free = false_0 != 0;
            return XDEBUG_PATH_MAP_RESULT_OK;
        }
    }
    *local_path = xdebug_str_create(
        &raw mut (*remote_filename).val as *mut ::core::ffi::c_char,
        (*remote_filename).len,
    );
    *local_line = remote_lineno as size_t;
    *must_free = true_0 != 0;
    return XDEBUG_PATH_MAP_RESULT_UNKNOWN;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_statement_call(
    mut filename: *mut zend_string,
    mut lineno: ::core::ffi::c_int,
) {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut extra_brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<
        xdebug_brk_info,
    >();
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut mapped_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut mapped_lineno: size_t = 0;
    let mut must_free_mapped_path: bool = false_0 != 0;
    if xdebug_globals.globals.debugger.context.do_connect_to_client != 0 {
        xdebug_globals.globals.debugger.context.do_connect_to_client = 0
            as ::core::ffi::c_int;
        xdebug_debug_init_if_requested_on_connect_to_client();
        xdebug_debug_init_if_requested_on_xdebug_break();
    }
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        return;
    }
    if xdebug_globals.globals.base.stack.is_null()
        || xdebug_vector_element_get(
                xdebug_globals.globals.base.stack,
                (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
            )
            .is_null()
    {
        return;
    }
    if xdebug_debugger_map_remote_to_local(
        filename,
        lineno,
        &raw mut mapped_path,
        &raw mut mapped_lineno,
        &raw mut must_free_mapped_path,
    ) == XDEBUG_PATH_MAP_RESULT_SKIP
    {
        return;
    }
    fse = xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
    ) as *mut function_stack_entry;
    if (*fse).user_defined() as ::core::ffi::c_int != 0
        && (*fse).function.type_0 & XFUNC_INCLUDES != 0
        && !(*executor_globals.current_execute_data).func.is_null()
        && (*(*executor_globals.current_execute_data).func).op_array.last
            >= 2 as uint32_t
        && (*executor_globals.current_execute_data)
            .opline
            .offset_from(
                (*(*executor_globals.current_execute_data).func).op_array.opcodes,
            ) as ::core::ffi::c_long
            == (*(*executor_globals.current_execute_data).func)
                .op_array
                .last
                .wrapping_sub(2 as uint32_t) as ::core::ffi::c_long
        && (*(*(*executor_globals.current_execute_data).func)
            .op_array
            .opcodes
            .offset(
                (*(*executor_globals.current_execute_data).func)
                    .op_array
                    .last
                    .wrapping_sub(1 as uint32_t) as isize,
            ))
            .opcode as ::core::ffi::c_int == ZEND_RETURN
        && (*(*(*executor_globals.current_execute_data).func)
            .op_array
            .opcodes
            .offset(
                (*(*executor_globals.current_execute_data).func)
                    .op_array
                    .last
                    .wrapping_sub(1 as uint32_t) as isize,
            ))
            .op1_type as ::core::ffi::c_int == IS_CONST
    {
        return;
    }
    xdebug_globals.globals.debugger.suppress_return_value_step = 0 as ::core::ffi::c_int
        != 0;
    if xdebug_globals.globals.debugger.context.do_break != 0 {
        let mut brk_info: *mut xdebug_brk_info = xdebug_globals
            .globals
            .debugger
            .context
            .pending_breakpoint;
        xdebug_globals.globals.debugger.context.do_break = 0 as ::core::ffi::c_int;
        xdebug_globals.globals.debugger.context.pending_breakpoint = ::core::ptr::null_mut::<
            xdebug_brk_info,
        >();
        if (*xdebug_globals.globals.debugger.context.handler)
            .remote_breakpoint
            .expect(
                "non-null function pointer",
            )(
            &raw mut xdebug_globals.globals.debugger.context,
            xdebug_globals.globals.base.stack,
            mapped_path,
            mapped_lineno as ::core::ffi::c_long,
            XDEBUG_BREAK,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            brk_info,
            ::core::ptr::null_mut::<zval>(),
        ) == 0
        {
            xdebug_mark_debug_connection_not_active();
        }
    } else if xdebug_globals.globals.debugger.context.do_finish != 0
        && finish_condition_met(fse, 0 as ::core::ffi::c_int) != 0
    {
        xdebug_globals.globals.debugger.context.do_finish = 0 as ::core::ffi::c_int;
        if (*xdebug_globals.globals.debugger.context.handler)
            .remote_breakpoint
            .expect(
                "non-null function pointer",
            )(
            &raw mut xdebug_globals.globals.debugger.context,
            xdebug_globals.globals.base.stack,
            mapped_path,
            mapped_lineno as ::core::ffi::c_long,
            XDEBUG_STEP,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<xdebug_brk_info>(),
            ::core::ptr::null_mut::<zval>(),
        ) == 0
        {
            xdebug_mark_debug_connection_not_active();
        }
    } else if xdebug_globals.globals.debugger.context.do_next != 0
        && next_condition_met(fse) != 0
    {
        xdebug_globals.globals.debugger.context.do_next = 0 as ::core::ffi::c_int;
        if (*xdebug_globals.globals.debugger.context.handler)
            .remote_breakpoint
            .expect(
                "non-null function pointer",
            )(
            &raw mut xdebug_globals.globals.debugger.context,
            xdebug_globals.globals.base.stack,
            mapped_path,
            mapped_lineno as ::core::ffi::c_long,
            XDEBUG_STEP,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<xdebug_brk_info>(),
            ::core::ptr::null_mut::<zval>(),
        ) == 0
        {
            xdebug_mark_debug_connection_not_active();
        }
    } else if xdebug_globals.globals.debugger.context.do_step != 0 {
        xdebug_globals.globals.debugger.context.do_step = 0 as ::core::ffi::c_int;
        if (*xdebug_globals.globals.debugger.context.handler)
            .remote_breakpoint
            .expect(
                "non-null function pointer",
            )(
            &raw mut xdebug_globals.globals.debugger.context,
            xdebug_globals.globals.base.stack,
            mapped_path,
            mapped_lineno as ::core::ffi::c_long,
            XDEBUG_STEP,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<xdebug_brk_info>(),
            ::core::ptr::null_mut::<zval>(),
        ) == 0
        {
            xdebug_mark_debug_connection_not_active();
        }
    } else if (*fse).has_line_breakpoints as ::core::ffi::c_int != 0
        && !xdebug_globals.globals.debugger.context.line_breakpoints.is_null()
    {
        let mut break_ok: ::core::ffi::c_int = 0;
        let mut res: ::core::ffi::c_int = 0;
        let mut retval: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        le = (*xdebug_globals.globals.debugger.context.line_breakpoints).head;
        while !le.is_null() {
            extra_brk_info = (*le).ptr as *mut xdebug_brk_info;
            if (*xdebug_globals.globals.debugger.context.handler)
                .break_on_line
                .expect(
                    "non-null function pointer",
                )(
                &raw mut xdebug_globals.globals.debugger.context,
                extra_brk_info,
                filename,
                lineno,
            ) != 0
            {
                break_ok = 1 as ::core::ffi::c_int;
                if !(*extra_brk_info).condition.is_null() {
                    break_ok = 0 as ::core::ffi::c_int;
                    res = xdebug_do_eval(
                        (*extra_brk_info).condition,
                        &raw mut retval,
                        ::core::ptr::null_mut::<*mut zend_string>(),
                    );
                    if res != 0 {
                        break_ok = (zval_get_type(&raw mut retval) as ::core::ffi::c_int
                            == IS_TRUE) as ::core::ffi::c_int;
                        zval_ptr_dtor_nogc(&raw mut retval);
                    }
                }
                if break_ok != 0 && xdebug_handle_hit_value(extra_brk_info) != 0 {
                    if !((*xdebug_globals.globals.debugger.context.handler)
                        .remote_breakpoint
                        .expect(
                            "non-null function pointer",
                        )(
                        &raw mut xdebug_globals.globals.debugger.context,
                        xdebug_globals.globals.base.stack,
                        mapped_path,
                        mapped_lineno as ::core::ffi::c_long,
                        XDEBUG_BREAK,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        extra_brk_info,
                        ::core::ptr::null_mut::<zval>(),
                    ) == 0)
                    {
                        break;
                    }
                    xdebug_mark_debug_connection_not_active();
                    break;
                }
            }
            le = (*le).next as *mut xdebug_llist_element;
        }
    }
    if must_free_mapped_path {
        xdebug_str_free(mapped_path);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_throw_exception_hook(
    mut exception: *mut zend_object,
    mut file: *mut zval,
    mut line: *mut zval,
    mut code: *mut zval,
    mut code_str: *mut ::core::ffi::c_char,
    mut message: *mut zval,
) {
    let mut exception_ce: *mut zend_class_entry = (*exception).ce
        as *mut zend_class_entry;
    let mut extra_brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<
        xdebug_brk_info,
    >();
    let mut mapped_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut mapped_lineno: size_t = 0;
    let mut must_free_mapped_path: bool = false_0 != 0;
    xdebug_debug_init_if_requested_on_error();
    if !xdebug_globals.globals.debugger.remote_connection_enabled
        || !xdebug_globals.globals.debugger.breakpoints_allowed
    {
        return;
    }
    if xdebug_debugger_map_remote_to_local(
        zend_get_executed_filename_ex(),
        zend_get_executed_lineno() as ::core::ffi::c_int,
        &raw mut mapped_path,
        &raw mut mapped_lineno,
        &raw mut must_free_mapped_path,
    ) == XDEBUG_PATH_MAP_RESULT_SKIP
    {
        return;
    }
    let mut exception_breakpoint_found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.suppress_return_value_step = 1 as ::core::ffi::c_int
        != 0;
    if xdebug_hash_extended_find(
        xdebug_globals.globals.debugger.context.exception_breakpoints,
        b"*\0" as *const u8 as *const ::core::ffi::c_char,
        1 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut extra_brk_info as *mut ::core::ffi::c_void
            as *mut *mut ::core::ffi::c_void,
    ) != 0
    {
        exception_breakpoint_found = 1 as ::core::ffi::c_int;
    } else {
        let mut ce_ptr: *mut zend_class_entry = exception_ce;
        loop {
            if xdebug_hash_extended_find(
                xdebug_globals.globals.debugger.context.exception_breakpoints,
                &raw mut (*(*ce_ptr).name).val as *mut ::core::ffi::c_char,
                (*(*ce_ptr).name).len as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                &raw mut extra_brk_info as *mut ::core::ffi::c_void
                    as *mut *mut ::core::ffi::c_void,
            ) != 0
            {
                exception_breakpoint_found = 1 as ::core::ffi::c_int;
            }
            ce_ptr = (*ce_ptr).c2rust_unnamed.parent as *mut zend_class_entry;
            if !(exception_breakpoint_found == 0 && !ce_ptr.is_null()) {
                break;
            }
        }
    }
    if exception_breakpoint_found != 0 && xdebug_handle_hit_value(extra_brk_info) != 0 {
        if (*xdebug_globals.globals.debugger.context.handler)
            .remote_breakpoint
            .expect(
                "non-null function pointer",
            )(
            &raw mut xdebug_globals.globals.debugger.context,
            xdebug_globals.globals.base.stack,
            mapped_path,
            mapped_lineno as ::core::ffi::c_long,
            XDEBUG_BREAK,
            &raw mut (*(*exception_ce).name).val as *mut ::core::ffi::c_char,
            if !code_str.is_null() {
                code_str
            } else if !code.is_null()
                && zval_get_type(code) as ::core::ffi::c_int == IS_STRING
            {
                &raw mut (*(*code).value.str_0).val as *mut ::core::ffi::c_char
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_char>()
            },
            if !message.is_null() {
                &raw mut (*(*message).value.str_0).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            extra_brk_info,
            ::core::ptr::null_mut::<zval>(),
        ) == 0
        {
            xdebug_mark_debug_connection_not_active();
        }
    }
    if must_free_mapped_path {
        xdebug_str_free(mapped_path);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_error_cb(
    mut error_filename: *mut zend_string,
    mut error_lineno: ::core::ffi::c_int,
    mut type_0: ::core::ffi::c_int,
    mut error_type_str: *mut ::core::ffi::c_char,
    mut buffer: *mut ::core::ffi::c_char,
) {
    let mut extra_brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<
        xdebug_brk_info,
    >();
    let mut mapped_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut mapped_lineno: size_t = 0;
    let mut must_free_mapped_path: bool = false_0 != 0;
    xdebug_debug_init_if_requested_on_error();
    if !xdebug_globals.globals.debugger.remote_connection_enabled
        || !xdebug_globals.globals.debugger.breakpoints_allowed
    {
        return;
    }
    if xdebug_debugger_map_remote_to_local(
        error_filename,
        error_lineno,
        &raw mut mapped_path,
        &raw mut mapped_lineno,
        &raw mut must_free_mapped_path,
    ) == XDEBUG_PATH_MAP_RESULT_SKIP
    {
        return;
    }
    if xdebug_globals.globals.debugger.context.send_notifications != 0
        && xdebug_globals.globals.debugger.context.inhibit_notifications == 0
    {
        if (*xdebug_globals.globals.debugger.context.handler)
            .remote_notification
            .expect(
                "non-null function pointer",
            )(
            &raw mut xdebug_globals.globals.debugger.context,
            mapped_path,
            mapped_lineno as ::core::ffi::c_long,
            type_0,
            error_type_str,
            buffer,
        ) == 0
        {
            xdebug_mark_debug_connection_not_active();
        }
    }
    if xdebug_hash_extended_find(
        xdebug_globals.globals.debugger.context.exception_breakpoints,
        error_type_str,
        strlen(error_type_str) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut extra_brk_info as *mut ::core::ffi::c_void
            as *mut *mut ::core::ffi::c_void,
    ) != 0
        || xdebug_hash_extended_find(
            xdebug_globals.globals.debugger.context.exception_breakpoints,
            b"*\0" as *const u8 as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            &raw mut extra_brk_info as *mut ::core::ffi::c_void
                as *mut *mut ::core::ffi::c_void,
        ) != 0
    {
        if xdebug_handle_hit_value(extra_brk_info) != 0 {
            let mut type_str: *mut ::core::ffi::c_char = xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                type_0,
            );
            if (*xdebug_globals.globals.debugger.context.handler)
                .remote_breakpoint
                .expect(
                    "non-null function pointer",
                )(
                &raw mut xdebug_globals.globals.debugger.context,
                xdebug_globals.globals.base.stack,
                mapped_path,
                mapped_lineno as ::core::ffi::c_long,
                XDEBUG_BREAK,
                error_type_str,
                type_str,
                buffer,
                extra_brk_info,
                ::core::ptr::null_mut::<zval>(),
            ) == 0
            {
                xdebug_mark_debug_connection_not_active();
            }
            free(type_str as *mut ::core::ffi::c_void);
        }
    }
    if must_free_mapped_path {
        xdebug_str_free(mapped_path);
    }
}
unsafe extern "C" fn handle_function_breakpoints(
    mut fse: *mut function_stack_entry,
    mut breakpoint_type: ::core::ffi::c_int,
    mut return_value: *mut zval,
) -> bool {
    let mut current_block: u64;
    let mut tmp_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_len: size_t = 0 as size_t;
    let mut extra_brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<
        xdebug_brk_info,
    >();
    let mut mapped_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut mapped_lineno: size_t = 0;
    let mut must_free_mapped_path: bool = false_0 != 0;
    if xdebug_globals.globals.debugger.context.function_breakpoints.is_null()
        || (*xdebug_globals.globals.debugger.context.function_breakpoints).size
            == 0 as size_t
    {
        return true_0 != 0;
    }
    if xdebug_debugger_map_remote_to_local(
        (*fse).filename,
        (*fse).lineno,
        &raw mut mapped_path,
        &raw mut mapped_lineno,
        &raw mut must_free_mapped_path,
    ) == XDEBUG_PATH_MAP_RESULT_SKIP
    {
        return true_0 != 0;
    }
    if (*fse).function.type_0 == XFUNC_NORMAL {
        tmp_len = (2 as size_t)
            .wrapping_add((*(*fse).function.function).len)
            .wrapping_add(1 as size_t);
        tmp_name = malloc(tmp_len) as *mut ::core::ffi::c_char;
        ap_php_snprintf(
            tmp_name,
            tmp_len,
            b"%c/%s\0" as *const u8 as *const ::core::ffi::c_char,
            if breakpoint_type & XDEBUG_BREAKPOINT_TYPE_CALL != 0 {
                'C' as i32
            } else {
                'R' as i32
            },
            &raw mut (*(*fse).function.function).val as *mut ::core::ffi::c_char,
        );
        current_block = 3512920355445576850;
    } else if (*fse).function.type_0 == XFUNC_MEMBER
        || (*fse).function.type_0 == XFUNC_STATIC_MEMBER
    {
        tmp_len = (2 as size_t)
            .wrapping_add((*(*fse).function.object_class).len)
            .wrapping_add(2 as size_t)
            .wrapping_add((*(*fse).function.function).len)
            .wrapping_add(1 as size_t);
        tmp_name = malloc(tmp_len) as *mut ::core::ffi::c_char;
        ap_php_snprintf(
            tmp_name,
            tmp_len,
            b"%c/%s::%s\0" as *const u8 as *const ::core::ffi::c_char,
            if breakpoint_type & XDEBUG_BREAKPOINT_TYPE_CALL != 0 {
                'C' as i32
            } else {
                'R' as i32
            },
            &raw mut (*(*fse).function.object_class).val as *mut ::core::ffi::c_char,
            &raw mut (*(*fse).function.function).val as *mut ::core::ffi::c_char,
        );
        current_block = 3512920355445576850;
    } else {
        current_block = 13150816212254691128;
    }
    match current_block {
        3512920355445576850 => {
            if xdebug_hash_extended_find(
                xdebug_globals.globals.debugger.context.function_breakpoints,
                tmp_name,
                tmp_len.wrapping_sub(1 as size_t) as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                &raw mut extra_brk_info as *mut ::core::ffi::c_void
                    as *mut *mut ::core::ffi::c_void,
            ) != 0
            {
                if (*extra_brk_info).disabled == 0
                    && (*extra_brk_info).function_break_type
                        == breakpoint_type & XDEBUG_BREAKPOINT_TYPES_MASK
                {
                    if xdebug_handle_hit_value(extra_brk_info) != 0 {
                        if (*fse).user_defined() as ::core::ffi::c_int == XDEBUG_BUILT_IN
                            || breakpoint_type & XDEBUG_BREAKPOINT_TYPE_RETURN != 0
                        {
                            if (*xdebug_globals.globals.debugger.context.handler)
                                .remote_breakpoint
                                .expect(
                                    "non-null function pointer",
                                )(
                                &raw mut xdebug_globals.globals.debugger.context,
                                xdebug_globals.globals.base.stack,
                                mapped_path,
                                mapped_lineno as ::core::ffi::c_long,
                                XDEBUG_BREAK,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                extra_brk_info,
                                return_value,
                            ) == 0
                            {
                                free(tmp_name as *mut ::core::ffi::c_void);
                                if must_free_mapped_path {
                                    xdebug_str_free(mapped_path);
                                }
                                return false_0 != 0;
                            }
                        } else {
                            xdebug_globals.globals.debugger.context.do_break = 1
                                as ::core::ffi::c_int;
                            xdebug_globals.globals.debugger.context.pending_breakpoint = extra_brk_info;
                        }
                    }
                }
            }
            free(tmp_name as *mut ::core::ffi::c_void);
        }
        _ => {}
    }
    if must_free_mapped_path {
        xdebug_str_free(mapped_path);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_set_has_line_breakpoints(
    mut fse: *mut function_stack_entry,
) {
    if (*fse).has_line_breakpoints {
        return;
    }
    (*fse).has_line_breakpoints = true_0 != 0;
    xdebug_log_ex(
        XLOG_CHAN_DEBUG,
        XLOG_DEBUG,
        b"HLB\0" as *const u8 as *const ::core::ffi::c_char,
        b"Setting 'has_line_breakpoints on %s (%s:%d)\0" as *const u8
            as *const ::core::ffi::c_char,
        if !(*fse).function.function.is_null() {
            &raw mut (*(*fse).function.function).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_char
        } else {
            b"{no func}\0" as *const u8 as *const ::core::ffi::c_char
        },
        &raw mut (*(*fse).filename).val as *mut ::core::ffi::c_char,
        (*fse).lineno,
    );
}
unsafe extern "C" fn mark_fse_as_having_line_breakpoints(
    mut fse: *mut function_stack_entry,
) {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    if xdebug_globals.globals.debugger.context.line_breakpoints.is_null()
        || (*xdebug_globals.globals.debugger.context.line_breakpoints).size
            == 0 as size_t
    {
        return;
    }
    if (*fse).user_defined() as ::core::ffi::c_int != XDEBUG_USER_DEFINED {
        return;
    }
    let mut current_block_12: u64;
    le = (*xdebug_globals.globals.debugger.context.line_breakpoints).head;
    while !le.is_null() {
        let mut extra_brk_info: *mut xdebug_brk_info = (*le).ptr as *mut xdebug_brk_info;
        let mut executed_filename: *mut zend_string = zend_get_executed_filename_ex();
        if !executed_filename.is_null() {
            if (*fse).function.type_0 == XFUNC_EVAL {
                let mut resolved_filename: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                if !xdebug_debugger_check_evaled_code_zstr(
                    executed_filename,
                    &raw mut resolved_filename,
                ) {
                    current_block_12 = 820271813250567934;
                } else if !zend_string_equals(
                    (*extra_brk_info).filename,
                    resolved_filename,
                ) {
                    zend_string_release(resolved_filename as *mut zend_string);
                    current_block_12 = 820271813250567934;
                } else {
                    zend_string_release(resolved_filename as *mut zend_string);
                    current_block_12 = 17407779659766490442;
                }
            } else if !zend_string_equals(
                (*extra_brk_info).filename,
                executed_filename,
            ) {
                current_block_12 = 820271813250567934;
            } else {
                current_block_12 = 17407779659766490442;
            }
            match current_block_12 {
                820271813250567934 => {}
                _ => {
                    if (*extra_brk_info).resolved_lineno as uint32_t
                        >= (*(*fse).op_array).line_start
                        && (*extra_brk_info).resolved_lineno as uint32_t
                            <= (*(*fse).op_array).line_end
                    {
                        xdebug_debugger_set_has_line_breakpoints(fse);
                        return;
                    }
                }
            }
        }
        le = (*le).next as *mut xdebug_llist_element;
    }
}
unsafe extern "C" fn handle_breakpoints(
    mut fse: *mut function_stack_entry,
    mut breakpoint_type: ::core::ffi::c_int,
    mut return_value: *mut zval,
) -> bool {
    let mut current_block: u64;
    let mut mapped_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut mapped_lineno: size_t = 0;
    let mut must_free_mapped_path: bool = false_0 != 0;
    let mut executed_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !(*fse).has_line_breakpoints {
        mark_fse_as_having_line_breakpoints(fse);
    }
    if !handle_function_breakpoints(fse, breakpoint_type, return_value) {
        return false_0 != 0;
    }
    if xdebug_globals.globals.debugger.context.breakpoint_include_return_value == 0
        || breakpoint_type & XDEBUG_BREAKPOINT_TYPE_RETURN == 0
        || xdebug_globals.globals.debugger.suppress_return_value_step
            as ::core::ffi::c_int != 0 || return_value.is_null()
    {
        return true_0 != 0;
    }
    executed_filename = zend_get_executed_filename_ex();
    if !executed_filename.is_null()
        && xdebug_debugger_map_remote_to_local(
            executed_filename,
            zend_get_executed_lineno() as ::core::ffi::c_int,
            &raw mut mapped_path,
            &raw mut mapped_lineno,
            &raw mut must_free_mapped_path,
        ) == XDEBUG_PATH_MAP_RESULT_SKIP
    {
        return true_0 != 0;
    }
    if must_free_mapped_path {
        xdebug_str_free(mapped_path);
    }
    if xdebug_debugger_map_remote_to_local(
        (*fse).filename,
        (*fse).lineno,
        &raw mut mapped_path,
        &raw mut mapped_lineno,
        &raw mut must_free_mapped_path,
    ) == XDEBUG_PATH_MAP_RESULT_SKIP
    {
        return true_0 != 0;
    }
    if xdebug_globals.globals.debugger.context.do_step != 0 {
        xdebug_globals.globals.debugger.context.do_step = 0 as ::core::ffi::c_int;
        current_block = 4808432441040389987;
    } else if xdebug_globals.globals.debugger.context.do_finish != 0
        && finish_condition_met(fse, 1 as ::core::ffi::c_int) != 0
    {
        xdebug_globals.globals.debugger.context.do_finish = 0 as ::core::ffi::c_int;
        current_block = 4808432441040389987;
    } else {
        current_block = 16268048010110381573;
    }
    match current_block {
        4808432441040389987 => {
            if (*xdebug_globals.globals.debugger.context.handler)
                .remote_breakpoint
                .expect(
                    "non-null function pointer",
                )(
                &raw mut xdebug_globals.globals.debugger.context,
                xdebug_globals.globals.base.stack,
                mapped_path,
                mapped_lineno as ::core::ffi::c_long,
                XDEBUG_BREAK,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<xdebug_brk_info>(),
                return_value,
            ) == 0
            {
                if must_free_mapped_path {
                    xdebug_str_free(mapped_path);
                }
                return false_0 != 0;
            }
        }
        _ => {}
    }
    if must_free_mapped_path {
        xdebug_str_free(mapped_path);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_handle_breakpoints(
    mut fse: *mut function_stack_entry,
    mut breakpoint_type: ::core::ffi::c_int,
    mut return_value: *mut zval,
) {
    if xdebug_globals.globals.debugger.remote_connection_enabled
        && xdebug_globals.globals.debugger.breakpoints_allowed as ::core::ffi::c_int != 0
    {
        if !handle_breakpoints(fse, breakpoint_type, return_value) {
            xdebug_mark_debug_connection_not_active();
        }
    }
}
unsafe extern "C" fn xdebug_ub_write(
    mut string: *const ::core::ffi::c_char,
    mut length: size_t,
) -> size_t {
    if xdebug_globals.globals.debugger.remote_connection_enabled {
        if -(1 as ::core::ffi::c_int)
            == (*xdebug_globals.globals.debugger.context.handler)
                .remote_stream_output
                .expect(
                    "non-null function pointer",
                )(string, length as ::core::ffi::c_uint)
        {
            return 0 as size_t;
        }
    }
    return xdebug_orig_ub_write.expect("non-null function pointer")(string, length);
}
unsafe extern "C" fn xdebug_hook_output_handlers() {
    if xdebug_orig_ub_write.is_none() {
        xdebug_orig_ub_write = sapi_module.ub_write;
        sapi_module.ub_write = Some(
            xdebug_ub_write
                as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
        ) as Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
    }
}
unsafe extern "C" fn xdebug_unhook_output_handlers() {
    sapi_module.ub_write = xdebug_orig_ub_write;
    xdebug_orig_ub_write = None;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_zend_startup() {
    xdebug_hook_output_handlers();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_zend_shutdown() {
    xdebug_unhook_output_handlers();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_minit() {
    xdebug_globals.globals.debugger.breakpoint_count = 0 as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_minfo() {
    php_info_print_table_start();
    php_info_print_table_header(
        2 as ::core::ffi::c_int,
        b"Debugger\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"IDE Key\0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_globals.globals.debugger.ide_key,
    );
    php_info_print_table_end();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_rinit() {
    let mut idekey: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    xdebug_disable_opcache_optimizer();
    xdebug_globals.globals.debugger.ide_key = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    idekey = xdebug_debugger_get_ide_key();
    if !idekey.is_null() && *idekey as ::core::ffi::c_int != 0 {
        if !xdebug_globals.globals.debugger.ide_key.is_null() {
            free(xdebug_globals.globals.debugger.ide_key as *mut ::core::ffi::c_void);
        }
        xdebug_globals.globals.debugger.ide_key = strdup(idekey);
    }
    xdebug_globals.globals.debugger.no_exec = 0 as ::core::ffi::c_uint;
    xdebug_lib_set_active_symbol_table(::core::ptr::null_mut::<HashTable>());
    let mut stop_no_exec: *mut zend_string = zend_string_init(
        b"XDEBUG_SESSION_STOP_NO_EXEC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    if (!zend_hash_find(
            core_globals.http_globals[1 as ::core::ffi::c_int as usize].value.arr,
            stop_no_exec as *mut zend_string,
        )
        .is_null()
        || !zend_hash_find(
                core_globals.http_globals[0 as ::core::ffi::c_int as usize].value.arr,
                stop_no_exec as *mut zend_string,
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
        xdebug_globals.globals.debugger.no_exec = 1 as ::core::ffi::c_uint;
    }
    zend_string_release(stop_no_exec as *mut zend_string);
    xdebug_mark_debug_connection_not_active();
    xdebug_globals.globals.debugger.breakpoints_allowed = 1 as ::core::ffi::c_int != 0;
    xdebug_globals.globals.debugger.suppress_return_value_step = 0 as ::core::ffi::c_int
        != 0;
    xdebug_globals.globals.debugger.detached = 0 as ::core::ffi::c_int != 0;
    xdebug_globals.globals.debugger.breakable_lines_map = xdebug_hash_alloc(
        2048 as ::core::ffi::c_int,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut xdebug_lines_list) -> ()>,
            xdebug_hash_dtor_t,
        >(
            Some(
                xdebug_line_list_dtor
                    as unsafe extern "C" fn(*mut xdebug_lines_list) -> (),
            ),
        ),
    );
    xdebug_globals.globals.debugger.function_count = 0 as size_t;
    xdebug_globals.globals.debugger.class_count = 0 as size_t;
    xdebug_globals.globals.debugger.context.program_name = ::core::ptr::null_mut::<
        zend_string,
    >();
    xdebug_globals.globals.debugger.context.list.last_filename = ::core::ptr::null_mut::<
        zend_string,
    >();
    xdebug_globals.globals.debugger.context.list.last_line = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_break = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.pending_breakpoint = ::core::ptr::null_mut::<
        xdebug_brk_info,
    >();
    xdebug_globals.globals.debugger.context.do_step = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_next = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_finish = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_connect_to_client = 0
        as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.connected_hostname = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    xdebug_globals.globals.debugger.context.connected_port = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.detached_message = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_post_deactivate() {
    if xdebug_globals.globals.debugger.remote_connection_enabled {
        (*xdebug_globals.globals.debugger.context.handler)
            .remote_deinit
            .expect(
                "non-null function pointer",
            )(&raw mut xdebug_globals.globals.debugger.context);
        xdebug_close_socket(xdebug_globals.globals.debugger.context.socket);
    }
    if !xdebug_globals.globals.debugger.context.program_name.is_null() {
        zend_string_release(
            xdebug_globals.globals.debugger.context.program_name as *mut zend_string,
        );
    }
    if !xdebug_globals.globals.debugger.ide_key.is_null() {
        free(xdebug_globals.globals.debugger.ide_key as *mut ::core::ffi::c_void);
        xdebug_globals.globals.debugger.ide_key = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    if !xdebug_globals.globals.debugger.context.list.last_filename.is_null() {
        zend_string_release(
            xdebug_globals.globals.debugger.context.list.last_filename
                as *mut zend_string,
        );
        xdebug_globals.globals.debugger.context.list.last_filename = ::core::ptr::null_mut::<
            zend_string,
        >();
    }
    xdebug_hash_destroy(xdebug_globals.globals.debugger.breakable_lines_map);
    xdebug_globals.globals.debugger.breakable_lines_map = ::core::ptr::null_mut::<
        xdebug_hash,
    >();
    if !xdebug_globals.globals.debugger.context.connected_hostname.is_null() {
        free(
            xdebug_globals.globals.debugger.context.connected_hostname
                as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.debugger.context.connected_hostname = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    if !xdebug_globals.globals.debugger.context.detached_message.is_null() {
        free(
            xdebug_globals.globals.debugger.context.detached_message
                as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.debugger.context.detached_message = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_get_breakable_lines_from_oparray(
    mut opa: *mut zend_op_array,
) -> *mut xdebug_set {
    let mut i: ::core::ffi::c_int = 0;
    let mut tmp: *mut xdebug_set = ::core::ptr::null_mut::<xdebug_set>();
    tmp = xdebug_set_create(
        ((*opa).line_end as ::core::ffi::c_uint).wrapping_add(1 as ::core::ffi::c_uint),
    );
    i = 0 as ::core::ffi::c_int;
    while (i as uint32_t) < (*opa).last {
        if (*(*opa).opcodes.offset(i as isize)).opcode as ::core::ffi::c_int
            == ZEND_EXT_STMT
        {
            xdebug_set_add(
                tmp,
                (*(*opa).opcodes.offset(i as isize)).lineno as ::core::ffi::c_uint,
            );
        }
        i += 1;
    }
    return tmp;
}
unsafe extern "C" fn xdebug_function_lines_map_dtor(
    mut lines_map: *mut xdebug_function_lines_map_item,
) {
    xdebug_set_free((*lines_map).lines_breakable);
    free(lines_map as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn xdebug_line_list_dtor(mut line_list: *mut xdebug_lines_list) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*line_list).count {
        xdebug_function_lines_map_dtor(*(*line_list).functions.offset(i as isize));
        i = i.wrapping_add(1);
    }
    free((*line_list).functions as *mut ::core::ffi::c_void);
    free(line_list as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn get_file_function_line_list(
    mut filename: *mut zend_string,
) -> *mut xdebug_lines_list {
    let mut lines_list: *mut xdebug_lines_list = ::core::ptr::null_mut::<
        xdebug_lines_list,
    >();
    if xdebug_hash_extended_find(
        xdebug_globals.globals.debugger.breakable_lines_map,
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        (*filename).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut lines_list as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
    ) != 0
    {
        return lines_list;
    }
    lines_list = malloc(::core::mem::size_of::<xdebug_lines_list>() as size_t)
        as *mut xdebug_lines_list;
    (*lines_list).count = 0 as size_t;
    (*lines_list).size = 0 as size_t;
    (*lines_list).functions = ::core::ptr::null_mut::<
        *mut xdebug_function_lines_map_item,
    >();
    xdebug_hash_add_or_update(
        xdebug_globals.globals.debugger.breakable_lines_map,
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        (*filename).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        lines_list as *mut ::core::ffi::c_void,
    );
    return lines_list;
}
unsafe extern "C" fn add_function_to_lines_list(
    mut lines_list: *mut xdebug_lines_list,
    mut opa: *mut zend_op_array,
) {
    let mut map_item: *mut xdebug_function_lines_map_item = malloc(
        ::core::mem::size_of::<xdebug_function_lines_map_item>() as size_t,
    ) as *mut xdebug_function_lines_map_item;
    (*map_item).line_start = (*opa).line_start as size_t;
    (*map_item).line_end = (*opa).line_end as size_t;
    (*map_item).line_span = (*opa).line_end.wrapping_sub((*opa).line_start) as size_t;
    (*map_item).lines_breakable = xdebug_debugger_get_breakable_lines_from_oparray(opa);
    if (*lines_list).count >= (*lines_list).size {
        (*lines_list).size = if (*lines_list).size == 0 as size_t {
            16 as size_t
        } else {
            (*lines_list).size.wrapping_mul(2 as size_t)
        };
        (*lines_list).functions = realloc(
            (*lines_list).functions as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut xdebug_function_lines_map_item>() as size_t)
                .wrapping_mul((*lines_list).size),
        ) as *mut *mut xdebug_function_lines_map_item;
    }
    let ref mut fresh0 = *(*lines_list).functions.offset((*lines_list).count as isize);
    *fresh0 = map_item;
    (*lines_list).count = (*lines_list).count.wrapping_add(1);
    if (*opa).num_dynamic_func_defs != 0 {
        let mut i: uint32_t = 0;
        i = 0 as uint32_t;
        while i < (*opa).num_dynamic_func_defs {
            add_function_to_lines_list(
                lines_list,
                *(*opa).dynamic_func_defs.offset(i as isize),
            );
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn resolve_breakpoints_for_function(
    mut lines_list: *mut xdebug_lines_list,
    mut opa: *mut zend_op_array,
) {
    add_function_to_lines_list(lines_list, opa);
}
unsafe extern "C" fn resolve_breakpoints_for_property_hooks(
    mut file_function_lines_list: *mut xdebug_lines_list,
    mut ce: *mut zend_class_entry,
    mut filename: *mut zend_string,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut prop_info: *mut zend_property_info = ::core::ptr::null_mut::<
        zend_property_info,
    >();
    let mut __ht: *const HashTable = &raw mut (*ce).properties_info;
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
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            prop_info = (*_z).value.ptr as *mut zend_property_info;
            if !(*prop_info).hooks.is_null() {
                i = 0 as ::core::ffi::c_int;
                while i < ZEND_PROPERTY_HOOK_COUNT {
                    if !(*(*prop_info).hooks.offset(i as isize)).is_null() {
                        if (**(*prop_info).hooks.offset(i as isize)).op_array.type_0
                            as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
                        {
                            if !((*filename).len
                                != (*(**(*prop_info).hooks.offset(i as isize))
                                    .op_array
                                    .filename)
                                    .len)
                            {
                                if !(strcmp(
                                    &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                    &raw mut (*(**(*prop_info).hooks.offset(i as isize))
                                        .op_array
                                        .filename)
                                        .val as *mut ::core::ffi::c_char,
                                ) != 0 as ::core::ffi::c_int)
                                {
                                    resolve_breakpoints_for_function(
                                        file_function_lines_list,
                                        &raw mut (**(*prop_info).hooks.offset(i as isize)).op_array,
                                    );
                                }
                            }
                        }
                    }
                    i += 1;
                }
            }
        }
        _p = _p.offset(1);
    }
}
unsafe extern "C" fn resolve_breakpoints_for_class(
    mut file_function_lines_list: *mut xdebug_lines_list,
    mut ce: *mut zend_class_entry,
    mut filename: *mut zend_string,
) {
    let mut function_op_array: *mut zend_op_array = ::core::ptr::null_mut::<
        zend_op_array,
    >();
    let mut __ht: *const HashTable = &raw mut (*ce).function_table;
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
    while _count > 0 as uint32_t {
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            function_op_array = (*_z).value.ptr as *mut zend_op_array;
            if (*function_op_array).type_0 as ::core::ffi::c_int
                != ZEND_INTERNAL_FUNCTION
            {
                if !((*filename).len != (*(*function_op_array).filename).len) {
                    if !(strcmp(
                        &raw mut (*filename).val as *mut ::core::ffi::c_char,
                        &raw mut (*(*function_op_array).filename).val
                            as *mut ::core::ffi::c_char,
                    ) != 0 as ::core::ffi::c_int)
                    {
                        resolve_breakpoints_for_function(
                            file_function_lines_list,
                            function_op_array,
                        );
                    }
                }
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    resolve_breakpoints_for_property_hooks(file_function_lines_list, ce, filename);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_compile_file(mut op_array: *mut zend_op_array) {
    let mut function_op_array: *mut zend_op_array = ::core::ptr::null_mut::<
        zend_op_array,
    >();
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    let mut file_function_lines_list: *mut xdebug_lines_list = ::core::ptr::null_mut::<
        xdebug_lines_list,
    >();
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        return;
    }
    if xdebug_globals.globals.debugger.breakable_lines_map.is_null() {
        return;
    }
    file_function_lines_list = get_file_function_line_list((*op_array).filename);
    let mut __ht: *const HashTable = compiler_globals.function_table;
    let mut _idx: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    while _idx > 0 as uint32_t {
        _z = (_z as *mut ::core::ffi::c_char).offset(-(_size as isize)) as *mut zval;
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            function_op_array = (*_z).value.ptr as *mut zend_op_array;
            if _idx as size_t == xdebug_globals.globals.debugger.function_count {
                break;
            }
            if (*function_op_array).type_0 as ::core::ffi::c_int
                != ZEND_INTERNAL_FUNCTION
            {
                resolve_breakpoints_for_function(
                    file_function_lines_list,
                    function_op_array,
                );
            }
        }
        _idx = _idx.wrapping_sub(1);
    }
    xdebug_globals.globals.debugger.function_count = (*compiler_globals.function_table)
        .nNumUsed as size_t;
    let mut __ht_0: *const HashTable = compiler_globals.class_table;
    let mut _idx_0: uint32_t = (*__ht_0).nNumUsed;
    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize) as *mut zval;
    while _idx_0 > 0 as uint32_t {
        _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(-(_size_0 as isize))
            as *mut zval;
        if !((zval_get_type(_z_0) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            class_entry = (*_z_0).value.ptr as *mut zend_class_entry;
            if _idx_0 as size_t == xdebug_globals.globals.debugger.class_count {
                break;
            }
            if !((*class_entry).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS) {
                resolve_breakpoints_for_class(
                    file_function_lines_list,
                    class_entry,
                    (*op_array).filename,
                );
            }
        }
        _idx_0 = _idx_0.wrapping_sub(1);
    }
    xdebug_globals.globals.debugger.class_count = (*compiler_globals.class_table)
        .nNumUsed as size_t;
    add_function_to_lines_list(file_function_lines_list, op_array);
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        return;
    }
    (*xdebug_globals.globals.debugger.context.handler)
        .resolve_breakpoints
        .expect(
            "non-null function pointer",
        )(&raw mut xdebug_globals.globals.debugger.context, (*op_array).filename);
}
unsafe extern "C" fn resolve_breakpoints_for_eval(
    mut eval_id: ::core::ffi::c_int,
    mut opa: *mut zend_op_array,
) {
    let mut lines_list: *mut xdebug_lines_list = ::core::ptr::null_mut::<
        xdebug_lines_list,
    >();
    let mut eval_filename: *mut ::core::ffi::c_char = xdebug_sprintf(
        b"dbgp://%d\0" as *const u8 as *const ::core::ffi::c_char,
        eval_id,
    );
    let mut eval_string: *mut zend_string = zend_string_init(
        eval_filename,
        strlen(eval_filename),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    lines_list = get_file_function_line_list(eval_string);
    add_function_to_lines_list(lines_list, opa);
    resolve_breakpoints_for_function(lines_list, opa);
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        zend_string_release(eval_string as *mut zend_string);
        free(eval_filename as *mut ::core::ffi::c_void);
        return;
    }
    (*xdebug_globals.globals.debugger.context.handler)
        .resolve_breakpoints
        .expect(
            "non-null function pointer",
        )(&raw mut xdebug_globals.globals.debugger.context, eval_string);
    zend_string_release(eval_string as *mut zend_string);
    free(eval_filename as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_register_eval(
    mut fse: *mut function_stack_entry,
) {
    if xdebug_globals.globals.debugger.remote_connection_enabled
        && (*xdebug_globals.globals.debugger.context.handler).register_eval_id.is_some()
    {
        let mut eval_id: ::core::ffi::c_int = (*xdebug_globals
            .globals
            .debugger
            .context
            .handler)
            .register_eval_id
            .expect(
                "non-null function pointer",
            )(&raw mut xdebug_globals.globals.debugger.context, fse);
        resolve_breakpoints_for_eval(eval_id, (*fse).op_array);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_debugger_restart_if_pid_changed() {
    let mut pid: zend_ulong = 0;
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        return;
    }
    pid = xdebug_get_pid();
    if xdebug_globals.globals.debugger.remote_connection_pid != pid {
        xdebug_restart_debugger();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_break(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    xdebug_debug_init_if_requested_on_xdebug_break();
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    xdebug_globals.globals.debugger.context.do_break = 1 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.pending_breakpoint = ::core::ptr::null_mut::<
        xdebug_brk_info,
    >();
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_connect_to_client(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    xdebug_globals.globals.debugger.context.do_connect_to_client = 1
        as ::core::ffi::c_int;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_is_debugger_active(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    (*return_value).u1.type_info = (if xdebug_globals
        .globals
        .debugger
        .remote_connection_enabled
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_notify(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut data,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fse = xdebug_get_stack_frame(0 as ::core::ffi::c_int);
    (*xdebug_globals.globals.debugger.context.handler)
        .user_notification
        .expect(
            "non-null function pointer",
        )(
        &raw mut xdebug_globals.globals.debugger.context,
        (*fse).filename,
        (*fse).lineno as ::core::ffi::c_long,
        data,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
pub const XLOG_INFO: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const XLOG_DEBUG: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const XLOG_CHAN_DEBUG: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XLOG_CHAN_PATHMAP: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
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
