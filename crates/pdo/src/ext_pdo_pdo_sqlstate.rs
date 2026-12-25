extern "C" {


    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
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
pub struct pdo_sqlstate_info {
    pub state: [::core::ffi::c_char; 5],
    pub desc: *const ::core::ffi::c_char,
}
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_str_add_ptr(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
static mut err_hash: HashTable = _zend_array {
    gc: _zend_refcounted_h {
        refcount: 0,
        u: C2RustUnnamed_5 { type_info: 0 },
    },
    u: C2RustUnnamed_6 {
        v: C2RustUnnamed_7 {
            flags: 0,
            _unused: 0,
            nIteratorsCount: 0,
            _unused2: 0,
        },
    },
    nTableMask: 0,
    c2rust_unnamed: C2RustUnnamed_4 {
        arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
    },
    nNumUsed: 0,
    nNumOfElements: 0,
    nTableSize: 0,
    nInternalPointer: 0,
    nNextFreeElement: 0,
    pDestructor: None,
};
static mut err_initializer: [pdo_sqlstate_info; 266] = unsafe {
    [
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"00000"),
            desc: b"No error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01000"),
            desc: b"Warning\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01001"),
            desc: b"Cursor operation conflict\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01002"),
            desc: b"Disconnect error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01003"),
            desc: b"NULL value eliminated in set function\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01004"),
            desc: b"String data, right truncated\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01006"),
            desc: b"Privilege not revoked\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01007"),
            desc: b"Privilege not granted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01008"),
            desc: b"Implicit zero bit padding\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"0100C"),
            desc: b"Dynamic result sets returned\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01P01"),
            desc: b"Deprecated feature\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01S00"),
            desc: b"Invalid connection string attribute\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01S01"),
            desc: b"Error in row\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01S02"),
            desc: b"Option value changed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01S06"),
            desc: b"Attempt to fetch before the result set returned the first rowset\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01S07"),
            desc: b"Fractional truncation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01S08"),
            desc: b"Error saving File DSN\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"01S09"),
            desc: b"Invalid keyword\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"02000"),
            desc: b"No data\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"02001"),
            desc: b"No additional dynamic result sets returned\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"03000"),
            desc: b"Sql statement not yet complete\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"07002"),
            desc: b"COUNT field incorrect\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"07005"),
            desc: b"Prepared statement not a cursor-specification\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"07006"),
            desc: b"Restricted data type attribute violation\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"07009"),
            desc: b"Invalid descriptor index\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"07S01"),
            desc: b"Invalid use of default parameter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"08000"),
            desc: b"Connection exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"08001"),
            desc: b"Client unable to establish connection\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"08002"),
            desc: b"Connection name in use\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"08003"),
            desc: b"Connection does not exist\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"08004"),
            desc: b"Server rejected the connection\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"08006"),
            desc: b"Connection failure\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"08007"),
            desc: b"Connection failure during transaction\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"08S01"),
            desc: b"Communication link failure\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"09000"),
            desc: b"Triggered action exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"0A000"),
            desc: b"Feature not supported\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"0B000"),
            desc: b"Invalid transaction initiation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"0F000"),
            desc: b"Locator exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"0F001"),
            desc: b"Invalid locator specification\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"0L000"),
            desc: b"Invalid grantor\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"0LP01"),
            desc: b"Invalid grant operation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"0P000"),
            desc: b"Invalid role specification\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"21000"),
            desc: b"Cardinality violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"21S01"),
            desc: b"Insert value list does not match column list\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"21S02"),
            desc: b"Degree of derived table does not match column list\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22000"),
            desc: b"Data exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22001"),
            desc: b"String data, right truncated\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22002"),
            desc: b"Indicator variable required but not supplied\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22003"),
            desc: b"Numeric value out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22004"),
            desc: b"Null value not allowed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22005"),
            desc: b"Error in assignment\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22007"),
            desc: b"Invalid datetime format\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22008"),
            desc: b"Datetime field overflow\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22009"),
            desc: b"Invalid time zone displacement value\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2200B"),
            desc: b"Escape character conflict\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2200C"),
            desc: b"Invalid use of escape character\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2200D"),
            desc: b"Invalid escape octet\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2200F"),
            desc: b"Zero length character string\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2200G"),
            desc: b"Most specific type mismatch\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22010"),
            desc: b"Invalid indicator parameter value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22011"),
            desc: b"Substring error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22012"),
            desc: b"Division by zero\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22015"),
            desc: b"Interval field overflow\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22018"),
            desc: b"Invalid character value for cast specification\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22019"),
            desc: b"Invalid escape character\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2201B"),
            desc: b"Invalid regular expression\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2201E"),
            desc: b"Invalid argument for logarithm\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2201F"),
            desc: b"Invalid argument for power function\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2201G"),
            desc: b"Invalid argument for width bucket function\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22020"),
            desc: b"Invalid limit value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22021"),
            desc: b"Character not in repertoire\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22022"),
            desc: b"Indicator overflow\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22023"),
            desc: b"Invalid parameter value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22024"),
            desc: b"Unterminated c string\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22025"),
            desc: b"Invalid escape sequence\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22026"),
            desc: b"String data, length mismatch\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22027"),
            desc: b"Trim error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2202E"),
            desc: b"Array subscript error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22P01"),
            desc: b"Floating point exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22P02"),
            desc: b"Invalid text representation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22P03"),
            desc: b"Invalid binary representation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22P04"),
            desc: b"Bad copy file format\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"22P05"),
            desc: b"Untranslatable character\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"23000"),
            desc: b"Integrity constraint violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"23001"),
            desc: b"Restrict violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"23502"),
            desc: b"Not null violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"23503"),
            desc: b"Foreign key violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"23505"),
            desc: b"Unique violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"23514"),
            desc: b"Check violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"24000"),
            desc: b"Invalid cursor state\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25000"),
            desc: b"Invalid transaction state\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25001"),
            desc: b"Active sql transaction\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25002"),
            desc: b"Branch transaction already active\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25003"),
            desc: b"Inappropriate access mode for branch transaction\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25004"),
            desc: b"Inappropriate isolation level for branch transaction\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25005"),
            desc: b"No active sql transaction for branch transaction\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25006"),
            desc: b"Read only sql transaction\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25007"),
            desc: b"Schema and data statement mixing not supported\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25008"),
            desc: b"Held cursor requires same isolation level\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25P01"),
            desc: b"No active sql transaction\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25P02"),
            desc: b"In failed sql transaction\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25S01"),
            desc: b"Transaction state\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25S02"),
            desc: b"Transaction is still active\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"25S03"),
            desc: b"Transaction is rolled back\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"26000"),
            desc: b"Invalid sql statement name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"27000"),
            desc: b"Triggered data change violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"28000"),
            desc: b"Invalid authorization specification\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2B000"),
            desc: b"Dependent privilege descriptors still exist\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2BP01"),
            desc: b"Dependent objects still exist\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2D000"),
            desc: b"Invalid transaction termination\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2F000"),
            desc: b"Sql routine exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2F002"),
            desc: b"Modifying sql data not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2F003"),
            desc: b"Prohibited sql statement attempted\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2F004"),
            desc: b"Reading sql data not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2F005"),
            desc: b"Function executed no return statement\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"34000"),
            desc: b"Invalid cursor name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"38000"),
            desc: b"External routine exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"38001"),
            desc: b"Containing sql not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"38002"),
            desc: b"Modifying sql data not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"38003"),
            desc: b"Prohibited sql statement attempted\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"38004"),
            desc: b"Reading sql data not permitted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"39000"),
            desc: b"External routine invocation exception\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"39001"),
            desc: b"Invalid sqlstate returned\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"39004"),
            desc: b"Null value not allowed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"39P01"),
            desc: b"Trigger protocol violated\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"39P02"),
            desc: b"Srf protocol violated\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"3B000"),
            desc: b"Savepoint exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"3B001"),
            desc: b"Invalid savepoint specification\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"3C000"),
            desc: b"Duplicate cursor name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"3D000"),
            desc: b"Invalid catalog name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"3F000"),
            desc: b"Invalid schema name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"40000"),
            desc: b"Transaction rollback\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"40001"),
            desc: b"Serialization failure\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"40002"),
            desc: b"Transaction integrity constraint violation\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"40003"),
            desc: b"Statement completion unknown\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"40P01"),
            desc: b"Deadlock detected\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42000"),
            desc: b"Syntax error or access violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42501"),
            desc: b"Insufficient privilege\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42601"),
            desc: b"Syntax error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42602"),
            desc: b"Invalid name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42611"),
            desc: b"Invalid column definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42622"),
            desc: b"Name too long\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42701"),
            desc: b"Duplicate column\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42702"),
            desc: b"Ambiguous column\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42703"),
            desc: b"Undefined column\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42704"),
            desc: b"Undefined object\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42710"),
            desc: b"Duplicate object\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42712"),
            desc: b"Duplicate alias\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42723"),
            desc: b"Duplicate function\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42725"),
            desc: b"Ambiguous function\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42803"),
            desc: b"Grouping error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42804"),
            desc: b"Datatype mismatch\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42809"),
            desc: b"Wrong object type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42830"),
            desc: b"Invalid foreign key\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42846"),
            desc: b"Cannot coerce\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42883"),
            desc: b"Undefined function\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42939"),
            desc: b"Reserved name\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P01"),
            desc: b"Undefined table\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P02"),
            desc: b"Undefined parameter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P03"),
            desc: b"Duplicate cursor\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P04"),
            desc: b"Duplicate database\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P05"),
            desc: b"Duplicate prepared statement\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P06"),
            desc: b"Duplicate schema\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P07"),
            desc: b"Duplicate table\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P08"),
            desc: b"Ambiguous parameter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P09"),
            desc: b"Ambiguous alias\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P10"),
            desc: b"Invalid column reference\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P11"),
            desc: b"Invalid cursor definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P12"),
            desc: b"Invalid database definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P13"),
            desc: b"Invalid function definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P14"),
            desc: b"Invalid prepared statement definition\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P15"),
            desc: b"Invalid schema definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P16"),
            desc: b"Invalid table definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P17"),
            desc: b"Invalid object definition\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42P18"),
            desc: b"Indeterminate datatype\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42S01"),
            desc: b"Base table or view already exists\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42S02"),
            desc: b"Base table or view not found\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42S11"),
            desc: b"Index already exists\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42S12"),
            desc: b"Index not found\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42S21"),
            desc: b"Column already exists\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"42S22"),
            desc: b"Column not found\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"44000"),
            desc: b"WITH CHECK OPTION violation\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"53000"),
            desc: b"Insufficient resources\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"53100"),
            desc: b"Disk full\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"53200"),
            desc: b"Out of memory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"53300"),
            desc: b"Too many connections\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"54000"),
            desc: b"Program limit exceeded\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"54001"),
            desc: b"Statement too complex\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"54011"),
            desc: b"Too many columns\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"54023"),
            desc: b"Too many arguments\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"55000"),
            desc: b"Object not in prerequisite state\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"55006"),
            desc: b"Object in use\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"55P02"),
            desc: b"Cant change runtime param\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"55P03"),
            desc: b"Lock not available\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"57000"),
            desc: b"Operator intervention\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"57014"),
            desc: b"Query canceled\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"57P01"),
            desc: b"Admin shutdown\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"57P02"),
            desc: b"Crash shutdown\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"57P03"),
            desc: b"Cannot connect now\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"58030"),
            desc: b"Io error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"58P01"),
            desc: b"Undefined file\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"58P02"),
            desc: b"Duplicate file\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"F0000"),
            desc: b"Config file error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"F0001"),
            desc: b"Lock file exists\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY000"),
            desc: b"General error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY001"),
            desc: b"Memory allocation error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY003"),
            desc: b"Invalid application buffer type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY004"),
            desc: b"Invalid SQL data type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY007"),
            desc: b"Associated statement is not prepared\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY008"),
            desc: b"Operation canceled\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY009"),
            desc: b"Invalid use of null pointer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY010"),
            desc: b"Function sequence error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY011"),
            desc: b"Attribute cannot be set now\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY012"),
            desc: b"Invalid transaction operation code\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY013"),
            desc: b"Memory management error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY014"),
            desc: b"Limit on the number of handles exceeded\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY015"),
            desc: b"No cursor name available\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY016"),
            desc: b"Cannot modify an implementation row descriptor\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY017"),
            desc: b"Invalid use of an automatically allocated descriptor handle\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY018"),
            desc: b"Server declined cancel request\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY019"),
            desc: b"Non-character and non-binary data sent in pieces\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY020"),
            desc: b"Attempt to concatenate a null value\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY021"),
            desc: b"Inconsistent descriptor information\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY024"),
            desc: b"Invalid attribute value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY090"),
            desc: b"Invalid string or buffer length\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY091"),
            desc: b"Invalid descriptor field identifier\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY092"),
            desc: b"Invalid attribute/option identifier\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY093"),
            desc: b"Invalid parameter number\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY095"),
            desc: b"Function type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY096"),
            desc: b"Invalid information type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY097"),
            desc: b"Column type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY098"),
            desc: b"Scope type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY099"),
            desc: b"Nullable type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY100"),
            desc: b"Uniqueness option type out of range\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY101"),
            desc: b"Accuracy option type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY103"),
            desc: b"Invalid retrieval code\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY104"),
            desc: b"Invalid precision or scale value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY105"),
            desc: b"Invalid parameter type\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY106"),
            desc: b"Fetch type out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY107"),
            desc: b"Row value out of range\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY109"),
            desc: b"Invalid cursor position\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY110"),
            desc: b"Invalid driver completion\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HY111"),
            desc: b"Invalid bookmark value\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HYC00"),
            desc: b"Optional feature not implemented\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HYT00"),
            desc: b"Timeout expired\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"HYT01"),
            desc: b"Connection timeout expired\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM001"),
            desc: b"Driver does not support this function\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM002"),
            desc: b"Data source name not found and no default driver specified\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM003"),
            desc: b"Specified driver could not be loaded\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM004"),
            desc: b"Driver's SQLAllocHandle on SQL_HANDLE_ENV failed\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM005"),
            desc: b"Driver's SQLAllocHandle on SQL_HANDLE_DBC failed\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM006"),
            desc: b"Driver's SQLSetConnectAttr failed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM007"),
            desc: b"No data source or driver specified; dialog prohibited\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM008"),
            desc: b"Dialog failed\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM009"),
            desc: b"Unable to load translation DLL\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM010"),
            desc: b"Data source name too long\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM011"),
            desc: b"Driver name too long\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM012"),
            desc: b"DRIVER keyword syntax error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM013"),
            desc: b"Trace file error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM014"),
            desc: b"Invalid name of File DSN\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"IM015"),
            desc: b"Corrupt file data source\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"P0000"),
            desc: b"Plpgsql error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"P0001"),
            desc: b"Raise exception\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"XX000"),
            desc: b"Internal error\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"XX001"),
            desc: b"Data corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        },
        pdo_sqlstate_info {
            state: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"XX002"),
            desc: b"Index corrupted\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn pdo_sqlstate_fini_error_table() {
    zend_hash_destroy(&raw mut err_hash);
}
#[no_mangle]
pub unsafe extern "C" fn pdo_sqlstate_init_error_table() {
    let mut i: size_t = 0;
    let mut info: *const pdo_sqlstate_info = ::core::ptr::null::<pdo_sqlstate_info>();
    _zend_hash_init(
        &raw mut err_hash,
        (::core::mem::size_of::<[pdo_sqlstate_info; 266]>() as usize)
            .wrapping_div(::core::mem::size_of::<pdo_sqlstate_info>() as usize) as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[pdo_sqlstate_info; 266]>() as usize)
            .wrapping_div(::core::mem::size_of::<pdo_sqlstate_info>() as usize)
    {
        info = (&raw const err_initializer as *const pdo_sqlstate_info).offset(i as isize)
            as *const pdo_sqlstate_info;
        zend_hash_str_add_ptr(
            &raw mut err_hash,
            &raw const (*info).state as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
            info as *mut ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn pdo_sqlstate_state_to_description(
    mut state: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut info: *const pdo_sqlstate_info = ::core::ptr::null::<pdo_sqlstate_info>();
    info = zend_hash_str_find_ptr(
        &raw mut err_hash,
        state,
        ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
    ) as *const pdo_sqlstate_info;
    if php_zend_type_core::ptr_is_present(info.is_null()) {
        return (*info).desc;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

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
