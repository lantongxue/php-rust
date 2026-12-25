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
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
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
    fn zend_class_init_statics(ce: *mut zend_class_entry);
    fn zend_get_properties_for(
        obj: *mut zval,
        purpose: zend_prop_purpose,
    ) -> *mut HashTable;
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_type_to_string(type_0: zend_type) -> *mut zend_string;
    fn zend_read_property(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_array_destroy(ht: *mut HashTable);
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    static mut compiler_globals: _zend_compiler_globals;
    static mut zend_ce_closure: *mut zend_class_entry;
    static mut executor_globals: zend_executor_globals;
    fn zend_fetch_class(
        class_name: *mut zend_string,
        fetch_type: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_get_zval_ptr(
        opline: *const zend_op,
        op_type: ::core::ffi::c_int,
        node: *const znode_op,
        execute_data: *const zend_execute_data,
    ) -> *mut zval;
    static mut core_globals: _php_core_globals;
    fn zend_clear_exception();
    fn xdebug_str_addl(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        le: ::core::ffi::c_int,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_add_zstr(xs: *mut xdebug_str, str: *const zend_string);
    fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const ::core::ffi::c_char, ...);
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_create(c: *const ::core::ffi::c_char, len: size_t) -> *mut xdebug_str;
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_stripcslashes(
        string: *mut ::core::ffi::c_char,
        new_len: *mut ::core::ffi::c_int,
    );
    fn xdebug_lib_has_active_data() -> ::core::ffi::c_int;
    fn xdebug_lib_has_active_function() -> ::core::ffi::c_int;
    fn xdebug_lib_has_active_object() -> ::core::ffi::c_int;
    fn xdebug_lib_get_active_data() -> *mut zend_execute_data;
    fn xdebug_lib_get_active_func_oparray() -> *mut zend_op_array;
    fn xdebug_lib_get_active_object() -> *mut zval;
    fn xdebug_lib_get_active_stack_entry() -> *mut function_stack_entry;
    fn xdebug_lib_get_active_symbol_table() -> *mut HashTable;
    fn xdebug_tracing_save_trace_context(
        old_trace_context: *mut *mut ::core::ffi::c_void,
    );
    fn xdebug_tracing_restore_trace_context(old_trace_context: *mut ::core::ffi::c_void);
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_strndup(
        s: *const ::core::ffi::c_char,
        length: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type off64_t = __off64_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type intptr_t = isize;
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
pub type xdebug_zend_closure_copy = _xdebug_zend_closure_copy;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_zend_closure_copy {
    pub std: zend_object,
    pub func: zend_function,
    pub this_ptr: zval,
    pub called_scope: *mut zend_class_entry,
    pub orig_internal_handler: zif_handler,
}
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint = ((1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_int)
    .wrapping_sub(1 as ::core::ffi::c_uint);
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_refcount_p(mut pz: *const zval) -> uint32_t {
    return zend_gc_refcount(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_READONLY: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_SELF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
#[inline(always)]
unsafe extern "C" fn zend_inline_hash_func(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_ulong {
    let mut hash: zend_ulong = 5381 as zend_ulong;
    while len >= 8 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int * 33 as ::core::ffi::c_int)
                    as ::core::ffi::c_long * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int * 33 as ::core::ffi::c_int)
                    as ::core::ffi::c_long * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(7 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(8 as size_t);
        str = str.offset(8 as ::core::ffi::c_int as isize);
    }
    if len >= 4 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int * 33 as ::core::ffi::c_int)
                    as ::core::ffi::c_long * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(4 as size_t);
        str = str.offset(4 as ::core::ffi::c_int as isize);
    }
    if len >= 2 as size_t {
        if len > 2 as size_t {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(
                    (*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(
                    *str.offset(2 as ::core::ffi::c_int as isize) as zend_ulong,
                );
        } else {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    (*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(
                    *str.offset(1 as ::core::ffi::c_int as isize) as zend_ulong,
                );
        }
    } else if php_zend_type_core::value_is_nonzero(len) {
        hash = hash.wrapping_mul(33 as zend_ulong).wrapping_add(*str as zend_ulong);
    }
    return hash | 0x8000000000000000 as zend_ulong;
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
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32
            || (*tmp as ::core::ffi::c_int) < '0' as i32
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_str_find(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(str, len, &raw mut idx) {
        return zend_hash_index_find(ht, idx)
    } else {
        return zend_hash_str_find(ht, str, len)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
pub const XFUNC_NORMAL: ::core::ffi::c_int = 1;
pub const XFUNC_STATIC_MEMBER: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const XFUNC_MEMBER: ::core::ffi::c_int = 3;
pub const XFUNC_EVAL: ::core::ffi::c_int = 16;
pub const XFUNC_INCLUDE: ::core::ffi::c_int = 17;
pub const XFUNC_INCLUDE_ONCE: ::core::ffi::c_int = 18;
pub const XFUNC_REQUIRE: ::core::ffi::c_int = 19;
pub const XFUNC_REQUIRE_ONCE: ::core::ffi::c_int = 20;
pub const XFUNC_MAIN: ::core::ffi::c_int = 21;
pub const XFUNC_FIBER: ::core::ffi::c_int = 22;
pub const XFUNC_ZEND_PASS: ::core::ffi::c_int = 32;
pub const XDEBUG_RETURN_VALUE_VAR_NAME: [::core::ffi::c_char; 15] = unsafe {
    ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"__RETURN_VALUE\0")
};
pub const XDEBUG_EXCEPTION_VALUE_VAR_NAME: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"__EXCEPTION\0")
};
pub const XDEBUG_VAR_OBJDEBUG_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_VAR_OBJDEBUG_USE_DEBUGINFO: ::core::ffi::c_int = 0x1
    as ::core::ffi::c_int;
pub const XDEBUG_SHOW_FNAME_ALLOW_HTML: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const XDEBUG_SHOW_FNAME_IGNORE_SCOPE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const XDEBUG_SHOW_FNAME_ADD_FILE_NAME: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn object_or_ancestor_is_internal(
    mut dzval: zval,
) -> ::core::ffi::c_int {
    let mut tmp_ce: *mut zend_class_entry = (*dzval.value.obj).ce
        as *mut zend_class_entry;
    loop {
        if (*tmp_ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
            return 1 as ::core::ffi::c_int;
        }
        tmp_ce = (*tmp_ce).c2rust_unnamed.parent as *mut zend_class_entry;
        if php_zend_type_core::ptr_is_absent(tmp_ce.is_null()) {
            break;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn object_with_missing_closure_variables(
    mut dzval: zval,
) -> ::core::ffi::c_int {
    let mut tmp_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut closure: *mut xdebug_zend_closure_copy =
        ::core::ptr::null_mut::<xdebug_zend_closure_copy>();
    if dzval.u1.v.type_0 as ::core::ffi::c_int != IS_OBJECT {
        return 0 as ::core::ffi::c_int;
    }
    tmp_ce = (*dzval.value.obj).ce as *mut zend_class_entry;
    if tmp_ce != zend_ce_closure {
        return 0 as ::core::ffi::c_int;
    }
    closure = dzval.value.obj as *mut xdebug_zend_closure_copy;
    if (*closure).func.type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        && php_zend_type_core::ptr_is_present((*closure).func.op_array.static_variables.is_null())
    {
        let mut static_variables: *mut HashTable = (if (*closure)
            .func
            .op_array
            .static_variables_ptr__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char).offset(
                (*closure).func.op_array.static_variables_ptr__ptr as intptr_t as isize,
            ) as *mut *mut ::core::ffi::c_void)
        } else {
            (*closure).func.op_array.static_variables_ptr__ptr as *mut ::core::ffi::c_void
        }) as *mut HashTable;
        if php_zend_type_core::ptr_is_absent(static_variables.is_null()) {
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_objdebug_pp(
    mut zval_pp: *mut *mut zval,
    mut flags: ::core::ffi::c_int,
) -> *mut HashTable {
    let mut dzval: zval = **zval_pp;
    let mut tmp: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if !xdebug_globals.globals.base.in_debug_info
        && (object_or_ancestor_is_internal(dzval) != 0
            || php_zend_type_core::flags_any_set(flags, XDEBUG_VAR_OBJDEBUG_USE_DEBUGINFO))
        && object_with_missing_closure_variables(dzval) == 0
        && (*(*dzval.value.obj).handlers).get_debug_info.is_some()
        && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())
    {
        let mut original_trace_context: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
            ::core::ffi::c_void,
        >();
        let mut orig_exception: *mut zend_object = ::core::ptr::null_mut::<
            zend_object,
        >();
        xdebug_tracing_save_trace_context(&raw mut original_trace_context);
        xdebug_globals.globals.base.in_debug_info = 1 as ::core::ffi::c_int != 0;
        orig_exception = executor_globals.exception;
        executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
        tmp = zend_get_properties_for(&raw mut dzval, ZEND_PROP_PURPOSE_DEBUG);
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            zend_clear_exception();
        }
        xdebug_globals.globals.base.in_debug_info = 0 as ::core::ffi::c_int != 0;
        xdebug_tracing_restore_trace_context(original_trace_context);
        executor_globals.exception = orig_exception;
        return tmp;
    } else {
        return zend_get_properties_for(&raw mut dzval, ZEND_PROP_PURPOSE_VAR_EXPORT)
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_error_type_simple(
    mut type_0: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    match type_0 {
        E_ERROR | E_CORE_ERROR | E_COMPILE_ERROR | E_USER_ERROR => {
            return strdup(b"fatal-error\0" as *const u8 as *const ::core::ffi::c_char);
        }
        E_RECOVERABLE_ERROR => {
            return strdup(
                b"recoverable-fatal-error\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        E_WARNING | E_CORE_WARNING | E_COMPILE_WARNING | E_USER_WARNING => {
            return strdup(b"warning\0" as *const u8 as *const ::core::ffi::c_char);
        }
        E_PARSE => {
            return strdup(b"parse-error\0" as *const u8 as *const ::core::ffi::c_char);
        }
        E_NOTICE | E_USER_NOTICE => {
            return strdup(b"notice\0" as *const u8 as *const ::core::ffi::c_char);
        }
        E_STRICT => {
            return strdup(
                b"strict-standards\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        E_DEPRECATED | E_USER_DEPRECATED => {
            return strdup(b"deprecated\0" as *const u8 as *const ::core::ffi::c_char);
        }
        0 => return strdup(b"xdebug\0" as *const u8 as *const ::core::ffi::c_char),
        _ => return strdup(b"unknown-error\0" as *const u8 as *const ::core::ffi::c_char),
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_error_type(
    mut type_0: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    match type_0 {
        E_ERROR | E_CORE_ERROR | E_COMPILE_ERROR | E_USER_ERROR => {
            return strdup(b"Fatal error\0" as *const u8 as *const ::core::ffi::c_char);
        }
        E_RECOVERABLE_ERROR => {
            return strdup(
                b"Recoverable fatal error\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        E_WARNING | E_CORE_WARNING | E_COMPILE_WARNING | E_USER_WARNING => {
            return strdup(b"Warning\0" as *const u8 as *const ::core::ffi::c_char);
        }
        E_PARSE => {
            return strdup(b"Parse error\0" as *const u8 as *const ::core::ffi::c_char);
        }
        E_NOTICE | E_USER_NOTICE => {
            return strdup(b"Notice\0" as *const u8 as *const ::core::ffi::c_char);
        }
        E_STRICT => {
            return strdup(
                b"Strict standards\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        E_DEPRECATED | E_USER_DEPRECATED => {
            return strdup(b"Deprecated\0" as *const u8 as *const ::core::ffi::c_char);
        }
        0 => return strdup(b"Xdebug\0" as *const u8 as *const ::core::ffi::c_char),
        _ => return strdup(b"Unknown error\0" as *const u8 as *const ::core::ffi::c_char),
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_zval_with_opline(
    mut zdata: *mut zend_execute_data,
    mut opline: *const zend_op,
    mut node_type: ::core::ffi::c_int,
    mut node: *const znode_op,
) -> *mut zval {
    return zend_get_zval_ptr(opline, node_type, node, zdata);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_zval(
    mut zdata: *mut zend_execute_data,
    mut node_type: ::core::ffi::c_int,
    mut node: *const znode_op,
) -> *mut zval {
    return xdebug_get_zval_with_opline(zdata, (*zdata).opline, node_type, node);
}
pub const XF_ST_ROOT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XF_ST_ARRAY_INDEX_NUM: ::core::ffi::c_int = 1;
pub const XF_ST_ARRAY_INDEX_ASSOC: ::core::ffi::c_int = 2;
pub const XF_ST_OBJ_PROPERTY: ::core::ffi::c_int = 3;
pub const XF_ST_STATIC_ROOT: ::core::ffi::c_int = 4;
pub const XF_ST_STATIC_PROPERTY: ::core::ffi::c_int = 5;
pub const XF_ST_ESCAPED_OBJ_PROPERTY: ::core::ffi::c_int = 6;
#[inline]
unsafe extern "C" fn fetch_ht_from_zval(mut z: *mut zval) -> *mut HashTable {
    match zval_get_type(z) as ::core::ffi::c_int {
        IS_ARRAY => return (*z).value.arr as *mut HashTable,
        IS_OBJECT => {
            return (*(*(*z).value.obj).handlers)
                .get_properties
                .expect("non-null function pointer")((*z).value.obj as *mut zend_object);
        }
        _ => {}
    }
    return ::core::ptr::null_mut::<HashTable>();
}
#[inline]
unsafe extern "C" fn fetch_classname_from_zval(
    mut z: *mut zval,
    mut length: *mut ::core::ffi::c_int,
    mut ce: *mut *mut zend_class_entry,
) -> *mut ::core::ffi::c_char {
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_get_type(z) as ::core::ffi::c_int == IS_INDIRECT {
        z = (*z).value.zv as *mut zval;
    }
    if zval_get_type(z) as ::core::ffi::c_int == IS_REFERENCE {
        z = &raw mut (*(*z).value.ref_0).val as *mut zval;
    }
    if zval_get_type(z) as ::core::ffi::c_int != IS_OBJECT {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    class_name = (*(*(*z).value.obj).handlers)
        .get_class_name
        .expect("non-null function pointer")((*z).value.obj);
    *ce = (*(*z).value.obj).ce as *mut zend_class_entry;
    *length = (*class_name).len as ::core::ffi::c_int;
    return _estrdup(&raw mut (*class_name).val as *mut ::core::ffi::c_char);
}
unsafe extern "C" fn prepare_search_key(
    mut name: *mut ::core::ffi::c_char,
    mut name_length: *mut ::core::ffi::c_uint,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut element: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut extra_length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(prefix_length) {
        if *prefix.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '*' as i32
        {
            extra_length = 3 as ::core::ffi::c_int;
        } else {
            extra_length = 2 as ::core::ffi::c_int + prefix_length;
        }
    }
    element = malloc(
        (*name_length)
            .wrapping_add(1 as ::core::ffi::c_uint)
            .wrapping_add(extra_length as ::core::ffi::c_uint) as size_t,
    ) as *mut ::core::ffi::c_char;
    memset(
        element as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (*name_length)
            .wrapping_add(1 as ::core::ffi::c_uint)
            .wrapping_add(extra_length as ::core::ffi::c_uint) as size_t,
    );
    if php_zend_type_core::value_is_nonzero(extra_length) {
        memcpy(
            element.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            (extra_length - 2 as ::core::ffi::c_int) as size_t,
        );
    }
    memcpy(
        element.offset(extra_length as isize) as *mut ::core::ffi::c_void,
        name as *const ::core::ffi::c_void,
        *name_length as size_t,
    );
    *name_length = (*name_length).wrapping_add(extra_length as ::core::ffi::c_uint);
    return element;
}
#[no_mangle]
pub unsafe extern "C" fn replace_star_by_null(
    mut name: *const ::core::ffi::c_char,
    mut name_length: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut tmp: *mut ::core::ffi::c_char = strdup(name);
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < name_length {
        if *tmp.offset(i as isize) as ::core::ffi::c_int == '*' as i32 {
            *tmp.offset(i as isize) = '\0' as i32 as ::core::ffi::c_char;
        }
        i += 1;
    }
    return tmp;
}
#[inline]
unsafe extern "C" fn get_spl_storage(
    mut parent: *mut zval,
    mut properties: *mut *mut HashTable,
    mut prop_name: *const ::core::ffi::c_char,
    mut prop_name_len: ::core::ffi::c_int,
) -> *mut zval {
    *properties = zend_get_properties_for(parent as *mut zval, ZEND_PROP_PURPOSE_DEBUG);
    return zend_hash_str_find(*properties, prop_name, prop_name_len as size_t)
        as *mut zval;
}
unsafe extern "C" fn handle_spl_classes(
    mut class_name: *const ::core::ffi::c_char,
    mut class_name_len: ::core::ffi::c_int,
    mut prop_name: *const ::core::ffi::c_char,
    mut prop_name_len: ::core::ffi::c_int,
    mut value_in: *mut zval,
    mut element: *mut *mut ::core::ffi::c_char,
    mut myht: *mut *mut HashTable,
    mut tmp_retval: *mut zval,
) -> ::core::ffi::c_int {
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    if strncmp(
        prop_name,
        b"storage\0" as *const u8 as *const ::core::ffi::c_char,
        prop_name_len as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        if strncmp(
            class_name,
            b"ArrayObject\0" as *const u8 as *const ::core::ffi::c_char,
            class_name_len as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            tmp = get_spl_storage(
                value_in,
                myht,
                b"\0ArrayObject\0storage\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            );
        } else if strncmp(
            class_name,
            b"ArrayIterator\0" as *const u8 as *const ::core::ffi::c_char,
            class_name_len as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            tmp = get_spl_storage(
                value_in,
                myht,
                b"\0ArrayIterator\0storage\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            );
        } else if strncmp(
            class_name,
            b"SplObjectStorage\0" as *const u8 as *const ::core::ffi::c_char,
            class_name_len as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            tmp = get_spl_storage(
                value_in,
                myht,
                b"\0SplObjectStorage\0storage\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            );
        } else {
            return 1 as ::core::ffi::c_int
        }
    } else if strncmp(
        prop_name,
        b"dllist\0" as *const u8 as *const ::core::ffi::c_char,
        prop_name_len as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        if strncmp(
            class_name,
            b"SplDoublyLinkedList\0" as *const u8 as *const ::core::ffi::c_char,
            class_name_len as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            tmp = get_spl_storage(
                value_in,
                myht,
                b"\0SplDoublyLinkedList\0dllist\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            );
        } else {
            return 1 as ::core::ffi::c_int
        }
    } else if strncmp(
        prop_name,
        b"heap\0" as *const u8 as *const ::core::ffi::c_char,
        prop_name_len as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        if strncmp(
            class_name,
            b"SplPriorityQueue\0" as *const u8 as *const ::core::ffi::c_char,
            class_name_len as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            tmp = get_spl_storage(
                value_in,
                myht,
                b"\0SplPriorityQueue\0heap\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            );
        } else {
            return 1 as ::core::ffi::c_int
        }
    } else {
        return 1 as ::core::ffi::c_int
    }
    *element = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        let mut _z1: *mut zval = tmp_retval;
        let mut _z2: *const zval = tmp;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        if php_zend_type_core::ptr_is_present((*myht).is_null()) {
            zend_array_release(*myht);
        }
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*myht).is_null()) {
        zend_array_release(*myht);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn fetch_zval_from_symbol_table(
    mut value_in: *mut zval,
    mut name: *mut ::core::ffi::c_char,
    mut name_length: ::core::ffi::c_uint,
    mut type_0: ::core::ffi::c_int,
    mut ccn: *mut ::core::ffi::c_char,
    mut ccnl: ::core::ffi::c_int,
    mut cce: *mut zend_class_entry,
) {
    let mut current_block: u64;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut element: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut element_length: ::core::ffi::c_uint = name_length;
    let mut zpp: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut free_duplicated_name: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut orig_value_in: *mut zval = value_in;
    let mut tmp_retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp_retval.u1.type_info = IS_UNDEF as uint32_t;
    if zval_get_type(value_in) as ::core::ffi::c_int == IS_INDIRECT {
        value_in = (*value_in).value.zv as *mut zval;
    }
    if (zval_get_type(value_in) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        value_in = &raw mut (*(*value_in).value.ref_0).val as *mut zval;
    }
    ht = fetch_ht_from_zval(value_in);
    match type_0 {
        XF_ST_STATIC_ROOT | XF_ST_STATIC_PROPERTY => {
            if php_zend_type_core::ptr_is_present(cce.is_null())
                && ((*cce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
                    || php_zend_type_core::flags_any_set((*cce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t))
            {
                zend_class_init_statics(cce);
            }
            element = prepare_search_key(
                name,
                &raw mut element_length,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            if php_zend_type_core::ptr_is_present(cce.is_null())
                && {
                    zpp = zend_hash_str_find_ptr(
                        &raw mut (*cce).properties_info,
                        element,
                        element_length as size_t,
                    ) as *mut zend_property_info;
                    php_zend_type_core::ptr_is_present(zpp.is_null())
                } && php_zend_type_core::value_is_nonzero((*cce).default_static_members_count)
                && !((if (*cce).static_members_table__ptr as uintptr_t
                    & 1 as ::core::ffi::c_long as uintptr_t != 0
                {
                    *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                        .offset((*cce).static_members_table__ptr as intptr_t as isize)
                        as *mut *mut ::core::ffi::c_void)
                } else {
                    (*cce).static_members_table__ptr as *mut ::core::ffi::c_void
                }) as *mut zval)
                    .is_null()
            {
                let mut _z1: *mut zval = &raw mut tmp_retval;
                let mut _z2: *const zval = ((if (*cce).static_members_table__ptr
                    as uintptr_t & 1 as ::core::ffi::c_long as uintptr_t != 0
                {
                    *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                        .offset((*cce).static_members_table__ptr as intptr_t as isize)
                        as *mut *mut ::core::ffi::c_void)
                } else {
                    (*cce).static_members_table__ptr as *mut ::core::ffi::c_void
                }) as *mut zval)
                    .offset((*zpp).offset as isize) as *mut zval;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
            } else {
                element_length = name_length;
                if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '*' as i32
                {
                    let mut secondStar: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    secondStar = strstr(
                        name.offset(1 as ::core::ffi::c_int as isize),
                        b"*\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if php_zend_type_core::ptr_is_present(secondStar.is_null()) {
                        free(element as *mut ::core::ffi::c_void);
                        element_length = (name_length as ::core::ffi::c_long
                            - secondStar
                                .offset(1 as ::core::ffi::c_int as isize)
                                .offset_from(name) as ::core::ffi::c_long)
                            as ::core::ffi::c_uint;
                        element = prepare_search_key(
                            secondStar.offset(1 as ::core::ffi::c_int as isize),
                            &raw mut element_length,
                            b"\0" as *const u8 as *const ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                        );
                        if php_zend_type_core::ptr_is_present(cce.is_null())
                            && {
                                zpp = zend_hash_str_find_ptr(
                                    &raw mut (*cce).properties_info,
                                    element,
                                    element_length as size_t,
                                ) as *mut zend_property_info;
                                php_zend_type_core::ptr_is_present(zpp.is_null())
                            }
                        {
                            let mut _z1_0: *mut zval = &raw mut tmp_retval;
                            let mut _z2_0: *const zval = ((if (*cce)
                                .static_members_table__ptr as uintptr_t
                                & 1 as ::core::ffi::c_long as uintptr_t != 0
                            {
                                *((compiler_globals.map_ptr_base
                                    as *mut ::core::ffi::c_char)
                                    .offset(
                                        (*cce).static_members_table__ptr as intptr_t as isize,
                                    ) as *mut *mut ::core::ffi::c_void)
                            } else {
                                (*cce).static_members_table__ptr as *mut ::core::ffi::c_void
                            }) as *mut zval)
                                .offset((*zpp).offset as isize) as *mut zval;
                            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                            (*_z1_0).value.counted = _gc_0;
                            (*_z1_0).u1.type_info = _t_0;
                            if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                                zend_gc_addref(&raw mut (*_gc_0).gc);
                            }
                        }
                    }
                }
            }
            current_block = 4465625859357894654;
        }
        XF_ST_ROOT => {
            if php_zend_type_core::ptr_is_present(xdebug_globals.globals.debugger.current_return_value.is_null())
                && strncmp(
                    name,
                    XDEBUG_RETURN_VALUE_VAR_NAME.as_ptr(),
                    name_length as size_t,
                ) == 0 as ::core::ffi::c_int
            {
                let mut _z1_1: *mut zval = &raw mut tmp_retval;
                let mut _z2_1: *const zval = xdebug_globals
                    .globals
                    .debugger
                    .current_return_value;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
                if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_1).gc);
                }
                current_block = 4465625859357894654;
            } else if xdebug_globals.globals.debugger.context.virtual_exception_value
                != 0 && php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
                && strncmp(
                    name,
                    XDEBUG_EXCEPTION_VALUE_VAR_NAME.as_ptr(),
                    name_length as size_t,
                ) == 0 as ::core::ffi::c_int
            {
                let mut __z: *mut zval = &raw mut tmp_retval;
                let mut __o: *mut zend_object = executor_globals.exception;
                zend_gc_addref(&raw mut (*__o).gc);
                (*__z).value.obj = __o as *mut zend_object;
                (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
                current_block = 4465625859357894654;
            } else {
                element = prepare_search_key(
                    name,
                    &raw mut element_length,
                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                if php_zend_type_core::value_is_nonzero(xdebug_lib_has_active_data())
                    && php_zend_type_core::value_is_nonzero(xdebug_lib_has_active_function())
                {
                    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    let mut hash_value: zend_ulong = zend_inline_hash_func(
                        element,
                        element_length as size_t,
                    );
                    let mut opa: *mut zend_op_array = xdebug_lib_get_active_func_oparray();
                    let mut CV: *mut *mut zval = ::core::ptr::null_mut::<*mut zval>();
                    if (*opa).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
                        loop {
                            if !(php_zend_type_core::ptr_is_present((*opa).vars.is_null()) && i < (*opa).last_var) {
                                current_block = 6002151390280567665;
                                break;
                            }
                            if (**(*opa).vars.offset(i as isize)).h == hash_value
                                && (**(*opa).vars.offset(i as isize)).len
                                    == element_length as size_t
                                && strncmp(
                                    &raw mut (**(*opa).vars.offset(i as isize)).val
                                        as *mut ::core::ffi::c_char,
                                    element,
                                    element_length as size_t,
                                ) == 0 as ::core::ffi::c_int
                            {
                                let mut CV_z: *mut zval = (xdebug_lib_get_active_data()
                                    as *mut zval)
                                    .offset((ZEND_CALL_FRAME_SLOT + i) as isize);
                                CV = &raw mut CV_z;
                                if php_zend_type_core::ptr_is_present(CV.is_null()) {
                                    let mut _z1_2: *mut zval = &raw mut tmp_retval;
                                    let mut _z2_2: *const zval = *CV;
                                    let mut _gc_2: *mut zend_refcounted = (*_z2_2)
                                        .value
                                        .counted;
                                    let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                                    (*_z1_2).value.counted = _gc_2;
                                    (*_z1_2).u1.type_info = _t_2;
                                    if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                                        zend_gc_addref(&raw mut (*_gc_2).gc);
                                    }
                                    current_block = 4465625859357894654;
                                    break;
                                }
                            }
                            i += 1;
                        }
                    } else {
                        current_block = 6002151390280567665;
                    }
                } else {
                    current_block = 6002151390280567665;
                }
                match current_block {
                    4465625859357894654 => {}
                    _ => {
                        free(element as *mut ::core::ffi::c_void);
                        ht = xdebug_lib_get_active_symbol_table();
                        current_block = 2852716625642467483;
                    }
                }
            }
        }
        XF_ST_ARRAY_INDEX_ASSOC => {
            current_block = 2852716625642467483;
        }
        XF_ST_ARRAY_INDEX_NUM => {
            element = prepare_search_key(
                name,
                &raw mut name_length,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            if php_zend_type_core::ptr_is_present(ht.is_null()) {
                let mut tmp_0: *mut zval = zend_hash_index_find(
                    ht,
                    strtoull(
                        element,
                        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                        10 as ::core::ffi::c_int,
                    ) as zend_ulong,
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(tmp_0.is_null()) {
                    let mut _z1_5: *mut zval = &raw mut tmp_retval;
                    let mut _z2_5: *const zval = tmp_0;
                    let mut _gc_5: *mut zend_refcounted = (*_z2_5).value.counted;
                    let mut _t_5: uint32_t = (*_z2_5).u1.type_info;
                    (*_z1_5).value.counted = _gc_5;
                    (*_z1_5).u1.type_info = _t_5;
                    if php_zend_type_core::flags_any_set(_t_5, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_5).gc);
                    }
                    current_block = 4465625859357894654;
                } else {
                    current_block = 4465625859357894654;
                }
            } else {
                current_block = 4465625859357894654;
            }
        }
        XF_ST_ESCAPED_OBJ_PROPERTY => {
            name = xdebug_strndup(name, name_length as ::core::ffi::c_int);
            free_duplicated_name = 1 as ::core::ffi::c_int;
            xdebug_stripcslashes(name, &raw mut name_length as *mut ::core::ffi::c_int);
            current_block = 4196172331050988798;
        }
        XF_ST_OBJ_PROPERTY => {
            current_block = 4196172331050988798;
        }
        _ => {
            current_block = 4465625859357894654;
        }
    }
    match current_block {
        4196172331050988798 => {
            if php_zend_type_core::ptr_is_absent(value_in.is_null())
                || zval_get_type(value_in) as ::core::ffi::c_int != IS_OBJECT
            {
                tmp_retval.u1.type_info = IS_UNDEF as uint32_t;
            } else {
                myht = xdebug_objdebug_pp(
                    &raw mut value_in,
                    XDEBUG_VAR_OBJDEBUG_DEFAULT,
                );
                if php_zend_type_core::ptr_is_present(myht.is_null()) {
                    let mut tmp_1: *mut zval = zend_symtable_str_find(
                        myht,
                        name,
                        name_length as size_t,
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp_1.is_null()) {
                        if zval_get_type(tmp_1) as ::core::ffi::c_int == IS_PTR {
                            if php_zend_type_core::ptr_is_present(myht.is_null()) {
                                zend_array_release(myht as *mut zend_array);
                            }
                            current_block = 1916861253953739583;
                        } else {
                            let mut _z1_6: *mut zval = &raw mut tmp_retval;
                            let mut _z2_6: *const zval = tmp_1;
                            let mut _gc_6: *mut zend_refcounted = (*_z2_6).value.counted;
                            let mut _t_6: uint32_t = (*_z2_6).u1.type_info;
                            (*_z1_6).value.counted = _gc_6;
                            (*_z1_6).u1.type_info = _t_6;
                            if php_zend_type_core::flags_any_set(_t_6, Z_TYPE_FLAGS_MASK as uint32_t) {
                                zend_gc_addref(&raw mut (*_gc_6).gc);
                            }
                            if php_zend_type_core::ptr_is_present(myht.is_null()) {
                                zend_array_release(myht as *mut zend_array);
                            }
                            current_block = 4465625859357894654;
                        }
                    } else {
                        let mut unmangled: *mut ::core::ffi::c_char = replace_star_by_null(
                            name,
                            name_length as ::core::ffi::c_int,
                        );
                        let mut tmp_2: *mut zval = zend_symtable_str_find(
                            myht,
                            unmangled,
                            name_length as size_t,
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_present(tmp_2.is_null()) {
                            let mut _z1_7: *mut zval = &raw mut tmp_retval;
                            let mut _z2_7: *const zval = tmp_2;
                            let mut _gc_7: *mut zend_refcounted = (*_z2_7).value.counted;
                            let mut _t_7: uint32_t = (*_z2_7).u1.type_info;
                            (*_z1_7).value.counted = _gc_7;
                            (*_z1_7).u1.type_info = _t_7;
                            if php_zend_type_core::flags_any_set(_t_7, Z_TYPE_FLAGS_MASK as uint32_t) {
                                zend_gc_addref(&raw mut (*_gc_7).gc);
                            }
                            if php_zend_type_core::ptr_is_present(myht.is_null()) {
                                zend_array_release(myht as *mut zend_array);
                            }
                            free(unmangled as *mut ::core::ffi::c_void);
                            current_block = 4465625859357894654;
                        } else {
                            free(unmangled as *mut ::core::ffi::c_void);
                            if php_zend_type_core::ptr_is_present(myht.is_null()) {
                                zend_array_release(myht as *mut zend_array);
                            }
                            current_block = 1916861253953739583;
                        }
                    }
                } else {
                    current_block = 1916861253953739583;
                }
                match current_block {
                    4465625859357894654 => {}
                    _ => {
                        if php_zend_type_core::ptr_is_present(cce.is_null()) {
                            let mut tmp_val: *mut zval = ::core::ptr::null_mut::<zval>();
                            tmp_val = zend_read_property(
                                cce,
                                (*value_in).value.obj as *mut zend_object,
                                name,
                                name_length as size_t,
                                1 as ::core::ffi::c_int != 0,
                                &raw mut tmp_retval,
                            );
                            if tmp_val != &raw mut tmp_retval
                                && tmp_val != &raw mut executor_globals.uninitialized_zval
                            {
                                let mut _z1_8: *mut zval = &raw mut tmp_retval;
                                let mut _z2_8: *const zval = tmp_val;
                                let mut _gc_8: *mut zend_refcounted = (*_z2_8)
                                    .value
                                    .counted;
                                let mut _t_8: uint32_t = (*_z2_8).u1.type_info;
                                (*_z1_8).value.counted = _gc_8;
                                (*_z1_8).u1.type_info = _t_8;
                                if php_zend_type_core::flags_any_set(_t_8, Z_TYPE_FLAGS_MASK as uint32_t) {
                                    zend_gc_addref(&raw mut (*_gc_8).gc);
                                }
                                current_block = 4465625859357894654;
                            } else {
                                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                    zend_clear_exception();
                                }
                                current_block = 3705522161509601321;
                            }
                        } else {
                            current_block = 3705522161509601321;
                        }
                        match current_block {
                            4465625859357894654 => {}
                            _ => {
                                element = prepare_search_key(
                                    name,
                                    &raw mut element_length,
                                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                                    0 as ::core::ffi::c_int,
                                );
                                if php_zend_type_core::ptr_is_present(ht.is_null()) {
                                    let mut tmp_3: *mut zval = zend_symtable_str_find(
                                        ht,
                                        element,
                                        element_length as size_t,
                                    ) as *mut zval;
                                    if php_zend_type_core::ptr_is_present(tmp_3.is_null()) {
                                        let mut _z1_9: *mut zval = &raw mut tmp_retval;
                                        let mut _z2_9: *const zval = tmp_3;
                                        let mut _gc_9: *mut zend_refcounted = (*_z2_9)
                                            .value
                                            .counted;
                                        let mut _t_9: uint32_t = (*_z2_9).u1.type_info;
                                        (*_z1_9).value.counted = _gc_9;
                                        (*_z1_9).u1.type_info = _t_9;
                                        if php_zend_type_core::flags_any_set(_t_9, Z_TYPE_FLAGS_MASK as uint32_t) {
                                            zend_gc_addref(&raw mut (*_gc_9).gc);
                                        }
                                        current_block = 4465625859357894654;
                                    } else {
                                        current_block = 12343738388509029619;
                                    }
                                } else {
                                    current_block = 12343738388509029619;
                                }
                                match current_block {
                                    4465625859357894654 => {}
                                    _ => {
                                        element_length = name_length;
                                        free(element as *mut ::core::ffi::c_void);
                                        element = prepare_search_key(
                                            name,
                                            &raw mut element_length,
                                            b"*\0" as *const u8 as *const ::core::ffi::c_char,
                                            1 as ::core::ffi::c_int,
                                        );
                                        if php_zend_type_core::ptr_is_present(ht.is_null()) {
                                            let mut tmp_4: *mut zval = zend_hash_str_find(
                                                ht,
                                                element,
                                                element_length as size_t,
                                            ) as *mut zval;
                                            if php_zend_type_core::ptr_is_present(tmp_4.is_null()) {
                                                let mut _z1_10: *mut zval = &raw mut tmp_retval;
                                                let mut _z2_10: *const zval = tmp_4;
                                                let mut _gc_10: *mut zend_refcounted = (*_z2_10)
                                                    .value
                                                    .counted;
                                                let mut _t_10: uint32_t = (*_z2_10).u1.type_info;
                                                (*_z1_10).value.counted = _gc_10;
                                                (*_z1_10).u1.type_info = _t_10;
                                                if php_zend_type_core::flags_any_set(_t_10, Z_TYPE_FLAGS_MASK as uint32_t) {
                                                    zend_gc_addref(&raw mut (*_gc_10).gc);
                                                }
                                                current_block = 4465625859357894654;
                                            } else {
                                                current_block = 8038949400865391589;
                                            }
                                        } else {
                                            current_block = 8038949400865391589;
                                        }
                                        match current_block {
                                            4465625859357894654 => {}
                                            _ => {
                                                element_length = name_length;
                                                free(element as *mut ::core::ffi::c_void);
                                                element = prepare_search_key(
                                                    name,
                                                    &raw mut element_length,
                                                    ccn,
                                                    ccnl,
                                                );
                                                if php_zend_type_core::ptr_is_present(ht.is_null()) {
                                                    let mut tmp_5: *mut zval = zend_hash_str_find(
                                                        ht,
                                                        element,
                                                        element_length as size_t,
                                                    ) as *mut zval;
                                                    if php_zend_type_core::ptr_is_present(tmp_5.is_null()) {
                                                        let mut _z1_11: *mut zval = &raw mut tmp_retval;
                                                        let mut _z2_11: *const zval = tmp_5;
                                                        let mut _gc_11: *mut zend_refcounted = (*_z2_11)
                                                            .value
                                                            .counted;
                                                        let mut _t_11: uint32_t = (*_z2_11).u1.type_info;
                                                        (*_z1_11).value.counted = _gc_11;
                                                        (*_z1_11).u1.type_info = _t_11;
                                                        if php_zend_type_core::flags_any_set(_t_11, Z_TYPE_FLAGS_MASK as uint32_t) {
                                                            zend_gc_addref(&raw mut (*_gc_11).gc);
                                                        }
                                                        current_block = 4465625859357894654;
                                                    } else {
                                                        current_block = 12638391263490919476;
                                                    }
                                                } else {
                                                    current_block = 12638391263490919476;
                                                }
                                                match current_block {
                                                    4465625859357894654 => {}
                                                    _ => {
                                                        element_length = name_length;
                                                        handle_spl_classes(
                                                            ccn,
                                                            ccnl,
                                                            name,
                                                            name_length as ::core::ffi::c_int,
                                                            value_in,
                                                            &raw mut element,
                                                            &raw mut myht,
                                                            &raw mut tmp_retval,
                                                        ) == 0;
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
        2852716625642467483 => {
            element = prepare_search_key(
                name,
                &raw mut name_length,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            xdebug_stripcslashes(
                element,
                &raw mut name_length as *mut ::core::ffi::c_int,
            );
            if type_0 == XF_ST_ROOT
                && strcmp(b"this\0" as *const u8 as *const ::core::ffi::c_char, element)
                    == 0 as ::core::ffi::c_int
            {
                if php_zend_type_core::value_is_nonzero(xdebug_lib_has_active_object()) {
                    let mut _z1_3: *mut zval = &raw mut tmp_retval;
                    let mut _z2_3: *const zval = xdebug_lib_get_active_object();
                    let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
                    let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                    (*_z1_3).value.counted = _gc_3;
                    (*_z1_3).u1.type_info = _t_3;
                    if php_zend_type_core::flags_any_set(_t_3, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_3).gc);
                    }
                } else {
                    tmp_retval.u1.type_info = IS_UNDEF as uint32_t;
                }
            } else if php_zend_type_core::ptr_is_present(ht.is_null()) {
                let mut tmp: *mut zval = zend_hash_str_find(
                    ht,
                    element,
                    name_length as size_t,
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                    let mut _z1_4: *mut zval = &raw mut tmp_retval;
                    let mut _z2_4: *const zval = tmp;
                    let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
                    let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
                    (*_z1_4).value.counted = _gc_4;
                    (*_z1_4).u1.type_info = _t_4;
                    if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_4).gc);
                    }
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(element.is_null()) {
        free(element as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_nonzero(free_duplicated_name) && php_zend_type_core::ptr_is_present(name.is_null()) {
        free(name as *mut ::core::ffi::c_void);
    }
    zval_ptr_dtor_nogc(orig_value_in as *mut zval);
    let mut _z1_12: *mut zval = orig_value_in;
    let mut _z2_12: *const zval = &raw mut tmp_retval;
    let mut _gc_12: *mut zend_refcounted = (*_z2_12).value.counted;
    let mut _t_12: uint32_t = (*_z2_12).u1.type_info;
    (*_z1_12).value.counted = _gc_12;
    (*_z1_12).u1.type_info = _t_12;
}
#[inline]
unsafe extern "C" fn is_objectish(mut value: *mut zval) -> ::core::ffi::c_int {
    match zval_get_type(value) as ::core::ffi::c_int {
        IS_OBJECT => return 1 as ::core::ffi::c_int,
        IS_INDIRECT => {
            if zval_get_type((*value).value.zv) as ::core::ffi::c_int == IS_OBJECT {
                return 1 as ::core::ffi::c_int;
            }
        }
        IS_REFERENCE => {
            if zval_get_type(&raw mut (*(*value).value.ref_0).val) as ::core::ffi::c_int
                == IS_OBJECT
            {
                return 1 as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_php_symbol(
    mut retval: *mut zval,
    mut name: *mut xdebug_str,
) {
    let mut found: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut state: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ptr: *mut ::core::ffi::c_char = (*name).d;
    let mut ctr: size_t = 0 as size_t;
    let mut keyword: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut keyword_end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut type_0: ::core::ffi::c_int = XF_ST_ROOT;
    let mut current_classname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut current_ce: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    let mut cc_length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut quotechar: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
    (*retval).u1.type_info = IS_UNDEF as uint32_t;
    loop {
        if ctr == (*name).l {
            found = 0 as ::core::ffi::c_int;
        } else {
            let mut current_block_167: u64;
            match state {
                0 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == '$' as i32 {
                        keyword = (ptr.offset(ctr as isize) as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize);
                        current_block_167 = 5710330377809666066;
                    } else if *ptr.offset(ctr as isize) as ::core::ffi::c_int
                        == ':' as i32
                    {
                        keyword = ptr.offset(ctr as isize) as *mut ::core::ffi::c_char;
                        state = 7 as ::core::ffi::c_int;
                        current_block_167 = 5710330377809666066;
                    } else {
                        keyword = ptr.offset(ctr as isize) as *mut ::core::ffi::c_char;
                        state = 1 as ::core::ffi::c_int;
                        current_block_167 = 13919491101119695731;
                    }
                }
                1 => {
                    current_block_167 = 13919491101119695731;
                }
                2 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int != '>' as i32 {
                        if *ptr.offset(ctr as isize) as ::core::ffi::c_int == '{' as i32
                        {
                            state = 11 as ::core::ffi::c_int;
                        } else {
                            keyword = ptr.offset(ctr as isize)
                                as *mut ::core::ffi::c_char;
                            state = 1 as ::core::ffi::c_int;
                        }
                    }
                    current_block_167 = 5710330377809666066;
                }
                8 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int != ':' as i32 {
                        keyword = ptr.offset(ctr as isize) as *mut ::core::ffi::c_char;
                        state = 1 as ::core::ffi::c_int;
                    }
                    current_block_167 = 5710330377809666066;
                }
                3 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == '\'' as i32
                        || *ptr.offset(ctr as isize) as ::core::ffi::c_int == '"' as i32
                    {
                        state = 4 as ::core::ffi::c_int;
                        keyword = (ptr.offset(ctr as isize) as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize);
                        quotechar = *ptr.offset(ctr as isize);
                        type_0 = XF_ST_ARRAY_INDEX_ASSOC;
                    }
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int >= '0' as i32
                        && *ptr.offset(ctr as isize) as ::core::ffi::c_int <= '9' as i32
                    {
                        cc_length = 0 as ::core::ffi::c_int;
                        state = 6 as ::core::ffi::c_int;
                        keyword = ptr.offset(ctr as isize) as *mut ::core::ffi::c_char;
                        type_0 = XF_ST_ARRAY_INDEX_NUM;
                    }
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == '-' as i32 {
                        state = 9 as ::core::ffi::c_int;
                        keyword = ptr.offset(ctr as isize) as *mut ::core::ffi::c_char;
                    }
                    current_block_167 = 5710330377809666066;
                }
                9 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int >= '0' as i32
                        && *ptr.offset(ctr as isize) as ::core::ffi::c_int <= '9' as i32
                    {
                        state = 6 as ::core::ffi::c_int;
                        type_0 = XF_ST_ARRAY_INDEX_NUM;
                    }
                    current_block_167 = 5710330377809666066;
                }
                4 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == '\\' as i32 {
                        state = 10 as ::core::ffi::c_int;
                    } else if *ptr.offset(ctr as isize) as ::core::ffi::c_int
                        == quotechar as ::core::ffi::c_int
                    {
                        quotechar = 0 as ::core::ffi::c_char;
                        state = 5 as ::core::ffi::c_int;
                        keyword_end = ptr.offset(ctr as isize)
                            as *mut ::core::ffi::c_char;
                        fetch_zval_from_symbol_table(
                            retval,
                            keyword,
                            keyword_end.offset_from(keyword) as ::core::ffi::c_long
                                as ::core::ffi::c_uint,
                            type_0,
                            current_classname,
                            cc_length,
                            current_ce,
                        );
                        if php_zend_type_core::ptr_is_present(current_classname.is_null()) {
                            _efree(current_classname as *mut ::core::ffi::c_void);
                        }
                        current_classname = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        cc_length = 0 as ::core::ffi::c_int;
                        if is_objectish(retval) != 0 {
                            current_classname = fetch_classname_from_zval(
                                retval,
                                &raw mut cc_length,
                                &raw mut current_ce,
                            );
                        }
                        keyword = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    }
                    current_block_167 = 5710330377809666066;
                }
                10 => {
                    state = 4 as ::core::ffi::c_int;
                    current_block_167 = 5710330377809666066;
                }
                5 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == ']' as i32 {
                        state = 1 as ::core::ffi::c_int;
                    }
                    current_block_167 = 5710330377809666066;
                }
                6 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == ']' as i32 {
                        state = 1 as ::core::ffi::c_int;
                        keyword_end = ptr.offset(ctr as isize)
                            as *mut ::core::ffi::c_char;
                        fetch_zval_from_symbol_table(
                            retval,
                            keyword,
                            keyword_end.offset_from(keyword) as ::core::ffi::c_long
                                as ::core::ffi::c_uint,
                            type_0,
                            current_classname,
                            cc_length,
                            current_ce,
                        );
                        if php_zend_type_core::ptr_is_present(current_classname.is_null()) {
                            _efree(current_classname as *mut ::core::ffi::c_void);
                        }
                        current_classname = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        cc_length = 0 as ::core::ffi::c_int;
                        if is_objectish(retval) != 0 {
                            current_classname = fetch_classname_from_zval(
                                retval,
                                &raw mut cc_length,
                                &raw mut current_ce,
                            );
                        }
                        keyword = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    }
                    current_block_167 = 5710330377809666066;
                }
                7 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == ':' as i32 {
                        let mut active_fse: *mut function_stack_entry = xdebug_lib_get_active_stack_entry();
                        state = 1 as ::core::ffi::c_int;
                        keyword_end = ptr.offset(ctr as isize)
                            as *mut ::core::ffi::c_char;
                        if strncmp(
                            keyword,
                            b"::\0" as *const u8 as *const ::core::ffi::c_char,
                            2 as size_t,
                        ) == 0 as ::core::ffi::c_int && php_zend_type_core::ptr_is_present(active_fse.is_null())
                            && php_zend_type_core::ptr_is_present((*active_fse).function.object_class.is_null())
                        {
                            let mut ce: *mut zend_class_entry = zend_fetch_class(
                                (*active_fse).function.object_class,
                                ZEND_FETCH_CLASS_SELF as uint32_t,
                            );
                            current_classname = _estrdup(
                                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            );
                            cc_length = strlen(
                                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            ) as ::core::ffi::c_int;
                            current_ce = ce;
                            keyword = (ptr.offset(ctr as isize)
                                as *mut ::core::ffi::c_char)
                                .offset(1 as ::core::ffi::c_int as isize);
                            type_0 = XF_ST_STATIC_ROOT;
                        } else {
                            keyword = ::core::ptr::null_mut::<::core::ffi::c_char>();
                        }
                    }
                    current_block_167 = 5710330377809666066;
                }
                11 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == '\'' as i32
                        || *ptr.offset(ctr as isize) as ::core::ffi::c_int == '"' as i32
                    {
                        state = 12 as ::core::ffi::c_int;
                        keyword = (ptr.offset(ctr as isize) as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize);
                        quotechar = *ptr.offset(ctr as isize);
                        type_0 = XF_ST_ESCAPED_OBJ_PROPERTY;
                    }
                    current_block_167 = 5710330377809666066;
                }
                12 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == '\\' as i32 {
                        state = 13 as ::core::ffi::c_int;
                    } else if *ptr.offset(ctr as isize) as ::core::ffi::c_int
                        == quotechar as ::core::ffi::c_int
                    {
                        quotechar = 0 as ::core::ffi::c_char;
                        state = 14 as ::core::ffi::c_int;
                        keyword_end = ptr.offset(ctr as isize)
                            as *mut ::core::ffi::c_char;
                        fetch_zval_from_symbol_table(
                            retval,
                            keyword,
                            keyword_end.offset_from(keyword) as ::core::ffi::c_long
                                as ::core::ffi::c_uint,
                            type_0,
                            current_classname,
                            cc_length,
                            current_ce,
                        );
                        if php_zend_type_core::ptr_is_present(current_classname.is_null()) {
                            _efree(current_classname as *mut ::core::ffi::c_void);
                        }
                        current_classname = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        cc_length = 0 as ::core::ffi::c_int;
                        if is_objectish(retval) != 0 {
                            current_classname = fetch_classname_from_zval(
                                retval,
                                &raw mut cc_length,
                                &raw mut current_ce,
                            );
                        }
                        keyword = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    }
                    current_block_167 = 5710330377809666066;
                }
                13 => {
                    state = 12 as ::core::ffi::c_int;
                    current_block_167 = 5710330377809666066;
                }
                14 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == '}' as i32 {
                        state = 1 as ::core::ffi::c_int;
                    }
                    current_block_167 = 5710330377809666066;
                }
                _ => {
                    current_block_167 = 5710330377809666066;
                }
            }
            match current_block_167 {
                13919491101119695731 => {
                    if *ptr.offset(ctr as isize) as ::core::ffi::c_int == '[' as i32 {
                        keyword_end = ptr.offset(ctr as isize)
                            as *mut ::core::ffi::c_char;
                        if php_zend_type_core::ptr_is_present(keyword.is_null()) {
                            fetch_zval_from_symbol_table(
                                retval,
                                keyword,
                                keyword_end.offset_from(keyword) as ::core::ffi::c_long
                                    as ::core::ffi::c_uint,
                                type_0,
                                current_classname,
                                cc_length,
                                current_ce,
                            );
                            if php_zend_type_core::ptr_is_present(current_classname.is_null()) {
                                _efree(current_classname as *mut ::core::ffi::c_void);
                            }
                            current_classname = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            cc_length = 0 as ::core::ffi::c_int;
                            current_ce = ::core::ptr::null_mut::<zend_class_entry>();
                            keyword = ::core::ptr::null_mut::<::core::ffi::c_char>();
                        }
                        state = 3 as ::core::ffi::c_int;
                    } else if *ptr.offset(ctr as isize) as ::core::ffi::c_int
                        == '-' as i32
                    {
                        keyword_end = ptr.offset(ctr as isize)
                            as *mut ::core::ffi::c_char;
                        if php_zend_type_core::ptr_is_present(keyword.is_null()) {
                            fetch_zval_from_symbol_table(
                                retval,
                                keyword,
                                keyword_end.offset_from(keyword) as ::core::ffi::c_long
                                    as ::core::ffi::c_uint,
                                type_0,
                                current_classname,
                                cc_length,
                                current_ce,
                            );
                            if php_zend_type_core::ptr_is_present(current_classname.is_null()) {
                                _efree(current_classname as *mut ::core::ffi::c_void);
                            }
                            current_classname = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            cc_length = 0 as ::core::ffi::c_int;
                            current_ce = ::core::ptr::null_mut::<zend_class_entry>();
                            if is_objectish(retval) != 0 {
                                current_classname = fetch_classname_from_zval(
                                    retval,
                                    &raw mut cc_length,
                                    &raw mut current_ce,
                                );
                            }
                            keyword = ::core::ptr::null_mut::<::core::ffi::c_char>();
                        }
                        state = 2 as ::core::ffi::c_int;
                        type_0 = XF_ST_OBJ_PROPERTY;
                    } else if *ptr.offset(ctr as isize) as ::core::ffi::c_int
                        == ':' as i32
                    {
                        keyword_end = ptr.offset(ctr as isize)
                            as *mut ::core::ffi::c_char;
                        if php_zend_type_core::ptr_is_present(keyword.is_null()) {
                            fetch_zval_from_symbol_table(
                                retval,
                                keyword,
                                keyword_end.offset_from(keyword) as ::core::ffi::c_long
                                    as ::core::ffi::c_uint,
                                type_0,
                                current_classname,
                                cc_length,
                                current_ce,
                            );
                            if php_zend_type_core::ptr_is_present(current_classname.is_null()) {
                                _efree(current_classname as *mut ::core::ffi::c_void);
                            }
                            current_classname = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            cc_length = 0 as ::core::ffi::c_int;
                            if is_objectish(retval) != 0 {
                                current_classname = fetch_classname_from_zval(
                                    retval,
                                    &raw mut cc_length,
                                    &raw mut current_ce,
                                );
                            }
                            keyword = ::core::ptr::null_mut::<::core::ffi::c_char>();
                        }
                        state = 8 as ::core::ffi::c_int;
                        type_0 = XF_ST_STATIC_PROPERTY;
                    }
                }
                _ => {}
            }
            ctr = ctr.wrapping_add(1);
        }
        if !(found < 0 as ::core::ffi::c_int) {
            break;
        }
    }
    if php_zend_type_core::ptr_is_present(keyword.is_null()) {
        fetch_zval_from_symbol_table(
            retval,
            keyword,
            (ptr.offset(ctr as isize) as *mut ::core::ffi::c_char).offset_from(keyword)
                as ::core::ffi::c_long as ::core::ffi::c_uint,
            type_0,
            current_classname,
            cc_length,
            current_ce,
        );
    }
    if php_zend_type_core::ptr_is_present(current_classname.is_null()) {
        _efree(current_classname as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn xdebug_get_property_info_for_slot(
    mut obj: *mut zend_object,
    mut val: *mut zval,
) -> *mut zend_property_info {
    let mut table: *mut *mut zend_property_info = (*(*obj).ce).properties_info_table
        as *mut *mut zend_property_info;
    let mut prop_num: intptr_t = val
        .offset_from(&raw mut (*obj).properties_table as *mut zval) as intptr_t;
    if php_zend_type_core::value_is_negative(prop_num)
        || prop_num >= (*(*obj).ce).default_properties_count as intptr_t
    {
        return ::core::ptr::null_mut::<zend_property_info>();
    }
    return *table.offset(prop_num as isize);
}
unsafe extern "C" fn xdebug_get_typed_property_info_for_slot(
    mut obj: *mut zend_object,
    mut val: *mut zval,
) -> *mut zend_property_info {
    let mut prop_info: *mut zend_property_info = xdebug_get_property_info_for_slot(
        obj,
        val,
    );
    if php_zend_type_core::ptr_is_present(prop_info.is_null())
        && (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t
    {
        return prop_info;
    }
    return ::core::ptr::null_mut::<zend_property_info>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_property_type(
    mut object: *mut zval,
    mut val: *mut zval,
) -> *mut xdebug_str {
    let mut type_str: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut info: *mut zend_property_info = ::core::ptr::null_mut::<
        zend_property_info,
    >();
    if zval_get_type(val) as ::core::ffi::c_int != IS_INDIRECT {
        return ::core::ptr::null_mut::<xdebug_str>();
    }
    val = (*val).value.zv as *mut zval;
    info = xdebug_get_typed_property_info_for_slot(
        (*object).value.obj as *mut zend_object,
        val,
    );
    if php_zend_type_core::ptr_is_present(info.is_null()) {
        let mut type_info: *mut zend_string = zend_type_to_string((*info).type_0);
        type_str = xdebug_str_new();
        if php_zend_type_core::flags_any_set((*info).flags, ZEND_ACC_READONLY as uint32_t) {
            xdebug_str_addl(
                type_str,
                b"readonly \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_str_add_zstr(type_str, type_info);
        zend_string_release(type_info as *mut zend_string);
    }
    return type_str;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_property_info(
    mut mangled_property: *mut ::core::ffi::c_char,
    mut mangled_len: ::core::ffi::c_int,
    mut modifier: *mut *const ::core::ffi::c_char,
    mut class_name: *mut *mut ::core::ffi::c_char,
) -> *mut xdebug_str {
    let mut cls_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut tmp_prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut tmp_prop_name_len: size_t = 0;
    let mut property_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut i_mangled: *mut zend_string = zend_string_init(
        mangled_property,
        (mangled_len - 1 as ::core::ffi::c_int) as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_unmangle_property_name_ex(
        i_mangled,
        &raw mut cls_name,
        &raw mut tmp_prop_name,
        &raw mut tmp_prop_name_len,
    );
    property_name = xdebug_str_create(
        tmp_prop_name as *mut ::core::ffi::c_char,
        tmp_prop_name_len,
    );
    *class_name = if php_zend_type_core::ptr_is_present(cls_name.is_null()) {
        strdup(cls_name)
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    zend_string_release(i_mangled as *mut zend_string);
    if php_zend_type_core::ptr_is_present((*class_name).is_null()) {
        if **class_name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '*' as i32
        {
            *modifier = b"protected\0" as *const u8 as *const ::core::ffi::c_char;
        } else {
            *modifier = b"private\0" as *const u8 as *const ::core::ffi::c_char;
        }
    } else {
        *modifier = b"public\0" as *const u8 as *const ::core::ffi::c_char;
    }
    return property_name;
}
pub const XDEBUG_MAX_INT: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_var_export_options_from_ini() -> *mut xdebug_var_export_options {
    let mut options: *mut xdebug_var_export_options = ::core::ptr::null_mut::<
        xdebug_var_export_options,
    >();
    options = malloc(::core::mem::size_of::<xdebug_var_export_options>() as size_t)
        as *mut xdebug_var_export_options;
    (*options).max_children = xdebug_globals.settings.library.display_max_children
        as ::core::ffi::c_int;
    (*options).max_data = xdebug_globals.settings.library.display_max_data
        as ::core::ffi::c_int;
    (*options).max_depth = xdebug_globals.settings.library.display_max_depth
        as ::core::ffi::c_int;
    (*options).show_hidden = 0 as ::core::ffi::c_int;
    (*options).show_location = 1 as ::core::ffi::c_int;
    (*options).extended_properties = 0 as ::core::ffi::c_int;
    (*options).encode_as_extended_property = 0 as ::core::ffi::c_int;
    if (*options).max_children == -(1 as ::core::ffi::c_int)
        || (*options).max_children > XDEBUG_MAX_INT
    {
        (*options).max_children = XDEBUG_MAX_INT;
    } else if (*options).max_children < 1 as ::core::ffi::c_int {
        (*options).max_children = 0 as ::core::ffi::c_int;
    }
    if (*options).max_data == -(1 as ::core::ffi::c_int)
        || (*options).max_data > XDEBUG_MAX_INT
    {
        (*options).max_data = XDEBUG_MAX_INT;
    } else if (*options).max_data < 1 as ::core::ffi::c_int {
        (*options).max_data = 0 as ::core::ffi::c_int;
    }
    if (*options).max_depth == -(1 as ::core::ffi::c_int)
        || (*options).max_depth > 1023 as ::core::ffi::c_int
    {
        (*options).max_depth = 1023 as ::core::ffi::c_int;
    } else if (*options).max_depth < 1 as ::core::ffi::c_int {
        (*options).max_depth = 0 as ::core::ffi::c_int;
    }
    (*options).runtime = calloc(
        ((*options).max_depth + 1 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<xdebug_var_runtime_page>() as size_t,
    ) as *mut xdebug_var_runtime_page;
    (*options).no_decoration = 0 as ::core::ffi::c_int;
    return options;
}
#[no_mangle]
pub static mut xdebug_var_nolimit_options: xdebug_var_export_options = xdebug_var_export_options {
    max_children: XDEBUG_MAX_INT,
    max_data: XDEBUG_MAX_INT,
    max_depth: 1023 as ::core::ffi::c_int,
    show_hidden: 1 as ::core::ffi::c_int,
    extended_properties: 0 as ::core::ffi::c_int,
    encode_as_extended_property: 0 as ::core::ffi::c_int,
    show_location: 0 as ::core::ffi::c_int,
    runtime: ::core::ptr::null::<xdebug_var_runtime_page>()
        as *mut xdebug_var_runtime_page,
    no_decoration: 0 as ::core::ffi::c_int,
};
#[no_mangle]
pub unsafe extern "C" fn xdebug_var_get_nolimit_options() -> *mut xdebug_var_export_options {
    return &raw mut xdebug_var_nolimit_options;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_add_variable_attributes(
    mut str: *mut xdebug_str,
    mut struc: *mut zval,
    mut html: zend_bool,
) {
    if html {
        xdebug_str_addl(
            str,
            b"<i>(\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else {
        xdebug_str_addl(
            str,
            b"(\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if zval_get_type(struc) as ::core::ffi::c_int >= IS_STRING
        && zval_get_type(struc) as ::core::ffi::c_int != IS_INDIRECT
    {
        if zval_get_type(struc) as ::core::ffi::c_int == IS_STRING
            && php_zend_type_core::flags_any_set(zval_gc_flags((*(*struc).value.str_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            xdebug_str_addl(
                str,
                b"interned\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        } else if zval_get_type(struc) as ::core::ffi::c_int == IS_ARRAY
            && php_zend_type_core::flags_any_set(zval_gc_flags((*(*struc).value.arr).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t)
        {
            xdebug_str_addl(
                str,
                b"immutable\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        } else {
            xdebug_str_add_fmt(
                str,
                b"refcount=%d\0" as *const u8 as *const ::core::ffi::c_char,
                zval_refcount_p(struc),
            );
        }
        xdebug_str_add_fmt(
            str,
            b", is_ref=%d\0" as *const u8 as *const ::core::ffi::c_char,
            (zval_get_type(struc) as ::core::ffi::c_int == IS_REFERENCE)
                as ::core::ffi::c_int,
        );
    } else {
        xdebug_str_addl(
            str,
            b"refcount=0, is_ref=0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if html {
        xdebug_str_addl(
            str,
            b")</i>\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else {
        xdebug_str_addl(
            str,
            b")=\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    };
}
static mut xml_encode_count: [::core::ffi::c_char; 256] = [
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    6 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
];
static mut xml_encode_map: [*const ::core::ffi::c_char; 64] = [
    b"&#0;\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"&#10;\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"&#13;\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"&quot;\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"&amp;\0" as *const u8 as *const ::core::ffi::c_char,
    b"&#39;\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"&lt;\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"&gt;\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub unsafe extern "C" fn xdebug_xmlize(
    mut s_string: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut newlen: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let mut i: ::core::ffi::c_int = 0;
    let mut w_pos: ::core::ffi::c_int = 0;
    let mut encoded_string_length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut new_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut string: *const ::core::ffi::c_uchar = s_string as *mut ::core::ffi::c_uchar;
    if php_zend_type_core::value_is_zero(len) {
        *newlen = 0 as size_t;
        return _estrdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
    }
    i = 0 as ::core::ffi::c_int;
    while (i as size_t) < len {
        encoded_string_length
            += xml_encode_count[*string.offset(i as isize) as usize]
                as ::core::ffi::c_int;
        i += 1;
    }
    if encoded_string_length as size_t == len {
        *newlen = len;
        return _estrdup(s_string);
    }
    new_string = (if 0 != 0 {
        if encoded_string_length + 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 16 as ::core::ffi::c_int
        {
            _emalloc_16()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 24 as ::core::ffi::c_int
        {
            _emalloc_24()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 32 as ::core::ffi::c_int
        {
            _emalloc_32()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 40 as ::core::ffi::c_int
        {
            _emalloc_40()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 48 as ::core::ffi::c_int
        {
            _emalloc_48()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 56 as ::core::ffi::c_int
        {
            _emalloc_56()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 64 as ::core::ffi::c_int
        {
            _emalloc_64()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 80 as ::core::ffi::c_int
        {
            _emalloc_80()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 96 as ::core::ffi::c_int
        {
            _emalloc_96()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 112 as ::core::ffi::c_int
        {
            _emalloc_112()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 128 as ::core::ffi::c_int
        {
            _emalloc_128()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 160 as ::core::ffi::c_int
        {
            _emalloc_160()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 192 as ::core::ffi::c_int
        {
            _emalloc_192()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 224 as ::core::ffi::c_int
        {
            _emalloc_224()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 256 as ::core::ffi::c_int
        {
            _emalloc_256()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 320 as ::core::ffi::c_int
        {
            _emalloc_320()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 384 as ::core::ffi::c_int
        {
            _emalloc_384()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 448 as ::core::ffi::c_int
        {
            _emalloc_448()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 512 as ::core::ffi::c_int
        {
            _emalloc_512()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 640 as ::core::ffi::c_int
        {
            _emalloc_640()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 768 as ::core::ffi::c_int
        {
            _emalloc_768()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 896 as ::core::ffi::c_int
        {
            _emalloc_896()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 1024 as ::core::ffi::c_int
        {
            _emalloc_1024()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 1280 as ::core::ffi::c_int
        {
            _emalloc_1280()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 1536 as ::core::ffi::c_int
        {
            _emalloc_1536()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 1792 as ::core::ffi::c_int
        {
            _emalloc_1792()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 2048 as ::core::ffi::c_int
        {
            _emalloc_2048()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 2560 as ::core::ffi::c_int
        {
            _emalloc_2560()
        } else if encoded_string_length + 1 as ::core::ffi::c_int
            <= 3072 as ::core::ffi::c_int
        {
            _emalloc_3072()
        } else if (encoded_string_length + 1 as ::core::ffi::c_int) as size_t
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large((encoded_string_length + 1 as ::core::ffi::c_int) as size_t)
        } else {
            _emalloc_huge((encoded_string_length + 1 as ::core::ffi::c_int) as size_t)
        }
    } else {
        _emalloc((encoded_string_length + 1 as ::core::ffi::c_int) as size_t)
    }) as *mut ::core::ffi::c_char;
    w_pos = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while (i as size_t) < len {
        let mut replacement_length: ::core::ffi::c_int = xml_encode_count[*string
            .offset(i as isize) as usize] as ::core::ffi::c_int;
        if replacement_length != 1 as ::core::ffi::c_int {
            let mut j: ::core::ffi::c_int = 0;
            j = 0 as ::core::ffi::c_int;
            while j < replacement_length {
                *new_string.offset(w_pos as isize) = *xml_encode_map[*string
                        .offset(i as isize) as usize]
                    .offset(j as isize);
                w_pos += 1;
                j += 1;
            }
        } else {
            *new_string.offset(w_pos as isize) = *string.offset(i as isize)
                as ::core::ffi::c_char;
            w_pos += 1;
        }
        i += 1;
    }
    *new_string.offset(w_pos as isize) = '\0' as i32 as ::core::ffi::c_char;
    *newlen = encoded_string_length as size_t;
    return new_string;
}
unsafe extern "C" fn xdebug_create_doc_link(
    mut f: xdebug_func,
) -> *mut ::core::ffi::c_char {
    let mut tmp_target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut retval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    match f.type_0 {
        XFUNC_NORMAL => {
            tmp_target = xdebug_sprintf(
                b"function.%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*f.function).val as *mut ::core::ffi::c_char,
            );
        }
        XFUNC_STATIC_MEMBER | XFUNC_MEMBER => {
            if zend_string_equals_cstr(
                f.function,
                b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                tmp_target = xdebug_sprintf(
                    b"%s.construct\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*f.object_class).val as *mut ::core::ffi::c_char,
                );
            } else {
                tmp_target = xdebug_sprintf(
                    b"%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*f.object_class).val as *mut ::core::ffi::c_char,
                    &raw mut (*f.function).val as *mut ::core::ffi::c_char,
                );
            }
        }
        _ => {}
    }
    loop {
        p = strchr(tmp_target, '_' as i32);
        if php_zend_type_core::ptr_is_absent(p.is_null()) {
            break;
        }
        *p = '-' as i32 as ::core::ffi::c_char;
    }
    retval = xdebug_sprintf(
        b"<a href='%s%s%s' target='_new'>%s</a>\0" as *const u8
            as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(core_globals.docref_root.is_null())
            && *core_globals.docref_root.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int != 0
        {
            core_globals.docref_root as *const ::core::ffi::c_char
        } else {
            b"http://www.php.net/\0" as *const u8 as *const ::core::ffi::c_char
        },
        tmp_target,
        core_globals.docref_ext,
        &raw mut (*f.function).val as *mut ::core::ffi::c_char,
    );
    free(tmp_target as *mut ::core::ffi::c_void);
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_show_fname(
    mut f: xdebug_func,
    mut flags: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    match f.type_0 {
        XFUNC_NORMAL => {
            if php_zend_type_core::value_is_nonzero(core_globals.html_errors as ::core::ffi::c_int)
                && php_zend_type_core::flags_any_set(flags, XDEBUG_SHOW_FNAME_ALLOW_HTML) && php_zend_type_core::value_is_nonzero(f.internal)
            {
                return xdebug_create_doc_link(f)
            } else {
                return xdebug_sprintf(
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*f.function).val as *mut ::core::ffi::c_char,
                )
            }
        }
        XFUNC_STATIC_MEMBER | XFUNC_MEMBER => {
            if php_zend_type_core::value_is_nonzero(core_globals.html_errors as ::core::ffi::c_int)
                && php_zend_type_core::flags_any_set(flags, XDEBUG_SHOW_FNAME_ALLOW_HTML) && php_zend_type_core::value_is_nonzero(f.internal)
            {
                return xdebug_create_doc_link(f)
            } else {
                if php_zend_type_core::ptr_is_present(f.scope_class.is_null())
                    && php_zend_type_core::flags_are_clear(flags, XDEBUG_SHOW_FNAME_IGNORE_SCOPE)
                {
                    return xdebug_sprintf(
                        b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*f.scope_class).val as *mut ::core::ffi::c_char,
                        if f.type_0 == XFUNC_STATIC_MEMBER {
                            b"::\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"->\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if php_zend_type_core::ptr_is_present(f.function.is_null()) {
                            &raw mut (*f.function).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_char
                        } else {
                            b"?\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                }
                return xdebug_sprintf(
                    b"%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present(f.object_class.is_null()) {
                        &raw mut (*f.object_class).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"?\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if f.type_0 == XFUNC_STATIC_MEMBER {
                        b"::\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"->\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if php_zend_type_core::ptr_is_present(f.function.is_null()) {
                        &raw mut (*f.function).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"?\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
        }
        XFUNC_EVAL => return strdup(b"eval\0" as *const u8 as *const ::core::ffi::c_char),
        XFUNC_INCLUDE => {
            return if php_zend_type_core::flags_any_set(flags, XDEBUG_SHOW_FNAME_ADD_FILE_NAME) {
                xdebug_sprintf(
                    b"{include:%s}\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*f.include_filename).val as *mut ::core::ffi::c_char,
                )
            } else {
                strdup(b"include\0" as *const u8 as *const ::core::ffi::c_char)
            };
        }
        XFUNC_INCLUDE_ONCE => {
            return if php_zend_type_core::flags_any_set(flags, XDEBUG_SHOW_FNAME_ADD_FILE_NAME) {
                xdebug_sprintf(
                    b"{include_once:%s}\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*f.include_filename).val as *mut ::core::ffi::c_char,
                )
            } else {
                strdup(b"include_once\0" as *const u8 as *const ::core::ffi::c_char)
            };
        }
        XFUNC_REQUIRE => {
            return if php_zend_type_core::flags_any_set(flags, XDEBUG_SHOW_FNAME_ADD_FILE_NAME) {
                xdebug_sprintf(
                    b"{require:%s}\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*f.include_filename).val as *mut ::core::ffi::c_char,
                )
            } else {
                strdup(b"require\0" as *const u8 as *const ::core::ffi::c_char)
            };
        }
        XFUNC_REQUIRE_ONCE => {
            return if php_zend_type_core::flags_any_set(flags, XDEBUG_SHOW_FNAME_ADD_FILE_NAME) {
                xdebug_sprintf(
                    b"{require_once:%s}\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*f.include_filename).val as *mut ::core::ffi::c_char,
                )
            } else {
                strdup(b"require_once\0" as *const u8 as *const ::core::ffi::c_char)
            };
        }
        XFUNC_MAIN => {
            return strdup(b"{main}\0" as *const u8 as *const ::core::ffi::c_char);
        }
        XFUNC_ZEND_PASS => {
            return strdup(b"{zend_pass}\0" as *const u8 as *const ::core::ffi::c_char);
        }
        XFUNC_FIBER => {
            return xdebug_sprintf(
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*f.function).val as *mut ::core::ffi::c_char,
            );
        }
        _ => return strdup(b"{unknown}\0" as *const u8 as *const ::core::ffi::c_char),
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = 2;
pub const E_PARSE: ::core::ffi::c_int = 4;
pub const E_NOTICE: ::core::ffi::c_int = 8;
pub const E_CORE_ERROR: ::core::ffi::c_int = 16;
pub const E_CORE_WARNING: ::core::ffi::c_int = 32;
pub const E_COMPILE_ERROR: ::core::ffi::c_int = 64;
pub const E_COMPILE_WARNING: ::core::ffi::c_int = 128;
pub const E_USER_ERROR: ::core::ffi::c_int = 256;
pub const E_USER_WARNING: ::core::ffi::c_int = 512;
pub const E_USER_NOTICE: ::core::ffi::c_int = 1024;
pub const E_STRICT: ::core::ffi::c_int = 2048;
pub const E_RECOVERABLE_ERROR: ::core::ffi::c_int = 4096;
pub const E_DEPRECATED: ::core::ffi::c_int = 8192;
pub const E_USER_DEPRECATED: ::core::ffi::c_int = 16384;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
