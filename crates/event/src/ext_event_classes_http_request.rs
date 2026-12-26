#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bufferevent {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evbuffer {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evhttp_connection {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evhttp_request {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_is_callable(
        callable: *mut zval,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
    ) -> bool;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn evhttp_send_error(
        req: *mut evhttp_request,
        error: ::core::ffi::c_int,
        reason: *const ::core::ffi::c_char,
    );
    fn evhttp_send_reply(
        req: *mut evhttp_request,
        code: ::core::ffi::c_int,
        reason: *const ::core::ffi::c_char,
        databuf: *mut evbuffer,
    );
    fn evhttp_send_reply_start(
        req: *mut evhttp_request,
        code: ::core::ffi::c_int,
        reason: *const ::core::ffi::c_char,
    );
    fn evhttp_send_reply_chunk(req: *mut evhttp_request, databuf: *mut evbuffer);
    fn evhttp_send_reply_end(req: *mut evhttp_request);
    fn evhttp_connection_get_bufferevent(
        evcon: *mut evhttp_connection,
    ) -> *mut bufferevent;
    fn evhttp_request_new(
        cb: Option<
            unsafe extern "C" fn(*mut evhttp_request, *mut ::core::ffi::c_void) -> (),
        >,
        arg: *mut ::core::ffi::c_void,
    ) -> *mut evhttp_request;
    fn evhttp_request_get_connection(req: *mut evhttp_request) -> *mut evhttp_connection;
    fn evhttp_connection_free(evcon: *mut evhttp_connection);
    fn evhttp_cancel_request(req: *mut evhttp_request);
    fn evhttp_request_get_uri(req: *const evhttp_request) -> *const ::core::ffi::c_char;
    fn evhttp_request_get_command(req: *const evhttp_request) -> evhttp_cmd_type;
    fn evhttp_request_get_response_code(
        req: *const evhttp_request,
    ) -> ::core::ffi::c_int;
    fn evhttp_request_get_input_headers(req: *mut evhttp_request) -> *mut evkeyvalq;
    fn evhttp_request_get_output_headers(req: *mut evhttp_request) -> *mut evkeyvalq;
    fn evhttp_request_get_input_buffer(req: *mut evhttp_request) -> *mut evbuffer;
    fn evhttp_request_get_output_buffer(req: *mut evhttp_request) -> *mut evbuffer;
    fn evhttp_request_get_host(req: *mut evhttp_request) -> *const ::core::ffi::c_char;
    fn evhttp_find_header(
        headers: *const evkeyvalq,
        key: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn evhttp_remove_header(
        headers: *mut evkeyvalq,
        key: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn evhttp_add_header(
        headers: *mut evkeyvalq,
        key: *const ::core::ffi::c_char,
        value: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn evhttp_clear_headers(headers: *mut evkeyvalq);
    fn php_event_get_exception() -> *mut zend_class_entry;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut php_event_bevent_ce: *mut zend_class_entry;
    static mut php_event_buffer_ce: *mut zend_class_entry;
    static mut php_event_http_conn_ce: *mut zend_class_entry;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info {
    pub size: size_t,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut zend_object,
    pub param_count: uint32_t,
    pub named_params: *mut HashTable,
}
pub type zend_fcall_info = _zend_fcall_info;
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
pub type zend_bool = bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct evkeyval {
    pub next: C2RustUnnamed_15,
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub tqe_next: *mut evkeyval,
    pub tqe_prev: *mut *mut evkeyval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct evkeyvalq {
    pub tqh_first: *mut evkeyval,
    pub tqh_last: *mut *mut evkeyval,
}
pub type evhttp_cmd_type = ::core::ffi::c_uint;
pub const EVHTTP_REQ_PATCH: evhttp_cmd_type = 256;
pub const EVHTTP_REQ_CONNECT: evhttp_cmd_type = 128;
pub const EVHTTP_REQ_TRACE: evhttp_cmd_type = 64;
pub const EVHTTP_REQ_OPTIONS: evhttp_cmd_type = 32;
pub const EVHTTP_REQ_DELETE: evhttp_cmd_type = 16;
pub const EVHTTP_REQ_PUT: evhttp_cmd_type = 8;
pub const EVHTTP_REQ_HEAD: evhttp_cmd_type = 4;
pub const EVHTTP_REQ_POST: evhttp_cmd_type = 2;
pub const EVHTTP_REQ_GET: evhttp_cmd_type = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_callback_t {
    pub func_name: zval,
    pub fci_cache: zend_fcall_info_cache,
}
pub type php_event_callback_t = _php_event_callback_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_bevent_t {
    pub bevent: *mut bufferevent,
    pub _internal: ::core::ffi::c_int,
    pub self_0: zval,
    pub data: zval,
    pub input: zval,
    pub output: zval,
    pub base: zval,
    pub cb_read: php_event_callback_t,
    pub cb_write: php_event_callback_t,
    pub cb_event: php_event_callback_t,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_bevent_t = _php_event_bevent_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_buffer_t {
    pub internal: zend_bool,
    pub buf: *mut evbuffer,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_buffer_t = _php_event_buffer_t;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const PHP_EVENT_REQ_HEADER_OUTPUT: C2RustUnnamed_16 = 2;
pub const PHP_EVENT_REQ_HEADER_INPUT: C2RustUnnamed_16 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_http_conn_t {
    pub conn: *mut evhttp_connection,
    pub base: zval,
    pub dns_base: zval,
    pub self_0: zval,
    pub data_closecb: zval,
    pub cb_close: php_event_callback_t,
    pub internal: zend_bool,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_http_conn_t = _php_event_http_conn_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_event_http_req_t {
    pub ptr: *mut evhttp_request,
    pub internal: zend_bool,
    pub self_0: zval,
    pub data: zval,
    pub cb: php_event_callback_t,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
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
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn php_event_copy_callback(
    mut cb: *mut php_event_callback_t,
    mut zcb: *mut zval,
) {
    let mut _z1: *mut zval = &raw mut (*cb).func_name;
    let mut _z2: *const zval = zcb;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    (*cb).fci_cache = empty_fcall_info_cache;
}
#[inline(always)]
unsafe extern "C" fn php_event_buffer_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_buffer_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut php_event_buffer_t
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_bevent_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_bevent_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(272 as ::core::ffi::c_ulong as isize))
            as *mut php_event_bevent_t
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_http_conn_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_http_conn_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut php_event_http_conn_t
    } else {
        ::core::ptr::null_mut::<php_event_http_conn_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_http_req_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_http_req_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(112 as ::core::ffi::c_ulong as isize))
            as *mut php_event_http_req_t
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn _get_http_req_headers(
    mut http_req: *const php_event_http_req_t,
    type_0: zend_long,
) -> *mut evkeyvalq {
    let mut headers: *mut evkeyvalq = ::core::ptr::null_mut::<evkeyvalq>();
    if type_0 == PHP_EVENT_REQ_HEADER_OUTPUT as ::core::ffi::c_int as zend_long {
        headers = evhttp_request_get_output_headers((*http_req).ptr);
    } else {
        headers = evhttp_request_get_input_headers((*http_req).ptr);
    }
    return headers;
}
unsafe extern "C" fn _req_handler(
    mut req: *mut evhttp_request,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut http_req: *mut php_event_http_req_t = arg as *mut php_event_http_req_t;
    let mut fci: zend_fcall_info = _zend_fcall_info {
        size: 0,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut argv: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zcallable: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _z1: *mut zval = &raw mut zcallable;
    let mut _z2: *const zval = &raw mut (*http_req).cb.func_name;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if !zend_is_callable(&raw mut zcallable, 0 as uint32_t, &raw mut func_name) {
        zend_string_release(func_name as *mut zend_string);
        return;
    }
    zend_string_release(func_name as *mut zend_string);
    if req.is_null()
        || zval_get_type(&raw mut (*http_req).self_0) as ::core::ffi::c_int == IS_UNDEF
    {
        argv[0 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_0: *mut zval = (&raw mut argv as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_0: *const zval = &raw mut (*http_req).self_0;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    }
    if zval_get_type(&raw mut (*http_req).data) as ::core::ffi::c_int == IS_UNDEF {
        argv[1 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_1: *mut zval = (&raw mut argv as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_1: *const zval = &raw mut (*http_req).data;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if _t_1 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
    }
    zend_fcall_info_init(
        &raw mut zcallable,
        0 as uint32_t,
        &raw mut fci,
        &raw mut (*http_req).cb.fci_cache,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
    fci.retval = &raw mut retval;
    fci.params = &raw mut argv as *mut zval;
    fci.param_count = 2 as uint32_t;
    if zend_call_function(&raw mut fci, &raw mut (*http_req).cb.fci_cache)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
            zval_ptr_dtor(&raw mut retval);
        }
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to invoke http request handler\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    (*http_req).ptr = ::core::ptr::null_mut::<evhttp_request>();
    zval_ptr_dtor(&raw mut zcallable);
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest___sleep(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    zend_throw_exception_ex(
        php_event_get_exception(),
        0 as zend_long,
        b"EventHttpRequest instances are not serializable\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest___wakeup(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    zend_throw_exception_ex(
        php_event_get_exception(),
        0 as zend_long,
        b"EventHttpRequest instances are not serializable\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zself: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut zcb: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zarg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut req: *mut evhttp_request = ::core::ptr::null_mut::<evhttp_request>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z|z!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zcb,
        &raw mut zarg,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !zself.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_http_req_fetch_object((*zself).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    req = evhttp_request_new(
        Some(
            _req_handler
                as unsafe extern "C" fn(
                    *mut evhttp_request,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        http_req as *mut ::core::ffi::c_void,
    );
    (*http_req).ptr = req;
    let mut _z1: *mut zval = &raw mut (*http_req).self_0;
    let mut _z2: *const zval = zself;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if !zarg.is_null() {
        let mut _z1_0: *mut zval = &raw mut (*http_req).data;
        let mut _z2_0: *const zval = zarg;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    } else {
        (*http_req).data.u1.type_info = IS_UNDEF as uint32_t;
    }
    php_event_copy_callback(&raw mut (*http_req).cb, zcb);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_free(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() || (*http_req).internal as ::core::ffi::c_int != 0 {
        return;
    }
    if !(*http_req).ptr.is_null() {
        (*http_req).internal = 1 as ::core::ffi::c_int != 0;
    }
    if !(zval_get_type(&raw mut (*http_req).self_0) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*http_req).self_0);
        (*http_req).self_0.u1.type_info = IS_UNDEF as uint32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getCommand(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = evhttp_request_get_command((*http_req).ptr) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getHost(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    str = evhttp_request_get_host((*http_req).ptr);
    if str.is_null() {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = str;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getUri(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    str = evhttp_request_get_uri((*http_req).ptr);
    if str.is_null() {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = str;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getResponseCode(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = evhttp_request_get_response_code((*http_req).ptr) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getInputHeaders(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut headers: *mut evkeyvalq = ::core::ptr::null_mut::<evkeyvalq>();
    let mut header: *mut evkeyval = ::core::ptr::null_mut::<evkeyval>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    headers = evhttp_request_get_input_headers((*http_req).ptr);
    header = (*headers).tqh_first;
    while !header.is_null() {
        add_assoc_string(return_value, (*header).key, (*header).value);
        header = (*header).next.tqe_next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getOutputHeaders(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut headers: *mut evkeyvalq = ::core::ptr::null_mut::<evkeyvalq>();
    let mut header: *mut evkeyval = ::core::ptr::null_mut::<evkeyval>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    headers = evhttp_request_get_output_headers((*http_req).ptr);
    header = (*headers).tqh_first;
    while !header.is_null() {
        add_assoc_string(return_value, (*header).key, (*header).value);
        header = (*header).next.tqe_next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getInputBuffer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    object_init_ex(return_value, php_event_buffer_ce);
    b = if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    (*b).buf = evhttp_request_get_input_buffer((*http_req).ptr);
    (*b).internal = 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getOutputBuffer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    object_init_ex(return_value, php_event_buffer_ce);
    b = if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    (*b).buf = evhttp_request_get_output_buffer((*http_req).ptr);
    (*b).internal = 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getBufferEvent(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut conn: *mut evhttp_connection = ::core::ptr::null_mut::<evhttp_connection>();
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    conn = evhttp_request_get_connection((*http_req).ptr);
    if conn.is_null() {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    object_init_ex(return_value, php_event_bevent_ce);
    bev = if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    (*bev).bevent = evhttp_connection_get_bufferevent(conn);
    let mut _z1: *mut zval = &raw mut (*bev).self_0;
    let mut _z2: *const zval = return_value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    (*bev).input.u1.type_info = IS_UNDEF as uint32_t;
    (*bev).output.u1.type_info = IS_UNDEF as uint32_t;
    (*bev)._internal = 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_getConnection(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut conn: *mut evhttp_connection = ::core::ptr::null_mut::<evhttp_connection>();
    let mut evcon: *mut php_event_http_conn_t = ::core::ptr::null_mut::<
        php_event_http_conn_t,
    >();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    conn = evhttp_request_get_connection((*http_req).ptr);
    if conn.is_null() {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    object_init_ex(return_value, php_event_http_conn_ce);
    evcon = if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_conn_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_http_conn_t>()
    };
    (*evcon).conn = conn;
    (*evcon).internal = TRUE != 0;
    let mut _z1: *mut zval = &raw mut (*evcon).self_0;
    let mut _z2: *const zval = return_value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_closeConnection(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut conn: *mut evhttp_connection = ::core::ptr::null_mut::<evhttp_connection>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    conn = evhttp_request_get_connection((*http_req).ptr);
    if conn.is_null() {
        return;
    }
    evhttp_connection_free(conn);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_sendError(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut error: zend_long = 0;
    let mut reason: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut reason_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut error,
        &raw mut reason,
        &raw mut reason_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    evhttp_send_error((*http_req).ptr, error as ::core::ffi::c_int, reason);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_sendReply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut code: zend_long = 0;
    let mut reason: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut reason_len: size_t = 0;
    let mut zbuf: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ls|O!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut code,
        &raw mut reason,
        &raw mut reason_len,
        &raw mut zbuf,
        php_event_buffer_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !zbuf.is_null() {
        b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
        } else {
            ::core::ptr::null_mut::<php_event_buffer_t>()
        };
    }
    evhttp_send_reply(
        (*http_req).ptr,
        code as ::core::ffi::c_int,
        reason,
        if !zbuf.is_null() { (*b).buf } else { ::core::ptr::null_mut::<evbuffer>() },
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_sendReplyChunk(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut zbuf: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbuf,
        php_event_buffer_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !zbuf.is_null() {
        b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
        } else {
            ::core::ptr::null_mut::<php_event_buffer_t>()
        };
        evhttp_send_reply_chunk((*http_req).ptr, (*b).buf);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_sendReplyEnd(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    evhttp_send_reply_end((*http_req).ptr);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_sendReplyStart(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut code: zend_long = 0;
    let mut reason: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut reason_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ls\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut code,
        &raw mut reason,
        &raw mut reason_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    evhttp_send_reply_start((*http_req).ptr, code as ::core::ffi::c_int, reason);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_cancel(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    evhttp_cancel_request((*http_req).ptr);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_addHeader(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    let mut value_len: size_t = 0;
    let mut headers: *mut evkeyvalq = ::core::ptr::null_mut::<evkeyvalq>();
    let mut type_0: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
        &raw mut value,
        &raw mut value_len,
        &raw mut type_0,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    headers = _get_http_req_headers(http_req, type_0);
    if evhttp_add_header(headers, key, value) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_clearHeaders(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut out_headers: *mut evkeyvalq = ::core::ptr::null_mut::<evkeyvalq>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    out_headers = evhttp_request_get_output_headers((*http_req).ptr);
    evhttp_clear_headers(out_headers);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_removeHeader(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    let mut headers: *mut evkeyvalq = ::core::ptr::null_mut::<evkeyvalq>();
    let mut type_0: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
        &raw mut type_0,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    headers = _get_http_req_headers(http_req, type_0);
    if evhttp_remove_header(headers, key) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventHttpRequest_findHeader(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut http_req: *mut php_event_http_req_t = ::core::ptr::null_mut::<
        php_event_http_req_t,
    >();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    let mut headers: *mut evkeyvalq = ::core::ptr::null_mut::<evkeyvalq>();
    let mut type_0: zend_long = 0;
    let mut val: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
        &raw mut type_0,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if type_0
        & !(PHP_EVENT_REQ_HEADER_INPUT as ::core::ffi::c_int
            | PHP_EVENT_REQ_HEADER_OUTPUT as ::core::ffi::c_int) as zend_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request type passed: %ld\0" as *const u8
                as *const ::core::ffi::c_char,
            type_0,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    http_req = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_http_req_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    if (*http_req).ptr.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid HTTP request object\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    headers = _get_http_req_headers(http_req, type_0);
    val = evhttp_find_header(headers, key);
    if val.is_null() {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = val;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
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
