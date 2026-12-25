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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_memory_usage(real_usage: bool) -> size_t;
    fn zend_memory_peak_usage(real_usage: bool) -> size_t;
    static mut executor_globals: zend_executor_globals;
    fn xdebug_llist_alloc(dtor: xdebug_llist_dtor) -> *mut xdebug_llist;
    fn xdebug_llist_insert_next(
        l: *mut xdebug_llist,
        e: *mut xdebug_llist_element,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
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
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_add_uint64(xs: *mut xdebug_str, num: uint64_t);
    fn xdebug_str_destroy(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_lib_start_with_request(for_mode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xdebug_lib_start_with_trigger(
        for_mode: ::core::ffi::c_int,
        found_trigger_value: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xdebug_call_original_opcode_handler_if_set(
        opcode: ::core::ffi::c_int,
        execute_data: *mut zend_execute_data,
    ) -> ::core::ffi::c_int;
    fn xdebug_lib_get_output_dir() -> *mut ::core::ffi::c_char;
    fn xdebug_format_output_filename(
        filename: *mut *mut ::core::ffi::c_char,
        format: *mut ::core::ffi::c_char,
        script_name: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xdebug_file_init(xf: *mut xdebug_file);
    fn xdebug_file_deinit(xf: *mut xdebug_file);
    fn xdebug_file_open(
        file: *mut xdebug_file,
        filename: *const ::core::ffi::c_char,
        extension: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xdebug_file_flush(file: *mut xdebug_file) -> ::core::ffi::c_int;
    fn xdebug_file_printf(
        file: *mut xdebug_file,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn xdebug_file_write(
        ptr: *const ::core::ffi::c_void,
        size: size_t,
        nmemb: size_t,
        file: *mut xdebug_file,
    ) -> size_t;
    fn xdebug_file_close(file: *mut xdebug_file) -> ::core::ffi::c_int;
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_get_nanotime() -> uint64_t;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_header_op(
        op: sapi_header_op_enum,
        arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_log_diagnose_permissions(
        channel: ::core::ffi::c_int,
        directory: *const ::core::ffi::c_char,
        filename: *const ::core::ffi::c_char,
    );
    fn xdebug_show_fname(
        t: xdebug_func,
        flags: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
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
pub type off64_t = __off64_t;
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
pub struct C2RustUnnamed_19 {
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
    pub child: C2RustUnnamed_21,
    pub ptr: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_19,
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
pub type xdebug_call_entry = _xdebug_call_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_call_entry {
    pub type_0: ::core::ffi::c_int,
    pub user_defined: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub function: *mut zend_string,
    pub lineno: ::core::ffi::c_int,
    pub nanotime_taken: uint64_t,
    pub mem_used: ::core::ffi::c_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_line {
    pub line: *const ::core::ffi::c_char,
    pub line_len: size_t,
    pub c2rust_unnamed: C2RustUnnamed_23,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_23 {
    pub response_code: zend_long,
    pub header_len: size_t,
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
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
pub const EG_FLAGS_IN_SHUTDOWN: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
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
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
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
#[inline]
unsafe extern "C" fn xdebug_vector_element_is_valid(
    mut v: *mut xdebug_vector,
    mut element: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if (element as *mut ::core::ffi::c_char) < (*v).data as *mut ::core::ffi::c_char {
        return 0 as ::core::ffi::c_int;
    }
    if element as *mut ::core::ffi::c_char
        > ((*v).data as *mut ::core::ffi::c_char)
            .offset(
                (*v).count.wrapping_sub(1 as size_t).wrapping_mul((*v).element_size)
                    as isize,
            )
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
pub const XFUNC_INCLUDE: ::core::ffi::c_int = 17;
pub const XFUNC_INCLUDE_ONCE: ::core::ffi::c_int = 18;
pub const XFUNC_REQUIRE: ::core::ffi::c_int = 19;
pub const XFUNC_REQUIRE_ONCE: ::core::ffi::c_int = 20;
pub const XDEBUG_BUILT_IN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_MODE_PROFILING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const XDEBUG_FILE_TYPE_NULL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_init_profiler_globals(
    mut xg: *mut xdebug_profiler_globals_t,
) {
    (*xg).active = 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_minit() {}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_mshutdown() {}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_rinit() {
    xdebug_file_init(&raw mut xdebug_globals.globals.profiler.profile_file);
    xdebug_globals.globals.profiler.profile_filename_refs = ::core::ptr::null_mut::<
        xdebug_hash,
    >();
    xdebug_globals.globals.profiler.profile_functionname_refs = ::core::ptr::null_mut::<
        xdebug_hash,
    >();
    xdebug_globals.globals.profiler.profile_last_filename_ref = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.profiler.php_internal_seen_before = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.profiler.profile_last_functionname_ref = 0
        as ::core::ffi::c_int;
    xdebug_globals.globals.profiler.active = 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn deinit_if_active() {
    if !xdebug_globals.globals.profiler.active {
        return;
    }
    xdebug_profiler_deinit();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_post_deactivate() {
    deinit_if_active();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_pcntl_exec_handler() {
    deinit_if_active();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_exit_function_handler() {
    let mut fse: *mut function_stack_entry = xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
    ) as *mut function_stack_entry;
    deinit_if_active();
    xdebug_profiler_free_function_details(fse);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_exit_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut cur_opcode: *const zend_op = (*execute_data).opline;
    deinit_if_active();
    return xdebug_call_original_opcode_handler_if_set(
        (*cur_opcode).opcode as ::core::ffi::c_int,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_init_if_requested(
    mut op_array: *mut zend_op_array,
) {
    if xdebug_globals.globals.profiler.active {
        return;
    }
    if executor_globals.flags as ::core::ffi::c_int & EG_FLAGS_IN_SHUTDOWN != 0 {
        return;
    }
    if xdebug_lib_start_with_request(XDEBUG_MODE_PROFILING) != 0
        || xdebug_lib_start_with_trigger(
            XDEBUG_MODE_PROFILING,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        ) != 0
    {
        xdebug_profiler_init(
            &raw mut (*(*op_array).filename).val as *mut ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_execute_ex(
    mut fse: *mut function_stack_entry,
    mut op_array: *mut zend_op_array,
) {
    if !xdebug_globals.globals.profiler.active {
        return;
    }
    xdebug_profiler_add_function_details_user(fse, op_array);
    xdebug_profiler_function_begin(fse);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_execute_ex_end(
    mut fse: *mut function_stack_entry,
) {
    xdebug_profiler_function_end(fse);
    xdebug_profiler_free_function_details(fse);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_execute_internal(
    mut fse: *mut function_stack_entry,
) {
    if !xdebug_globals.globals.profiler.active {
        return;
    }
    xdebug_profiler_add_function_details_internal(fse);
    xdebug_profiler_function_begin(fse);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_execute_internal_end(
    mut fse: *mut function_stack_entry,
) {
    if !xdebug_globals.globals.profiler.active {
        return;
    }
    xdebug_profiler_function_end(fse);
    xdebug_profiler_free_function_details(fse);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profile_call_entry_dtor(
    mut dummy: *mut ::core::ffi::c_void,
    mut elem: *mut ::core::ffi::c_void,
) {
    let mut ce: *mut xdebug_call_entry = elem as *mut xdebug_call_entry;
    if !(*ce).function.is_null() {
        zend_string_release((*ce).function as *mut zend_string);
    }
    if !(*ce).filename.is_null() {
        zend_string_release((*ce).filename as *mut zend_string);
    }
    free(ce as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn profiler_write_header(
    mut file: *mut xdebug_file,
    mut script_name: *mut ::core::ffi::c_char,
) {
    if xdebug_globals.settings.profiler.profiler_append {
        xdebug_file_printf(
            file,
            b"\n==== NEW PROFILING FILE ==============================================\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    xdebug_file_printf(
        file,
        b"version: 1\ncreator: xdebug %s (PHP %s)\n\0" as *const u8
            as *const ::core::ffi::c_char,
        XDEBUG_VERSION.as_ptr(),
        xdebug_globals.globals.base.php_version_run_time,
    );
    xdebug_file_printf(
        file,
        b"cmd: %s\npart: 1\npositions: line\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
        script_name,
    );
    xdebug_file_printf(
        file,
        b"events: Time_(10ns) Memory_(bytes)\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    xdebug_file_flush(file);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_init(
    mut script_name: *mut ::core::ffi::c_char,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut output_dir: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if xdebug_globals.globals.profiler.active {
        return;
    }
    if strlen(xdebug_globals.settings.profiler.profiler_output_name) == 0
        || xdebug_format_output_filename(
            &raw mut fname,
            xdebug_globals.settings.profiler.profiler_output_name,
            script_name,
        ) <= 0 as ::core::ffi::c_int
    {
        return;
    }
    output_dir = xdebug_lib_get_output_dir();
    if *output_dir.offset(strlen(output_dir).wrapping_sub(1 as size_t) as isize)
        as ::core::ffi::c_int == '/' as i32
    {
        filename = xdebug_sprintf(
            b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
            output_dir,
            fname,
        );
    } else {
        filename = xdebug_sprintf(
            b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
            output_dir,
            DEFAULT_SLASH,
            fname,
        );
    }
    if xdebug_file_open(
        &raw mut xdebug_globals.globals.profiler.profile_file,
        filename,
        ::core::ptr::null::<::core::ffi::c_char>(),
        if xdebug_globals.settings.profiler.profiler_append as ::core::ffi::c_int != 0 {
            b"ab\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"wb\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) == 0
    {
        xdebug_log_diagnose_permissions(XLOG_CHAN_PROFILE, output_dir, fname);
    } else {
        profiler_write_header(
            &raw mut xdebug_globals.globals.profiler.profile_file,
            script_name,
        );
        if sapi_globals.headers_sent == 0 {
            let mut ctr: sapi_header_line = sapi_header_line {
                line: ::core::ptr::null::<::core::ffi::c_char>(),
                line_len: 0,
                c2rust_unnamed: C2RustUnnamed_23 {
                    response_code: 0,
                },
            };
            ctr.line = xdebug_sprintf(
                b"X-Xdebug-Profile-Filename: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                xdebug_globals.globals.profiler.profile_file.name,
            );
            ctr.line_len = strlen(ctr.line);
            sapi_header_op(
                SAPI_HEADER_REPLACE,
                &raw mut ctr as *mut ::core::ffi::c_void,
            );
            free(ctr.line as *mut ::core::ffi::c_void);
        }
        xdebug_globals.globals.profiler.profiler_start_nanotime = xdebug_get_nanotime();
        xdebug_globals.globals.profiler.active = 1 as ::core::ffi::c_int != 0;
        xdebug_globals.globals.profiler.profile_filename_refs = xdebug_hash_alloc(
            128 as ::core::ffi::c_int,
            Some(free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
        );
        xdebug_globals.globals.profiler.profile_functionname_refs = xdebug_hash_alloc(
            128 as ::core::ffi::c_int,
            Some(free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
        );
        xdebug_globals.globals.profiler.profile_last_filename_ref = 1
            as ::core::ffi::c_int;
        xdebug_globals.globals.profiler.profile_last_functionname_ref = 0
            as ::core::ffi::c_int;
    }
    free(filename as *mut ::core::ffi::c_void);
    free(fname as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_deinit() {
    let mut fse: *mut function_stack_entry = xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
    ) as *mut function_stack_entry;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as size_t) < (*xdebug_globals.globals.base.stack).count {
        xdebug_profiler_function_end(fse);
        i += 1;
        fse = fse.offset(-1);
    }
    xdebug_file_printf(
        &raw mut xdebug_globals.globals.profiler.profile_file,
        b"summary: %lu %zd\n\n\0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_get_nanotime()
            .wrapping_sub(xdebug_globals.globals.profiler.profiler_start_nanotime)
            .wrapping_add(5 as uint64_t)
            .wrapping_div(10 as uint64_t) as ::core::ffi::c_ulong,
        zend_memory_peak_usage(0 as ::core::ffi::c_int != 0),
    );
    xdebug_globals.globals.profiler.active = 0 as ::core::ffi::c_int != 0;
    xdebug_file_flush(&raw mut xdebug_globals.globals.profiler.profile_file);
    if xdebug_globals.globals.profiler.profile_file.type_0 != XDEBUG_FILE_TYPE_NULL {
        xdebug_file_close(&raw mut xdebug_globals.globals.profiler.profile_file);
        xdebug_file_deinit(&raw mut xdebug_globals.globals.profiler.profile_file);
    }
    xdebug_hash_destroy(xdebug_globals.globals.profiler.profile_filename_refs);
    xdebug_hash_destroy(xdebug_globals.globals.profiler.profile_functionname_refs);
    xdebug_globals.globals.profiler.profile_filename_refs = ::core::ptr::null_mut::<
        xdebug_hash,
    >();
    xdebug_globals.globals.profiler.profile_functionname_refs = ::core::ptr::null_mut::<
        xdebug_hash,
    >();
}
#[inline]
unsafe extern "C" fn xdebug_profiler_function_push(mut fse: *mut function_stack_entry) {
    (*fse).profile.nanotime = (*fse)
        .profile
        .nanotime
        .wrapping_add(xdebug_get_nanotime().wrapping_sub((*fse).profile.nanotime_mark));
    (*fse).profile.nanotime_mark = 0 as uint64_t;
    (*fse).profile.memory = ((*fse).profile.memory as size_t)
        .wrapping_add(
            zend_memory_usage(0 as ::core::ffi::c_int != 0)
                .wrapping_sub((*fse).profile.mem_mark as size_t),
        ) as ::core::ffi::c_long as ::core::ffi::c_long;
    (*fse).profile.mem_mark = 0 as ::core::ffi::c_long;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_function_continue(
    mut fse: *mut function_stack_entry,
) {
    (*fse).profile.nanotime_mark = xdebug_get_nanotime();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_function_pause(
    mut fse: *mut function_stack_entry,
) {
    xdebug_profiler_function_push(fse);
}
#[inline]
unsafe extern "C" fn add_filename_ref(
    mut buffer: *mut xdebug_str,
    mut name: *mut ::core::ffi::c_char,
) {
    let mut ref_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if xdebug_hash_extended_find(
        xdebug_globals.globals.profiler.profile_filename_refs,
        name,
        strlen(name) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut ref_0 as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
    ) != 0
    {
        xdebug_str_add(buffer, ref_0, 0 as ::core::ffi::c_int);
    } else {
        xdebug_globals.globals.profiler.profile_last_filename_ref += 1;
        ref_0 = xdebug_sprintf(
            b"(%d)\0" as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.globals.profiler.profile_last_filename_ref,
        );
        xdebug_hash_add_or_update(
            xdebug_globals.globals.profiler.profile_filename_refs,
            name,
            strlen(name) as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            ref_0 as *mut ::core::ffi::c_void,
        );
        xdebug_str_add(buffer, ref_0, 0 as ::core::ffi::c_int);
        xdebug_str_addc(buffer, ' ' as i32 as ::core::ffi::c_char);
        xdebug_str_add(buffer, name, 0 as ::core::ffi::c_int);
    };
}
#[inline]
unsafe extern "C" fn add_functionname_ref(
    mut buffer: *mut xdebug_str,
    mut name: *mut ::core::ffi::c_char,
) {
    let mut ref_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if xdebug_hash_extended_find(
        xdebug_globals.globals.profiler.profile_functionname_refs,
        name,
        strlen(name) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut ref_0 as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
    ) != 0
    {
        xdebug_str_add(buffer, ref_0, 0 as ::core::ffi::c_int);
    } else {
        xdebug_globals.globals.profiler.profile_last_functionname_ref += 1;
        ref_0 = xdebug_sprintf(
            b"(%d)\0" as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.globals.profiler.profile_last_functionname_ref,
        );
        xdebug_hash_add_or_update(
            xdebug_globals.globals.profiler.profile_functionname_refs,
            name,
            strlen(name) as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            ref_0 as *mut ::core::ffi::c_void,
        );
        xdebug_str_add(buffer, ref_0, 0 as ::core::ffi::c_int);
        xdebug_str_addc(buffer, ' ' as i32 as ::core::ffi::c_char);
        xdebug_str_add(buffer, name, 0 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_add_function_details_user(
    mut fse: *mut function_stack_entry,
    mut op_array: *mut zend_op_array,
) {
    let mut tmp_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    tmp_name = xdebug_show_fname((*fse).function, XDEBUG_SHOW_FNAME_DEFAULT);
    match (*fse).function.type_0 {
        XFUNC_INCLUDE | XFUNC_INCLUDE_ONCE | XFUNC_REQUIRE | XFUNC_REQUIRE_ONCE => {
            tmp_fname = xdebug_sprintf(
                b"%s::%s\0" as *const u8 as *const ::core::ffi::c_char,
                tmp_name,
                &raw mut (*(*fse).function.include_filename).val
                    as *mut ::core::ffi::c_char,
            );
            free(tmp_name as *mut ::core::ffi::c_void);
            tmp_name = tmp_fname;
            (*fse).profiler.lineno = 1 as ::core::ffi::c_int;
        }
        _ => {
            if !op_array.is_null() {
                (*fse).profiler.lineno = (*(*fse).op_array).line_start
                    as ::core::ffi::c_int;
            } else {
                (*fse).profiler.lineno = (*fse).lineno;
            }
        }
    }
    if (*fse).profiler.lineno == 0 as ::core::ffi::c_int {
        (*fse).profiler.lineno = 1 as ::core::ffi::c_int;
    }
    if !op_array.is_null() && !(*op_array).filename.is_null() {
        (*fse).profiler.filename = zend_string_copy(
            (*op_array).filename as *mut zend_string,
        ) as *mut zend_string;
    } else {
        (*fse).profiler.filename = zend_string_copy((*fse).filename as *mut zend_string)
            as *mut zend_string;
    }
    (*fse).profiler.function = zend_string_init(
        tmp_name,
        strlen(tmp_name),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    free(tmp_name as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_add_function_details_internal(
    mut fse: *mut function_stack_entry,
) {
    let mut tmp_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    tmp_name = xdebug_show_fname((*fse).function, XDEBUG_SHOW_FNAME_DEFAULT);
    match (*fse).function.type_0 {
        XFUNC_INCLUDE | XFUNC_INCLUDE_ONCE | XFUNC_REQUIRE | XFUNC_REQUIRE_ONCE => {
            tmp_fname = xdebug_sprintf(
                b"%s::%s\0" as *const u8 as *const ::core::ffi::c_char,
                tmp_name,
                (*fse).function.include_filename,
            );
            free(tmp_name as *mut ::core::ffi::c_void);
            tmp_name = tmp_fname;
            (*fse).profiler.lineno = 1 as ::core::ffi::c_int;
        }
        _ => {
            (*fse).profiler.lineno = (*fse).lineno;
        }
    }
    if (*fse).profiler.lineno == 0 as ::core::ffi::c_int {
        (*fse).profiler.lineno = 1 as ::core::ffi::c_int;
    }
    (*fse).profiler.filename = zend_string_copy((*fse).filename as *mut zend_string)
        as *mut zend_string;
    (*fse).profiler.function = zend_string_init(
        tmp_name,
        strlen(tmp_name),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    free(tmp_name as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_function_begin(
    mut fse: *mut function_stack_entry,
) {
    (*fse).profile.nanotime = 0 as uint64_t;
    (*fse).profile.nanotime_mark = xdebug_get_nanotime();
    (*fse).profile.memory = 0 as ::core::ffi::c_long;
    (*fse).profile.mem_mark = zend_memory_usage(0 as ::core::ffi::c_int != 0)
        as ::core::ffi::c_long;
}
pub const TMP_KEY_BUFFER_LEN: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const TMP_KEY_PREFIX: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"php::\0")
};
pub const TMP_KEY_PREFIX_LEN: usize = (::core::mem::size_of::<[::core::ffi::c_char; 6]>()
    as usize)
    .wrapping_sub(1 as usize);
pub const TMP_KEY_MAX_LEN: usize = (TMP_KEY_BUFFER_LEN as usize)
    .wrapping_sub(TMP_KEY_PREFIX_LEN)
    .wrapping_sub(1 as usize);
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_function_end(
    mut fse: *mut function_stack_entry,
) {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut file_buffer: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut tmp_key: [::core::ffi::c_char; 1024] = [0; 1024];
    if !xdebug_globals.globals.profiler.active {
        return;
    }
    memcpy(
        &raw mut tmp_key as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        TMP_KEY_PREFIX.as_ptr() as *const ::core::ffi::c_void,
        TMP_KEY_PREFIX_LEN,
    );
    if xdebug_vector_element_is_valid(
        xdebug_globals.globals.base.stack,
        fse.offset(-(1 as ::core::ffi::c_int as isize)) as *mut ::core::ffi::c_void,
    ) != 0
        && (*fse.offset(-(1 as ::core::ffi::c_int as isize))).profile.call_list.is_null()
    {
        let ref mut fresh0 = (*fse.offset(-(1 as ::core::ffi::c_int as isize)))
            .profile
            .call_list;
        *fresh0 = xdebug_llist_alloc(
            Some(
                xdebug_profile_call_entry_dtor
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
        );
    }
    if (*fse).profile.call_list.is_null() {
        (*fse).profile.call_list = xdebug_llist_alloc(
            Some(
                xdebug_profile_call_entry_dtor
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
        );
    }
    xdebug_profiler_function_push(fse);
    if xdebug_vector_element_is_valid(
        xdebug_globals.globals.base.stack,
        fse.offset(-(1 as ::core::ffi::c_int as isize)) as *mut ::core::ffi::c_void,
    ) != 0
    {
        let mut ce: *mut xdebug_call_entry = malloc(
            ::core::mem::size_of::<xdebug_call_entry>() as size_t,
        ) as *mut xdebug_call_entry;
        (*ce).filename = zend_string_copy((*fse).profiler.filename as *mut zend_string)
            as *mut zend_string;
        (*ce).function = zend_string_copy((*fse).profiler.function as *mut zend_string)
            as *mut zend_string;
        (*ce).nanotime_taken = (*fse).profile.nanotime;
        (*ce).lineno = (*fse).lineno;
        (*ce).user_defined = (*fse).user_defined() as ::core::ffi::c_int;
        (*ce).mem_used = (*fse).profile.memory;
        xdebug_llist_insert_next(
            (*fse.offset(-(1 as ::core::ffi::c_int as isize))).profile.call_list,
            ::core::ptr::null_mut::<xdebug_llist_element>(),
            ce as *const ::core::ffi::c_void,
        );
    }
    if (*fse).user_defined() as ::core::ffi::c_int == XDEBUG_BUILT_IN {
        let mut tmp_key_funcname_len: size_t = (*(*fse).profiler.function).len;
        memcpy(
            (&raw mut tmp_key as *mut ::core::ffi::c_char)
                .offset(TMP_KEY_PREFIX_LEN as isize) as *mut ::core::ffi::c_void,
            &raw mut (*(*fse).profiler.function).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            if tmp_key_funcname_len > TMP_KEY_MAX_LEN {
                TMP_KEY_MAX_LEN
            } else {
                tmp_key_funcname_len.wrapping_add(1 as size_t)
            },
        );
        tmp_key[(TMP_KEY_BUFFER_LEN - 1 as ::core::ffi::c_int) as usize] = '\0' as i32
            as ::core::ffi::c_char;
        if xdebug_globals.globals.profiler.php_internal_seen_before != 0 {
            xdebug_str_addl(
                &raw mut file_buffer,
                b"fl=(1)\n\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        } else {
            xdebug_str_addl(
                &raw mut file_buffer,
                b"fl=(1) php:internal\n\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            xdebug_globals.globals.profiler.php_internal_seen_before = 1
                as ::core::ffi::c_int;
        }
        xdebug_str_addl(
            &raw mut file_buffer,
            b"fn=\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        add_functionname_ref(
            &raw mut file_buffer,
            &raw mut tmp_key as *mut ::core::ffi::c_char,
        );
        xdebug_str_addc(&raw mut file_buffer, '\n' as i32 as ::core::ffi::c_char);
    } else {
        xdebug_str_addl(
            &raw mut file_buffer,
            b"fl=\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        add_filename_ref(
            &raw mut file_buffer,
            &raw mut (*(*fse).profiler.filename).val as *mut ::core::ffi::c_char,
        );
        xdebug_str_addl(
            &raw mut file_buffer,
            b"\nfn=\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        add_functionname_ref(
            &raw mut file_buffer,
            &raw mut (*(*fse).profiler.function).val as *mut ::core::ffi::c_char,
        );
        xdebug_str_addc(&raw mut file_buffer, '\n' as i32 as ::core::ffi::c_char);
    }
    le = (*(*fse).profile.call_list).head;
    while !le.is_null() {
        let mut call_entry: *mut xdebug_call_entry = (*le).ptr as *mut xdebug_call_entry;
        (*fse).profile.nanotime = (*fse)
            .profile
            .nanotime
            .wrapping_sub((*call_entry).nanotime_taken);
        (*fse).profile.memory -= (*call_entry).mem_used;
        le = (*le).next as *mut xdebug_llist_element;
    }
    xdebug_str_add_uint64(&raw mut file_buffer, (*fse).profiler.lineno as uint64_t);
    xdebug_str_addc(&raw mut file_buffer, ' ' as i32 as ::core::ffi::c_char);
    xdebug_str_add_uint64(
        &raw mut file_buffer,
        (*fse).profile.nanotime.wrapping_add(5 as uint64_t).wrapping_div(10 as uint64_t),
    );
    xdebug_str_addc(&raw mut file_buffer, ' ' as i32 as ::core::ffi::c_char);
    xdebug_str_add_uint64(
        &raw mut file_buffer,
        (if (*fse).profile.memory >= 0 as ::core::ffi::c_long {
            (*fse).profile.memory
        } else {
            0 as ::core::ffi::c_long
        }) as uint64_t,
    );
    xdebug_str_addc(&raw mut file_buffer, '\n' as i32 as ::core::ffi::c_char);
    le = (*(*fse).profile.call_list).head;
    while !le.is_null() {
        let mut call_entry_0: *mut xdebug_call_entry = (*le).ptr
            as *mut xdebug_call_entry;
        if (*call_entry_0).user_defined == XDEBUG_BUILT_IN {
            let mut tmp_key_funcname_len_0: size_t = (*(*call_entry_0).function).len;
            memcpy(
                (&raw mut tmp_key as *mut ::core::ffi::c_char)
                    .offset(TMP_KEY_PREFIX_LEN as isize) as *mut ::core::ffi::c_void,
                &raw mut (*(*call_entry_0).function).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                if tmp_key_funcname_len_0 > TMP_KEY_MAX_LEN {
                    TMP_KEY_MAX_LEN
                } else {
                    tmp_key_funcname_len_0.wrapping_add(1 as size_t)
                },
            );
            tmp_key[(TMP_KEY_BUFFER_LEN - 1 as ::core::ffi::c_int) as usize] = '\0'
                as i32 as ::core::ffi::c_char;
            if xdebug_globals.globals.profiler.php_internal_seen_before != 0 {
                xdebug_str_addl(
                    &raw mut file_buffer,
                    b"cfl=(1)\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            } else {
                xdebug_str_addl(
                    &raw mut file_buffer,
                    b"cfl=(1) php:internal\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                xdebug_globals.globals.profiler.php_internal_seen_before = 1
                    as ::core::ffi::c_int;
            }
            xdebug_str_addl(
                &raw mut file_buffer,
                b"cfn=\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            add_functionname_ref(
                &raw mut file_buffer,
                &raw mut tmp_key as *mut ::core::ffi::c_char,
            );
            xdebug_str_addc(&raw mut file_buffer, '\n' as i32 as ::core::ffi::c_char);
        } else {
            xdebug_str_addl(
                &raw mut file_buffer,
                b"cfl=\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            add_filename_ref(
                &raw mut file_buffer,
                &raw mut (*(*call_entry_0).filename).val as *mut ::core::ffi::c_char,
            );
            xdebug_str_addl(
                &raw mut file_buffer,
                b"\ncfn=\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            add_functionname_ref(
                &raw mut file_buffer,
                &raw mut (*(*call_entry_0).function).val as *mut ::core::ffi::c_char,
            );
            xdebug_str_addc(&raw mut file_buffer, '\n' as i32 as ::core::ffi::c_char);
        }
        xdebug_str_addl(
            &raw mut file_buffer,
            b"calls=1 0 0\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add_uint64(&raw mut file_buffer, (*call_entry_0).lineno as uint64_t);
        xdebug_str_addc(&raw mut file_buffer, ' ' as i32 as ::core::ffi::c_char);
        xdebug_str_add_uint64(
            &raw mut file_buffer,
            (*call_entry_0)
                .nanotime_taken
                .wrapping_add(5 as uint64_t)
                .wrapping_div(10 as uint64_t),
        );
        xdebug_str_addc(&raw mut file_buffer, ' ' as i32 as ::core::ffi::c_char);
        xdebug_str_add_uint64(
            &raw mut file_buffer,
            (if (*call_entry_0).mem_used >= 0 as ::core::ffi::c_long {
                (*call_entry_0).mem_used
            } else {
                0 as ::core::ffi::c_long
            }) as uint64_t,
        );
        xdebug_str_addc(&raw mut file_buffer, '\n' as i32 as ::core::ffi::c_char);
        le = (*le).next as *mut xdebug_llist_element;
    }
    xdebug_str_addc(&raw mut file_buffer, '\n' as i32 as ::core::ffi::c_char);
    xdebug_file_write(
        file_buffer.d as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        file_buffer.l,
        &raw mut xdebug_globals.globals.profiler.profile_file,
    );
    xdebug_str_destroy(&raw mut file_buffer);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_profiler_free_function_details(
    mut fse: *mut function_stack_entry,
) {
    if !(*fse).profiler.function.is_null() {
        zend_string_release((*fse).profiler.function as *mut zend_string);
        (*fse).profiler.function = ::core::ptr::null_mut::<zend_string>();
    }
    if !(*fse).profiler.filename.is_null() {
        zend_string_release((*fse).profiler.filename as *mut zend_string);
        (*fse).profiler.filename = ::core::ptr::null_mut::<zend_string>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_profiler_filename() -> *mut ::core::ffi::c_char {
    if !xdebug_globals.globals.profiler.active {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return xdebug_globals.globals.profiler.profile_file.name;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_profiler_filename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = xdebug_get_profiler_filename();
    if filename.is_null() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = filename;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
pub const XDEBUG_VERSION: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"3.5.4-dev\0")
};
pub const XLOG_CHAN_PROFILE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const XDEBUG_SHOW_FNAME_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
