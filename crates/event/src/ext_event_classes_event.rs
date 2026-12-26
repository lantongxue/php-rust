#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct event_base {
    _private: [u8; 0],
}
#[repr(C)]
pub struct event {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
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
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn convert_to_long(op: *mut zval);
    fn zend_objects_store_del(object: *mut zend_object);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn event_get_supported_methods() -> *mut *const ::core::ffi::c_char;
    fn event_base_free(_: *mut event_base);
    fn event_new(
        _: *mut event_base,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_short,
        _: event_callback_fn,
        _: *mut ::core::ffi::c_void,
    ) -> *mut event;
    fn event_assign(
        _: *mut event,
        _: *mut event_base,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_short,
        _: event_callback_fn,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn event_free(_: *mut event);
    fn event_add(ev: *mut event, timeout: *const timeval) -> ::core::ffi::c_int;
    fn event_remove_timer(ev: *mut event) -> ::core::ffi::c_int;
    fn event_del(_: *mut event) -> ::core::ffi::c_int;
    fn event_pending(
        ev: *const event,
        events: ::core::ffi::c_short,
        tv: *mut timeval,
    ) -> ::core::ffi::c_int;
    fn event_get_base(ev: *const event) -> *mut event_base;
    fn event_get_assignment(
        event: *const event,
        base_out: *mut *mut event_base,
        fd_out: *mut ::core::ffi::c_int,
        events_out: *mut ::core::ffi::c_short,
        callback_out: *mut event_callback_fn,
        arg_out: *mut *mut ::core::ffi::c_void,
    );
    fn event_priority_set(_: *mut event, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn php_event_zval_to_fd(pfd: *mut zval) -> php_socket_t;
    fn php_event_call_or_break(
        base: *mut event_base,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        cleanup_cb: php_event_break_loop_cleanup,
        cleanup_data: *mut ::core::ffi::c_void,
    );
    static mut php_event_ce: *mut zend_class_entry;
    static mut php_event_base_ce: *mut zend_class_entry;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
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
pub type php_socket_t = ::core::ffi::c_int;
pub type event_callback_fn = Option<
    unsafe extern "C" fn(
        ::core::ffi::c_int,
        ::core::ffi::c_short,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_callback_t {
    pub func_name: zval,
    pub fci_cache: zend_fcall_info_cache,
}
pub type php_event_callback_t = _php_event_callback_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_base_t {
    pub base: *mut event_base,
    pub deferred: *mut event_base,
    pub bound_events: ::core::ffi::c_uint,
    pub internal: zend_bool,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_base_t = _php_event_base_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_t {
    pub event: *mut event,
    pub base_obj: *mut zend_object,
    pub stream_res: *mut zend_resource,
    pub data: zval,
    pub cb: php_event_callback_t,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_t = _php_event_t;
pub type php_event_event_t = php_event_t;
pub type php_event_break_loop_cleanup = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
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
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_FREE_CALLED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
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
pub const NSIG: ::core::ffi::c_int = _NSIG;
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const EV_TIMEOUT: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const EV_READ: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const EV_WRITE: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const EV_SIGNAL: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const EV_PERSIST: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const EV_ET: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn php_event_free_callback(mut cb: *mut php_event_callback_t) {
    if !(zval_get_type(&raw mut (*cb).func_name) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*cb).func_name);
    }
}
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
unsafe extern "C" fn php_event_replace_callback(
    mut cb: *mut php_event_callback_t,
    mut zcb: *mut zval,
) {
    php_event_free_callback(cb);
    php_event_copy_callback(cb, zcb);
}
#[inline(always)]
unsafe extern "C" fn php_event_base_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_base_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut php_event_base_t
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_event_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_event_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(104 as ::core::ffi::c_ulong as isize))
            as *mut php_event_event_t
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_release_base(mut base_obj: *mut zend_object) {
    let mut b: *mut php_event_base_t = php_event_base_fetch_object(base_obj);
    (*b).bound_events = (*b).bound_events.wrapping_sub(1);
    if (*b).bound_events == 0 && !(*b).deferred.is_null()
        && zval_gc_flags((*base_obj).gc.u.type_info) & IS_OBJ_FREE_CALLED as uint32_t
            != 0
    {
        event_base_free((*b).deferred);
        (*b).deferred = ::core::ptr::null_mut::<event_base>();
    }
    zend_object_release(base_obj);
}
#[inline(always)]
unsafe extern "C" fn php_event_bind_base_obj(
    mut slot: *mut *mut zend_object,
    mut zbase: *mut zval,
) {
    let mut old: *mut zend_object = *slot;
    *slot = (*zbase).value.obj as *mut zend_object;
    zend_gc_addref(&raw mut (**slot).gc);
    let ref mut fresh0 = (*php_event_base_fetch_object(*slot)).bound_events;
    *fresh0 = (*fresh0).wrapping_add(1);
    if !old.is_null() {
        php_event_release_base(old);
    }
}
#[inline(always)]
unsafe extern "C" fn php_event_unbind_base_obj(mut slot: *mut *mut zend_object) {
    if !(*slot).is_null() {
        let mut base_obj: *mut zend_object = *slot;
        *slot = ::core::ptr::null_mut::<zend_object>();
        php_event_release_base(base_obj);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_to_signum(mut pzfd: *mut zval) -> ::core::ffi::c_int {
    let mut fd: ::core::ffi::c_int = 0;
    convert_to_long(pzfd as *mut zval);
    fd = (*pzfd).value.lval as ::core::ffi::c_int;
    if fd < 0 as ::core::ffi::c_int || fd >= NSIG {
        return -(1 as ::core::ffi::c_int);
    }
    return fd;
}
unsafe extern "C" fn php_event_get_event_base(mut e: *mut event) -> *mut event_base {
    return event_get_base(e);
}
#[inline(always)]
unsafe extern "C" fn event_break_cleanup(mut data: *mut ::core::ffi::c_void) {
    let mut e: *mut php_event_t = data as *mut php_event_t;
    if (*e).event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    event_del((*e).event);
}
#[inline(always)]
unsafe extern "C" fn call_function(
    mut fci: *mut zend_fcall_info,
    mut e: *mut php_event_t,
) {
    let mut base: *mut event_base = php_event_get_event_base((*e).event);
    php_event_call_or_break(
        base,
        fci,
        &raw mut (*e).cb.fci_cache,
        Some(
            event_break_cleanup as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        e as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn timer_cb(
    mut fd: ::core::ffi::c_int,
    mut what: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut e: *mut php_event_t = arg as *mut php_event_t;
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
    let mut argv: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zcallable: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut zcallable;
    let mut _z2: *const zval = &raw mut (*e).cb.func_name;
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
    if zval_get_type(&raw mut (*e).data) as ::core::ffi::c_int == IS_UNDEF {
        argv[0 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_0: *mut zval = (&raw mut argv as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_0: *const zval = &raw mut (*e).data;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    }
    zend_fcall_info_init(
        &raw mut zcallable,
        0 as uint32_t,
        &raw mut fci,
        &raw mut (*e).cb.fci_cache,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
    fci.retval = &raw mut retval;
    fci.params = &raw mut argv as *mut zval;
    fci.param_count = 1 as uint32_t;
    call_function(&raw mut fci, e);
    zval_ptr_dtor(&raw mut zcallable);
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
}
unsafe extern "C" fn event_cb(
    mut fd: ::core::ffi::c_int,
    mut what: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut e: *mut php_event_t = arg as *mut php_event_t;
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
    let mut argv: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zcallable: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut zcallable;
    let mut _z2: *const zval = &raw mut (*e).cb.func_name;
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
    if what as ::core::ffi::c_int & EV_SIGNAL != 0 || (*e).stream_res.is_null() {
        let mut __z: *mut zval = (&raw mut argv as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z).value.lval = fd as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else if !(*e).stream_res.is_null() {
        let mut __z_0: *mut zval = (&raw mut argv as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_0).value.res = (*e).stream_res;
        (*__z_0).u1.type_info = IS_RESOURCE_EX as uint32_t;
        let mut _pz: *mut zval = (&raw mut argv as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        if (*_pz).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            zval_addref_p(_pz as *mut zval);
        }
    } else {
        argv[0 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    }
    let mut __z_1: *mut zval = (&raw mut argv as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_1).value.lval = what as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    if !(zval_get_type(&raw mut (*e).data) as ::core::ffi::c_int == IS_UNDEF) {
        let mut _z1_0: *mut zval = (&raw mut argv as *mut zval)
            .offset(2 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_0: *const zval = &raw mut (*e).data;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    } else {
        argv[2 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    }
    zend_fcall_info_init(
        &raw mut zcallable,
        0 as uint32_t,
        &raw mut fci,
        &raw mut (*e).cb.fci_cache,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
    fci.retval = &raw mut retval;
    fci.params = &raw mut argv as *mut zval;
    fci.param_count = 3 as uint32_t;
    call_function(&raw mut fci, e);
    zval_ptr_dtor(&raw mut zcallable);
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor(
        (&raw mut argv as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
}
unsafe extern "C" fn signal_cb(
    mut signum: ::core::ffi::c_int,
    mut what: ::core::ffi::c_short,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut e: *mut php_event_t = arg as *mut php_event_t;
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
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zcallable: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut zcallable;
    let mut _z2: *const zval = &raw mut (*e).cb.func_name;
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
    let mut __z: *mut zval = (&raw mut argv as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.lval = signum as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    if zval_get_type(&raw mut (*e).data) as ::core::ffi::c_int == IS_UNDEF {
        argv[1 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_0: *mut zval = (&raw mut argv as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_0: *const zval = &raw mut (*e).data;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    }
    zend_fcall_info_init(
        &raw mut zcallable,
        0 as uint32_t,
        &raw mut fci,
        &raw mut (*e).cb.fci_cache,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
    fci.retval = &raw mut retval;
    fci.params = &raw mut argv as *mut zval;
    fci.param_count = 2 as uint32_t;
    call_function(&raw mut fci, e);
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
pub unsafe extern "C" fn zim_Event___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut event: *mut event = ::core::ptr::null_mut::<event>();
    let mut zbase: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pzfd: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zcb: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut b: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
    let mut fd: ::core::ffi::c_int = 0;
    let mut what: zend_long = 0;
    let mut zself: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut zarg: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ozlz|z!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbase,
        php_event_base_ce,
        &raw mut pzfd,
        &raw mut what,
        &raw mut zcb,
        &raw mut zarg,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if what
        & !(EV_TIMEOUT | EV_READ | EV_WRITE | EV_SIGNAL | EV_PERSIST | EV_ET)
            as zend_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid mask\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if what & EV_SIGNAL as zend_long != 0 {
        fd = zval_to_signum(pzfd);
        if fd == -(1 as ::core::ffi::c_int) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Invalid signal passed\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    } else if what & EV_TIMEOUT as zend_long != 0 {
        fd = -(1 as ::core::ffi::c_int);
    } else {
        fd = php_event_zval_to_fd(pzfd);
        if fd < 0 as ::core::ffi::c_int {
            return;
        }
    }
    b = if !zbase.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_base_fetch_object((*zbase).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    if (*b).base.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"EventBase object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    e = (if !zself.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_event_fetch_object((*zself).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    event = event_new(
        (*b).base,
        fd,
        what as ::core::ffi::c_short,
        Some(
            event_cb
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        e as *mut ::core::ffi::c_void,
    );
    if event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"event_new failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*e).event = event;
    php_event_bind_base_obj(&raw mut (*e).base_obj, zbase);
    if !zarg.is_null() {
        let mut _z1: *mut zval = &raw mut (*e).data;
        let mut _z2: *const zval = zarg;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    } else {
        (*e).data.u1.type_info = IS_UNDEF as uint32_t;
    }
    php_event_copy_callback(&raw mut (*e).cb, zcb);
    if what & EV_SIGNAL as zend_long != 0 {
        (*e).stream_res = ::core::ptr::null_mut::<zend_resource>();
    } else if zval_get_type(pzfd) as ::core::ffi::c_int == IS_RESOURCE {
        (*e).stream_res = if fd == -(1 as ::core::ffi::c_int) {
            ::core::ptr::null_mut::<zend_resource>()
        } else {
            (*pzfd).value.res
        };
    } else {
        (*e).stream_res = ::core::ptr::null_mut::<zend_resource>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_free(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
    e = (if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_event_fetch_object(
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
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    if !(*e).event.is_null() {
        event_free((*e).event);
        (*e).event = ::core::ptr::null_mut::<event>();
    }
    php_event_unbind_base_obj(&raw mut (*e).base_obj);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_set(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbase: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut b: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
    let mut pzfd: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut what: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut fci: zend_fcall_info = _zend_fcall_info {
        size: 0 as size_t,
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
    let mut fci_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut zarg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut whatshort: ::core::ffi::c_short = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oz!|lf!z!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbase,
        php_event_base_ce,
        &raw mut pzfd,
        &raw mut what,
        &raw mut fci,
        &raw mut fci_cache,
        &raw mut zarg,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if what != -(1 as ::core::ffi::c_int) as zend_long {
        if what
            & !(EV_TIMEOUT | EV_READ | EV_WRITE | EV_SIGNAL | EV_PERSIST | EV_ET)
                as zend_long != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Invalid events mask\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if what & EV_SIGNAL as zend_long != 0 {
            if zval_to_signum(pzfd) == -(1 as ::core::ffi::c_int) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Invalid signal passed\0" as *const u8 as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        } else {
            fd = php_event_zval_to_fd(pzfd);
            if fd < 0 as ::core::ffi::c_int {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
    }
    e = (if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_event_fetch_object(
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
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    if (*e).event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Event object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    b = if !zbase.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_base_fetch_object((*zbase).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    if (*b).base.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"EventBase object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if event_pending(
        (*e).event,
        (EV_READ | EV_WRITE | EV_SIGNAL | EV_TIMEOUT) as ::core::ffi::c_short,
        ::core::ptr::null_mut::<timeval>(),
    ) != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Can't modify pending event\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !pzfd.is_null() {
        if what != -(1 as ::core::ffi::c_int) as zend_long
            && what & EV_SIGNAL as zend_long != 0
        {
            (*e).stream_res = ::core::ptr::null_mut::<zend_resource>();
        } else if zval_get_type(pzfd) as ::core::ffi::c_int == IS_RESOURCE {
            (*e).stream_res = (*pzfd).value.res;
        } else {
            (*e).stream_res = ::core::ptr::null_mut::<zend_resource>();
        }
    }
    if fci.size != 0 as size_t {
        php_event_replace_callback(&raw mut (*e).cb, &raw mut fci.function_name);
    }
    if !zarg.is_null() {
        if !(zval_get_type(&raw mut (*e).data) as ::core::ffi::c_int == IS_UNDEF) {
            zval_ptr_dtor(&raw mut (*e).data);
        }
        let mut _z1: *mut zval = &raw mut (*e).data;
        let mut _z2: *const zval = zarg;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    }
    whatshort = what as ::core::ffi::c_short;
    event_get_assignment(
        (*e).event,
        ::core::ptr::null_mut::<*mut event_base>(),
        if !pzfd.is_null() {
            ::core::ptr::null_mut::<::core::ffi::c_int>()
        } else {
            &raw mut fd
        },
        if whatshort as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
            &raw mut whatshort
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_short>()
        },
        ::core::ptr::null_mut::<event_callback_fn>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    );
    if event_assign(
        (*e).event,
        (*b).base,
        fd,
        whatshort,
        Some(
            event_cb
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        e as *mut ::core::ffi::c_void,
    ) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    php_event_bind_base_obj(&raw mut (*e).base_obj, zbase);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_getSupportedMethods(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut methods: *mut *const ::core::ffi::c_char = ::core::ptr::null_mut::<
        *const ::core::ffi::c_char,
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
    methods = event_get_supported_methods();
    if methods.is_null() {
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
    i = 0 as ::core::ffi::c_int;
    while !(*methods.offset(i as isize)).is_null() {
        add_next_index_string(return_value, *methods.offset(i as isize));
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_add(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
    let mut timeout: ::core::ffi::c_double = -(1 as ::core::ffi::c_int)
        as ::core::ffi::c_double;
    let mut res: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut timeout,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    e = (if !zevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_event_fetch_object((*zevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    if (*e).event.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed adding event: Event object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if timeout == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double {
        res = event_add((*e).event, ::core::ptr::null::<timeval>());
    } else {
        let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
        tv.tv_sec = timeout as zend_long as __time_t;
        tv.tv_usec = ((timeout - tv.tv_sec as ::core::ffi::c_double) * 1e6f64)
            as zend_long as __suseconds_t;
        res = event_add((*e).event, &raw mut tv);
    }
    if res != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed adding event\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_del(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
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
    e = (if !zevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_event_fetch_object((*zevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    if (*e).event.is_null() || event_del((*e).event) != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed deletting event\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_removeTimer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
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
    e = (if !zevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_event_fetch_object((*zevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    if (*e).event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Event object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if event_remove_timer((*e).event) != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed deletting event\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_setPriority(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
    let mut priority: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut priority,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    e = (if !zevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_event_fetch_object((*zevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    if (*e).event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Event object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if event_priority_set((*e).event, priority as ::core::ffi::c_int) != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to set event priority: %ld\0" as *const u8
                as *const ::core::ffi::c_char,
            priority,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_pending(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
    let mut flags: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    e = (if !zevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_event_fetch_object((*zevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    if (*e).event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Event object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if event_pending(
        (*e).event,
        flags as ::core::ffi::c_short,
        ::core::ptr::null_mut::<timeval>(),
    ) != 0
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_timer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbase: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut b: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut zcb: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zarg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
    let mut event: *mut event = ::core::ptr::null_mut::<event>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oz|z!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbase,
        php_event_base_ce,
        &raw mut zcb,
        &raw mut zarg,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbase.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_base_fetch_object((*zbase).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    if (*b).base.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"EventBase object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_event_ce);
    e = (if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_event_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    event = event_new(
        (*b).base,
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_short,
        Some(
            timer_cb
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        e as *mut ::core::ffi::c_void,
    );
    if event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*e).event = event;
    php_event_bind_base_obj(&raw mut (*e).base_obj, zbase);
    if !zarg.is_null() {
        let mut _z1: *mut zval = &raw mut (*e).data;
        let mut _z2: *const zval = zarg;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    } else {
        (*e).data.u1.type_info = IS_UNDEF as uint32_t;
    }
    php_event_copy_callback(&raw mut (*e).cb, zcb);
    (*e).stream_res = ::core::ptr::null_mut::<zend_resource>();
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_setTimer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbase: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut b: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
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
    let mut fci_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut zarg: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Of|z!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbase,
        php_event_base_ce,
        &raw mut fci,
        &raw mut fci_cache,
        &raw mut zarg,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    e = (if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_event_fetch_object(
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
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    if (*e).event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Event object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if event_pending(
        (*e).event,
        EV_TIMEOUT as ::core::ffi::c_short,
        ::core::ptr::null_mut::<timeval>(),
    ) != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Can't modify pending timer\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    b = if !zbase.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_base_fetch_object((*zbase).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    if (*b).base.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"EventBase object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    php_event_replace_callback(&raw mut (*e).cb, &raw mut fci.function_name);
    if !zarg.is_null() {
        let mut _z1: *mut zval = &raw mut (*e).data;
        let mut _z2: *const zval = zarg;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    } else {
        (*e).data.u1.type_info = IS_UNDEF as uint32_t;
    }
    (*e).stream_res = ::core::ptr::null_mut::<zend_resource>();
    if event_assign(
        (*e).event,
        (*b).base,
        -(1 as ::core::ffi::c_int),
        0 as ::core::ffi::c_short,
        Some(
            timer_cb
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        e as *mut ::core::ffi::c_void,
    ) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    php_event_bind_base_obj(&raw mut (*e).base_obj, zbase);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Event_signal(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut event: *mut event = ::core::ptr::null_mut::<event>();
    let mut zbase: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zcb: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zarg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut e: *mut php_event_t = ::core::ptr::null_mut::<php_event_t>();
    let mut b: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut signum: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Olz|z!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbase,
        php_event_base_ce,
        &raw mut signum,
        &raw mut zcb,
        &raw mut zarg,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if signum < 0 as zend_long || signum >= NSIG as zend_long {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid signal passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    b = if !zbase.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_base_fetch_object((*zbase).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    if (*b).base.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"EventBase object is malformed or freed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_event_ce);
    e = (if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_event_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    }) as *mut php_event_t;
    event = event_new(
        (*b).base,
        signum as ::core::ffi::c_int,
        (EV_SIGNAL | EV_PERSIST) as ::core::ffi::c_short,
        Some(
            signal_cb
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        e as *mut ::core::ffi::c_void,
    );
    if event.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*e).event = event;
    php_event_bind_base_obj(&raw mut (*e).base_obj, zbase);
    if !zarg.is_null() {
        let mut _z1: *mut zval = &raw mut (*e).data;
        let mut _z2: *const zval = zarg;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    } else {
        (*e).data.u1.type_info = IS_UNDEF as uint32_t;
    }
    php_event_copy_callback(&raw mut (*e).cb, zcb);
    (*e).stream_res = ::core::ptr::null_mut::<zend_resource>();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const _NSIG: ::core::ffi::c_int = __SIGRTMAX + 1 as ::core::ffi::c_int;
pub const __SIGRTMAX: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
