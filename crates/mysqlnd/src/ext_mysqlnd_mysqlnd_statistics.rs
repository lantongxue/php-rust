use ::core::arch::asm;
extern "C" {


    fn free(__ptr: *mut ::core::ffi::c_void);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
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
pub struct st_mysqlnd_string {
    pub s: *mut ::core::ffi::c_char,
    pub l: size_t,
}
pub type MYSQLND_STRING = st_mysqlnd_string;
pub type MYSQLND_STATS = st_mysqlnd_stats;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stats {
    pub count: size_t,
    pub values: [uint64_t; 0],
}
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h (same precedent as src/zend_alloc.rs,
    // round 9): res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_safe_address_guarded(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> size_t {
    let mut overflow: bool = false;
    let mut ret: size_t = zend_safe_address(nmemb, size, offset, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            nmemb,
            size,
            offset,
        );
    }
    return ret;
}
#[inline]
unsafe extern "C" fn DBG_ENTER(func_name: *const ::core::ffi::c_char) {}
#[no_mangle]
pub static mut mysqlnd_stats_values_names: [MYSQLND_STRING; 163] = [st_mysqlnd_string {
    s: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    l: 0,
}; 163];
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_fill_stats_hash(
    stats: *const MYSQLND_STATS,
    mut names: *const MYSQLND_STRING,
    mut return_value: *mut zval,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if (*stats).count as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array((*stats).count as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array((*stats).count as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*stats).count {
        let mut tmp: [::core::ffi::c_char; 25] = [0; 25];
        ap_php_snprintf(
            &raw mut tmp as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t,
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            *(&raw const (*stats).values as *const uint64_t).offset(i as isize),
        );
        add_assoc_string_ex(
            return_value,
            (*names.offset(i as isize)).s,
            (*names.offset(i as isize)).l,
            &raw mut tmp as *mut ::core::ffi::c_char,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_stats_init(
    mut stats: *mut *mut MYSQLND_STATS,
    statistic_count: size_t,
    persistent: bool,
) {
    let mut size: size_t = zend_safe_address_guarded(
        statistic_count,
        ::core::mem::size_of::<uint64_t>() as size_t,
        ::core::mem::size_of::<MYSQLND_STATS>() as size_t,
    );
    *stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_calloc(1 as size_t, size)
    } else {
        _ecalloc(1 as size_t, size)
    }) as *mut MYSQLND_STATS;
    (**stats).count = statistic_count;
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_stats_end(mut stats: *mut MYSQLND_STATS, persistent: bool) {
    if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        free(stats as *mut ::core::ffi::c_void);
    } else {
        _efree(stats as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn _mysqlnd_get_client_stats(
    mut stats_ptr: *mut MYSQLND_STATS,
    mut return_value: *mut zval,
) {
    DBG_ENTER(b"_mysqlnd_get_client_stats\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(stats_ptr.is_null()) {
        mysqlnd_fill_stats_hash(
            stats_ptr,
            &raw const mysqlnd_stats_values_names as *const MYSQLND_STRING,
            return_value,
        );
    } else {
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
    };
}
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
unsafe extern "C" fn run_static_initializers() {
    mysqlnd_stats_values_names = [
        st_mysqlnd_string {
            s: b"bytes_sent\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_sent\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"protocol_overhead_in\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"protocol_overhead_out\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_ok_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_eof_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_rset_header_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_rset_field_meta_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_rset_row_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_prepare_response_packet\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_change_user_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_sent_command\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_ok\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_eof\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_rset_header\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_rset_field_meta\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_rset_row\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_prepare_response\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_change_user\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"result_set_queries\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"non_result_set_queries\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"no_index_used\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bad_index_used\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"slow_queries\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"buffered_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"unbuffered_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"ps_buffered_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"ps_unbuffered_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"flushed_normal_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"flushed_ps_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"ps_prepared_never_executed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"ps_prepared_once_executed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_server_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_server_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_buffered_from_client_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_buffered_from_client_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_normal_buffered\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 41]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_normal_unbuffered\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_ps_buffered\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_ps_unbuffered\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_ps_cursor\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_affected_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_affected_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_skipped_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_skipped_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"copy_on_write_saved\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"copy_on_write_performed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"command_buffer_too_small\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"connect_success\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"connect_failure\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"connection_reused\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"reconnect\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"pconnect_success\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"active_connections\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"active_persistent_connections\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"explicit_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"implicit_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"disconnect_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"in_middle_of_command_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"explicit_free_result\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"implicit_free_result\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"explicit_stmt_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"implicit_stmt_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_emalloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_emalloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_ecalloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_ecalloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_erealloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_erealloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_efree_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_efree_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_malloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_malloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_calloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_calloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_realloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_realloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_free_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_free_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_estrndup_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_strndup_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_estrdup_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_strdup_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_edupl_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_dupl_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_null\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_bit\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_tinyint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_short\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_int24\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_int\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_bigint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_decimal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_float\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_double\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_date\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_year\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_time\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_datetime\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_timestamp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_blob\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_enum\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_set\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_geometry\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_other\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_null\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_bit\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_tinyint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_short\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_int24\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_int\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_bigint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_decimal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_float\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_double\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_date\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_year\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_time\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_datetime\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_timestamp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_json\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_blob\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_enum\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_set\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_geometry\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_other\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"init_command_executed_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"init_command_failed_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_quit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_init_db\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_query\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_field_list\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_create_db\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_drop_db\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_refresh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_shutdown\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_statistics\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_process_info\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_connect\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_process_kill\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_debug\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_ping\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_time\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_delayed_insert\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_change_user\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_binlog_dump\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_table_dump\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_connect_out\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_register_slave\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_prepare\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_execute\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_send_long_data\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_reset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_set_option\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_fetch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_deamon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_real_data_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_real_data_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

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
