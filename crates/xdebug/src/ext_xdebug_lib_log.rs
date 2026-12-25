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
extern "C" {
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    static mut module_registry: HashTable;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn php_log_err_with_severity(
        log_message: *const ::core::ffi::c_char,
        syslog_type_int: ::core::ffi::c_int,
    );
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addl(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        le: ::core::ffi::c_int,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_add_va_fmt(
        xs: *mut xdebug_str,
        fmt: *const ::core::ffi::c_char,
        argv: ::core::ffi::VaList,
    );
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_destroy(s: *mut xdebug_str);
    fn zend_html_puts(s: *const ::core::ffi::c_char, len: size_t);
    fn xdebug_get_pid() -> zend_ulong;
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_fopen(
        fname: *mut ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        extension: *const ::core::ffi::c_char,
        new_fname: *mut *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn xdebug_get_profiler_filename() -> *mut ::core::ffi::c_char;
    fn xdebug_get_trace_filename() -> *mut ::core::ffi::c_char;
    fn xdebug_get_nanotime() -> uint64_t;
    fn xdebug_nanotime_to_chars(
        nanotime: uint64_t,
        precision: ::core::ffi::c_uchar,
    ) -> *mut ::core::ffi::c_char;
    static mut sapi_module: sapi_module_struct;
    fn php_info_print_table_colspan_header(
        num_cols: ::core::ffi::c_int,
        header: *const ::core::ffi::c_char,
    );
    fn php_info_print_table_header(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    static mut xdebug_globals: zend_xdebug_globals;
    static mut php_ini_opened_path: *mut ::core::ffi::c_char;
    static mut php_ini_scanned_path: *mut ::core::ffi::c_char;
    static mut php_ini_scanned_files: *mut ::core::ffi::c_char;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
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
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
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
    pub last_exception_trace: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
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
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_settings_t {
    pub output_name: *mut ::core::ffi::c_char,
}
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_globals_t {
    pub active: zend_bool,
    pub file: *mut FILE,
    pub filename: *mut ::core::ffi::c_char,
}
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct gzFile_s {
    pub have: ::core::ffi::c_uint,
    pub next: *mut ::core::ffi::c_uchar,
    pub pos: off64_t,
}
pub type gzFile = *mut gzFile_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_file {
    pub type_0: ::core::ffi::c_int,
    pub fp: C2RustUnnamed_18,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type xdebug_file = _xdebug_file;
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
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_settings_t {
    pub profiler_output_name: *mut ::core::ffi::c_char,
    pub profiler_append: zend_bool,
}
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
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
pub union C2RustUnnamed_20 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_globals_t {
    pub trace_handler: *mut xdebug_trace_handler_t,
    pub trace_context: *mut ::core::ffi::c_void,
}
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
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
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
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
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type sapi_module_struct = _sapi_module_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_22,
    pub settings: C2RustUnnamed_21,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_runtime_page {
    pub page: ::core::ffi::c_int,
    pub current_element_nr: ::core::ffi::c_int,
    pub start_element_nr: ::core::ffi::c_int,
    pub end_element_nr: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_export_options {
    pub max_children: ::core::ffi::c_int,
    pub max_data: ::core::ffi::c_int,
    pub max_depth: ::core::ffi::c_int,
    pub show_hidden: ::core::ffi::c_int,
    pub extended_properties: ::core::ffi::c_int,
    pub encode_as_extended_property: ::core::ffi::c_int,
    pub show_location: ::core::ffi::c_int,
    pub runtime: *mut xdebug_var_runtime_page,
    pub no_decoration: ::core::ffi::c_int,
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_INI_DISPLAY_ORIG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INI_DISPLAY_ACTIVE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const LOG_NOTICE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const XDEBUG_MODE_DEVELOP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const XDEBUG_MODE_COVERAGE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const XDEBUG_MODE_STEP_DEBUG: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const XDEBUG_MODE_GCSTATS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const XDEBUG_MODE_PROFILING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const XDEBUG_MODE_TRACING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const XDEBUG_VERSION: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"3.5.4-dev\0")
};
#[no_mangle]
pub unsafe extern "C" fn xdebug_lib_docs_base() -> *mut ::core::ffi::c_char {
    let mut env: *mut ::core::ffi::c_char = getenv(
        b"XDEBUG_DOCS_BASE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(env.is_null()) {
        return env;
    }
    return b"https://xdebug.org/docs/\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub static mut xdebug_level_msg_prefix: [*const ::core::ffi::c_char; 11] = [
    b"C\0" as *const u8 as *const ::core::ffi::c_char,
    b"E\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"W\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"I\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"D\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut xdebug_log_prefix: [*const ::core::ffi::c_char; 11] = [
    b"CRIT:\0" as *const u8 as *const ::core::ffi::c_char,
    b"ERR: \0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"WARN: \0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"INFO: \0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"DEBUG: \0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut xdebug_log_prefix_emoji: [*const ::core::ffi::c_char; 11] = [
    b"\xE2\x98\xA0\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xF0\x9F\x9B\x91 \0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE2\x9A\xA0\xEF\xB8\x8F \0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xF0\x9F\x9B\x88 \0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE2\x80\xA2 \0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut xdebug_channel_msg_prefix: [*const ::core::ffi::c_char; 9] = [
    b"CFG-\0" as *const u8 as *const ::core::ffi::c_char,
    b"LOG-\0" as *const u8 as *const ::core::ffi::c_char,
    b"DBG-\0" as *const u8 as *const ::core::ffi::c_char,
    b"GC-\0" as *const u8 as *const ::core::ffi::c_char,
    b"PROF-\0" as *const u8 as *const ::core::ffi::c_char,
    b"TRACE-\0" as *const u8 as *const ::core::ffi::c_char,
    b"COV-\0" as *const u8 as *const ::core::ffi::c_char,
    b"BASE-\0" as *const u8 as *const ::core::ffi::c_char,
    b"PATHMAP-\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut xdebug_channel_name: [*const ::core::ffi::c_char; 9] = [
    b"[Config] \0" as *const u8 as *const ::core::ffi::c_char,
    b"[Log Files] \0" as *const u8 as *const ::core::ffi::c_char,
    b"[Step Debug] \0" as *const u8 as *const ::core::ffi::c_char,
    b"[GC Stats] \0" as *const u8 as *const ::core::ffi::c_char,
    b"[Profiler] \0" as *const u8 as *const ::core::ffi::c_char,
    b"[Tracing] \0" as *const u8 as *const ::core::ffi::c_char,
    b"[Coverage] \0" as *const u8 as *const ::core::ffi::c_char,
    b"[Base] \0" as *const u8 as *const ::core::ffi::c_char,
    b"[Path Mapping] \0" as *const u8 as *const ::core::ffi::c_char,
];
#[inline]
unsafe extern "C" fn xdebug_internal_log(
    mut channel: ::core::ffi::c_int,
    mut log_level: ::core::ffi::c_int,
    mut message: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut pid: zend_ulong = 0;
    if php_zend_type_core::ptr_is_absent(xdebug_globals.globals.library.log_file.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    pid = xdebug_get_pid();
    if !xdebug_globals.globals.library.log_opened_message_sent
        && php_zend_type_core::ptr_is_present(xdebug_globals.globals.library.log_open_timestring.is_null())
    {
        xdebug_globals.globals.library.log_opened_message_sent = 1 as ::core::ffi::c_int
            != 0;
        fprintf(
            xdebug_globals.globals.library.log_file,
            b"[%lu] Log opened at %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            pid,
            xdebug_globals.globals.library.log_open_timestring,
        );
        fflush(xdebug_globals.globals.library.log_file);
        free(
            xdebug_globals.globals.library.log_open_timestring
                as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.library.log_open_timestring = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    fprintf(
        xdebug_globals.globals.library.log_file,
        b"[%lu] %s%s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        pid,
        xdebug_channel_name[channel as usize],
        xdebug_log_prefix[log_level as usize],
        message,
    );
    fflush(xdebug_globals.globals.library.log_file);
    return 1 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn xdebug_diagnostic_log(
    mut channel: ::core::ffi::c_int,
    mut log_level: ::core::ffi::c_int,
    mut error_code: *const ::core::ffi::c_char,
    mut message: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_absent(xdebug_globals.globals.library.diagnosis_buffer.is_null()) || log_level > XLOG_WARN
    {
        return;
    }
    if php_zend_type_core::value_is_nonzero(sapi_module.phpinfo_as_text) {
        xdebug_str_add(
            xdebug_globals.globals.library.diagnosis_buffer,
            xdebug_channel_name[channel as usize],
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            xdebug_globals.globals.library.diagnosis_buffer,
            xdebug_log_prefix[log_level as usize],
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            xdebug_globals.globals.library.diagnosis_buffer,
            message,
            0 as ::core::ffi::c_int,
        );
    } else {
        xdebug_str_addl(
            xdebug_globals.globals.library.diagnosis_buffer,
            b"<tr><td class=\"i\">\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"<tr><td class=\"i\">\0" as *const u8 as *const ::core::ffi::c_char)
                as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            xdebug_globals.globals.library.diagnosis_buffer,
            xdebug_log_prefix_emoji[log_level as usize],
            0 as ::core::ffi::c_int,
        );
        xdebug_str_addl(
            xdebug_globals.globals.library.diagnosis_buffer,
            b"</td><td class=\"v\">\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"</td><td class=\"v\">\0" as *const u8 as *const ::core::ffi::c_char)
                as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            xdebug_globals.globals.library.diagnosis_buffer,
            xdebug_channel_name[channel as usize],
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            xdebug_globals.globals.library.diagnosis_buffer,
            message,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_addl(
            xdebug_globals.globals.library.diagnosis_buffer,
            b"</td><td class=\"d\"><a href=\"\0" as *const u8
                as *const ::core::ffi::c_char,
            strlen(
                b"</td><td class=\"d\"><a href=\"\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            xdebug_globals.globals.library.diagnosis_buffer,
            xdebug_lib_docs_base(),
            0 as ::core::ffi::c_int,
        );
        xdebug_str_addl(
            xdebug_globals.globals.library.diagnosis_buffer,
            b"errors#\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"errors#\0" as *const u8 as *const ::core::ffi::c_char)
                as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            xdebug_globals.globals.library.diagnosis_buffer,
            xdebug_channel_msg_prefix[channel as usize],
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            xdebug_globals.globals.library.diagnosis_buffer,
            xdebug_level_msg_prefix[log_level as usize],
            0 as ::core::ffi::c_int,
        );
        if php_zend_type_core::ptr_is_present(error_code.is_null()) {
            xdebug_str_addc(
                xdebug_globals.globals.library.diagnosis_buffer,
                '-' as i32 as ::core::ffi::c_char,
            );
            xdebug_str_add(
                xdebug_globals.globals.library.diagnosis_buffer,
                error_code,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_str_addl(
            xdebug_globals.globals.library.diagnosis_buffer,
            b"\">\xE2\x8A\x95</a></td></tr>\0" as *const u8
                as *const ::core::ffi::c_char,
            strlen(
                b"\">\xE2\x8A\x95</a></td></tr>\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    xdebug_str_addc(
        xdebug_globals.globals.library.diagnosis_buffer,
        '\n' as i32 as ::core::ffi::c_char,
    );
}
#[inline]
unsafe extern "C" fn xdebug_php_log(
    mut channel: ::core::ffi::c_int,
    mut log_level: ::core::ffi::c_int,
    mut error_code: *const ::core::ffi::c_char,
    mut message: *const ::core::ffi::c_char,
) {
    let mut formatted_message: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    if log_level > XLOG_ERR {
        return;
    }
    xdebug_str_addl(
        &raw mut formatted_message,
        b"Xdebug: \0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Xdebug: \0" as *const u8 as *const ::core::ffi::c_char)
            as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_str_add(
        &raw mut formatted_message,
        xdebug_channel_name[channel as usize],
        0 as ::core::ffi::c_int,
    );
    xdebug_str_add(&raw mut formatted_message, message, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(error_code.is_null()) && log_level == XLOG_CRIT {
        xdebug_str_addl(
            &raw mut formatted_message,
            b" (See: \0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b" (See: \0" as *const u8 as *const ::core::ffi::c_char)
                as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            &raw mut formatted_message,
            xdebug_lib_docs_base(),
            0 as ::core::ffi::c_int,
        );
        xdebug_str_addl(
            &raw mut formatted_message,
            b"errors#\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"errors#\0" as *const u8 as *const ::core::ffi::c_char)
                as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            &raw mut formatted_message,
            xdebug_channel_msg_prefix[channel as usize],
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            &raw mut formatted_message,
            xdebug_level_msg_prefix[log_level as usize],
            0 as ::core::ffi::c_int,
        );
        xdebug_str_addc(&raw mut formatted_message, '-' as i32 as ::core::ffi::c_char);
        xdebug_str_add(&raw mut formatted_message, error_code, 0 as ::core::ffi::c_int);
        xdebug_str_addc(&raw mut formatted_message, ')' as i32 as ::core::ffi::c_char);
    }
    php_log_err_with_severity(formatted_message.d, LOG_NOTICE);
    xdebug_str_destroy(&raw mut formatted_message);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_log_ex(
    mut channel: ::core::ffi::c_int,
    mut log_level: ::core::ffi::c_int,
    mut error_code: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut message: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut argv: crate::valist::VaListImpl;
    let mut logged_to_xdebug_log: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if xdebug_globals.settings.library.log_level < log_level as zend_long {
        return;
    }
    argv = crate::valist::VaListImpl::from_va_list(args.clone());
    xdebug_str_add_va_fmt(&raw mut message, fmt, argv.as_va_list());
    logged_to_xdebug_log = xdebug_internal_log(channel, log_level, message.d);
    xdebug_diagnostic_log(channel, log_level, error_code, message.d);
    if php_zend_type_core::value_is_zero(logged_to_xdebug_log)
        || xdebug_globals.settings.library.log_level == XLOG_CRIT as zend_long
    {
        xdebug_php_log(channel, log_level, error_code, message.d);
    }
    xdebug_str_destroy(&raw mut message);
}
unsafe extern "C" fn log_filename_not_opened(
    mut channel: ::core::ffi::c_int,
    mut directory: *const ::core::ffi::c_char,
    mut filename: *const ::core::ffi::c_char,
) {
    let mut full_filename: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    if php_zend_type_core::ptr_is_present(directory.is_null()) {
        xdebug_str_add(&raw mut full_filename, directory, 0 as ::core::ffi::c_int);
        if !(*directory.offset(strlen(directory).wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int == '/' as i32)
        {
            xdebug_str_addc(
                &raw mut full_filename,
                DEFAULT_SLASH as ::core::ffi::c_char,
            );
        }
    }
    xdebug_str_add(&raw mut full_filename, filename, 0 as ::core::ffi::c_int);
    xdebug_log_ex(
        channel,
        XLOG_ERR,
        b"OPEN\0" as *const u8 as *const ::core::ffi::c_char,
        b"File '%s' could not be opened.\0" as *const u8 as *const ::core::ffi::c_char,
        full_filename.d,
    );
    xdebug_str_destroy(&raw mut full_filename);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_log_diagnose_permissions(
    mut channel: ::core::ffi::c_int,
    mut directory: *const ::core::ffi::c_char,
    mut filename: *const ::core::ffi::c_char,
) {
    let mut dir_info: stat = stat {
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
    log_filename_not_opened(channel, directory, filename);
    if php_zend_type_core::ptr_is_absent(directory.is_null()) {
        return;
    }
    if stat(directory, &raw mut dir_info) == -(1 as ::core::ffi::c_int) {
        xdebug_log_ex(
            channel,
            XLOG_WARN,
            b"STAT\0" as *const u8 as *const ::core::ffi::c_char,
            b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char,
            directory,
            strerror(*__errno_location()),
        );
        return;
    }
    if !(dir_info.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t) {
        xdebug_log_ex(
            channel,
            XLOG_WARN,
            b"NOTDIR\0" as *const u8 as *const ::core::ffi::c_char,
            b"The path '%s' is not a directory.\0" as *const u8
                as *const ::core::ffi::c_char,
            directory,
        );
        return;
    }
    xdebug_log_ex(
        channel,
        XLOG_WARN,
        b"PERM\0" as *const u8 as *const ::core::ffi::c_char,
        b"The path '%s' has the permissions: 0%03o.\0" as *const u8
            as *const ::core::ffi::c_char,
        directory,
        dir_info.st_mode & 0o777 as __mode_t,
    );
}
unsafe extern "C" fn xdebug_info_printf(
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: size_t = 0;
    let mut written: size_t = 0;
    let mut argv: crate::valist::VaListImpl;
    argv = crate::valist::VaListImpl::from_va_list(args.clone());
    len = zend_vspprintf(&raw mut buf, 0 as size_t, fmt, argv.as_va_list());
    written = php_output_write(buf, len);
    _efree(buf as *mut ::core::ffi::c_void);
    return written as ::core::ffi::c_int;
}
unsafe extern "C" fn print_logo() {
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        let mut __str: *const ::core::ffi::c_char = b"<tr><td colspan=\"2\" class=\"l\">\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str, strlen(__str));
        let mut __str_0: *const ::core::ffi::c_char = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"176\" height=\"91\" viewBox=\"0 0 351 181\"><title>Xdebug</title><g fill=\"none\" fill-rule=\"evenodd\" stroke=\"#FFF\"><g transform=\"translate(5 5)\"><path fill=\"#317E1E\" fill-rule=\"nonzero\" stroke-width=\"5\" d=\"M127.9 85.5l68.2 70.7.4 17.3h-38.6l-60.8-59.7-60 59.7h-39v-17.6l69.7-69.8-69.6-71.2V-2.5h38.7l60.2 60 61-60h38.3v16l-68.5 72z\"></path><circle cx=\"75.9\" cy=\"74.6\" r=\"3.5\" stroke-opacity=\".8\" stroke-width=\"4\"></circle><circle cx=\"105.1\" cy=\"85\" r=\"3.5\" stroke-opacity=\".8\" stroke-width=\"4\"></circle><circle cx=\"158.4\" cy=\"15\" r=\"3.5\" stroke-opacity=\".8\" stroke-width=\"4\"></circle><circle cx=\"50.9\" cy=\"140\" r=\"3.5\" stroke-opacity=\".8\" stroke-width=\"4\"></circle><circle cx=\"180.4\" cy=\"158.5\" r=\"3.5\" stroke-opacity=\".8\" stroke-width=\"4\"></circle><path stroke-linecap=\"square\" stroke-linejoin=\"round\" stroke-width=\"4\" d=\"M32.6 158.2L42 149M104.3 69.1l49.4-49.4\"></path><path stroke-linejoin=\"round\" stroke-width=\"4\" d=\"M102.3 82.7L30.3 10H11.2M167.4 10H183M11.2 160.7l79.2-78\"></path><path stroke-linejoin=\"round\" stroke-opacity=\".7\" stroke-width=\"4\" d=\"M116.3 74.6L181 10\"></path><path stroke-linejoin=\"round\" stroke-width=\"4\" d=\"M20.7 19.7l52.7 52.6\"></path><path stroke-linejoin=\"round\" stroke-opacity=\".7\" stroke-width=\"4\" d=\"M116.3 96.7l32 32\"></path><path stroke-linejoin=\"round\" stroke-width=\"4\" d=\"M155.2 133.6l22.1 22M53.6 137.5L97 94.9l67.1 66.6h4.9\"></path></g><g fill=\"#000\" fill-rule=\"nonzero\" stroke-width=\"4\"><path d=\"M158.3 107.7V72.9c0-.5 0-.5-.8-.5-.7 0-.7 0-.7.6v34.7c0 .6 0 .5.7.5.8 0 .7 0 .7-.5zm3.9 11.2a22.5 22.5 0 0 1-20-.7c-3.4-2-5.2-4.8-5.2-8.4V69.6c0-3 1.5-5.6 4.3-7.4a17 17 0 0 1 9.2-2.4c3 0 5.6.3 7.7 1V47H178v73h-15l-.8-1.1zM200.9 84V73.2c0-.8 0-.8-.8-.8s-.8 0-.8.8V84h1.6zm-1.6 12.5v11c0 .7 0 .7.8.7.7 0 .8 0 .8-.8V97.2h19.8v10.4c0 8.9-7.3 13.2-20.7 13.2-13.3 0-20.5-4.5-20.5-13.7V73.6c0-9.2 7.2-13.8 20.5-13.8 13.4 0 20.7 4.4 20.7 13.4v23.3h-21.4zM243.3 107.7V73c0-.6 0-.6-.7-.6-.8 0-.8 0-.8.5v34.8c0 .6 0 .5.8.5.7 0 .7 0 .7-.5zm-5.4 11.1l-.9 1.3h-15V47h19.8v13.8c2.1-.7 4.7-1 7.9-1 3.1 0 6.1.8 8.8 2.3 3 1.6 4.6 4.2 4.6 7.5v40.2c0 3.6-1.8 6.4-5.3 8.4a22.5 22.5 0 0 1-19.9.6zM285.8 119.7c-2.1.8-4.7 1.1-7.8 1.1a17 17 0 0 1-9.1-2.4c-2.8-1.7-4.4-4.2-4.4-7.2v-51h19.8v47.5c0 .6 0 .5.8.5.7 0 .7 0 .7-.4V60h19.8v60h-19.8v-.4zM328.3 108.3V73c0-.6 0-.6-.7-.6-.8 0-.8 0-.8.6V108c0 .6 0 .6.8.6.7 0 .7 0 .7-.4zm-.9 11.8c-2 .5-4.2.7-6.9.7a17 17 0 0 1-9.1-2.4c-2.9-1.7-4.4-4.2-4.4-7.2V71c0-7.4 5.2-11.2 14.6-11.2 2.3 0 5 .7 8.3 2l1.7-1.7H348v57.3c0 4.4-1 9.5-2.8 12-2.1 3.2-7.7 4.5-17 4.5h-18.4v-12h14.9c1.1 0 2-.7 2.7-1.8z\"></path></g></g></svg>\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_0, strlen(__str_0));
        let mut __str_1: *const ::core::ffi::c_char = b"</td></tr>\n\0" as *const u8
            as *const ::core::ffi::c_char;
        php_output_write(__str_1, strlen(__str_1));
    } else {
        let mut __str_2: *const ::core::ffi::c_char = b"\x1B[1m__   __   _      _                 \n\x1B[1m\\ \\ / /  | |    | |                \n\x1B[1m \\ V / __| | ___| |__  _   _  __ _ \n\x1B[1m  > < / _` |/ _ \\ '_ \\| | | |/ _` |\n\x1B[1m / . \\ (_| |  __/ |_) | |_| | (_| |\n\x1B[1m/_/ \\_\\__,_|\\___|_.__/ \\__,_|\\__, |\n\x1B[1m                              __/ |\n\x1B[1m                             |___/ \n\n\x1B[0m\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_2, strlen(__str_2));
    };
}
unsafe extern "C" fn print_feature_row(
    mut name: *const ::core::ffi::c_char,
    mut flag: ::core::ffi::c_int,
    mut doc_name: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        let mut __str: *const ::core::ffi::c_char = b"<tr>\0" as *const u8
            as *const ::core::ffi::c_char;
        php_output_write(__str, strlen(__str));
        let mut __str_0: *const ::core::ffi::c_char = b"<td class=\"e\">\0" as *const u8
            as *const ::core::ffi::c_char;
        php_output_write(__str_0, strlen(__str_0));
        let mut __str_1: *const ::core::ffi::c_char = name;
        php_output_write(__str_1, strlen(__str_1));
        let mut __str_2: *const ::core::ffi::c_char = b"</td><td class=\"v\">\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_2, strlen(__str_2));
        let mut __str_3: *const ::core::ffi::c_char = if if xdebug_global_mode & flag
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0
        {
            b"\xE2\x9C\x94 enabled\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\xE2\x9C\x98 disabled\0" as *const u8 as *const ::core::ffi::c_char
        };
        php_output_write(__str_3, strlen(__str_3));
        let mut __str_4: *const ::core::ffi::c_char = b"</td><td class=\"d\"><a href=\"\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_4, strlen(__str_4));
        let mut __str_5: *const ::core::ffi::c_char = xdebug_lib_docs_base();
        php_output_write(__str_5, strlen(__str_5));
        let mut __str_6: *const ::core::ffi::c_char = doc_name;
        php_output_write(__str_6, strlen(__str_6));
        let mut __str_7: *const ::core::ffi::c_char = b"\">\xE2\x8A\x95</a></td></tr>\n\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_7, strlen(__str_7));
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            name,
            if if xdebug_global_mode & flag != 0 {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            } != 0
            {
                b"\xE2\x9C\x94 enabled\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\xE2\x9C\x98 disabled\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_print_info() {
    php_info_print_table_start();
    print_logo();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Version\0" as *const u8 as *const ::core::ffi::c_char,
        XDEBUG_VERSION.as_ptr(),
    );
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        xdebug_info_printf(
            b"<tr><td colspan='2' style='background-color: white; text-align: center'>%s</td></tr>\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"<a style='color: #317E1E; background-color: transparent; font-weight: bold; text-decoration: underline' href='https://xdebug.org/support'>Support Xdebug on Patreon, GitHub, or as a business</a>\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        xdebug_info_printf(
            b"Support Xdebug on Patreon, GitHub, or as a business: https://xdebug.org/support\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    php_info_print_table_end();
    php_info_print_table_start();
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        php_info_print_table_colspan_header(
            3 as ::core::ffi::c_int,
            (if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.library.mode_from_environment) {
                b"Enabled Features<br/>(through 'XDEBUG_MODE' env variable)\0"
                    as *const u8 as *const ::core::ffi::c_char
            } else {
                b"Enabled Features<br/>(through 'xdebug.mode' setting)\0" as *const u8
                    as *const ::core::ffi::c_char
            }) as *mut ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            (if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.library.mode_from_environment) {
                b"Enabled Features (through 'XDEBUG_MODE' env variable)\0" as *const u8
                    as *const ::core::ffi::c_char
            } else {
                b"Enabled Features (through 'xdebug.mode' setting)\0" as *const u8
                    as *const ::core::ffi::c_char
            }) as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        php_info_print_table_header(
            3 as ::core::ffi::c_int,
            b"Feature\0" as *const u8 as *const ::core::ffi::c_char,
            b"Enabled/Disabled\0" as *const u8 as *const ::core::ffi::c_char,
            b"Docs\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_header(
            2 as ::core::ffi::c_int,
            b"Feature\0" as *const u8 as *const ::core::ffi::c_char,
            b"Enabled/Disabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    print_feature_row(
        b"Development Helpers\0" as *const u8 as *const ::core::ffi::c_char,
        XDEBUG_MODE_DEVELOP,
        b"develop\0" as *const u8 as *const ::core::ffi::c_char,
    );
    print_feature_row(
        b"Coverage\0" as *const u8 as *const ::core::ffi::c_char,
        XDEBUG_MODE_COVERAGE,
        b"code_coverage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    print_feature_row(
        b"GC Stats\0" as *const u8 as *const ::core::ffi::c_char,
        XDEBUG_MODE_GCSTATS,
        b"garbage_collection\0" as *const u8 as *const ::core::ffi::c_char,
    );
    print_feature_row(
        b"Profiler\0" as *const u8 as *const ::core::ffi::c_char,
        XDEBUG_MODE_PROFILING,
        b"profiler\0" as *const u8 as *const ::core::ffi::c_char,
    );
    print_feature_row(
        b"Step Debugger\0" as *const u8 as *const ::core::ffi::c_char,
        XDEBUG_MODE_STEP_DEBUG,
        b"remote\0" as *const u8 as *const ::core::ffi::c_char,
    );
    print_feature_row(
        b"Tracing\0" as *const u8 as *const ::core::ffi::c_char,
        XDEBUG_MODE_TRACING,
        b"trace\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
    php_info_print_table_start();
    php_info_print_table_colspan_header(
        2 as ::core::ffi::c_int,
        b"Optional Features\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Compressed File Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"yes (gzip)\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Clock Source\0" as *const u8 as *const ::core::ffi::c_char,
        b"clock_gettime\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"TSC Clock Source\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.base.working_tsc_clock) {
            b"available\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"unavailable\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"'xdebug://gateway' pseudo-host support\0" as *const u8
            as *const ::core::ffi::c_char,
        b"yes\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"'xdebug://nameserver' pseudo-host support\0" as *const u8
            as *const ::core::ffi::c_char,
        b"yes\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.private_tmp.is_null()) {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Systemd Private Temp Directory\0" as *const u8
                as *const ::core::ffi::c_char,
            xdebug_globals.globals.base.private_tmp,
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Systemd Private Temp Directory\0" as *const u8
                as *const ::core::ffi::c_char,
            b"not enabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    php_info_print_table_end();
}
unsafe extern "C" fn xdebug_print_php_section() {
    php_info_print_table_start();
    php_info_print_table_colspan_header(
        2 as ::core::ffi::c_int,
        b"PHP\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    php_info_print_table_colspan_header(
        2 as ::core::ffi::c_int,
        b"Build Configuration\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Version (Run Time)\0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_globals.globals.base.php_version_run_time,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Version (Compile Time)\0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_globals.globals.base.php_version_compile_time,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Debug Build\0" as *const u8 as *const ::core::ffi::c_char,
        b"no\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Thread Safety\0" as *const u8 as *const ::core::ffi::c_char,
        b"disabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_colspan_header(
        2 as ::core::ffi::c_int,
        b"Settings\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Configuration File (php.ini) Path\0" as *const u8
            as *const ::core::ffi::c_char,
        PHP_CONFIG_FILE_PATH.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Loaded Configuration File\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(php_ini_opened_path.is_null()) {
            php_ini_opened_path as *const ::core::ffi::c_char
        } else {
            b"(none)\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Scan this dir for additional .ini files\0" as *const u8
            as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(php_ini_scanned_path.is_null()) {
            php_ini_scanned_path as *const ::core::ffi::c_char
        } else {
            b"(none)\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Additional .ini files parsed\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(php_ini_scanned_files.is_null()) {
            php_ini_scanned_files as *const ::core::ffi::c_char
        } else {
            b"(none)\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_end();
}
unsafe extern "C" fn php_ini_displayer_cb(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    if (*ini_entry).displayer.is_some() {
        (*ini_entry).displayer.expect("non-null function pointer")(ini_entry, type_0);
    } else {
        let mut display_string: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut display_string_length: size_t = 0;
        let mut esc_html: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if type_0 == ZEND_INI_DISPLAY_ORIG
            && php_zend_type_core::value_is_nonzero((*ini_entry).modified as ::core::ffi::c_int)
        {
            if php_zend_type_core::ptr_is_present((*ini_entry).orig_value.is_null())
                && *(&raw mut (*(*ini_entry).orig_value).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
            {
                display_string = &raw mut (*(*ini_entry).orig_value).val
                    as *mut ::core::ffi::c_char;
                display_string_length = (*(*ini_entry).orig_value).len;
                esc_html = (php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text)) as ::core::ffi::c_int;
            } else if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
                display_string = b"<i>no value</i>\0" as *const u8
                    as *const ::core::ffi::c_char;
                display_string_length = (::core::mem::size_of::<
                    [::core::ffi::c_char; 16],
                >() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            } else {
                display_string = b"no value\0" as *const u8
                    as *const ::core::ffi::c_char;
                display_string_length = (::core::mem::size_of::<
                    [::core::ffi::c_char; 9],
                >() as usize)
                    .wrapping_sub(1 as usize) as size_t;
            }
        } else if php_zend_type_core::ptr_is_present((*ini_entry).value.is_null())
            && *(&raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
        {
            display_string = &raw mut (*(*ini_entry).value).val
                as *mut ::core::ffi::c_char;
            display_string_length = (*(*ini_entry).value).len;
            esc_html = (php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text)) as ::core::ffi::c_int;
        } else if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
            display_string = b"<i>no value</i>\0" as *const u8
                as *const ::core::ffi::c_char;
            display_string_length = (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                as usize)
                .wrapping_sub(1 as usize) as size_t;
        } else {
            display_string = b"no value\0" as *const u8 as *const ::core::ffi::c_char;
            display_string_length = (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                as usize)
                .wrapping_sub(1 as usize) as size_t;
        }
        if php_zend_type_core::value_is_nonzero(esc_html) {
            zend_html_puts(display_string, display_string_length);
        } else {
            php_output_write(display_string, display_string_length);
        }
    };
}
unsafe extern "C" fn if_overridden_xdebug_mode(
    mut name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if strcmp(b"xdebug.mode\0" as *const u8 as *const ::core::ffi::c_char, name)
        == 0 as ::core::ffi::c_int
        && php_zend_type_core::value_is_nonzero(xdebug_globals.globals.library.mode_from_environment)
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn is_using_private_tmp_directory(
    mut file_name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(file_name.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    return (php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.private_tmp.is_null())
        && strstr(file_name, b"/tmp\0" as *const u8 as *const ::core::ffi::c_char)
            == file_name) as ::core::ffi::c_int;
}
unsafe extern "C" fn private_tmp_directory(
    mut file_name: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if is_using_private_tmp_directory(file_name) != 0 {
        return xdebug_globals.globals.base.private_tmp;
    }
    return b"\0" as *const u8 as *const ::core::ffi::c_char;
}
unsafe extern "C" fn xdebug_print_settings() {
    let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<
        zend_module_entry,
    >();
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    let mut module_number: ::core::ffi::c_int = 0;
    let mut name: *mut zend_string = zend_string_init(
        b"xdebug\0" as *const u8 as *const ::core::ffi::c_char,
        6 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    module = zend_hash_find_ptr(&raw mut module_registry, name as *mut zend_string)
        as *mut zend_module_entry;
    zend_string_release(name as *mut zend_string);
    if php_zend_type_core::ptr_is_absent(module.is_null()) {
        return;
    }
    module_number = (*module).module_number;
    php_info_print_table_start();
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        php_info_print_table_header(
            4 as ::core::ffi::c_int,
            b"Directive\0" as *const u8 as *const ::core::ffi::c_char,
            b"Local Value\0" as *const u8 as *const ::core::ffi::c_char,
            b"Master Value\0" as *const u8 as *const ::core::ffi::c_char,
            b"Docs\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_header(
            3 as ::core::ffi::c_int,
            b"Directive\0" as *const u8 as *const ::core::ffi::c_char,
            b"Local Value\0" as *const u8 as *const ::core::ffi::c_char,
            b"Master Value\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let mut __ht: *const HashTable = executor_globals.ini_directives;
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
            ini_entry = (*_z).value.ptr as *mut zend_ini_entry;
            if !((*ini_entry).module_number != module_number) {
                if !(php_zend_type_core::ptr_is_present((*ini_entry).value.is_null())
                    && strncmp(
                        &raw mut (*(*ini_entry).value).val as *mut ::core::ffi::c_char,
                        b"This setting has\0" as *const u8 as *const ::core::ffi::c_char,
                        16 as size_t,
                    ) == 0 as ::core::ffi::c_int)
                {
                    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
                        let mut __str: *const ::core::ffi::c_char = b"<tr>\0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str, strlen(__str));
                        let mut __str_0: *const ::core::ffi::c_char = b"<td class=\"e\">\0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str_0, strlen(__str_0));
                        php_output_write(
                            &raw mut (*(*ini_entry).name).val
                                as *mut ::core::ffi::c_char,
                            (*(*ini_entry).name).len,
                        );
                        if if_overridden_xdebug_mode(
                            &raw mut (*(*ini_entry).name).val as *mut ::core::ffi::c_char,
                        ) != 0
                        {
                            let mut __str_1: *const ::core::ffi::c_char = b" <small>(through XDEBUG_MODE)</small>\0"
                                as *const u8 as *const ::core::ffi::c_char;
                            php_output_write(__str_1, strlen(__str_1));
                        }
                        let mut __str_2: *const ::core::ffi::c_char = b"</td><td class=\"v\">\0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str_2, strlen(__str_2));
                        if if_overridden_xdebug_mode(
                            &raw mut (*(*ini_entry).name).val as *mut ::core::ffi::c_char,
                        ) != 0
                        {
                            let mut __str_3: *const ::core::ffi::c_char = getenv(
                                b"XDEBUG_MODE\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            php_output_write(__str_3, strlen(__str_3));
                        } else {
                            if (strcmp(
                                &raw mut (*(*ini_entry).name).val
                                    as *mut ::core::ffi::c_char,
                                b"xdebug.output_dir\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                                || strcmp(
                                    &raw mut (*(*ini_entry).name).val
                                        as *mut ::core::ffi::c_char,
                                    b"xdebug.log\0" as *const u8 as *const ::core::ffi::c_char,
                                ) == 0 as ::core::ffi::c_int)
                                && (php_zend_type_core::ptr_is_present((*ini_entry).value.is_null())
                                    && *(&raw mut (*(*ini_entry).value).val
                                        as *mut ::core::ffi::c_char)
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int != 0)
                                && is_using_private_tmp_directory(
                                    &raw mut (*(*ini_entry).value).val
                                        as *mut ::core::ffi::c_char,
                                ) != 0
                            {
                                let mut __str_4: *const ::core::ffi::c_char = xdebug_globals
                                    .globals
                                    .base
                                    .private_tmp;
                                php_output_write(__str_4, strlen(__str_4));
                            }
                            php_ini_displayer_cb(ini_entry, ZEND_INI_DISPLAY_ACTIVE);
                        }
                        let mut __str_5: *const ::core::ffi::c_char = b"</td><td class=\"v\">\0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str_5, strlen(__str_5));
                        php_ini_displayer_cb(ini_entry, ZEND_INI_DISPLAY_ORIG);
                        let mut __str_6: *const ::core::ffi::c_char = b"</td><td class=\"d\"><a href=\"\0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str_6, strlen(__str_6));
                        let mut __str_7: *const ::core::ffi::c_char = xdebug_lib_docs_base();
                        php_output_write(__str_7, strlen(__str_7));
                        let mut __str_8: *const ::core::ffi::c_char = b"all_settings#\0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str_8, strlen(__str_8));
                        php_output_write(
                            &raw mut (*(*ini_entry).name).val
                                as *mut ::core::ffi::c_char,
                            (*(*ini_entry).name).len,
                        );
                        let mut __str_9: *const ::core::ffi::c_char = b"\">\xE2\x8A\x95</a></td></tr>\n\0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str_9, strlen(__str_9));
                    } else {
                        php_output_write(
                            &raw mut (*(*ini_entry).name).val
                                as *mut ::core::ffi::c_char,
                            (*(*ini_entry).name).len,
                        );
                        if if_overridden_xdebug_mode(
                            &raw mut (*(*ini_entry).name).val as *mut ::core::ffi::c_char,
                        ) != 0
                        {
                            let mut __str_10: *const ::core::ffi::c_char = b" (through XDEBUG_MODE)\0"
                                as *const u8 as *const ::core::ffi::c_char;
                            php_output_write(__str_10, strlen(__str_10));
                        }
                        let mut __str_11: *const ::core::ffi::c_char = b" => \0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str_11, strlen(__str_11));
                        if if_overridden_xdebug_mode(
                            &raw mut (*(*ini_entry).name).val as *mut ::core::ffi::c_char,
                        ) != 0
                        {
                            let mut __str_12: *const ::core::ffi::c_char = getenv(
                                b"XDEBUG_MODE\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            php_output_write(__str_12, strlen(__str_12));
                        } else {
                            php_ini_displayer_cb(ini_entry, ZEND_INI_DISPLAY_ACTIVE);
                        }
                        let mut __str_13: *const ::core::ffi::c_char = b" => \0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str_13, strlen(__str_13));
                        php_ini_displayer_cb(ini_entry, ZEND_INI_DISPLAY_ORIG);
                        let mut __str_14: *const ::core::ffi::c_char = b"\n\0"
                            as *const u8 as *const ::core::ffi::c_char;
                        php_output_write(__str_14, strlen(__str_14));
                    }
                }
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    php_info_print_table_end();
}
unsafe extern "C" fn print_html_header() {
    if php_zend_type_core::value_is_nonzero(sapi_module.phpinfo_as_text) {
        return;
    }
    let mut __str: *const ::core::ffi::c_char = b"<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Transitional//EN\" \"DTD/xhtml1-transitional.dtd\">\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str, strlen(__str));
    let mut __str_0: *const ::core::ffi::c_char = b"<html xmlns=\"http://www.w3.org/1999/xhtml\">\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_0, strlen(__str_0));
    let mut __str_1: *const ::core::ffi::c_char = b"<head>\n\0" as *const u8
        as *const ::core::ffi::c_char;
    php_output_write(__str_1, strlen(__str_1));
    let mut __str_2: *const ::core::ffi::c_char = b"<style type=\"text/css\">\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_2, strlen(__str_2));
    let mut __str_3: *const ::core::ffi::c_char = b"body {background-color: #fff; color: #222; font-family: sans-serif;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_3, strlen(__str_3));
    let mut __str_4: *const ::core::ffi::c_char = b"pre {margin: 0; font-family: monospace;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_4, strlen(__str_4));
    let mut __str_5: *const ::core::ffi::c_char = b"a:link, a:hover, a:visited {color: black; text-decoration: underline;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_5, strlen(__str_5));
    let mut __str_6: *const ::core::ffi::c_char = b"table {border-collapse: separate; border: 1px solid #666; width: 934px; box-shadow: 1px 2px 3px #ccc; border-bottom: none; border-right: none; border-spacing: 0;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_6, strlen(__str_6));
    let mut __str_7: *const ::core::ffi::c_char = b".center {text-align: center;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_7, strlen(__str_7));
    let mut __str_8: *const ::core::ffi::c_char = b".center table {margin: 1em auto; text-align: left;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_8, strlen(__str_8));
    let mut __str_9: *const ::core::ffi::c_char = b".center th {text-align: center !important;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_9, strlen(__str_9));
    let mut __str_10: *const ::core::ffi::c_char = b"td, th {border: 1px solid #666; font-size: 75%; vertical-align: baseline; padding: 4px 5px; border-left: none; border-top: none;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_10, strlen(__str_10));
    let mut __str_11: *const ::core::ffi::c_char = b"th {top: 0; background: inherit; position: sticky;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_11, strlen(__str_11));
    let mut __str_12: *const ::core::ffi::c_char = b"h1 {font-size: 150%;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_12, strlen(__str_12));
    let mut __str_13: *const ::core::ffi::c_char = b"h2 {font-size: 125%;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_13, strlen(__str_13));
    let mut __str_14: *const ::core::ffi::c_char = b".p {text-align: left;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_14, strlen(__str_14));
    let mut __str_15: *const ::core::ffi::c_char = b".e {background-color: #e5f5d5; width: 300px; font-weight: bold;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_15, strlen(__str_15));
    let mut __str_16: *const ::core::ffi::c_char = b".h {background-color: #bbde94; font-weight: bold;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_16, strlen(__str_16));
    let mut __str_17: *const ::core::ffi::c_char = b".v {background-color: #ddd; max-width: 300px; overflow-x: auto; word-wrap: break-word;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_17, strlen(__str_17));
    let mut __str_18: *const ::core::ffi::c_char = b".i {background-color: #ddd; text-align: center; font-size: 1em; font-family: serif; width: 1em;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_18, strlen(__str_18));
    let mut __str_19: *const ::core::ffi::c_char = b".v i {color: #999;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_19, strlen(__str_19));
    let mut __str_20: *const ::core::ffi::c_char = b".d {background-color: #ddd; width: 1em; text-align: center;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_20, strlen(__str_20));
    let mut __str_21: *const ::core::ffi::c_char = b".l {background-color: #bbde94;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_21, strlen(__str_21));
    let mut __str_22: *const ::core::ffi::c_char = b"img {float: right; border: 0;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_22, strlen(__str_22));
    let mut __str_23: *const ::core::ffi::c_char = b"hr {width: 934px; background-color: #ccc; border: 0; height: 1px;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_23, strlen(__str_23));
    let mut __str_24: *const ::core::ffi::c_char = b"</style>\n\0" as *const u8
        as *const ::core::ffi::c_char;
    php_output_write(__str_24, strlen(__str_24));
    let mut __str_25: *const ::core::ffi::c_char = b"<title>Xdebug \0" as *const u8
        as *const ::core::ffi::c_char;
    php_output_write(__str_25, strlen(__str_25));
    let mut __str_26: *const ::core::ffi::c_char = b"3.5.4-dev\0" as *const u8
        as *const ::core::ffi::c_char;
    php_output_write(__str_26, strlen(__str_26));
    let mut __str_27: *const ::core::ffi::c_char = b"</title>\0" as *const u8
        as *const ::core::ffi::c_char;
    php_output_write(__str_27, strlen(__str_27));
    let mut __str_28: *const ::core::ffi::c_char = b"<meta name=\"ROBOTS\" content=\"NOINDEX,NOFOLLOW,NOARCHIVE\" />\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_28, strlen(__str_28));
    let mut __str_29: *const ::core::ffi::c_char = b"</head>\n\0" as *const u8
        as *const ::core::ffi::c_char;
    php_output_write(__str_29, strlen(__str_29));
    let mut __str_30: *const ::core::ffi::c_char = b"<body><div class=\"center\">\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_30, strlen(__str_30));
}
unsafe extern "C" fn print_html_footer() {
    if php_zend_type_core::value_is_nonzero(sapi_module.phpinfo_as_text) {
        return;
    }
    php_output_write(
        b"</div></body></html>\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"</div></body></html>\0" as *const u8 as *const ::core::ffi::c_char),
    );
}
unsafe extern "C" fn print_diagnostic_log() {
    php_info_print_table_start();
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        php_info_print_table_colspan_header(
            3 as ::core::ffi::c_int,
            b"Diagnostic Log\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"Diagnostic Log\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.library.diagnosis_buffer.is_null())
        && php_zend_type_core::value_is_nonzero((*xdebug_globals.globals.library.diagnosis_buffer).l)
    {
        if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
            let mut __str: *const ::core::ffi::c_char = b"<tr class=\"h\"><th colspan=\"2\">Message</th><th>Docs</th></tr>\n\0"
                as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str, strlen(__str));
        }
        php_output_write(
            (*xdebug_globals.globals.library.diagnosis_buffer).d,
            (*xdebug_globals.globals.library.diagnosis_buffer).l,
        );
    } else if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        let mut __str_0: *const ::core::ffi::c_char = b"<tr><td class=\"v\" colspan=\"3\">No messages</td></tr>\n\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str_0, strlen(__str_0));
    } else {
        let mut __str_1: *const ::core::ffi::c_char = b"No messages\n\0" as *const u8
            as *const ::core::ffi::c_char;
        php_output_write(__str_1, strlen(__str_1));
    }
    php_info_print_table_end();
}
unsafe extern "C" fn print_profile_information() {
    let mut file_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        return;
    }
    file_name = xdebug_get_profiler_filename();
    php_info_print_table_start();
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        let mut __str: *const ::core::ffi::c_char = b"<tr class=\"h\"><th colspan=\"2\">Profiler</th><th>Docs</th></tr>\n\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str, strlen(__str));
        if php_zend_type_core::ptr_is_present(file_name.is_null()) {
            xdebug_info_printf(
                b"<tr><td class=\"e\">Profile File</td><td class=\"v\">%s%s</td><td class=\"d\"><a href=\"%sprofiler\">\xE2\x8A\x95</a></td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                private_tmp_directory(file_name),
                file_name,
                xdebug_lib_docs_base(),
            );
        } else {
            xdebug_info_printf(
                b"<tr><td colspan=\"2\" class=\"d\">Profiler is not active</td><td class=\"d\"><a href=\"%sprofiler\">\xE2\x8A\x95</a></td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                xdebug_lib_docs_base(),
            );
        }
    } else {
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"Profiler\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(file_name.is_null()) {
            if is_using_private_tmp_directory(file_name) != 0 {
                php_info_print_table_row(
                    2 as ::core::ffi::c_int,
                    b"Profile File Directory\0" as *const u8
                        as *const ::core::ffi::c_char,
                    xdebug_globals.globals.base.private_tmp,
                );
            }
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Profile File\0" as *const u8 as *const ::core::ffi::c_char,
                file_name,
            );
        } else {
            let mut __str_0: *const ::core::ffi::c_char = b"Profiler is not active\n\0"
                as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str_0, strlen(__str_0));
        }
    }
    php_info_print_table_end();
}
unsafe extern "C" fn print_step_debug_information() {
    let mut is_active: ::core::ffi::c_int = 0;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        return;
    }
    is_active = xdebug_globals.globals.debugger.remote_connection_enabled
        as ::core::ffi::c_int;
    php_info_print_table_start();
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        let mut __str: *const ::core::ffi::c_char = b"<tr class=\"h\"><th colspan=\"2\">Step Debugging</th><th>Docs</th></tr>\n\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str, strlen(__str));
        xdebug_info_printf(
            b"<tr><td class=\"e\">Debugger</td><td class=\"v\">%s</td><td class=\"d\"><a href=\"%sstep_debug\">\xE2\x8A\x95</a></td></tr>\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::value_is_nonzero(is_active) {
                b"Active\0" as *const u8 as *const ::core::ffi::c_char
            } else if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.debugger.detached as ::core::ffi::c_int)
            {
                b"Detached\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"Not Active\0" as *const u8 as *const ::core::ffi::c_char
            },
            xdebug_lib_docs_base(),
        );
        if php_zend_type_core::ptr_is_present(xdebug_globals.globals.debugger.context.connected_hostname.is_null()) {
            if strcmp(
                xdebug_globals.settings.debugger.cloud_id,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                xdebug_info_printf(
                    b"<tr><td class=\"e\">Connected Client</td><td class=\"v\">%s:%d</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    xdebug_globals.globals.debugger.context.connected_hostname,
                    xdebug_globals.globals.debugger.context.connected_port,
                );
            } else {
                xdebug_info_printf(
                    b"<tr><td class=\"e\">Xdebug Cloud Host</td><td class=\"v\">%s:%d</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    xdebug_globals.globals.debugger.context.connected_hostname,
                    xdebug_globals.globals.debugger.context.connected_port,
                );
                xdebug_info_printf(
                    b"<tr><td class=\"e\">Xdebug Cloud ID</td><td class=\"v\">%s</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    xdebug_globals.settings.debugger.cloud_id,
                );
            }
        }
        if xdebug_globals.globals.debugger.detached {
            xdebug_info_printf(
                b"<tr><td class=\"e\">Detached</td><td class=\"v\">%s</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present(xdebug_globals.globals.debugger.context.detached_message.is_null()) {
                    xdebug_globals.globals.debugger.context.detached_message
                        as *const ::core::ffi::c_char
                } else {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        } else if php_zend_type_core::ptr_is_present(xdebug_globals.globals.debugger.context.options.is_null()) {
            let mut options: *mut xdebug_var_export_options = ::core::ptr::null_mut::<
                xdebug_var_export_options,
            >();
            let mut __str_0: *const ::core::ffi::c_char = b"<tr class=\"h\"><th colspan=\"3\">DBGp Settings</th></tr>\n\0"
                as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str_0, strlen(__str_0));
            options = xdebug_globals.globals.debugger.context.options
                as *mut xdebug_var_export_options;
            xdebug_info_printf(
                b"<tr><td class=\"e\">Max Children</td><td class=\"v\">%d</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*options).max_children,
            );
            xdebug_info_printf(
                b"<tr><td class=\"e\">Max Data</td><td class=\"v\">%d</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*options).max_data,
            );
            xdebug_info_printf(
                b"<tr><td class=\"e\">Max Depth</td><td class=\"v\">%d</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*options).max_depth,
            );
            xdebug_info_printf(
                b"<tr><td class=\"e\">Show Hidden Properties</td><td class=\"v\">%s</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero((*options).show_hidden) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"<tr><td class=\"e\">Extended Properties</td><td class=\"v\">%s</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero((*options).extended_properties) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"<tr><td class=\"e\">Notifications</td><td class=\"v\">%s</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.debugger.context.send_notifications) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"<tr><td class=\"e\">Resolved Breakpoints</td><td class=\"v\">%s</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.debugger.context.resolved_breakpoints) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"<tr><td class=\"e\">Breakpoint: Details</td><td class=\"v\">%s</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.debugger.context.breakpoint_details) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"<tr><td class=\"e\">Breakpoint: Include Return Values</td><td class=\"v\">%s</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                if xdebug_globals
                    .globals
                    .debugger
                    .context
                    .breakpoint_include_return_value != 0
                {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"<tr><td class=\"e\">Virtual __EXCEPTION Value</td><td class=\"v\">%s</td><td class=\"d\">&nbsp;</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.debugger.context.virtual_exception_value) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
    } else {
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"Step Debugging\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::value_is_nonzero(is_active) {
            let mut __str_1: *const ::core::ffi::c_char = b"Debugger is active\n\0"
                as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str_1, strlen(__str_1));
        } else {
            let mut __str_2: *const ::core::ffi::c_char = b"Debugger is not active\n\0"
                as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str_2, strlen(__str_2));
        }
        if php_zend_type_core::ptr_is_present(xdebug_globals.globals.debugger.context.connected_hostname.is_null()) {
            if strcmp(
                xdebug_globals.settings.debugger.cloud_id,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                xdebug_info_printf(
                    b"Connected Client => %s:%d\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    xdebug_globals.globals.debugger.context.connected_hostname,
                    xdebug_globals.globals.debugger.context.connected_port,
                );
            } else {
                xdebug_info_printf(
                    b"Xdebug Cloud Host => %s:%d\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    xdebug_globals.globals.debugger.context.connected_hostname,
                    xdebug_globals.globals.debugger.context.connected_port,
                );
                xdebug_info_printf(
                    b"Xdebug Cloud ID => %s\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    xdebug_globals.settings.debugger.cloud_id,
                );
            }
        }
        if xdebug_globals.globals.debugger.detached {
            xdebug_info_printf(
                b"Detached => %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present(xdebug_globals.globals.debugger.context.detached_message.is_null()) {
                    xdebug_globals.globals.debugger.context.detached_message
                        as *const ::core::ffi::c_char
                } else {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        } else if php_zend_type_core::ptr_is_present(xdebug_globals.globals.debugger.context.options.is_null()) {
            let mut options_0: *mut xdebug_var_export_options = xdebug_globals
                .globals
                .debugger
                .context
                .options as *mut xdebug_var_export_options;
            let mut __str_3: *const ::core::ffi::c_char = b"\nDBGp Settings\n\0"
                as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str_3, strlen(__str_3));
            xdebug_info_printf(
                b"Max Children => %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*options_0).max_children,
            );
            xdebug_info_printf(
                b"Max Data => %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*options_0).max_data,
            );
            xdebug_info_printf(
                b"Max Depth => %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*options_0).max_depth,
            );
            xdebug_info_printf(
                b"Show Hidden Properties => %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero((*options_0).show_hidden) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"Extended Properties => %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero((*options_0).extended_properties) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"Notifications => %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.debugger.context.send_notifications) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"Resolved Breakpoints => %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.debugger.context.resolved_breakpoints) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"Breakpoint: Details => %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.debugger.context.breakpoint_details) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"Breakpoint: Include Return Values => %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                if xdebug_globals
                    .globals
                    .debugger
                    .context
                    .breakpoint_include_return_value != 0
                {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            xdebug_info_printf(
                b"Virtual __EXCEPTION Value => %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.debugger.context.virtual_exception_value) {
                    b"Yes\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"No\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
    }
    php_info_print_table_end();
}
unsafe extern "C" fn print_trace_information() {
    let mut file_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        return;
    }
    file_name = xdebug_get_trace_filename();
    php_info_print_table_start();
    if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        let mut __str: *const ::core::ffi::c_char = b"<tr class=\"h\"><th colspan=\"2\">Function Tracing</th><th>Docs</th></tr>\n\0"
            as *const u8 as *const ::core::ffi::c_char;
        php_output_write(__str, strlen(__str));
        if php_zend_type_core::ptr_is_present(file_name.is_null()) {
            xdebug_info_printf(
                b"<tr><td class=\"e\">Trace File</td><td class=\"v\">%s%s</td><td class=\"d\"><a href=\"%strace\">\xE2\x8A\x95</a></td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                private_tmp_directory(file_name),
                file_name,
                xdebug_lib_docs_base(),
            );
        } else {
            xdebug_info_printf(
                b"<tr><td colspan=\"2\" class=\"d\">Function tracing is not active</td><td class=\"d\"><a href=\"%strace\">\xE2\x8A\x95</a></td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                xdebug_lib_docs_base(),
            );
        }
    } else {
        php_info_print_table_colspan_header(
            2 as ::core::ffi::c_int,
            b"Function Tracing\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(file_name.is_null()) {
            if is_using_private_tmp_directory(file_name) != 0 {
                php_info_print_table_row(
                    2 as ::core::ffi::c_int,
                    b"Trace File Directory\0" as *const u8 as *const ::core::ffi::c_char,
                    xdebug_globals.globals.base.private_tmp,
                );
            }
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Trace File\0" as *const u8 as *const ::core::ffi::c_char,
                file_name,
            );
        } else {
            let mut __str_0: *const ::core::ffi::c_char = b"Function tracing is not active\n\0"
                as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str_0, strlen(__str_0));
        }
    }
    php_info_print_table_end();
}
unsafe extern "C" fn xdebug_display_all_info() {
    print_html_header();
    xdebug_print_info();
    print_diagnostic_log();
    print_step_debug_information();
    print_profile_information();
    print_trace_information();
    xdebug_print_php_section();
    xdebug_print_settings();
    print_html_footer();
}
unsafe extern "C" fn info_modes_set(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 6 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(6 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(6 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        add_next_index_stringl(
            return_value,
            b"coverage\0" as *const u8 as *const ::core::ffi::c_char,
            8 as size_t,
        );
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        add_next_index_stringl(
            return_value,
            b"debug\0" as *const u8 as *const ::core::ffi::c_char,
            5 as size_t,
        );
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        add_next_index_stringl(
            return_value,
            b"develop\0" as *const u8 as *const ::core::ffi::c_char,
            7 as size_t,
        );
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        add_next_index_stringl(
            return_value,
            b"gcstats\0" as *const u8 as *const ::core::ffi::c_char,
            7 as size_t,
        );
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        add_next_index_stringl(
            return_value,
            b"profile\0" as *const u8 as *const ::core::ffi::c_char,
            7 as size_t,
        );
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        add_next_index_stringl(
            return_value,
            b"trace\0" as *const u8 as *const ::core::ffi::c_char,
            5 as size_t,
        );
    }
}
unsafe extern "C" fn info_extension_flags_set(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 1 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(1 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(1 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_next_index_stringl(
        return_value,
        b"compression\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"compression\0" as *const u8 as *const ::core::ffi::c_char),
    );
    add_next_index_stringl(
        return_value,
        b"control-socket\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"control-socket\0" as *const u8 as *const ::core::ffi::c_char),
    );
    if xdebug_globals.globals.base.working_tsc_clock == 1 as ::core::ffi::c_uint {
        add_next_index_stringl(
            return_value,
            b"tsc\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"tsc\0" as *const u8 as *const ::core::ffi::c_char),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_info(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut group: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut current_block_42: u64;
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
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut group,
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
    if php_zend_type_core::ptr_is_absent(group.is_null()) {
        xdebug_display_all_info();
        return;
    }
    if zend_string_equals_cstr(
        group,
        b"mode\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        info_modes_set(execute_data, return_value);
        return;
    }
    if zend_string_equals_cstr(
        group,
        b"extension-flags\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        info_extension_flags_set(execute_data, return_value);
        return;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"The information group '%s' is not available\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*group).val as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_open_log() {
    xdebug_globals.globals.library.log_file = ::core::ptr::null_mut::<FILE>();
    xdebug_globals.globals.library.log_opened_message_sent = 0 as ::core::ffi::c_int
        != 0;
    xdebug_globals.globals.library.log_open_timestring = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_present(xdebug_globals.settings.library.log.is_null())
        && strlen(xdebug_globals.settings.library.log) != 0
    {
        xdebug_globals.globals.library.log_file = xdebug_fopen(
            xdebug_globals.settings.library.log,
            b"a\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        );
    }
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.library.log_file.is_null()) {
        xdebug_globals.globals.library.log_open_timestring = xdebug_nanotime_to_chars(
            xdebug_get_nanotime(),
            6 as ::core::ffi::c_uchar,
        );
    } else if strlen(xdebug_globals.settings.library.log) != 0 {
        xdebug_log_diagnose_permissions(
            XLOG_CHAN_LOGFILE,
            ::core::ptr::null::<::core::ffi::c_char>(),
            xdebug_globals.settings.library.log,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_close_log() {
    let mut timestr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(xdebug_globals.globals.library.log_file.is_null()) {
        return;
    }
    if xdebug_globals.globals.library.log_opened_message_sent {
        let mut pid: zend_ulong = 0;
        pid = xdebug_get_pid();
        timestr = xdebug_nanotime_to_chars(
            xdebug_get_nanotime(),
            6 as ::core::ffi::c_uchar,
        );
        fprintf(
            xdebug_globals.globals.library.log_file,
            b"[%lu] Log closed at %s\n\n\0" as *const u8 as *const ::core::ffi::c_char,
            pid,
            timestr,
        );
        fflush(xdebug_globals.globals.library.log_file);
        free(timestr as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.library.log_open_timestring.is_null()) {
        free(
            xdebug_globals.globals.library.log_open_timestring
                as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.library.log_open_timestring = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    fclose(xdebug_globals.globals.library.log_file);
    xdebug_globals.globals.library.log_file = ::core::ptr::null_mut::<FILE>();
}
pub const XLOG_CRIT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XLOG_ERR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XLOG_WARN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XLOG_CHAN_LOGFILE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PHP_CONFIG_FILE_PATH: [::core::ffi::c_char; 15] = unsafe {
    ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"/usr/local/lib\0")
};
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
