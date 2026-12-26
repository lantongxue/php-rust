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
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_get_compiled_variable_name(
        op_array: *const zend_op_array,
        var: uint32_t,
    ) -> *mut zend_string;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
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
    fn xdebug_str_add_str(xs: *mut xdebug_str, str: *const xdebug_str);
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_get_stack_frame(nr: ::core::ffi::c_int) -> *mut function_stack_entry;
    fn xdebug_disable_opcache_optimizer();
    fn xdebug_lib_start_with_request(for_mode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xdebug_lib_start_with_trigger(
        for_mode: ::core::ffi::c_int,
        found_trigger_value: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xdebug_set_opcode_handler(
        opcode: ::core::ffi::c_int,
        handler: user_opcode_handler_t,
    );
    fn xdebug_register_with_opcode_multi_handler(
        opcode: ::core::ffi::c_int,
        handler: user_opcode_handler_t,
    );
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
    fn xdebug_file_ctor() -> *mut xdebug_file;
    fn xdebug_file_dtor(xf: *mut xdebug_file);
    fn xdebug_file_open(
        file: *mut xdebug_file,
        filename: *const ::core::ffi::c_char,
        extension: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static mut xdebug_globals: zend_xdebug_globals;
    static mut xdebug_trace_handler_textual: xdebug_trace_handler_t;
    static mut xdebug_trace_handler_flamegraph_cost: xdebug_trace_handler_t;
    static mut xdebug_trace_handler_flamegraph_mem: xdebug_trace_handler_t;
    static mut xdebug_trace_handler_computerized: xdebug_trace_handler_t;
    static mut xdebug_trace_handler_html: xdebug_trace_handler_t;
    fn xdebug_log_ex(
        channel: ::core::ffi::c_int,
        log_level: ::core::ffi::c_int,
        error_code: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn xdebug_log_diagnose_permissions(
        channel: ::core::ffi::c_int,
        directory: *const ::core::ffi::c_char,
        filename: *const ::core::ffi::c_char,
    );
    fn xdebug_var_export_options_from_ini() -> *mut xdebug_var_export_options;
    fn xdebug_get_zval(
        zdata: *mut zend_execute_data,
        node_type: ::core::ffi::c_int,
        node: *const znode_op,
    ) -> *mut zval;
    fn xdebug_get_zval_with_opline(
        zdata: *mut zend_execute_data,
        opline: *const zend_op,
        node_type: ::core::ffi::c_int,
        node: *const znode_op,
    ) -> *mut zval;
    fn xdebug_get_zval_value_line(
        val: *mut zval,
        debug_zval: ::core::ffi::c_int,
        options: *mut xdebug_var_export_options,
    ) -> *mut xdebug_str;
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
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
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
pub struct C2RustUnnamed_21 {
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
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_21,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_runtime_page {
    pub page: ::core::ffi::c_int,
    pub current_element_nr: ::core::ffi::c_int,
    pub start_element_nr: ::core::ffi::c_int,
    pub end_element_nr: ::core::ffi::c_int,
}
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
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
pub const ZEND_ACC_GENERATOR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 24 as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_ADD: uint32_t = 1 as uint32_t;
pub const ZEND_SUB: uint32_t = 2 as uint32_t;
pub const ZEND_MUL: uint32_t = 3 as uint32_t;
pub const ZEND_DIV: uint32_t = 4 as uint32_t;
pub const ZEND_MOD: uint32_t = 5 as uint32_t;
pub const ZEND_SL: uint32_t = 6 as uint32_t;
pub const ZEND_SR: uint32_t = 7 as uint32_t;
pub const ZEND_CONCAT: uint32_t = 8 as uint32_t;
pub const ZEND_BW_OR: uint32_t = 9 as uint32_t;
pub const ZEND_BW_AND: uint32_t = 10 as uint32_t;
pub const ZEND_BW_XOR: uint32_t = 11 as uint32_t;
pub const ZEND_POW: uint32_t = 12 as uint32_t;
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_STATIC_PROP: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_DIM_OP: ::core::ffi::c_int = 27 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OBJ_OP: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_STATIC_PROP_OP: ::core::ffi::c_int = 29 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_REF: ::core::ffi::c_int = 30 as ::core::ffi::c_int;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OBJ_REF: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_STATIC_PROP_REF: ::core::ffi::c_int = 33 as ::core::ffi::c_int;
pub const ZEND_PRE_INC: ::core::ffi::c_int = 34;
pub const ZEND_PRE_DEC: ::core::ffi::c_int = 35;
pub const ZEND_POST_INC: ::core::ffi::c_int = 36;
pub const ZEND_POST_DEC: ::core::ffi::c_int = 37;
pub const ZEND_PRE_INC_STATIC_PROP: ::core::ffi::c_int = 38 as ::core::ffi::c_int;
pub const ZEND_PRE_DEC_STATIC_PROP: ::core::ffi::c_int = 39 as ::core::ffi::c_int;
pub const ZEND_POST_INC_STATIC_PROP: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const ZEND_POST_DEC_STATIC_PROP: ::core::ffi::c_int = 41 as ::core::ffi::c_int;
pub const ZEND_FETCH_W: ::core::ffi::c_int = 83 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_W: ::core::ffi::c_int = 84 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_W: ::core::ffi::c_int = 85 as ::core::ffi::c_int;
pub const ZEND_FETCH_RW: ::core::ffi::c_int = 86 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_RW: ::core::ffi::c_int = 87 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_RW: ::core::ffi::c_int = 88 as ::core::ffi::c_int;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101 as ::core::ffi::c_int;
pub const ZEND_PRE_INC_OBJ: ::core::ffi::c_int = 132 as ::core::ffi::c_int;
pub const ZEND_PRE_DEC_OBJ: ::core::ffi::c_int = 133;
pub const ZEND_POST_INC_OBJ: ::core::ffi::c_int = 134;
pub const ZEND_POST_DEC_OBJ: ::core::ffi::c_int = 135 as ::core::ffi::c_int;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_FETCH_STATIC_PROP_R: ::core::ffi::c_int = 173 as ::core::ffi::c_int;
pub const ZEND_FETCH_STATIC_PROP_W: ::core::ffi::c_int = 174 as ::core::ffi::c_int;
pub const ZEND_FETCH_STATIC_PROP_RW: ::core::ffi::c_int = 175 as ::core::ffi::c_int;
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
    } else if false {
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
    if (if false { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && ret.is_null()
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
pub const XFUNC_ZEND_PASS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const XDEBUG_TRACE_OPTION_APPEND: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const XDEBUG_TRACE_OPTION_COMPUTERIZED: ::core::ffi::c_int = 0x2
    as ::core::ffi::c_int;
pub const XDEBUG_TRACE_OPTION_HTML: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const XDEBUG_TRACE_OPTION_NAKED_FILENAME: ::core::ffi::c_int = 0x8
    as ::core::ffi::c_int;
pub const XDEBUG_TRACE_OPTION_FLAMEGRAPH_COST: ::core::ffi::c_int = 0x10
    as ::core::ffi::c_int;
pub const XDEBUG_TRACE_OPTION_FLAMEGRAPH_MEM: ::core::ffi::c_int = 0x20
    as ::core::ffi::c_int;
pub const XDEBUG_MODE_TRACING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
unsafe extern "C" fn xdebug_select_trace_handler(
    mut options: ::core::ffi::c_int,
) -> *mut xdebug_trace_handler_t {
    let mut tmp: *mut xdebug_trace_handler_t = ::core::ptr::null_mut::<
        xdebug_trace_handler_t,
    >();
    match xdebug_globals.settings.tracing.trace_format {
        0 => {
            tmp = &raw mut xdebug_trace_handler_textual;
        }
        1 => {
            tmp = &raw mut xdebug_trace_handler_computerized;
        }
        2 => {
            tmp = &raw mut xdebug_trace_handler_html;
        }
        3 => {
            tmp = &raw mut xdebug_trace_handler_flamegraph_cost;
        }
        4 => {
            tmp = &raw mut xdebug_trace_handler_flamegraph_mem;
        }
        _ => {
            zend_error(
                E_NOTICE,
                b"A wrong value for xdebug.trace_format was selected (%d), defaulting to the textual format\0"
                    as *const u8 as *const ::core::ffi::c_char,
                xdebug_globals.settings.tracing.trace_format as ::core::ffi::c_int,
            );
            tmp = &raw mut xdebug_trace_handler_textual;
        }
    }
    if php_zend_type_core::flags_any_set(options, XDEBUG_TRACE_OPTION_FLAMEGRAPH_COST) {
        tmp = &raw mut xdebug_trace_handler_flamegraph_cost;
    }
    if php_zend_type_core::flags_any_set(options, XDEBUG_TRACE_OPTION_FLAMEGRAPH_MEM) {
        tmp = &raw mut xdebug_trace_handler_flamegraph_mem;
    }
    if php_zend_type_core::flags_any_set(options, XDEBUG_TRACE_OPTION_COMPUTERIZED) {
        tmp = &raw mut xdebug_trace_handler_computerized;
    }
    if php_zend_type_core::flags_any_set(options, XDEBUG_TRACE_OPTION_HTML) {
        tmp = &raw mut xdebug_trace_handler_html;
    }
    if (*tmp).init.is_none() || (*tmp).deinit.is_none() || (*tmp).get_filename.is_none()
    {
        xdebug_log_ex(
            XLOG_CHAN_TRACE,
            XLOG_CRIT,
            b"HNDLR\0" as *const u8 as *const ::core::ffi::c_char,
            b"Broken trace handler for format '%d', missing 'init', 'deinit', or 'get_filename'  handler\0"
                as *const u8 as *const ::core::ffi::c_char,
            options,
        );
    }
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_trace_open_file(
    mut requested_filename: *mut ::core::ffi::c_char,
    mut script_filename: *mut zend_string,
    mut options: ::core::ffi::c_long,
) -> *mut xdebug_file {
    let mut file: *mut xdebug_file = xdebug_file_ctor();
    let mut filename_to_use: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut generated_filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut output_dir: *mut ::core::ffi::c_char = xdebug_lib_get_output_dir();
    if !requested_filename.is_null() && strlen(requested_filename) != 0 {
        filename_to_use = strdup(requested_filename);
    } else {
        if strlen(xdebug_globals.settings.tracing.trace_output_name) == 0
            || xdebug_format_output_filename(
                &raw mut generated_filename,
                xdebug_globals.settings.tracing.trace_output_name,
                &raw mut (*script_filename).val as *mut ::core::ffi::c_char,
            ) <= 0 as ::core::ffi::c_int
        {
            xdebug_file_dtor(file);
            return ::core::ptr::null_mut::<xdebug_file>();
        }
        output_dir = xdebug_lib_get_output_dir();
        if *output_dir.offset(strlen(output_dir).wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int == '/' as i32
        {
            filename_to_use = xdebug_sprintf(
                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                output_dir,
                generated_filename,
            );
        } else {
            filename_to_use = xdebug_sprintf(
                b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                output_dir,
                DEFAULT_SLASH,
                generated_filename,
            );
        }
    }
    if xdebug_file_open(
        file,
        filename_to_use,
        if php_zend_type_core::flags_any_set(options, XDEBUG_TRACE_OPTION_NAKED_FILENAME as ::core::ffi::c_long) {
            ::core::ptr::null::<::core::ffi::c_char>()
        } else {
            b"xt\0" as *const u8 as *const ::core::ffi::c_char
        },
        if php_zend_type_core::flags_any_set(options, XDEBUG_TRACE_OPTION_APPEND as ::core::ffi::c_long) {
            b"ab\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"wb\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) == 0
    {
        xdebug_log_diagnose_permissions(XLOG_CHAN_TRACE, output_dir, generated_filename);
    }
    if !generated_filename.is_null() {
        free(generated_filename as *mut ::core::ffi::c_void);
    }
    free(filename_to_use as *mut ::core::ffi::c_void);
    return file;
}
unsafe extern "C" fn xdebug_start_trace(
    mut fname: *mut ::core::ffi::c_char,
    mut script_filename: *mut zend_string,
    mut options: ::core::ffi::c_long,
) -> *mut ::core::ffi::c_char {
    if !xdebug_globals.globals.tracing.trace_context.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    xdebug_globals.globals.tracing.trace_handler = xdebug_select_trace_handler(
        options as ::core::ffi::c_int,
    );
    if xdebug_globals.globals.tracing.trace_handler.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    xdebug_globals.globals.tracing.trace_context = (*xdebug_globals
        .globals
        .tracing
        .trace_handler)
        .init
        .expect("non-null function pointer")(fname, script_filename, options);
    if xdebug_globals.globals.tracing.trace_context.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*xdebug_globals.globals.tracing.trace_handler).write_header.is_some() {
        (*xdebug_globals.globals.tracing.trace_handler)
            .write_header
            .expect(
                "non-null function pointer",
            )(xdebug_globals.globals.tracing.trace_context);
    }
    return strdup(
        (*xdebug_globals.globals.tracing.trace_handler)
            .get_filename
            .expect(
                "non-null function pointer",
            )(xdebug_globals.globals.tracing.trace_context),
    );
}
unsafe extern "C" fn xdebug_stop_trace() {
    if xdebug_globals.globals.tracing.trace_context.is_null() {
        return;
    }
    if (*xdebug_globals.globals.tracing.trace_handler).write_footer.is_some() {
        (*xdebug_globals.globals.tracing.trace_handler)
            .write_footer
            .expect(
                "non-null function pointer",
            )(xdebug_globals.globals.tracing.trace_context);
    }
    (*xdebug_globals.globals.tracing.trace_handler)
        .deinit
        .expect(
            "non-null function pointer",
        )(xdebug_globals.globals.tracing.trace_context);
    xdebug_globals.globals.tracing.trace_context = NULL_0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_trace_filename() -> *mut ::core::ffi::c_char {
    if !(!xdebug_globals.globals.tracing.trace_context.is_null()
        && !xdebug_globals.globals.tracing.trace_handler.is_null()
        && (*xdebug_globals.globals.tracing.trace_handler).get_filename.is_some())
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return (*xdebug_globals.globals.tracing.trace_handler)
        .get_filename
        .expect(
            "non-null function pointer",
        )(xdebug_globals.globals.tracing.trace_context);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_start_trace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fname_len: size_t = 0 as size_t;
    let mut trace_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut options: zend_long = xdebug_globals.settings.tracing.trace_options;
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_NOTICE,
            b"Functionality is not enabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if !xdebug_globals.globals.tracing.trace_context.is_null() {
        zend_error(
            E_NOTICE,
            b"Function trace already started\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|sl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname,
        &raw mut fname_len,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fse = xdebug_get_stack_frame(0 as ::core::ffi::c_int);
    trace_fname = xdebug_start_trace(
        fname,
        (*fse).filename,
        options as ::core::ffi::c_long,
    );
    if !trace_fname.is_null() {
        let mut _s: *const ::core::ffi::c_char = trace_fname;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            false,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        free(trace_fname as *mut ::core::ffi::c_void);
        return;
    } else {
        zend_error(
            E_NOTICE,
            b"Trace could not be started\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_stop_trace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        zend_error(
            E_NOTICE,
            b"Functionality is not enabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if xdebug_globals.globals.tracing.trace_context.is_null() {
        zend_error(
            E_NOTICE,
            b"Function trace was not started\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = (*xdebug_globals
        .globals
        .tracing
        .trace_handler)
        .get_filename
        .expect(
            "non-null function pointer",
        )(xdebug_globals.globals.tracing.trace_context);
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    xdebug_stop_trace();
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_get_tracefile_name(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    filename = xdebug_get_trace_filename();
    if filename.is_null() {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = filename;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
unsafe extern "C" fn get_assign_operation(
    mut extended_value: uint32_t,
) -> *const ::core::ffi::c_char {
    match extended_value {
        1 => return b"+=\0" as *const u8 as *const ::core::ffi::c_char,
        2 => return b"-=\0" as *const u8 as *const ::core::ffi::c_char,
        3 => return b"*=\0" as *const u8 as *const ::core::ffi::c_char,
        4 => return b"/=\0" as *const u8 as *const ::core::ffi::c_char,
        5 => return b"%=\0" as *const u8 as *const ::core::ffi::c_char,
        6 => return b"<<=\0" as *const u8 as *const ::core::ffi::c_char,
        7 => return b">>=\0" as *const u8 as *const ::core::ffi::c_char,
        8 => return b".=\0" as *const u8 as *const ::core::ffi::c_char,
        9 => return b"|=\0" as *const u8 as *const ::core::ffi::c_char,
        10 => return b"&=\0" as *const u8 as *const ::core::ffi::c_char,
        11 => return b"^=\0" as *const u8 as *const ::core::ffi::c_char,
        12 => return b"**=\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
unsafe extern "C" fn xdebug_is_static_call(
    mut first_opcode: *const zend_op,
    mut cur_opcode: *const zend_op,
    mut prev_opcode: *const zend_op,
    mut found_opcode: *mut *const zend_op,
) -> ::core::ffi::c_int {
    let mut opcode_ptr: *const zend_op = ::core::ptr::null::<zend_op>();
    opcode_ptr = cur_opcode;
    if (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_ASSIGN_STATIC_PROP
        || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_ASSIGN_STATIC_PROP_REF
        || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_PRE_INC_STATIC_PROP
        || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_PRE_DEC_STATIC_PROP
        || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_POST_INC_STATIC_PROP
        || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_POST_DEC_STATIC_PROP
    {
        *found_opcode = opcode_ptr;
        return 1 as ::core::ffi::c_int;
    }
    while !((*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_EXT_STMT)
        && !((*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_STATIC_PROP_W
            || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_STATIC_PROP_RW)
    {
        opcode_ptr = opcode_ptr.offset(-(1 as ::core::ffi::c_int as isize));
        if opcode_ptr < first_opcode {
            return 0 as ::core::ffi::c_int;
        }
    }
    if (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_STATIC_PROP_W
        || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_STATIC_PROP_RW
    {
        *found_opcode = opcode_ptr;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_find_referenced_opline(
    mut execute_data: *mut zend_execute_data,
    mut cur_opcode: *const zend_op,
    mut op1_or_op2: ::core::ffi::c_int,
) -> *const zend_op {
    let mut variable_number: size_t = 0;
    let mut scan_opcode: *const zend_op = ::core::ptr::null::<zend_op>();
    let mut found: ::core::ffi::c_int = 0;
    let mut op_type: ::core::ffi::c_int = if op1_or_op2 == 1 as ::core::ffi::c_int {
        (*cur_opcode).op1_type as ::core::ffi::c_int
    } else {
        (*cur_opcode).op2_type as ::core::ffi::c_int
    };
    if op_type != IS_VAR {
        return ::core::ptr::null::<zend_op>();
    }
    variable_number = (if op1_or_op2 == 1 as ::core::ffi::c_int {
        (*cur_opcode).op1.var
    } else {
        (*cur_opcode).op2.var
    }) as size_t;
    scan_opcode = cur_opcode;
    found = 0 as ::core::ffi::c_int;
    loop {
        scan_opcode = scan_opcode.offset(-1);
        if (*scan_opcode).result_type as ::core::ffi::c_int == IS_VAR
            && (*scan_opcode).result.var as size_t == variable_number
        {
            found = 1 as ::core::ffi::c_int;
        }
        if !(found == 0) {
            break;
        }
    }
    return scan_opcode;
}
unsafe extern "C" fn is_fetch_op(mut op: *const zend_op) -> ::core::ffi::c_int {
    return ((*op).opcode as ::core::ffi::c_int == ZEND_FETCH_DIM_W
        || (*op).opcode as ::core::ffi::c_int == ZEND_FETCH_DIM_RW
        || (*op).opcode as ::core::ffi::c_int == ZEND_FETCH_OBJ_W
        || (*op).opcode as ::core::ffi::c_int == ZEND_FETCH_OBJ_RW
        || (*op).opcode as ::core::ffi::c_int == ZEND_FETCH_W
        || (*op).opcode as ::core::ffi::c_int == ZEND_FETCH_RW) as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_find_var_name(
    mut execute_data: *mut zend_execute_data,
    mut cur_opcode: *const zend_op,
) -> *mut ::core::ffi::c_char {
    let mut next_opcode: *const zend_op = ::core::ptr::null::<zend_op>();
    let mut prev_opcode: *const zend_op = ::core::ptr::null::<zend_op>();
    let mut opcode_ptr: *const zend_op = ::core::ptr::null::<zend_op>();
    let mut dimval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut name: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut gohungfound: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut is_static: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut zval_value: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut options: *mut xdebug_var_export_options = ::core::ptr::null_mut::<
        xdebug_var_export_options,
    >();
    let mut static_opcode_ptr: *const zend_op = ::core::ptr::null::<zend_op>();
    let mut lower_bound: *const zend_op = (*op_array).opcodes;
    next_opcode = cur_opcode.offset(1 as ::core::ffi::c_int as isize);
    prev_opcode = cur_opcode.offset(-(1 as ::core::ffi::c_int as isize));
    if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN {
        xdebug_str_addc(&raw mut name, '$' as i32 as ::core::ffi::c_char);
        xdebug_str_add(
            &raw mut name,
            &raw mut (*(zend_get_compiled_variable_name
                as unsafe extern "C" fn(
                    *const zend_op_array,
                    uint32_t,
                ) -> *mut zend_string)(op_array, (*cur_opcode).result.var))
                .val as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        return name.d;
    }
    is_static = xdebug_is_static_call(
        (*op_array).opcodes,
        cur_opcode,
        prev_opcode,
        &raw mut static_opcode_ptr,
    );
    options = xdebug_var_export_options_from_ini();
    (*options).no_decoration = 1 as ::core::ffi::c_int;
    if (*cur_opcode).op1_type as ::core::ffi::c_int == IS_CV {
        xdebug_str_addc(&raw mut name, '$' as i32 as ::core::ffi::c_char);
        xdebug_str_add(
            &raw mut name,
            &raw mut (*(zend_get_compiled_variable_name
                as unsafe extern "C" fn(
                    *const zend_op_array,
                    uint32_t,
                ) -> *mut zend_string)(op_array, (*cur_opcode).op1.var))
                .val as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
    } else if (*cur_opcode).op1_type as ::core::ffi::c_int == IS_VAR
        && (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN
        && ((*prev_opcode).opcode as ::core::ffi::c_int == ZEND_FETCH_W
            || (*prev_opcode).opcode as ::core::ffi::c_int == ZEND_FETCH_RW)
    {
        if is_static != 0 {
            xdebug_str_addl(
                &raw mut name,
                b"self::\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        } else {
            zval_value = xdebug_get_zval_value_line(
                xdebug_get_zval_with_opline(
                    execute_data,
                    prev_opcode,
                    (*prev_opcode).op1_type as ::core::ffi::c_int,
                    &raw const (*prev_opcode).op1,
                ),
                0 as ::core::ffi::c_int,
                options,
            );
            xdebug_str_addc(&raw mut name, '$' as i32 as ::core::ffi::c_char);
            xdebug_str_add_str(&raw mut name, zval_value);
            xdebug_str_free(zval_value);
        }
    } else if is_static != 0 {
        xdebug_str_addl(
            &raw mut name,
            b"self::\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if (*cur_opcode).opcode as ::core::ffi::c_int >= ZEND_PRE_INC_OBJ
        && (*cur_opcode).opcode as ::core::ffi::c_int <= ZEND_POST_DEC_OBJ
    {
        zval_value = xdebug_get_zval_value_line(
            xdebug_get_zval(
                execute_data,
                (*cur_opcode).op2_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op2,
            ),
            0 as ::core::ffi::c_int,
            options,
        );
        xdebug_str_addl(
            &raw mut name,
            b"$this->\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add_str(&raw mut name, zval_value);
        xdebug_str_free(zval_value);
    }
    if (*cur_opcode).opcode as ::core::ffi::c_int >= ZEND_PRE_INC_STATIC_PROP
        && (*cur_opcode).opcode as ::core::ffi::c_int <= ZEND_POST_DEC_STATIC_PROP
    {
        zval_value = xdebug_get_zval_value_line(
            xdebug_get_zval(
                execute_data,
                (*cur_opcode).op1_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op1,
            ),
            0 as ::core::ffi::c_int,
            options,
        );
        xdebug_str_add_str(&raw mut name, zval_value);
        xdebug_str_free(zval_value);
    }
    gohungfound = 0 as ::core::ffi::c_int;
    if is_static == 0 {
        if cur_opcode == lower_bound {
            gohungfound = 1 as ::core::ffi::c_int;
        }
        opcode_ptr = prev_opcode;
        while opcode_ptr >= lower_bound && is_fetch_op(opcode_ptr) != 0 {
            opcode_ptr = opcode_ptr.offset(-(1 as ::core::ffi::c_int as isize));
            gohungfound = 1 as ::core::ffi::c_int;
        }
        opcode_ptr = opcode_ptr.offset(1 as ::core::ffi::c_int as isize);
    } else {
        opcode_ptr = static_opcode_ptr;
        gohungfound = 1 as ::core::ffi::c_int;
    }
    if gohungfound != 0 {
        let mut cv_found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        loop {
            if (*opcode_ptr).op1_type as ::core::ffi::c_int == IS_UNUSED
                && ((*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_OBJ_W
                    || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_OBJ_RW)
            {
                xdebug_str_addl(
                    &raw mut name,
                    b"$this\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            if (*opcode_ptr).op1_type as ::core::ffi::c_int == IS_CV {
                xdebug_str_addc(&raw mut name, '$' as i32 as ::core::ffi::c_char);
                xdebug_str_add(
                    &raw mut name,
                    &raw mut (*(zend_get_compiled_variable_name
                        as unsafe extern "C" fn(
                            *const zend_op_array,
                            uint32_t,
                        ) -> *mut zend_string)(op_array, (*opcode_ptr).op1.var))
                        .val as *mut ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
            }
            if (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_STATIC_PROP_W
                || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_STATIC_PROP_R
                || (*opcode_ptr).opcode as ::core::ffi::c_int
                    == ZEND_FETCH_STATIC_PROP_RW
            {
                zval_value = xdebug_get_zval_value_line(
                    xdebug_get_zval_with_opline(
                        execute_data,
                        opcode_ptr,
                        (*opcode_ptr).op1_type as ::core::ffi::c_int,
                        &raw const (*opcode_ptr).op1,
                    ),
                    0 as ::core::ffi::c_int,
                    options,
                );
                xdebug_str_add_str(&raw mut name, zval_value);
                xdebug_str_free(zval_value);
            }
            if (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_W {
                zval_value = xdebug_get_zval_value_line(
                    xdebug_get_zval_with_opline(
                        execute_data,
                        opcode_ptr,
                        (*opcode_ptr).op1_type as ::core::ffi::c_int,
                        &raw const (*opcode_ptr).op1,
                    ),
                    0 as ::core::ffi::c_int,
                    options,
                );
                xdebug_str_add_str(&raw mut name, zval_value);
                xdebug_str_free(zval_value);
            }
            if is_static != 0
                && (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_RW
            {
                zval_value = xdebug_get_zval_value_line(
                    xdebug_get_zval_with_opline(
                        execute_data,
                        opcode_ptr,
                        (*opcode_ptr).op1_type as ::core::ffi::c_int,
                        &raw const (*opcode_ptr).op1,
                    ),
                    0 as ::core::ffi::c_int,
                    options,
                );
                xdebug_str_add_str(&raw mut name, zval_value);
                xdebug_str_free(zval_value);
            }
            if (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_DIM_W
                || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_DIM_RW
            {
                zval_value = xdebug_get_zval_value_line(
                    xdebug_get_zval_with_opline(
                        execute_data,
                        opcode_ptr,
                        (*opcode_ptr).op2_type as ::core::ffi::c_int,
                        &raw const (*opcode_ptr).op2,
                    ),
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<xdebug_var_export_options>(),
                );
                xdebug_str_addc(&raw mut name, '[' as i32 as ::core::ffi::c_char);
                if !zval_value.is_null() {
                    xdebug_str_add_str(&raw mut name, zval_value);
                }
                xdebug_str_addc(&raw mut name, ']' as i32 as ::core::ffi::c_char);
                xdebug_str_free(zval_value);
            } else if (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_OBJ_W
                || (*opcode_ptr).opcode as ::core::ffi::c_int == ZEND_FETCH_OBJ_RW
            {
                zval_value = xdebug_get_zval_value_line(
                    xdebug_get_zval_with_opline(
                        execute_data,
                        opcode_ptr,
                        (*opcode_ptr).op2_type as ::core::ffi::c_int,
                        &raw const (*opcode_ptr).op2,
                    ),
                    0 as ::core::ffi::c_int,
                    options,
                );
                xdebug_str_addl(
                    &raw mut name,
                    b"->\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_add_str(&raw mut name, zval_value);
                xdebug_str_free(zval_value);
            }
            opcode_ptr = opcode_ptr.offset(1 as ::core::ffi::c_int as isize);
            if (*opcode_ptr).op1_type as ::core::ffi::c_int == IS_CV {
                cv_found = 1 as ::core::ffi::c_int;
            }
            if !(cv_found == 0 && is_fetch_op(opcode_ptr) != 0) {
                break;
            }
        }
    }
    if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OBJ
        || (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OBJ_REF
    {
        if (*cur_opcode).op1_type as ::core::ffi::c_int == IS_UNUSED {
            xdebug_str_addl(
                &raw mut name,
                b"$this\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        dimval = xdebug_get_zval(
            execute_data,
            (*cur_opcode).op2_type as ::core::ffi::c_int,
            &raw const (*cur_opcode).op2,
        );
        xdebug_str_addl(
            &raw mut name,
            b"->\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add(
            &raw mut name,
            &raw mut (*(*dimval).value.str_0).val as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
    }
    if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_STATIC_PROP_REF {
        dimval = xdebug_get_zval(
            execute_data,
            (*cur_opcode).op1_type as ::core::ffi::c_int,
            &raw const (*cur_opcode).op1,
        );
        xdebug_str_add(
            &raw mut name,
            &raw mut (*(*dimval).value.str_0).val as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
    }
    if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_DIM_OP {
        zval_value = xdebug_get_zval_value_line(
            xdebug_get_zval(
                execute_data,
                (*cur_opcode).op2_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op2,
            ),
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<xdebug_var_export_options>(),
        );
        xdebug_str_addc(&raw mut name, '[' as i32 as ::core::ffi::c_char);
        xdebug_str_add_str(&raw mut name, zval_value);
        xdebug_str_addc(&raw mut name, ']' as i32 as ::core::ffi::c_char);
        xdebug_str_free(zval_value);
    }
    if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OBJ_OP {
        zval_value = xdebug_get_zval_value_line(
            xdebug_get_zval(
                execute_data,
                (*cur_opcode).op2_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op2,
            ),
            0 as ::core::ffi::c_int,
            options,
        );
        if (*cur_opcode).op1_type as ::core::ffi::c_int == IS_UNUSED {
            xdebug_str_addl(
                &raw mut name,
                b"$this->\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        } else {
            xdebug_str_addl(
                &raw mut name,
                b"->\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_str_add_str(&raw mut name, zval_value);
        xdebug_str_free(zval_value);
    }
    if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_STATIC_PROP_OP {
        zval_value = xdebug_get_zval_value_line(
            xdebug_get_zval(
                execute_data,
                (*cur_opcode).op1_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op1,
            ),
            0 as ::core::ffi::c_int,
            options,
        );
        xdebug_str_addl(
            &raw mut name,
            b"self::\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_add_str(&raw mut name, zval_value);
        xdebug_str_free(zval_value);
    }
    if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_DIM {
        if (*next_opcode).opcode as ::core::ffi::c_int == ZEND_OP_DATA
            && (*cur_opcode).op2_type as ::core::ffi::c_int == IS_UNUSED
        {
            xdebug_str_addl(
                &raw mut name,
                b"[]\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        } else {
            zval_value = xdebug_get_zval_value_line(
                xdebug_get_zval_with_opline(
                    execute_data,
                    opcode_ptr,
                    (*opcode_ptr).op2_type as ::core::ffi::c_int,
                    &raw const (*opcode_ptr).op2,
                ),
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<xdebug_var_export_options>(),
            );
            xdebug_str_addc(&raw mut name, '[' as i32 as ::core::ffi::c_char);
            xdebug_str_add_str(&raw mut name, zval_value);
            xdebug_str_addc(&raw mut name, ']' as i32 as ::core::ffi::c_char);
            xdebug_str_free(zval_value);
        }
    }
    if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_STATIC_PROP {
        dimval = xdebug_get_zval(
            execute_data,
            (*cur_opcode).op1_type as ::core::ffi::c_int,
            &raw const (*cur_opcode).op1,
        );
        xdebug_str_add(
            &raw mut name,
            &raw mut (*(*dimval).value.str_0).val as *mut ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
    }
    free((*options).runtime as *mut ::core::ffi::c_void);
    free(options as *mut ::core::ffi::c_void);
    return name.d;
}
unsafe extern "C" fn xdebug_common_assign_dim_handler(
    mut op: *const ::core::ffi::c_char,
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut lineno: ::core::ffi::c_int = 0;
    let mut cur_opcode: *const zend_op = ::core::ptr::null::<zend_op>();
    let mut next_opcode: *const zend_op = ::core::ptr::null::<zend_op>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut right_full_varname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    cur_opcode = (*execute_data).opline;
    next_opcode = cur_opcode.offset(1 as ::core::ffi::c_int as isize);
    file = &raw mut (*(*op_array).filename).val as *mut ::core::ffi::c_char;
    lineno = (*cur_opcode).lineno as ::core::ffi::c_int;
    if !xdebug_globals.globals.tracing.trace_context.is_null()
        && xdebug_globals.settings.tracing.collect_assignments as ::core::ffi::c_int != 0
    {
        let mut full_varname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN
            && (*cur_opcode).result_type as ::core::ffi::c_int != IS_CV
        {
            return xdebug_call_original_opcode_handler_if_set(
                (*cur_opcode).opcode as ::core::ffi::c_int,
                execute_data,
            );
        }
        full_varname = xdebug_find_var_name(execute_data, (*execute_data).opline);
        if (*cur_opcode).opcode as ::core::ffi::c_int >= ZEND_PRE_INC
            && (*cur_opcode).opcode as ::core::ffi::c_int <= ZEND_POST_DEC
        {
            let mut tmp_varname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            match (*cur_opcode).opcode as ::core::ffi::c_int {
                ZEND_PRE_INC => {
                    tmp_varname = xdebug_sprintf(
                        b"++%s\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                ZEND_POST_INC => {
                    tmp_varname = xdebug_sprintf(
                        b"%s++\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                ZEND_PRE_DEC => {
                    tmp_varname = xdebug_sprintf(
                        b"--%s\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                ZEND_POST_DEC => {
                    tmp_varname = xdebug_sprintf(
                        b"%s--\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                _ => {}
            }
            free(full_varname as *mut ::core::ffi::c_void);
            full_varname = tmp_varname;
            val = xdebug_get_zval(
                execute_data,
                (*cur_opcode).op1_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op1,
            );
        } else if (*cur_opcode).opcode as ::core::ffi::c_int >= ZEND_PRE_INC_OBJ
            && (*cur_opcode).opcode as ::core::ffi::c_int <= ZEND_POST_DEC_OBJ
        {
            let mut tmp_varname_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            match (*cur_opcode).opcode as ::core::ffi::c_int {
                ZEND_PRE_INC_OBJ => {
                    tmp_varname_0 = xdebug_sprintf(
                        b"++%s\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                ZEND_POST_INC_OBJ => {
                    tmp_varname_0 = xdebug_sprintf(
                        b"%s++\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                ZEND_PRE_DEC_OBJ => {
                    tmp_varname_0 = xdebug_sprintf(
                        b"--%s\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                ZEND_POST_DEC_OBJ => {
                    tmp_varname_0 = xdebug_sprintf(
                        b"%s--\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                _ => {}
            }
            free(full_varname as *mut ::core::ffi::c_void);
            full_varname = tmp_varname_0;
            val = xdebug_get_zval(
                execute_data,
                (*cur_opcode).op2_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op2,
            );
        } else if (*cur_opcode).opcode as ::core::ffi::c_int >= ZEND_PRE_INC_STATIC_PROP
            && (*cur_opcode).opcode as ::core::ffi::c_int <= ZEND_POST_DEC_STATIC_PROP
        {
            let mut tmp_varname_1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            match (*cur_opcode).opcode as ::core::ffi::c_int {
                ZEND_PRE_INC_STATIC_PROP => {
                    tmp_varname_1 = xdebug_sprintf(
                        b"++%s\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                ZEND_POST_INC_STATIC_PROP => {
                    tmp_varname_1 = xdebug_sprintf(
                        b"%s++\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                ZEND_PRE_DEC_STATIC_PROP => {
                    tmp_varname_1 = xdebug_sprintf(
                        b"--%s\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                ZEND_POST_DEC_STATIC_PROP => {
                    tmp_varname_1 = xdebug_sprintf(
                        b"%s--\0" as *const u8 as *const ::core::ffi::c_char,
                        full_varname,
                    );
                }
                _ => {}
            }
            free(full_varname as *mut ::core::ffi::c_void);
            full_varname = tmp_varname_1;
            val = xdebug_get_zval(
                execute_data,
                (*cur_opcode).op2_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op2,
            );
        } else if (*next_opcode).opcode as ::core::ffi::c_int == ZEND_OP_DATA
            && (*cur_opcode).opcode as ::core::ffi::c_int != ZEND_ASSIGN_OBJ_REF
            && (*cur_opcode).opcode as ::core::ffi::c_int != ZEND_ASSIGN_STATIC_PROP_REF
        {
            val = xdebug_get_zval_with_opline(
                execute_data,
                next_opcode,
                (*next_opcode).op1_type as ::core::ffi::c_int,
                &raw const (*next_opcode).op1,
            );
        } else if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN {
            val = xdebug_get_zval(
                execute_data,
                (*cur_opcode).op1_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op1,
            );
        } else if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_REF {
            if (*cur_opcode).op2_type as ::core::ffi::c_int == IS_CV {
                right_full_varname = xdebug_sprintf(
                    b"$%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(zend_get_compiled_variable_name
                        as unsafe extern "C" fn(
                            *const zend_op_array,
                            uint32_t,
                        ) -> *mut zend_string)(op_array, (*cur_opcode).op2.var))
                        .val as *mut ::core::ffi::c_char,
                );
            } else {
                let mut referenced_opline: *const zend_op = xdebug_find_referenced_opline(
                    execute_data,
                    cur_opcode,
                    2 as ::core::ffi::c_int,
                );
                right_full_varname = xdebug_find_var_name(
                    execute_data,
                    referenced_opline,
                );
            }
        } else if (*cur_opcode).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OBJ_REF {
            if (*next_opcode).op1_type as ::core::ffi::c_int == IS_CV {
                right_full_varname = xdebug_sprintf(
                    b"$%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(zend_get_compiled_variable_name
                        as unsafe extern "C" fn(
                            *const zend_op_array,
                            uint32_t,
                        ) -> *mut zend_string)(op_array, (*next_opcode).op1.var))
                        .val as *mut ::core::ffi::c_char,
                );
            } else {
                let mut referenced_opline_0: *const zend_op = xdebug_find_referenced_opline(
                    execute_data,
                    next_opcode,
                    1 as ::core::ffi::c_int,
                );
                right_full_varname = xdebug_find_var_name(
                    execute_data,
                    referenced_opline_0,
                );
            }
        } else if (*cur_opcode).opcode as ::core::ffi::c_int
            == ZEND_ASSIGN_STATIC_PROP_REF
        {
            if (*next_opcode).op1_type as ::core::ffi::c_int == IS_CV {
                right_full_varname = xdebug_sprintf(
                    b"$%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(zend_get_compiled_variable_name
                        as unsafe extern "C" fn(
                            *const zend_op_array,
                            uint32_t,
                        ) -> *mut zend_string)(op_array, (*next_opcode).op1.var))
                        .val as *mut ::core::ffi::c_char,
                );
            } else {
                let mut referenced_opline_1: *const zend_op = xdebug_find_referenced_opline(
                    execute_data,
                    next_opcode,
                    1 as ::core::ffi::c_int,
                );
                right_full_varname = xdebug_find_var_name(
                    execute_data,
                    referenced_opline_1,
                );
            }
        } else {
            val = xdebug_get_zval(
                execute_data,
                (*cur_opcode).op2_type as ::core::ffi::c_int,
                &raw const (*cur_opcode).op2,
            );
        }
        fse = xdebug_vector_element_get(
            xdebug_globals.globals.base.stack,
            (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
        ) as *mut function_stack_entry;
        if !xdebug_globals.globals.tracing.trace_context.is_null()
            && xdebug_globals.settings.tracing.collect_assignments as ::core::ffi::c_int
                != 0
            && (*xdebug_globals.globals.tracing.trace_handler).assignment.is_some()
        {
            (*xdebug_globals.globals.tracing.trace_handler)
                .assignment
                .expect(
                    "non-null function pointer",
                )(
                xdebug_globals.globals.tracing.trace_context,
                fse,
                full_varname,
                val,
                right_full_varname,
                op,
                file,
                lineno,
            );
        }
        free(full_varname as *mut ::core::ffi::c_void);
        free(right_full_varname as *mut ::core::ffi::c_void);
    }
    return xdebug_call_original_opcode_handler_if_set(
        (*cur_opcode).opcode as ::core::ffi::c_int,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"=\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_qm_assign_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"=\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_op_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut op: *const ::core::ffi::c_char = get_assign_operation(
        (*(*execute_data).opline).extended_value,
    );
    return xdebug_common_assign_dim_handler(op, execute_data);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_dim_op_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut op: *const ::core::ffi::c_char = get_assign_operation(
        (*(*execute_data).opline).extended_value,
    );
    return xdebug_common_assign_dim_handler(op, execute_data);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_obj_op_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut op: *const ::core::ffi::c_char = get_assign_operation(
        (*(*execute_data).opline).extended_value,
    );
    return xdebug_common_assign_dim_handler(op, execute_data);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_static_prop_op_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut op: *const ::core::ffi::c_char = get_assign_operation(
        (*(*execute_data).opline).extended_value,
    );
    return xdebug_common_assign_dim_handler(op, execute_data);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_pre_inc_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_post_inc_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_pre_dec_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_post_dec_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_pre_inc_obj_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_post_inc_obj_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_pre_dec_obj_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_post_dec_obj_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_concat_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b".=\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_dim_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"=\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_obj_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"=\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_ref_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"=&\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_obj_ref_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"=&\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_static_prop_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"=\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_assign_static_prop_ref_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"=&\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_pre_inc_static_prop_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_pre_dec_static_prop_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_post_inc_static_prop_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_post_dec_static_prop_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    return xdebug_common_assign_dim_handler(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        execute_data,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_init_tracing_globals(
    mut xg: *mut xdebug_tracing_globals_t,
) {
    (*xg).trace_handler = ::core::ptr::null_mut::<xdebug_trace_handler_t>();
    (*xg).trace_context = NULL_0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_minit(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {
    xdebug_register_with_opcode_multi_handler(
        ZEND_ASSIGN,
        Some(
            xdebug_assign_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_register_with_opcode_multi_handler(
        ZEND_QM_ASSIGN,
        Some(
            xdebug_qm_assign_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ASSIGN_OP,
        Some(
            xdebug_assign_op_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ASSIGN_DIM_OP,
        Some(
            xdebug_assign_dim_op_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ASSIGN_OBJ_OP,
        Some(
            xdebug_assign_obj_op_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ASSIGN_STATIC_PROP_OP,
        Some(
            xdebug_assign_static_prop_op_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_register_with_opcode_multi_handler(
        ZEND_ASSIGN_DIM,
        Some(
            xdebug_assign_dim_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_register_with_opcode_multi_handler(
        ZEND_ASSIGN_OBJ,
        Some(
            xdebug_assign_obj_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ASSIGN_REF,
        Some(
            xdebug_assign_ref_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_PRE_INC,
        Some(
            xdebug_pre_inc_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_POST_INC,
        Some(
            xdebug_post_inc_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_PRE_DEC,
        Some(
            xdebug_pre_dec_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_POST_DEC,
        Some(
            xdebug_post_dec_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_PRE_INC_OBJ,
        Some(
            xdebug_pre_inc_obj_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_POST_INC_OBJ,
        Some(
            xdebug_post_inc_obj_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_PRE_DEC_OBJ,
        Some(
            xdebug_pre_dec_obj_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_POST_DEC_OBJ,
        Some(
            xdebug_post_dec_obj_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ASSIGN_OBJ_REF,
        Some(
            xdebug_assign_obj_ref_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_register_with_opcode_multi_handler(
        ZEND_ASSIGN_STATIC_PROP,
        Some(
            xdebug_assign_static_prop_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_ASSIGN_STATIC_PROP_REF,
        Some(
            xdebug_assign_static_prop_ref_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_PRE_INC_STATIC_PROP,
        Some(
            xdebug_pre_inc_static_prop_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_PRE_DEC_STATIC_PROP,
        Some(
            xdebug_pre_dec_static_prop_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_POST_INC_STATIC_PROP,
        Some(
            xdebug_post_inc_static_prop_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
    xdebug_set_opcode_handler(
        ZEND_POST_DEC_STATIC_PROP,
        Some(
            xdebug_post_dec_static_prop_handler
                as unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_register_constants(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {
    zend_register_long_constant(
        b"XDEBUG_TRACE_APPEND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x1 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_TRACE_COMPUTERIZED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x2 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_TRACE_FLAMEGRAPH_COST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x10 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_TRACE_FLAMEGRAPH_MEM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x20 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_TRACE_HTML\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x4 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XDEBUG_TRACE_NAKED_FILENAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x8 as zend_long,
        0 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_rinit() {
    xdebug_globals.globals.tracing.trace_handler = ::core::ptr::null_mut::<
        xdebug_trace_handler_t,
    >();
    xdebug_globals.globals.tracing.trace_context = NULL_0;
    xdebug_disable_opcache_optimizer();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_post_deactivate() {
    if !xdebug_globals.globals.tracing.trace_context.is_null() {
        xdebug_stop_trace();
    }
    xdebug_globals.globals.tracing.trace_context = NULL_0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_init_if_requested(
    mut op_array: *mut zend_op_array,
) {
    if xdebug_lib_start_with_request(XDEBUG_MODE_TRACING) != 0
        || xdebug_lib_start_with_trigger(
            XDEBUG_MODE_TRACING,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        ) != 0
    {
        free(
            xdebug_start_trace(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                (*op_array).filename,
                xdebug_globals.settings.tracing.trace_options as ::core::ffi::c_long,
            ) as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_execute_ex(mut fse: *mut function_stack_entry) {
    if (*fse).filtered_tracing as ::core::ffi::c_int != 0
        || xdebug_globals.globals.tracing.trace_context.is_null()
    {
        return;
    }
    if (*xdebug_globals.globals.tracing.trace_handler).function_entry.is_some() {
        (*xdebug_globals.globals.tracing.trace_handler)
            .function_entry
            .expect(
                "non-null function pointer",
            )(xdebug_globals.globals.tracing.trace_context, fse);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_execute_ex_end(
    mut fse: *mut function_stack_entry,
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    if (*fse).filtered_tracing as ::core::ffi::c_int != 0
        || xdebug_globals.globals.tracing.trace_context.is_null()
    {
        return;
    }
    if (*xdebug_globals.globals.tracing.trace_handler).function_exit.is_some() {
        (*xdebug_globals.globals.tracing.trace_handler)
            .function_exit
            .expect(
                "non-null function pointer",
            )(xdebug_globals.globals.tracing.trace_context, fse);
    }
    if !xdebug_globals.settings.tracing.collect_return {
        return;
    }
    op_array = &raw mut (*(*execute_data).func).op_array;
    if execute_data.is_null() || (*execute_data).return_value.is_null() {
        return;
    }
    if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_GENERATOR as uint32_t) {
        if (*xdebug_globals.globals.tracing.trace_handler)
            .generator_return_value
            .is_some()
        {
            (*xdebug_globals.globals.tracing.trace_handler)
                .generator_return_value
                .expect(
                    "non-null function pointer",
                )(
                xdebug_globals.globals.tracing.trace_context,
                fse,
                (*execute_data).return_value as *mut zend_generator,
            );
        }
    } else if (*xdebug_globals.globals.tracing.trace_handler).return_value.is_some() {
        (*xdebug_globals.globals.tracing.trace_handler)
            .return_value
            .expect(
                "non-null function pointer",
            )(xdebug_globals.globals.tracing.trace_context, fse, return_value);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_execute_internal(
    mut fse: *mut function_stack_entry,
) -> ::core::ffi::c_int {
    if (*fse).filtered_tracing as ::core::ffi::c_int != 0
        || xdebug_globals.globals.tracing.trace_context.is_null()
    {
        return 0 as ::core::ffi::c_int;
    }
    if (*fse).function.type_0 != XFUNC_ZEND_PASS
        && (*xdebug_globals.globals.tracing.trace_handler).function_entry.is_some()
    {
        (*xdebug_globals.globals.tracing.trace_handler)
            .function_entry
            .expect(
                "non-null function pointer",
            )(xdebug_globals.globals.tracing.trace_context, fse);
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_execute_internal_end(
    mut fse: *mut function_stack_entry,
    mut return_value: *mut zval,
) {
    if (*fse).filtered_tracing as ::core::ffi::c_int != 0
        || xdebug_globals.globals.tracing.trace_context.is_null()
    {
        return;
    }
    if (*fse).function.type_0 != XFUNC_ZEND_PASS
        && (*xdebug_globals.globals.tracing.trace_handler).function_exit.is_some()
    {
        (*xdebug_globals.globals.tracing.trace_handler)
            .function_exit
            .expect(
                "non-null function pointer",
            )(xdebug_globals.globals.tracing.trace_context, fse);
    }
    if xdebug_globals.settings.tracing.collect_return as ::core::ffi::c_int != 0
        && (*fse).function.type_0 != XFUNC_ZEND_PASS && !return_value.is_null()
        && (*xdebug_globals.globals.tracing.trace_handler).return_value.is_some()
    {
        (*xdebug_globals.globals.tracing.trace_handler)
            .return_value
            .expect(
                "non-null function pointer",
            )(xdebug_globals.globals.tracing.trace_context, fse, return_value);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_save_trace_context(
    mut original_trace_context: *mut *mut ::core::ffi::c_void,
) {
    *original_trace_context = xdebug_globals.globals.tracing.trace_context;
    xdebug_globals.globals.tracing.trace_context = NULL_0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_tracing_restore_trace_context(
    mut original_trace_context: *mut ::core::ffi::c_void,
) {
    xdebug_globals.globals.tracing.trace_context = original_trace_context;
}
pub const XLOG_CRIT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XLOG_CHAN_TRACE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
