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

extern "C" {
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
    fn explicit_bzero(__s: *mut ::core::ffi::c_void, __n: size_t);
    fn php_hash_copy(
        ops: *const ::core::ffi::c_void,
        orig_context: *const ::core::ffi::c_void,
        dest_context: *mut ::core::ffi::c_void,
    ) -> zend_result;
    fn php_hash_serialize(
        context: *const php_hashcontext_object,
        magic: *mut zend_long,
        zv: *mut zval,
    ) -> hash_spec_result;
    fn php_hash_unserialize_spec(
        hash: *mut php_hashcontext_object,
        zv: *const zval,
        spec: *const ::core::ffi::c_char,
    ) -> hash_spec_result;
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
pub type hash_spec_result = ::core::ffi::c_int;
pub const CONTEXT_VALIDATION_FAILURE: hash_spec_result = -2000;
pub const BYTE_OFFSET_POS_ERROR: hash_spec_result = -1000;
pub const WRONG_CONTEXT_SIZE: hash_spec_result = -999;
pub const HASH_SPEC_FAILURE: hash_spec_result = -1;
pub const HASH_SPEC_SUCCESS: hash_spec_result = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hashcontext_object {
    pub ops: *const php_hash_ops,
    pub context: *mut ::core::ffi::c_void,
    pub options: zend_long,
    pub key: *mut ::core::ffi::c_uchar,
    pub std: zend_object,
}
pub type php_hash_ops = _php_hash_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hash_ops {
    pub algo: *const ::core::ffi::c_char,
    pub hash_init: php_hash_init_func_t,
    pub hash_update: php_hash_update_func_t,
    pub hash_final: php_hash_final_func_t,
    pub hash_copy: php_hash_copy_func_t,
    pub hash_serialize: php_hash_serialize_func_t,
    pub hash_unserialize: php_hash_unserialize_func_t,
    pub serialize_spec: *const ::core::ffi::c_char,
    pub digest_size: size_t,
    pub block_size: size_t,
    pub context_size: size_t,
    pub is_crypto: [u8; 1],
    pub c2rust_padding: [u8; 7],
    pub context_align: size_t,
}

impl _php_hash_ops {
    /// Bitfield accessors (c2rust-bitfields is not a dependency):
    /// the C field is `unsigned int is_crypto:1`, bit 0 of this byte.
    /// The reader is unused in most algo TUs, but the setter IS used:
    /// c2rust builds the ops tables in `run_static_initializers`
    /// (.init_array) and calls `init.set_is_crypto(...)` there.
    pub fn is_crypto(&self) -> ::core::ffi::c_uint {
        (self.is_crypto[0] & 1) as ::core::ffi::c_uint
    }
    pub fn set_is_crypto(&mut self, v: ::core::ffi::c_uint) {
        self.is_crypto[0] = (self.is_crypto[0] & !1) | (v as u8 & 1);
    }
}
pub type php_hash_unserialize_func_t = Option<
    unsafe extern "C" fn(*mut php_hashcontext_object, zend_long, *const zval) -> hash_spec_result,
>;
pub type php_hashcontext_object = _php_hashcontext_object;
pub type php_hash_serialize_func_t = Option<
    unsafe extern "C" fn(
        *const php_hashcontext_object,
        *mut zend_long,
        *mut zval,
    ) -> hash_spec_result,
>;
pub type php_hash_copy_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
    ) -> zend_result,
>;
pub type php_hash_final_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut ::core::ffi::c_void) -> ()>;
pub type php_hash_update_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_uchar, size_t) -> (),
>;
pub type php_hash_init_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_GOST_CTX {
    pub state: [uint32_t; 16],
    pub count: [uint32_t; 2],
    pub length: ::core::ffi::c_uchar,
    pub buffer: [::core::ffi::c_uchar; 32],
    pub tables: *const [[uint32_t; 256]; 4],
}
pub const PHP_HASH_SERIALIZE_MAGIC_SPEC: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn Gost(mut context: *mut PHP_GOST_CTX, mut data: *mut uint32_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut l: uint32_t = 0;
    let mut r: uint32_t = 0;
    let mut t: uint32_t = 0;
    let mut key: [uint32_t; 8] = [0; 8];
    let mut u: [uint32_t; 8] = [0; 8];
    let mut v: [uint32_t; 8] = [0; 8];
    let mut w: [uint32_t; 8] = [0; 8];
    let mut s: [uint32_t; 8] = [0; 8];
    let mut h: *mut uint32_t = &raw mut (*context).state as *mut uint32_t;
    let mut m: *mut uint32_t = data as *mut uint32_t;
    memcpy(
        &raw mut u as *mut uint32_t as *mut ::core::ffi::c_void,
        &raw mut (*context).state as *mut uint32_t as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 8]>() as size_t,
    );
    memcpy(
        &raw mut v as *mut uint32_t as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 8]>() as size_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 8 as ::core::ffi::c_int {
        w[0 as ::core::ffi::c_int as usize] =
            u[0 as ::core::ffi::c_int as usize] ^ v[0 as ::core::ffi::c_int as usize];
        w[1 as ::core::ffi::c_int as usize] =
            u[1 as ::core::ffi::c_int as usize] ^ v[1 as ::core::ffi::c_int as usize];
        w[2 as ::core::ffi::c_int as usize] =
            u[2 as ::core::ffi::c_int as usize] ^ v[2 as ::core::ffi::c_int as usize];
        w[3 as ::core::ffi::c_int as usize] =
            u[3 as ::core::ffi::c_int as usize] ^ v[3 as ::core::ffi::c_int as usize];
        w[4 as ::core::ffi::c_int as usize] =
            u[4 as ::core::ffi::c_int as usize] ^ v[4 as ::core::ffi::c_int as usize];
        w[5 as ::core::ffi::c_int as usize] =
            u[5 as ::core::ffi::c_int as usize] ^ v[5 as ::core::ffi::c_int as usize];
        w[6 as ::core::ffi::c_int as usize] =
            u[6 as ::core::ffi::c_int as usize] ^ v[6 as ::core::ffi::c_int as usize];
        w[7 as ::core::ffi::c_int as usize] =
            u[7 as ::core::ffi::c_int as usize] ^ v[7 as ::core::ffi::c_int as usize];
        key[0 as ::core::ffi::c_int as usize] = w[0 as ::core::ffi::c_int as usize]
            & 0xff as uint32_t
            | (w[2 as ::core::ffi::c_int as usize] & 0xff as uint32_t) << 8 as ::core::ffi::c_int
            | (w[4 as ::core::ffi::c_int as usize] & 0xff as uint32_t) << 16 as ::core::ffi::c_int
            | (w[6 as ::core::ffi::c_int as usize] & 0xff as uint32_t) << 24 as ::core::ffi::c_int;
        key[1 as ::core::ffi::c_int as usize] = (w[0 as ::core::ffi::c_int as usize]
            & 0xff00 as uint32_t)
            >> 8 as ::core::ffi::c_int
            | w[2 as ::core::ffi::c_int as usize] & 0xff00 as uint32_t
            | (w[4 as ::core::ffi::c_int as usize] & 0xff00 as uint32_t) << 8 as ::core::ffi::c_int
            | (w[6 as ::core::ffi::c_int as usize] & 0xff00 as uint32_t)
                << 16 as ::core::ffi::c_int;
        key[2 as ::core::ffi::c_int as usize] = (w[0 as ::core::ffi::c_int as usize]
            & 0xff0000 as uint32_t)
            >> 16 as ::core::ffi::c_int
            | (w[2 as ::core::ffi::c_int as usize] & 0xff0000 as uint32_t)
                >> 8 as ::core::ffi::c_int
            | w[4 as ::core::ffi::c_int as usize] & 0xff0000 as uint32_t
            | (w[6 as ::core::ffi::c_int as usize] & 0xff0000 as uint32_t)
                << 8 as ::core::ffi::c_int;
        key[3 as ::core::ffi::c_int as usize] = (w[0 as ::core::ffi::c_int as usize]
            & 0xff000000 as uint32_t)
            >> 24 as ::core::ffi::c_int
            | (w[2 as ::core::ffi::c_int as usize] & 0xff000000 as uint32_t)
                >> 16 as ::core::ffi::c_int
            | (w[4 as ::core::ffi::c_int as usize] & 0xff000000 as uint32_t)
                >> 8 as ::core::ffi::c_int
            | w[6 as ::core::ffi::c_int as usize] & 0xff000000 as uint32_t;
        key[4 as ::core::ffi::c_int as usize] = w[1 as ::core::ffi::c_int as usize]
            & 0xff as uint32_t
            | (w[3 as ::core::ffi::c_int as usize] & 0xff as uint32_t) << 8 as ::core::ffi::c_int
            | (w[5 as ::core::ffi::c_int as usize] & 0xff as uint32_t) << 16 as ::core::ffi::c_int
            | (w[7 as ::core::ffi::c_int as usize] & 0xff as uint32_t) << 24 as ::core::ffi::c_int;
        key[5 as ::core::ffi::c_int as usize] = (w[1 as ::core::ffi::c_int as usize]
            & 0xff00 as uint32_t)
            >> 8 as ::core::ffi::c_int
            | w[3 as ::core::ffi::c_int as usize] & 0xff00 as uint32_t
            | (w[5 as ::core::ffi::c_int as usize] & 0xff00 as uint32_t) << 8 as ::core::ffi::c_int
            | (w[7 as ::core::ffi::c_int as usize] & 0xff00 as uint32_t)
                << 16 as ::core::ffi::c_int;
        key[6 as ::core::ffi::c_int as usize] = (w[1 as ::core::ffi::c_int as usize]
            & 0xff0000 as uint32_t)
            >> 16 as ::core::ffi::c_int
            | (w[3 as ::core::ffi::c_int as usize] & 0xff0000 as uint32_t)
                >> 8 as ::core::ffi::c_int
            | w[5 as ::core::ffi::c_int as usize] & 0xff0000 as uint32_t
            | (w[7 as ::core::ffi::c_int as usize] & 0xff0000 as uint32_t)
                << 8 as ::core::ffi::c_int;
        key[7 as ::core::ffi::c_int as usize] = (w[1 as ::core::ffi::c_int as usize]
            & 0xff000000 as uint32_t)
            >> 24 as ::core::ffi::c_int
            | (w[3 as ::core::ffi::c_int as usize] & 0xff000000 as uint32_t)
                >> 16 as ::core::ffi::c_int
            | (w[5 as ::core::ffi::c_int as usize] & 0xff000000 as uint32_t)
                >> 8 as ::core::ffi::c_int
            | w[7 as ::core::ffi::c_int as usize] & 0xff000000 as uint32_t;
        r = *h.offset(i as isize);
        l = *h.offset((i + 1 as ::core::ffi::c_int) as isize);
        t = key[0 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[1 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[2 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[3 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[4 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[5 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[6 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[7 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[0 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[1 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[2 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[3 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[4 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[5 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[6 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[7 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[0 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[1 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[2 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[3 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[4 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[5 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[6 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[7 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[7 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[6 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[5 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[4 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[3 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[2 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[1 as ::core::ffi::c_int as usize].wrapping_add(r);
        l ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = key[0 as ::core::ffi::c_int as usize].wrapping_add(l);
        r ^= (*(*context).tables)[0 as ::core::ffi::c_int as usize]
            [(t & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[1 as ::core::ffi::c_int as usize]
                [(t >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[2 as ::core::ffi::c_int as usize]
                [(t >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as usize]
            ^ (*(*context).tables)[3 as ::core::ffi::c_int as usize]
                [(t >> 24 as ::core::ffi::c_int) as usize];
        t = r;
        r = l;
        l = t;
        s[i as usize] = r;
        s[(i + 1 as ::core::ffi::c_int) as usize] = l;
        if i != 6 as ::core::ffi::c_int {
            l = u[0 as ::core::ffi::c_int as usize] ^ u[2 as ::core::ffi::c_int as usize];
            r = u[1 as ::core::ffi::c_int as usize] ^ u[3 as ::core::ffi::c_int as usize];
            u[0 as ::core::ffi::c_int as usize] = u[2 as ::core::ffi::c_int as usize];
            u[1 as ::core::ffi::c_int as usize] = u[3 as ::core::ffi::c_int as usize];
            u[2 as ::core::ffi::c_int as usize] = u[4 as ::core::ffi::c_int as usize];
            u[3 as ::core::ffi::c_int as usize] = u[5 as ::core::ffi::c_int as usize];
            u[4 as ::core::ffi::c_int as usize] = u[6 as ::core::ffi::c_int as usize];
            u[5 as ::core::ffi::c_int as usize] = u[7 as ::core::ffi::c_int as usize];
            u[6 as ::core::ffi::c_int as usize] = l;
            u[7 as ::core::ffi::c_int as usize] = r;
            if i == 2 as ::core::ffi::c_int {
                u[0 as ::core::ffi::c_int as usize] =
                    (u[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
                        ^ 0xff00ff00 as ::core::ffi::c_uint) as uint32_t;
                u[1 as ::core::ffi::c_int as usize] =
                    (u[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
                        ^ 0xff00ff00 as ::core::ffi::c_uint) as uint32_t;
                u[2 as ::core::ffi::c_int as usize] ^= 0xff00ff as uint32_t;
                u[3 as ::core::ffi::c_int as usize] ^= 0xff00ff as uint32_t;
                u[4 as ::core::ffi::c_int as usize] ^= 0xffff00 as uint32_t;
                u[5 as ::core::ffi::c_int as usize] =
                    (u[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
                        ^ 0xff0000ff as ::core::ffi::c_uint) as uint32_t;
                u[6 as ::core::ffi::c_int as usize] ^= 0xff as uint32_t;
                u[7 as ::core::ffi::c_int as usize] =
                    (u[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
                        ^ 0xff00ffff as ::core::ffi::c_uint) as uint32_t;
            }
            l = v[0 as ::core::ffi::c_int as usize];
            r = v[2 as ::core::ffi::c_int as usize];
            v[0 as ::core::ffi::c_int as usize] = v[4 as ::core::ffi::c_int as usize];
            v[2 as ::core::ffi::c_int as usize] = v[6 as ::core::ffi::c_int as usize];
            v[4 as ::core::ffi::c_int as usize] = l ^ r;
            v[6 as ::core::ffi::c_int as usize] = v[0 as ::core::ffi::c_int as usize] ^ r;
            l = v[1 as ::core::ffi::c_int as usize];
            r = v[3 as ::core::ffi::c_int as usize];
            v[1 as ::core::ffi::c_int as usize] = v[5 as ::core::ffi::c_int as usize];
            v[3 as ::core::ffi::c_int as usize] = v[7 as ::core::ffi::c_int as usize];
            v[5 as ::core::ffi::c_int as usize] = l ^ r;
            v[7 as ::core::ffi::c_int as usize] = v[1 as ::core::ffi::c_int as usize] ^ r;
        }
        i += 2 as ::core::ffi::c_int;
    }
    u[0 as ::core::ffi::c_int as usize] =
        *m.offset(0 as ::core::ffi::c_int as isize) ^ s[6 as ::core::ffi::c_int as usize];
    u[1 as ::core::ffi::c_int as usize] =
        *m.offset(1 as ::core::ffi::c_int as isize) ^ s[7 as ::core::ffi::c_int as usize];
    u[2 as ::core::ffi::c_int as usize] = *m.offset(2 as ::core::ffi::c_int as isize)
        ^ s[0 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[0 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ s[1 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ s[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize]
        ^ s[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ s[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    u[3 as ::core::ffi::c_int as usize] = *m.offset(3 as ::core::ffi::c_int as isize)
        ^ s[0 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ s[0 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[1 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ s[1 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[3 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize]
        ^ s[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ s[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    u[4 as ::core::ffi::c_int as usize] = *m.offset(4 as ::core::ffi::c_int as isize)
        ^ s[0 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ s[0 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[1 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ s[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[3 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[4 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ s[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    u[5 as ::core::ffi::c_int as usize] = *m.offset(5 as ::core::ffi::c_int as isize)
        ^ s[0 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[0 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ s[1 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ s[2 as ::core::ffi::c_int as usize]
        ^ s[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[3 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[4 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[5 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ s[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    u[6 as ::core::ffi::c_int as usize] = *m.offset(6 as ::core::ffi::c_int as isize)
        ^ s[0 as ::core::ffi::c_int as usize]
        ^ s[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[3 as ::core::ffi::c_int as usize]
        ^ s[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[4 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[5 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize]
        ^ s[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int;
    u[7 as ::core::ffi::c_int as usize] = *m.offset(7 as ::core::ffi::c_int as isize)
        ^ s[0 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ s[0 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[1 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ s[1 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[3 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[4 as ::core::ffi::c_int as usize]
        ^ s[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[5 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ s[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ s[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    v[0 as ::core::ffi::c_int as usize] = *h.offset(0 as ::core::ffi::c_int as isize)
        ^ u[1 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    v[1 as ::core::ffi::c_int as usize] = *h.offset(1 as ::core::ffi::c_int as isize)
        ^ u[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    v[2 as ::core::ffi::c_int as usize] = *h.offset(2 as ::core::ffi::c_int as isize)
        ^ u[3 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    v[3 as ::core::ffi::c_int as usize] = *h.offset(3 as ::core::ffi::c_int as isize)
        ^ u[4 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    v[4 as ::core::ffi::c_int as usize] = *h.offset(4 as ::core::ffi::c_int as isize)
        ^ u[5 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    v[5 as ::core::ffi::c_int as usize] = *h.offset(5 as ::core::ffi::c_int as isize)
        ^ u[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    v[6 as ::core::ffi::c_int as usize] = *h.offset(6 as ::core::ffi::c_int as isize)
        ^ u[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    v[7 as ::core::ffi::c_int as usize] = *h.offset(7 as ::core::ffi::c_int as isize)
        ^ u[0 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ u[0 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ u[1 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ u[1 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ u[7 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t;
    *h.offset(0 as ::core::ffi::c_int as isize) = v[0 as ::core::ffi::c_int as usize]
        & 0xffff0000 as uint32_t
        ^ v[0 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ v[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[4 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize]
        ^ v[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] & 0xffff as uint32_t;
    *h.offset(1 as ::core::ffi::c_int as isize) = v[0 as ::core::ffi::c_int as usize]
        << 16 as ::core::ffi::c_int
        ^ v[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[0 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ v[1 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ v[2 as ::core::ffi::c_int as usize]
        ^ v[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize]
        ^ v[7 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ v[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    *h.offset(2 as ::core::ffi::c_int as isize) = v[0 as ::core::ffi::c_int as usize]
        & 0xffff as uint32_t
        ^ v[0 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ v[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize]
        ^ v[4 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize]
        ^ v[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ v[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    *h.offset(3 as ::core::ffi::c_int as isize) = v[0 as ::core::ffi::c_int as usize]
        << 16 as ::core::ffi::c_int
        ^ v[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[0 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ v[1 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ v[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[2 as ::core::ffi::c_int as usize]
        ^ v[3 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[4 as ::core::ffi::c_int as usize]
        ^ v[5 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] & 0xffff as uint32_t
        ^ v[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int;
    *h.offset(4 as ::core::ffi::c_int as isize) = v[0 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize]
        ^ v[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[2 as ::core::ffi::c_int as usize]
        ^ v[3 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize]
        ^ v[4 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize]
        ^ v[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int;
    *h.offset(5 as ::core::ffi::c_int as isize) = v[0 as ::core::ffi::c_int as usize]
        << 16 as ::core::ffi::c_int
        ^ v[0 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ v[1 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t
        ^ v[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[2 as ::core::ffi::c_int as usize]
        ^ v[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize]
        ^ v[4 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[4 as ::core::ffi::c_int as usize]
        ^ v[5 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize]
        ^ v[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] & 0xffff0000 as uint32_t;
    *h.offset(6 as ::core::ffi::c_int as isize) = v[0 as ::core::ffi::c_int as usize]
        ^ v[2 as ::core::ffi::c_int as usize]
        ^ v[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize]
        ^ v[3 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[4 as ::core::ffi::c_int as usize]
        ^ v[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize]
        ^ v[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize]
        ^ v[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize];
    *h.offset(7 as ::core::ffi::c_int as isize) = v[0 as ::core::ffi::c_int as usize]
        ^ v[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[2 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[3 as ::core::ffi::c_int as usize]
        ^ v[4 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[4 as ::core::ffi::c_int as usize]
        ^ v[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[5 as ::core::ffi::c_int as usize]
        ^ v[6 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize] << 16 as ::core::ffi::c_int
        ^ v[7 as ::core::ffi::c_int as usize];
}
#[inline]
unsafe extern "C" fn GostTransform(
    mut context: *mut PHP_GOST_CTX,
    mut input: *const ::core::ffi::c_uchar,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut data: [uint32_t; 8] = [0; 8];
    let mut temp: uint32_t = 0 as uint32_t;
    i = 0 as ::core::ffi::c_int;
    j = 0 as ::core::ffi::c_int;
    while i < 8 as ::core::ffi::c_int {
        data[i as usize] = *input.offset(j as isize) as uint32_t
            | (*input.offset((j + 1 as ::core::ffi::c_int) as isize) as uint32_t)
                << 8 as ::core::ffi::c_int
            | (*input.offset((j + 2 as ::core::ffi::c_int) as isize) as uint32_t)
                << 16 as ::core::ffi::c_int
            | (*input.offset((j + 3 as ::core::ffi::c_int) as isize) as uint32_t)
                << 24 as ::core::ffi::c_int;
        (*context).state[(i + 8 as ::core::ffi::c_int) as usize] = (*context).state
            [(i + 8 as ::core::ffi::c_int) as usize]
            .wrapping_add(data[i as usize].wrapping_add(temp));
        temp = if (*context).state[(i + 8 as ::core::ffi::c_int) as usize] < data[i as usize] {
            1 as uint32_t
        } else if (*context).state[(i + 8 as ::core::ffi::c_int) as usize] == data[i as usize] {
            temp
        } else {
            0 as uint32_t
        };
        i += 1;
        j += 4 as ::core::ffi::c_int;
    }
    Gost(context, &raw mut data as *mut uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_GOSTInit(mut context: *mut PHP_GOST_CTX, mut args: *mut HashTable) {
    memset(
        context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<PHP_GOST_CTX>() as size_t,
    );
    (*context).tables = &raw const tables_test as *const [[uint32_t; 256]; 4];
}
#[no_mangle]
pub unsafe extern "C" fn PHP_GOSTInitCrypto(
    mut context: *mut PHP_GOST_CTX,
    mut args: *mut HashTable,
) {
    PHP_GOSTInit(context, ::core::ptr::null_mut::<HashTable>());
    (*context).tables = &raw const tables_crypto as *const [[uint32_t; 256]; 4];
}
#[no_mangle]
pub unsafe extern "C" fn PHP_GOSTUpdate(
    mut context: *mut PHP_GOST_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    let mut count: uint64_t = (((*context).count[1 as ::core::ffi::c_int as usize] as uint64_t)
        << 32 as ::core::ffi::c_int
        | (*context).count[0 as ::core::ffi::c_int as usize] as uint64_t)
        .wrapping_add((len as uint64_t).wrapping_mul(8 as uint64_t));
    (*context).count[0 as ::core::ffi::c_int as usize] = count as uint32_t;
    (*context).count[1 as ::core::ffi::c_int as usize] =
        (count >> 32 as ::core::ffi::c_int) as uint32_t;
    if ((*context).length as size_t).wrapping_add(len) < 32 as size_t {
        memcpy(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
                .offset((*context).length as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            input as *const ::core::ffi::c_void,
            len,
        );
        (*context).length = ((*context).length as ::core::ffi::c_int
            + len as ::core::ffi::c_uchar as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    } else {
        let mut i: size_t = 0 as size_t;
        let mut r: size_t = ((*context).length as size_t)
            .wrapping_add(len)
            .wrapping_rem(32 as size_t);
        if (*context).length != 0 {
            i = (32 as ::core::ffi::c_int - (*context).length as ::core::ffi::c_int) as size_t;
            memcpy(
                (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
                    .offset((*context).length as isize) as *mut ::core::ffi::c_uchar
                    as *mut ::core::ffi::c_void,
                input as *const ::core::ffi::c_void,
                i,
            );
            GostTransform(
                context,
                &raw mut (*context).buffer as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_uchar,
            );
        }
        while i.wrapping_add(32 as size_t) <= len {
            GostTransform(context, input.offset(i as isize));
            i = i.wrapping_add(32 as size_t);
        }
        memcpy(
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            input.offset(i as isize) as *const ::core::ffi::c_void,
            r,
        );
        explicit_bzero(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(r as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            (32 as size_t).wrapping_sub(r),
        );
        (*context).length = r as ::core::ffi::c_uchar;
    };
}
#[no_mangle]
pub unsafe extern "C" fn PHP_GOSTFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_GOST_CTX,
) {
    let mut i: uint32_t = 0;
    let mut j: uint32_t = 0;
    let mut l: [uint32_t; 8] = [0 as ::core::ffi::c_int as uint32_t, 0, 0, 0, 0, 0, 0, 0];
    if (*context).length != 0 {
        GostTransform(
            context,
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_uchar,
        );
    }
    memcpy(
        &raw mut l as *mut uint32_t as *mut ::core::ffi::c_void,
        &raw mut (*context).count as *mut uint32_t as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 2]>() as size_t,
    );
    Gost(context, &raw mut l as *mut uint32_t);
    memcpy(
        &raw mut l as *mut uint32_t as *mut ::core::ffi::c_void,
        (&raw mut (*context).state as *mut uint32_t).offset(8 as ::core::ffi::c_int as isize)
            as *mut uint32_t as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 8]>() as size_t,
    );
    Gost(context, &raw mut l as *mut uint32_t);
    i = 0 as uint32_t;
    j = 0 as uint32_t;
    while j < 32 as uint32_t {
        *digest.offset(j as isize) =
            ((*context).state[i as usize] & 0xff as uint32_t) as ::core::ffi::c_uchar;
        *digest.offset(j.wrapping_add(1 as uint32_t) as isize) =
            ((*context).state[i as usize] >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        *digest.offset(j.wrapping_add(2 as uint32_t) as isize) =
            ((*context).state[i as usize] >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        *digest.offset(j.wrapping_add(3 as uint32_t) as isize) =
            ((*context).state[i as usize] >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
        j = j.wrapping_add(4 as uint32_t);
    }
    explicit_bzero(
        context as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_GOST_CTX>() as size_t,
    );
}
unsafe extern "C" fn php_gost_unserialize(
    mut hash: *mut php_hashcontext_object,
    mut magic: zend_long,
    mut zv: *const zval,
) -> hash_spec_result {
    let mut ctx: *mut PHP_GOST_CTX = (*hash).context as *mut PHP_GOST_CTX;
    let mut r: hash_spec_result = HASH_SPEC_FAILURE;
    if magic == PHP_HASH_SERIALIZE_MAGIC_SPEC as zend_long
        && {
            r = php_hash_unserialize_spec(hash, zv, PHP_GOST_SPEC.as_ptr());
            r as ::core::ffi::c_int == HASH_SPEC_SUCCESS as ::core::ffi::c_int
        }
        && ((*ctx).length as usize) < ::core::mem::size_of::<[::core::ffi::c_uchar; 32]>() as usize
    {
        return HASH_SPEC_SUCCESS;
    }
    return (if r as ::core::ffi::c_int != HASH_SPEC_SUCCESS as ::core::ffi::c_int {
        r as ::core::ffi::c_int
    } else {
        CONTEXT_VALIDATION_FAILURE as ::core::ffi::c_int
    }) as hash_spec_result;
}
#[no_mangle]
pub static mut php_hash_gost_ops: php_hash_ops = _php_hash_ops {
    algo: ::core::ptr::null::<::core::ffi::c_char>(),
    hash_init: None,
    hash_update: None,
    hash_final: None,
    hash_copy: None,
    hash_serialize: None,
    hash_unserialize: None,
    serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
    digest_size: 0,
    block_size: 0,
    context_size: 0,
    is_crypto: [0; 1],
    c2rust_padding: [0; 7],
    context_align: 0,
};
#[no_mangle]
pub static mut php_hash_gost_crypto_ops: php_hash_ops = _php_hash_ops {
    algo: ::core::ptr::null::<::core::ffi::c_char>(),
    hash_init: None,
    hash_update: None,
    hash_final: None,
    hash_copy: None,
    hash_serialize: None,
    hash_unserialize: None,
    serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
    digest_size: 0,
    block_size: 0,
    context_size: 0,
    is_crypto: [0; 1],
    c2rust_padding: [0; 7],
    context_align: 0,
};
pub const PHP_GOST_SPEC: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"l16l2bb32\0") };
static mut tables_test: [[uint32_t; 256]; 4] = [
    [
        0x72000 as ::core::ffi::c_ulong as uint32_t,
        0x75000 as ::core::ffi::c_ulong as uint32_t,
        0x74800 as ::core::ffi::c_ulong as uint32_t,
        0x71000 as ::core::ffi::c_ulong as uint32_t,
        0x76800 as ::core::ffi::c_ulong as uint32_t,
        0x74000 as ::core::ffi::c_ulong as uint32_t,
        0x70000 as ::core::ffi::c_ulong as uint32_t,
        0x77000 as ::core::ffi::c_ulong as uint32_t,
        0x73000 as ::core::ffi::c_ulong as uint32_t,
        0x75800 as ::core::ffi::c_ulong as uint32_t,
        0x70800 as ::core::ffi::c_ulong as uint32_t,
        0x76000 as ::core::ffi::c_ulong as uint32_t,
        0x73800 as ::core::ffi::c_ulong as uint32_t,
        0x77800 as ::core::ffi::c_ulong as uint32_t,
        0x72800 as ::core::ffi::c_ulong as uint32_t,
        0x71800 as ::core::ffi::c_ulong as uint32_t,
        0x5a000 as ::core::ffi::c_ulong as uint32_t,
        0x5d000 as ::core::ffi::c_ulong as uint32_t,
        0x5c800 as ::core::ffi::c_ulong as uint32_t,
        0x59000 as ::core::ffi::c_ulong as uint32_t,
        0x5e800 as ::core::ffi::c_ulong as uint32_t,
        0x5c000 as ::core::ffi::c_ulong as uint32_t,
        0x58000 as ::core::ffi::c_ulong as uint32_t,
        0x5f000 as ::core::ffi::c_ulong as uint32_t,
        0x5b000 as ::core::ffi::c_ulong as uint32_t,
        0x5d800 as ::core::ffi::c_ulong as uint32_t,
        0x58800 as ::core::ffi::c_ulong as uint32_t,
        0x5e000 as ::core::ffi::c_ulong as uint32_t,
        0x5b800 as ::core::ffi::c_ulong as uint32_t,
        0x5f800 as ::core::ffi::c_ulong as uint32_t,
        0x5a800 as ::core::ffi::c_ulong as uint32_t,
        0x59800 as ::core::ffi::c_ulong as uint32_t,
        0x22000 as ::core::ffi::c_ulong as uint32_t,
        0x25000 as ::core::ffi::c_ulong as uint32_t,
        0x24800 as ::core::ffi::c_ulong as uint32_t,
        0x21000 as ::core::ffi::c_ulong as uint32_t,
        0x26800 as ::core::ffi::c_ulong as uint32_t,
        0x24000 as ::core::ffi::c_ulong as uint32_t,
        0x20000 as ::core::ffi::c_ulong as uint32_t,
        0x27000 as ::core::ffi::c_ulong as uint32_t,
        0x23000 as ::core::ffi::c_ulong as uint32_t,
        0x25800 as ::core::ffi::c_ulong as uint32_t,
        0x20800 as ::core::ffi::c_ulong as uint32_t,
        0x26000 as ::core::ffi::c_ulong as uint32_t,
        0x23800 as ::core::ffi::c_ulong as uint32_t,
        0x27800 as ::core::ffi::c_ulong as uint32_t,
        0x22800 as ::core::ffi::c_ulong as uint32_t,
        0x21800 as ::core::ffi::c_ulong as uint32_t,
        0x62000 as ::core::ffi::c_ulong as uint32_t,
        0x65000 as ::core::ffi::c_ulong as uint32_t,
        0x64800 as ::core::ffi::c_ulong as uint32_t,
        0x61000 as ::core::ffi::c_ulong as uint32_t,
        0x66800 as ::core::ffi::c_ulong as uint32_t,
        0x64000 as ::core::ffi::c_ulong as uint32_t,
        0x60000 as ::core::ffi::c_ulong as uint32_t,
        0x67000 as ::core::ffi::c_ulong as uint32_t,
        0x63000 as ::core::ffi::c_ulong as uint32_t,
        0x65800 as ::core::ffi::c_ulong as uint32_t,
        0x60800 as ::core::ffi::c_ulong as uint32_t,
        0x66000 as ::core::ffi::c_ulong as uint32_t,
        0x63800 as ::core::ffi::c_ulong as uint32_t,
        0x67800 as ::core::ffi::c_ulong as uint32_t,
        0x62800 as ::core::ffi::c_ulong as uint32_t,
        0x61800 as ::core::ffi::c_ulong as uint32_t,
        0x32000 as ::core::ffi::c_ulong as uint32_t,
        0x35000 as ::core::ffi::c_ulong as uint32_t,
        0x34800 as ::core::ffi::c_ulong as uint32_t,
        0x31000 as ::core::ffi::c_ulong as uint32_t,
        0x36800 as ::core::ffi::c_ulong as uint32_t,
        0x34000 as ::core::ffi::c_ulong as uint32_t,
        0x30000 as ::core::ffi::c_ulong as uint32_t,
        0x37000 as ::core::ffi::c_ulong as uint32_t,
        0x33000 as ::core::ffi::c_ulong as uint32_t,
        0x35800 as ::core::ffi::c_ulong as uint32_t,
        0x30800 as ::core::ffi::c_ulong as uint32_t,
        0x36000 as ::core::ffi::c_ulong as uint32_t,
        0x33800 as ::core::ffi::c_ulong as uint32_t,
        0x37800 as ::core::ffi::c_ulong as uint32_t,
        0x32800 as ::core::ffi::c_ulong as uint32_t,
        0x31800 as ::core::ffi::c_ulong as uint32_t,
        0x6a000 as ::core::ffi::c_ulong as uint32_t,
        0x6d000 as ::core::ffi::c_ulong as uint32_t,
        0x6c800 as ::core::ffi::c_ulong as uint32_t,
        0x69000 as ::core::ffi::c_ulong as uint32_t,
        0x6e800 as ::core::ffi::c_ulong as uint32_t,
        0x6c000 as ::core::ffi::c_ulong as uint32_t,
        0x68000 as ::core::ffi::c_ulong as uint32_t,
        0x6f000 as ::core::ffi::c_ulong as uint32_t,
        0x6b000 as ::core::ffi::c_ulong as uint32_t,
        0x6d800 as ::core::ffi::c_ulong as uint32_t,
        0x68800 as ::core::ffi::c_ulong as uint32_t,
        0x6e000 as ::core::ffi::c_ulong as uint32_t,
        0x6b800 as ::core::ffi::c_ulong as uint32_t,
        0x6f800 as ::core::ffi::c_ulong as uint32_t,
        0x6a800 as ::core::ffi::c_ulong as uint32_t,
        0x69800 as ::core::ffi::c_ulong as uint32_t,
        0x7a000 as ::core::ffi::c_ulong as uint32_t,
        0x7d000 as ::core::ffi::c_ulong as uint32_t,
        0x7c800 as ::core::ffi::c_ulong as uint32_t,
        0x79000 as ::core::ffi::c_ulong as uint32_t,
        0x7e800 as ::core::ffi::c_ulong as uint32_t,
        0x7c000 as ::core::ffi::c_ulong as uint32_t,
        0x78000 as ::core::ffi::c_ulong as uint32_t,
        0x7f000 as ::core::ffi::c_ulong as uint32_t,
        0x7b000 as ::core::ffi::c_ulong as uint32_t,
        0x7d800 as ::core::ffi::c_ulong as uint32_t,
        0x78800 as ::core::ffi::c_ulong as uint32_t,
        0x7e000 as ::core::ffi::c_ulong as uint32_t,
        0x7b800 as ::core::ffi::c_ulong as uint32_t,
        0x7f800 as ::core::ffi::c_ulong as uint32_t,
        0x7a800 as ::core::ffi::c_ulong as uint32_t,
        0x79800 as ::core::ffi::c_ulong as uint32_t,
        0x52000 as ::core::ffi::c_ulong as uint32_t,
        0x55000 as ::core::ffi::c_ulong as uint32_t,
        0x54800 as ::core::ffi::c_ulong as uint32_t,
        0x51000 as ::core::ffi::c_ulong as uint32_t,
        0x56800 as ::core::ffi::c_ulong as uint32_t,
        0x54000 as ::core::ffi::c_ulong as uint32_t,
        0x50000 as ::core::ffi::c_ulong as uint32_t,
        0x57000 as ::core::ffi::c_ulong as uint32_t,
        0x53000 as ::core::ffi::c_ulong as uint32_t,
        0x55800 as ::core::ffi::c_ulong as uint32_t,
        0x50800 as ::core::ffi::c_ulong as uint32_t,
        0x56000 as ::core::ffi::c_ulong as uint32_t,
        0x53800 as ::core::ffi::c_ulong as uint32_t,
        0x57800 as ::core::ffi::c_ulong as uint32_t,
        0x52800 as ::core::ffi::c_ulong as uint32_t,
        0x51800 as ::core::ffi::c_ulong as uint32_t,
        0x12000 as ::core::ffi::c_ulong as uint32_t,
        0x15000 as ::core::ffi::c_ulong as uint32_t,
        0x14800 as ::core::ffi::c_ulong as uint32_t,
        0x11000 as ::core::ffi::c_ulong as uint32_t,
        0x16800 as ::core::ffi::c_ulong as uint32_t,
        0x14000 as ::core::ffi::c_ulong as uint32_t,
        0x10000 as ::core::ffi::c_ulong as uint32_t,
        0x17000 as ::core::ffi::c_ulong as uint32_t,
        0x13000 as ::core::ffi::c_ulong as uint32_t,
        0x15800 as ::core::ffi::c_ulong as uint32_t,
        0x10800 as ::core::ffi::c_ulong as uint32_t,
        0x16000 as ::core::ffi::c_ulong as uint32_t,
        0x13800 as ::core::ffi::c_ulong as uint32_t,
        0x17800 as ::core::ffi::c_ulong as uint32_t,
        0x12800 as ::core::ffi::c_ulong as uint32_t,
        0x11800 as ::core::ffi::c_ulong as uint32_t,
        0x1a000 as ::core::ffi::c_ulong as uint32_t,
        0x1d000 as ::core::ffi::c_ulong as uint32_t,
        0x1c800 as ::core::ffi::c_ulong as uint32_t,
        0x19000 as ::core::ffi::c_ulong as uint32_t,
        0x1e800 as ::core::ffi::c_ulong as uint32_t,
        0x1c000 as ::core::ffi::c_ulong as uint32_t,
        0x18000 as ::core::ffi::c_ulong as uint32_t,
        0x1f000 as ::core::ffi::c_ulong as uint32_t,
        0x1b000 as ::core::ffi::c_ulong as uint32_t,
        0x1d800 as ::core::ffi::c_ulong as uint32_t,
        0x18800 as ::core::ffi::c_ulong as uint32_t,
        0x1e000 as ::core::ffi::c_ulong as uint32_t,
        0x1b800 as ::core::ffi::c_ulong as uint32_t,
        0x1f800 as ::core::ffi::c_ulong as uint32_t,
        0x1a800 as ::core::ffi::c_ulong as uint32_t,
        0x19800 as ::core::ffi::c_ulong as uint32_t,
        0x42000 as ::core::ffi::c_ulong as uint32_t,
        0x45000 as ::core::ffi::c_ulong as uint32_t,
        0x44800 as ::core::ffi::c_ulong as uint32_t,
        0x41000 as ::core::ffi::c_ulong as uint32_t,
        0x46800 as ::core::ffi::c_ulong as uint32_t,
        0x44000 as ::core::ffi::c_ulong as uint32_t,
        0x40000 as ::core::ffi::c_ulong as uint32_t,
        0x47000 as ::core::ffi::c_ulong as uint32_t,
        0x43000 as ::core::ffi::c_ulong as uint32_t,
        0x45800 as ::core::ffi::c_ulong as uint32_t,
        0x40800 as ::core::ffi::c_ulong as uint32_t,
        0x46000 as ::core::ffi::c_ulong as uint32_t,
        0x43800 as ::core::ffi::c_ulong as uint32_t,
        0x47800 as ::core::ffi::c_ulong as uint32_t,
        0x42800 as ::core::ffi::c_ulong as uint32_t,
        0x41800 as ::core::ffi::c_ulong as uint32_t,
        0xa000 as ::core::ffi::c_ulong as uint32_t,
        0xd000 as ::core::ffi::c_ulong as uint32_t,
        0xc800 as ::core::ffi::c_ulong as uint32_t,
        0x9000 as ::core::ffi::c_ulong as uint32_t,
        0xe800 as ::core::ffi::c_ulong as uint32_t,
        0xc000 as ::core::ffi::c_ulong as uint32_t,
        0x8000 as ::core::ffi::c_ulong as uint32_t,
        0xf000 as ::core::ffi::c_ulong as uint32_t,
        0xb000 as ::core::ffi::c_ulong as uint32_t,
        0xd800 as ::core::ffi::c_ulong as uint32_t,
        0x8800 as ::core::ffi::c_ulong as uint32_t,
        0xe000 as ::core::ffi::c_ulong as uint32_t,
        0xb800 as ::core::ffi::c_ulong as uint32_t,
        0xf800 as ::core::ffi::c_ulong as uint32_t,
        0xa800 as ::core::ffi::c_ulong as uint32_t,
        0x9800 as ::core::ffi::c_ulong as uint32_t,
        0x2000 as ::core::ffi::c_ulong as uint32_t,
        0x5000 as ::core::ffi::c_ulong as uint32_t,
        0x4800 as ::core::ffi::c_ulong as uint32_t,
        0x1000 as ::core::ffi::c_ulong as uint32_t,
        0x6800 as ::core::ffi::c_ulong as uint32_t,
        0x4000 as ::core::ffi::c_ulong as uint32_t,
        0 as ::core::ffi::c_ulong as uint32_t,
        0x7000 as ::core::ffi::c_ulong as uint32_t,
        0x3000 as ::core::ffi::c_ulong as uint32_t,
        0x5800 as ::core::ffi::c_ulong as uint32_t,
        0x800 as ::core::ffi::c_ulong as uint32_t,
        0x6000 as ::core::ffi::c_ulong as uint32_t,
        0x3800 as ::core::ffi::c_ulong as uint32_t,
        0x7800 as ::core::ffi::c_ulong as uint32_t,
        0x2800 as ::core::ffi::c_ulong as uint32_t,
        0x1800 as ::core::ffi::c_ulong as uint32_t,
        0x3a000 as ::core::ffi::c_ulong as uint32_t,
        0x3d000 as ::core::ffi::c_ulong as uint32_t,
        0x3c800 as ::core::ffi::c_ulong as uint32_t,
        0x39000 as ::core::ffi::c_ulong as uint32_t,
        0x3e800 as ::core::ffi::c_ulong as uint32_t,
        0x3c000 as ::core::ffi::c_ulong as uint32_t,
        0x38000 as ::core::ffi::c_ulong as uint32_t,
        0x3f000 as ::core::ffi::c_ulong as uint32_t,
        0x3b000 as ::core::ffi::c_ulong as uint32_t,
        0x3d800 as ::core::ffi::c_ulong as uint32_t,
        0x38800 as ::core::ffi::c_ulong as uint32_t,
        0x3e000 as ::core::ffi::c_ulong as uint32_t,
        0x3b800 as ::core::ffi::c_ulong as uint32_t,
        0x3f800 as ::core::ffi::c_ulong as uint32_t,
        0x3a800 as ::core::ffi::c_ulong as uint32_t,
        0x39800 as ::core::ffi::c_ulong as uint32_t,
        0x2a000 as ::core::ffi::c_ulong as uint32_t,
        0x2d000 as ::core::ffi::c_ulong as uint32_t,
        0x2c800 as ::core::ffi::c_ulong as uint32_t,
        0x29000 as ::core::ffi::c_ulong as uint32_t,
        0x2e800 as ::core::ffi::c_ulong as uint32_t,
        0x2c000 as ::core::ffi::c_ulong as uint32_t,
        0x28000 as ::core::ffi::c_ulong as uint32_t,
        0x2f000 as ::core::ffi::c_ulong as uint32_t,
        0x2b000 as ::core::ffi::c_ulong as uint32_t,
        0x2d800 as ::core::ffi::c_ulong as uint32_t,
        0x28800 as ::core::ffi::c_ulong as uint32_t,
        0x2e000 as ::core::ffi::c_ulong as uint32_t,
        0x2b800 as ::core::ffi::c_ulong as uint32_t,
        0x2f800 as ::core::ffi::c_ulong as uint32_t,
        0x2a800 as ::core::ffi::c_ulong as uint32_t,
        0x29800 as ::core::ffi::c_ulong as uint32_t,
        0x4a000 as ::core::ffi::c_ulong as uint32_t,
        0x4d000 as ::core::ffi::c_ulong as uint32_t,
        0x4c800 as ::core::ffi::c_ulong as uint32_t,
        0x49000 as ::core::ffi::c_ulong as uint32_t,
        0x4e800 as ::core::ffi::c_ulong as uint32_t,
        0x4c000 as ::core::ffi::c_ulong as uint32_t,
        0x48000 as ::core::ffi::c_ulong as uint32_t,
        0x4f000 as ::core::ffi::c_ulong as uint32_t,
        0x4b000 as ::core::ffi::c_ulong as uint32_t,
        0x4d800 as ::core::ffi::c_ulong as uint32_t,
        0x48800 as ::core::ffi::c_ulong as uint32_t,
        0x4e000 as ::core::ffi::c_ulong as uint32_t,
        0x4b800 as ::core::ffi::c_ulong as uint32_t,
        0x4f800 as ::core::ffi::c_ulong as uint32_t,
        0x4a800 as ::core::ffi::c_ulong as uint32_t,
        0x49800 as ::core::ffi::c_ulong as uint32_t,
    ],
    [
        0x3a80000 as ::core::ffi::c_ulong as uint32_t,
        0x3c00000 as ::core::ffi::c_ulong as uint32_t,
        0x3880000 as ::core::ffi::c_ulong as uint32_t,
        0x3e80000 as ::core::ffi::c_ulong as uint32_t,
        0x3d00000 as ::core::ffi::c_ulong as uint32_t,
        0x3980000 as ::core::ffi::c_ulong as uint32_t,
        0x3a00000 as ::core::ffi::c_ulong as uint32_t,
        0x3900000 as ::core::ffi::c_ulong as uint32_t,
        0x3f00000 as ::core::ffi::c_ulong as uint32_t,
        0x3f80000 as ::core::ffi::c_ulong as uint32_t,
        0x3e00000 as ::core::ffi::c_ulong as uint32_t,
        0x3b80000 as ::core::ffi::c_ulong as uint32_t,
        0x3b00000 as ::core::ffi::c_ulong as uint32_t,
        0x3800000 as ::core::ffi::c_ulong as uint32_t,
        0x3c80000 as ::core::ffi::c_ulong as uint32_t,
        0x3d80000 as ::core::ffi::c_ulong as uint32_t,
        0x6a80000 as ::core::ffi::c_ulong as uint32_t,
        0x6c00000 as ::core::ffi::c_ulong as uint32_t,
        0x6880000 as ::core::ffi::c_ulong as uint32_t,
        0x6e80000 as ::core::ffi::c_ulong as uint32_t,
        0x6d00000 as ::core::ffi::c_ulong as uint32_t,
        0x6980000 as ::core::ffi::c_ulong as uint32_t,
        0x6a00000 as ::core::ffi::c_ulong as uint32_t,
        0x6900000 as ::core::ffi::c_ulong as uint32_t,
        0x6f00000 as ::core::ffi::c_ulong as uint32_t,
        0x6f80000 as ::core::ffi::c_ulong as uint32_t,
        0x6e00000 as ::core::ffi::c_ulong as uint32_t,
        0x6b80000 as ::core::ffi::c_ulong as uint32_t,
        0x6b00000 as ::core::ffi::c_ulong as uint32_t,
        0x6800000 as ::core::ffi::c_ulong as uint32_t,
        0x6c80000 as ::core::ffi::c_ulong as uint32_t,
        0x6d80000 as ::core::ffi::c_ulong as uint32_t,
        0x5280000 as ::core::ffi::c_ulong as uint32_t,
        0x5400000 as ::core::ffi::c_ulong as uint32_t,
        0x5080000 as ::core::ffi::c_ulong as uint32_t,
        0x5680000 as ::core::ffi::c_ulong as uint32_t,
        0x5500000 as ::core::ffi::c_ulong as uint32_t,
        0x5180000 as ::core::ffi::c_ulong as uint32_t,
        0x5200000 as ::core::ffi::c_ulong as uint32_t,
        0x5100000 as ::core::ffi::c_ulong as uint32_t,
        0x5700000 as ::core::ffi::c_ulong as uint32_t,
        0x5780000 as ::core::ffi::c_ulong as uint32_t,
        0x5600000 as ::core::ffi::c_ulong as uint32_t,
        0x5380000 as ::core::ffi::c_ulong as uint32_t,
        0x5300000 as ::core::ffi::c_ulong as uint32_t,
        0x5000000 as ::core::ffi::c_ulong as uint32_t,
        0x5480000 as ::core::ffi::c_ulong as uint32_t,
        0x5580000 as ::core::ffi::c_ulong as uint32_t,
        0xa80000 as ::core::ffi::c_ulong as uint32_t,
        0xc00000 as ::core::ffi::c_ulong as uint32_t,
        0x880000 as ::core::ffi::c_ulong as uint32_t,
        0xe80000 as ::core::ffi::c_ulong as uint32_t,
        0xd00000 as ::core::ffi::c_ulong as uint32_t,
        0x980000 as ::core::ffi::c_ulong as uint32_t,
        0xa00000 as ::core::ffi::c_ulong as uint32_t,
        0x900000 as ::core::ffi::c_ulong as uint32_t,
        0xf00000 as ::core::ffi::c_ulong as uint32_t,
        0xf80000 as ::core::ffi::c_ulong as uint32_t,
        0xe00000 as ::core::ffi::c_ulong as uint32_t,
        0xb80000 as ::core::ffi::c_ulong as uint32_t,
        0xb00000 as ::core::ffi::c_ulong as uint32_t,
        0x800000 as ::core::ffi::c_ulong as uint32_t,
        0xc80000 as ::core::ffi::c_ulong as uint32_t,
        0xd80000 as ::core::ffi::c_ulong as uint32_t,
        0x280000 as ::core::ffi::c_ulong as uint32_t,
        0x400000 as ::core::ffi::c_ulong as uint32_t,
        0x80000 as ::core::ffi::c_ulong as uint32_t,
        0x680000 as ::core::ffi::c_ulong as uint32_t,
        0x500000 as ::core::ffi::c_ulong as uint32_t,
        0x180000 as ::core::ffi::c_ulong as uint32_t,
        0x200000 as ::core::ffi::c_ulong as uint32_t,
        0x100000 as ::core::ffi::c_ulong as uint32_t,
        0x700000 as ::core::ffi::c_ulong as uint32_t,
        0x780000 as ::core::ffi::c_ulong as uint32_t,
        0x600000 as ::core::ffi::c_ulong as uint32_t,
        0x380000 as ::core::ffi::c_ulong as uint32_t,
        0x300000 as ::core::ffi::c_ulong as uint32_t,
        0 as ::core::ffi::c_ulong as uint32_t,
        0x480000 as ::core::ffi::c_ulong as uint32_t,
        0x580000 as ::core::ffi::c_ulong as uint32_t,
        0x4280000 as ::core::ffi::c_ulong as uint32_t,
        0x4400000 as ::core::ffi::c_ulong as uint32_t,
        0x4080000 as ::core::ffi::c_ulong as uint32_t,
        0x4680000 as ::core::ffi::c_ulong as uint32_t,
        0x4500000 as ::core::ffi::c_ulong as uint32_t,
        0x4180000 as ::core::ffi::c_ulong as uint32_t,
        0x4200000 as ::core::ffi::c_ulong as uint32_t,
        0x4100000 as ::core::ffi::c_ulong as uint32_t,
        0x4700000 as ::core::ffi::c_ulong as uint32_t,
        0x4780000 as ::core::ffi::c_ulong as uint32_t,
        0x4600000 as ::core::ffi::c_ulong as uint32_t,
        0x4380000 as ::core::ffi::c_ulong as uint32_t,
        0x4300000 as ::core::ffi::c_ulong as uint32_t,
        0x4000000 as ::core::ffi::c_ulong as uint32_t,
        0x4480000 as ::core::ffi::c_ulong as uint32_t,
        0x4580000 as ::core::ffi::c_ulong as uint32_t,
        0x4a80000 as ::core::ffi::c_ulong as uint32_t,
        0x4c00000 as ::core::ffi::c_ulong as uint32_t,
        0x4880000 as ::core::ffi::c_ulong as uint32_t,
        0x4e80000 as ::core::ffi::c_ulong as uint32_t,
        0x4d00000 as ::core::ffi::c_ulong as uint32_t,
        0x4980000 as ::core::ffi::c_ulong as uint32_t,
        0x4a00000 as ::core::ffi::c_ulong as uint32_t,
        0x4900000 as ::core::ffi::c_ulong as uint32_t,
        0x4f00000 as ::core::ffi::c_ulong as uint32_t,
        0x4f80000 as ::core::ffi::c_ulong as uint32_t,
        0x4e00000 as ::core::ffi::c_ulong as uint32_t,
        0x4b80000 as ::core::ffi::c_ulong as uint32_t,
        0x4b00000 as ::core::ffi::c_ulong as uint32_t,
        0x4800000 as ::core::ffi::c_ulong as uint32_t,
        0x4c80000 as ::core::ffi::c_ulong as uint32_t,
        0x4d80000 as ::core::ffi::c_ulong as uint32_t,
        0x7a80000 as ::core::ffi::c_ulong as uint32_t,
        0x7c00000 as ::core::ffi::c_ulong as uint32_t,
        0x7880000 as ::core::ffi::c_ulong as uint32_t,
        0x7e80000 as ::core::ffi::c_ulong as uint32_t,
        0x7d00000 as ::core::ffi::c_ulong as uint32_t,
        0x7980000 as ::core::ffi::c_ulong as uint32_t,
        0x7a00000 as ::core::ffi::c_ulong as uint32_t,
        0x7900000 as ::core::ffi::c_ulong as uint32_t,
        0x7f00000 as ::core::ffi::c_ulong as uint32_t,
        0x7f80000 as ::core::ffi::c_ulong as uint32_t,
        0x7e00000 as ::core::ffi::c_ulong as uint32_t,
        0x7b80000 as ::core::ffi::c_ulong as uint32_t,
        0x7b00000 as ::core::ffi::c_ulong as uint32_t,
        0x7800000 as ::core::ffi::c_ulong as uint32_t,
        0x7c80000 as ::core::ffi::c_ulong as uint32_t,
        0x7d80000 as ::core::ffi::c_ulong as uint32_t,
        0x7280000 as ::core::ffi::c_ulong as uint32_t,
        0x7400000 as ::core::ffi::c_ulong as uint32_t,
        0x7080000 as ::core::ffi::c_ulong as uint32_t,
        0x7680000 as ::core::ffi::c_ulong as uint32_t,
        0x7500000 as ::core::ffi::c_ulong as uint32_t,
        0x7180000 as ::core::ffi::c_ulong as uint32_t,
        0x7200000 as ::core::ffi::c_ulong as uint32_t,
        0x7100000 as ::core::ffi::c_ulong as uint32_t,
        0x7700000 as ::core::ffi::c_ulong as uint32_t,
        0x7780000 as ::core::ffi::c_ulong as uint32_t,
        0x7600000 as ::core::ffi::c_ulong as uint32_t,
        0x7380000 as ::core::ffi::c_ulong as uint32_t,
        0x7300000 as ::core::ffi::c_ulong as uint32_t,
        0x7000000 as ::core::ffi::c_ulong as uint32_t,
        0x7480000 as ::core::ffi::c_ulong as uint32_t,
        0x7580000 as ::core::ffi::c_ulong as uint32_t,
        0x2280000 as ::core::ffi::c_ulong as uint32_t,
        0x2400000 as ::core::ffi::c_ulong as uint32_t,
        0x2080000 as ::core::ffi::c_ulong as uint32_t,
        0x2680000 as ::core::ffi::c_ulong as uint32_t,
        0x2500000 as ::core::ffi::c_ulong as uint32_t,
        0x2180000 as ::core::ffi::c_ulong as uint32_t,
        0x2200000 as ::core::ffi::c_ulong as uint32_t,
        0x2100000 as ::core::ffi::c_ulong as uint32_t,
        0x2700000 as ::core::ffi::c_ulong as uint32_t,
        0x2780000 as ::core::ffi::c_ulong as uint32_t,
        0x2600000 as ::core::ffi::c_ulong as uint32_t,
        0x2380000 as ::core::ffi::c_ulong as uint32_t,
        0x2300000 as ::core::ffi::c_ulong as uint32_t,
        0x2000000 as ::core::ffi::c_ulong as uint32_t,
        0x2480000 as ::core::ffi::c_ulong as uint32_t,
        0x2580000 as ::core::ffi::c_ulong as uint32_t,
        0x3280000 as ::core::ffi::c_ulong as uint32_t,
        0x3400000 as ::core::ffi::c_ulong as uint32_t,
        0x3080000 as ::core::ffi::c_ulong as uint32_t,
        0x3680000 as ::core::ffi::c_ulong as uint32_t,
        0x3500000 as ::core::ffi::c_ulong as uint32_t,
        0x3180000 as ::core::ffi::c_ulong as uint32_t,
        0x3200000 as ::core::ffi::c_ulong as uint32_t,
        0x3100000 as ::core::ffi::c_ulong as uint32_t,
        0x3700000 as ::core::ffi::c_ulong as uint32_t,
        0x3780000 as ::core::ffi::c_ulong as uint32_t,
        0x3600000 as ::core::ffi::c_ulong as uint32_t,
        0x3380000 as ::core::ffi::c_ulong as uint32_t,
        0x3300000 as ::core::ffi::c_ulong as uint32_t,
        0x3000000 as ::core::ffi::c_ulong as uint32_t,
        0x3480000 as ::core::ffi::c_ulong as uint32_t,
        0x3580000 as ::core::ffi::c_ulong as uint32_t,
        0x6280000 as ::core::ffi::c_ulong as uint32_t,
        0x6400000 as ::core::ffi::c_ulong as uint32_t,
        0x6080000 as ::core::ffi::c_ulong as uint32_t,
        0x6680000 as ::core::ffi::c_ulong as uint32_t,
        0x6500000 as ::core::ffi::c_ulong as uint32_t,
        0x6180000 as ::core::ffi::c_ulong as uint32_t,
        0x6200000 as ::core::ffi::c_ulong as uint32_t,
        0x6100000 as ::core::ffi::c_ulong as uint32_t,
        0x6700000 as ::core::ffi::c_ulong as uint32_t,
        0x6780000 as ::core::ffi::c_ulong as uint32_t,
        0x6600000 as ::core::ffi::c_ulong as uint32_t,
        0x6380000 as ::core::ffi::c_ulong as uint32_t,
        0x6300000 as ::core::ffi::c_ulong as uint32_t,
        0x6000000 as ::core::ffi::c_ulong as uint32_t,
        0x6480000 as ::core::ffi::c_ulong as uint32_t,
        0x6580000 as ::core::ffi::c_ulong as uint32_t,
        0x5a80000 as ::core::ffi::c_ulong as uint32_t,
        0x5c00000 as ::core::ffi::c_ulong as uint32_t,
        0x5880000 as ::core::ffi::c_ulong as uint32_t,
        0x5e80000 as ::core::ffi::c_ulong as uint32_t,
        0x5d00000 as ::core::ffi::c_ulong as uint32_t,
        0x5980000 as ::core::ffi::c_ulong as uint32_t,
        0x5a00000 as ::core::ffi::c_ulong as uint32_t,
        0x5900000 as ::core::ffi::c_ulong as uint32_t,
        0x5f00000 as ::core::ffi::c_ulong as uint32_t,
        0x5f80000 as ::core::ffi::c_ulong as uint32_t,
        0x5e00000 as ::core::ffi::c_ulong as uint32_t,
        0x5b80000 as ::core::ffi::c_ulong as uint32_t,
        0x5b00000 as ::core::ffi::c_ulong as uint32_t,
        0x5800000 as ::core::ffi::c_ulong as uint32_t,
        0x5c80000 as ::core::ffi::c_ulong as uint32_t,
        0x5d80000 as ::core::ffi::c_ulong as uint32_t,
        0x1280000 as ::core::ffi::c_ulong as uint32_t,
        0x1400000 as ::core::ffi::c_ulong as uint32_t,
        0x1080000 as ::core::ffi::c_ulong as uint32_t,
        0x1680000 as ::core::ffi::c_ulong as uint32_t,
        0x1500000 as ::core::ffi::c_ulong as uint32_t,
        0x1180000 as ::core::ffi::c_ulong as uint32_t,
        0x1200000 as ::core::ffi::c_ulong as uint32_t,
        0x1100000 as ::core::ffi::c_ulong as uint32_t,
        0x1700000 as ::core::ffi::c_ulong as uint32_t,
        0x1780000 as ::core::ffi::c_ulong as uint32_t,
        0x1600000 as ::core::ffi::c_ulong as uint32_t,
        0x1380000 as ::core::ffi::c_ulong as uint32_t,
        0x1300000 as ::core::ffi::c_ulong as uint32_t,
        0x1000000 as ::core::ffi::c_ulong as uint32_t,
        0x1480000 as ::core::ffi::c_ulong as uint32_t,
        0x1580000 as ::core::ffi::c_ulong as uint32_t,
        0x2a80000 as ::core::ffi::c_ulong as uint32_t,
        0x2c00000 as ::core::ffi::c_ulong as uint32_t,
        0x2880000 as ::core::ffi::c_ulong as uint32_t,
        0x2e80000 as ::core::ffi::c_ulong as uint32_t,
        0x2d00000 as ::core::ffi::c_ulong as uint32_t,
        0x2980000 as ::core::ffi::c_ulong as uint32_t,
        0x2a00000 as ::core::ffi::c_ulong as uint32_t,
        0x2900000 as ::core::ffi::c_ulong as uint32_t,
        0x2f00000 as ::core::ffi::c_ulong as uint32_t,
        0x2f80000 as ::core::ffi::c_ulong as uint32_t,
        0x2e00000 as ::core::ffi::c_ulong as uint32_t,
        0x2b80000 as ::core::ffi::c_ulong as uint32_t,
        0x2b00000 as ::core::ffi::c_ulong as uint32_t,
        0x2800000 as ::core::ffi::c_ulong as uint32_t,
        0x2c80000 as ::core::ffi::c_ulong as uint32_t,
        0x2d80000 as ::core::ffi::c_ulong as uint32_t,
        0x1a80000 as ::core::ffi::c_ulong as uint32_t,
        0x1c00000 as ::core::ffi::c_ulong as uint32_t,
        0x1880000 as ::core::ffi::c_ulong as uint32_t,
        0x1e80000 as ::core::ffi::c_ulong as uint32_t,
        0x1d00000 as ::core::ffi::c_ulong as uint32_t,
        0x1980000 as ::core::ffi::c_ulong as uint32_t,
        0x1a00000 as ::core::ffi::c_ulong as uint32_t,
        0x1900000 as ::core::ffi::c_ulong as uint32_t,
        0x1f00000 as ::core::ffi::c_ulong as uint32_t,
        0x1f80000 as ::core::ffi::c_ulong as uint32_t,
        0x1e00000 as ::core::ffi::c_ulong as uint32_t,
        0x1b80000 as ::core::ffi::c_ulong as uint32_t,
        0x1b00000 as ::core::ffi::c_ulong as uint32_t,
        0x1800000 as ::core::ffi::c_ulong as uint32_t,
        0x1c80000 as ::core::ffi::c_ulong as uint32_t,
        0x1d80000 as ::core::ffi::c_ulong as uint32_t,
    ],
    [
        0x30000002 as ::core::ffi::c_ulong as uint32_t,
        0x60000002 as ::core::ffi::c_ulong as uint32_t,
        0x38000002 as ::core::ffi::c_ulong as uint32_t,
        0x8000002 as ::core::ffi::c_ulong as uint32_t,
        0x28000002 as ::core::ffi::c_ulong as uint32_t,
        0x78000002 as ::core::ffi::c_ulong as uint32_t,
        0x68000002 as ::core::ffi::c_ulong as uint32_t,
        0x40000002 as ::core::ffi::c_ulong as uint32_t,
        0x20000002 as ::core::ffi::c_ulong as uint32_t,
        0x50000002 as ::core::ffi::c_ulong as uint32_t,
        0x48000002 as ::core::ffi::c_ulong as uint32_t,
        0x70000002 as ::core::ffi::c_ulong as uint32_t,
        0x2 as ::core::ffi::c_ulong as uint32_t,
        0x18000002 as ::core::ffi::c_ulong as uint32_t,
        0x58000002 as ::core::ffi::c_ulong as uint32_t,
        0x10000002 as ::core::ffi::c_ulong as uint32_t,
        0xb0000005 as ::core::ffi::c_ulong as uint32_t,
        0xe0000005 as ::core::ffi::c_ulong as uint32_t,
        0xb8000005 as ::core::ffi::c_ulong as uint32_t,
        0x88000005 as ::core::ffi::c_ulong as uint32_t,
        0xa8000005 as ::core::ffi::c_ulong as uint32_t,
        0xf8000005 as ::core::ffi::c_ulong as uint32_t,
        0xe8000005 as ::core::ffi::c_ulong as uint32_t,
        0xc0000005 as ::core::ffi::c_ulong as uint32_t,
        0xa0000005 as ::core::ffi::c_ulong as uint32_t,
        0xd0000005 as ::core::ffi::c_ulong as uint32_t,
        0xc8000005 as ::core::ffi::c_ulong as uint32_t,
        0xf0000005 as ::core::ffi::c_ulong as uint32_t,
        0x80000005 as ::core::ffi::c_ulong as uint32_t,
        0x98000005 as ::core::ffi::c_ulong as uint32_t,
        0xd8000005 as ::core::ffi::c_ulong as uint32_t,
        0x90000005 as ::core::ffi::c_ulong as uint32_t,
        0x30000005 as ::core::ffi::c_ulong as uint32_t,
        0x60000005 as ::core::ffi::c_ulong as uint32_t,
        0x38000005 as ::core::ffi::c_ulong as uint32_t,
        0x8000005 as ::core::ffi::c_ulong as uint32_t,
        0x28000005 as ::core::ffi::c_ulong as uint32_t,
        0x78000005 as ::core::ffi::c_ulong as uint32_t,
        0x68000005 as ::core::ffi::c_ulong as uint32_t,
        0x40000005 as ::core::ffi::c_ulong as uint32_t,
        0x20000005 as ::core::ffi::c_ulong as uint32_t,
        0x50000005 as ::core::ffi::c_ulong as uint32_t,
        0x48000005 as ::core::ffi::c_ulong as uint32_t,
        0x70000005 as ::core::ffi::c_ulong as uint32_t,
        0x5 as ::core::ffi::c_ulong as uint32_t,
        0x18000005 as ::core::ffi::c_ulong as uint32_t,
        0x58000005 as ::core::ffi::c_ulong as uint32_t,
        0x10000005 as ::core::ffi::c_ulong as uint32_t,
        0x30000000 as ::core::ffi::c_ulong as uint32_t,
        0x60000000 as ::core::ffi::c_ulong as uint32_t,
        0x38000000 as ::core::ffi::c_ulong as uint32_t,
        0x8000000 as ::core::ffi::c_ulong as uint32_t,
        0x28000000 as ::core::ffi::c_ulong as uint32_t,
        0x78000000 as ::core::ffi::c_ulong as uint32_t,
        0x68000000 as ::core::ffi::c_ulong as uint32_t,
        0x40000000 as ::core::ffi::c_ulong as uint32_t,
        0x20000000 as ::core::ffi::c_ulong as uint32_t,
        0x50000000 as ::core::ffi::c_ulong as uint32_t,
        0x48000000 as ::core::ffi::c_ulong as uint32_t,
        0x70000000 as ::core::ffi::c_ulong as uint32_t,
        0 as ::core::ffi::c_ulong as uint32_t,
        0x18000000 as ::core::ffi::c_ulong as uint32_t,
        0x58000000 as ::core::ffi::c_ulong as uint32_t,
        0x10000000 as ::core::ffi::c_ulong as uint32_t,
        0xb0000003 as ::core::ffi::c_ulong as uint32_t,
        0xe0000003 as ::core::ffi::c_ulong as uint32_t,
        0xb8000003 as ::core::ffi::c_ulong as uint32_t,
        0x88000003 as ::core::ffi::c_ulong as uint32_t,
        0xa8000003 as ::core::ffi::c_ulong as uint32_t,
        0xf8000003 as ::core::ffi::c_ulong as uint32_t,
        0xe8000003 as ::core::ffi::c_ulong as uint32_t,
        0xc0000003 as ::core::ffi::c_ulong as uint32_t,
        0xa0000003 as ::core::ffi::c_ulong as uint32_t,
        0xd0000003 as ::core::ffi::c_ulong as uint32_t,
        0xc8000003 as ::core::ffi::c_ulong as uint32_t,
        0xf0000003 as ::core::ffi::c_ulong as uint32_t,
        0x80000003 as ::core::ffi::c_ulong as uint32_t,
        0x98000003 as ::core::ffi::c_ulong as uint32_t,
        0xd8000003 as ::core::ffi::c_ulong as uint32_t,
        0x90000003 as ::core::ffi::c_ulong as uint32_t,
        0x30000001 as ::core::ffi::c_ulong as uint32_t,
        0x60000001 as ::core::ffi::c_ulong as uint32_t,
        0x38000001 as ::core::ffi::c_ulong as uint32_t,
        0x8000001 as ::core::ffi::c_ulong as uint32_t,
        0x28000001 as ::core::ffi::c_ulong as uint32_t,
        0x78000001 as ::core::ffi::c_ulong as uint32_t,
        0x68000001 as ::core::ffi::c_ulong as uint32_t,
        0x40000001 as ::core::ffi::c_ulong as uint32_t,
        0x20000001 as ::core::ffi::c_ulong as uint32_t,
        0x50000001 as ::core::ffi::c_ulong as uint32_t,
        0x48000001 as ::core::ffi::c_ulong as uint32_t,
        0x70000001 as ::core::ffi::c_ulong as uint32_t,
        0x1 as ::core::ffi::c_ulong as uint32_t,
        0x18000001 as ::core::ffi::c_ulong as uint32_t,
        0x58000001 as ::core::ffi::c_ulong as uint32_t,
        0x10000001 as ::core::ffi::c_ulong as uint32_t,
        0xb0000000 as ::core::ffi::c_ulong as uint32_t,
        0xe0000000 as ::core::ffi::c_ulong as uint32_t,
        0xb8000000 as ::core::ffi::c_ulong as uint32_t,
        0x88000000 as ::core::ffi::c_ulong as uint32_t,
        0xa8000000 as ::core::ffi::c_ulong as uint32_t,
        0xf8000000 as ::core::ffi::c_ulong as uint32_t,
        0xe8000000 as ::core::ffi::c_ulong as uint32_t,
        0xc0000000 as ::core::ffi::c_ulong as uint32_t,
        0xa0000000 as ::core::ffi::c_ulong as uint32_t,
        0xd0000000 as ::core::ffi::c_ulong as uint32_t,
        0xc8000000 as ::core::ffi::c_ulong as uint32_t,
        0xf0000000 as ::core::ffi::c_ulong as uint32_t,
        0x80000000 as ::core::ffi::c_ulong as uint32_t,
        0x98000000 as ::core::ffi::c_ulong as uint32_t,
        0xd8000000 as ::core::ffi::c_ulong as uint32_t,
        0x90000000 as ::core::ffi::c_ulong as uint32_t,
        0xb0000006 as ::core::ffi::c_ulong as uint32_t,
        0xe0000006 as ::core::ffi::c_ulong as uint32_t,
        0xb8000006 as ::core::ffi::c_ulong as uint32_t,
        0x88000006 as ::core::ffi::c_ulong as uint32_t,
        0xa8000006 as ::core::ffi::c_ulong as uint32_t,
        0xf8000006 as ::core::ffi::c_ulong as uint32_t,
        0xe8000006 as ::core::ffi::c_ulong as uint32_t,
        0xc0000006 as ::core::ffi::c_ulong as uint32_t,
        0xa0000006 as ::core::ffi::c_ulong as uint32_t,
        0xd0000006 as ::core::ffi::c_ulong as uint32_t,
        0xc8000006 as ::core::ffi::c_ulong as uint32_t,
        0xf0000006 as ::core::ffi::c_ulong as uint32_t,
        0x80000006 as ::core::ffi::c_ulong as uint32_t,
        0x98000006 as ::core::ffi::c_ulong as uint32_t,
        0xd8000006 as ::core::ffi::c_ulong as uint32_t,
        0x90000006 as ::core::ffi::c_ulong as uint32_t,
        0xb0000001 as ::core::ffi::c_ulong as uint32_t,
        0xe0000001 as ::core::ffi::c_ulong as uint32_t,
        0xb8000001 as ::core::ffi::c_ulong as uint32_t,
        0x88000001 as ::core::ffi::c_ulong as uint32_t,
        0xa8000001 as ::core::ffi::c_ulong as uint32_t,
        0xf8000001 as ::core::ffi::c_ulong as uint32_t,
        0xe8000001 as ::core::ffi::c_ulong as uint32_t,
        0xc0000001 as ::core::ffi::c_ulong as uint32_t,
        0xa0000001 as ::core::ffi::c_ulong as uint32_t,
        0xd0000001 as ::core::ffi::c_ulong as uint32_t,
        0xc8000001 as ::core::ffi::c_ulong as uint32_t,
        0xf0000001 as ::core::ffi::c_ulong as uint32_t,
        0x80000001 as ::core::ffi::c_ulong as uint32_t,
        0x98000001 as ::core::ffi::c_ulong as uint32_t,
        0xd8000001 as ::core::ffi::c_ulong as uint32_t,
        0x90000001 as ::core::ffi::c_ulong as uint32_t,
        0x30000003 as ::core::ffi::c_ulong as uint32_t,
        0x60000003 as ::core::ffi::c_ulong as uint32_t,
        0x38000003 as ::core::ffi::c_ulong as uint32_t,
        0x8000003 as ::core::ffi::c_ulong as uint32_t,
        0x28000003 as ::core::ffi::c_ulong as uint32_t,
        0x78000003 as ::core::ffi::c_ulong as uint32_t,
        0x68000003 as ::core::ffi::c_ulong as uint32_t,
        0x40000003 as ::core::ffi::c_ulong as uint32_t,
        0x20000003 as ::core::ffi::c_ulong as uint32_t,
        0x50000003 as ::core::ffi::c_ulong as uint32_t,
        0x48000003 as ::core::ffi::c_ulong as uint32_t,
        0x70000003 as ::core::ffi::c_ulong as uint32_t,
        0x3 as ::core::ffi::c_ulong as uint32_t,
        0x18000003 as ::core::ffi::c_ulong as uint32_t,
        0x58000003 as ::core::ffi::c_ulong as uint32_t,
        0x10000003 as ::core::ffi::c_ulong as uint32_t,
        0x30000004 as ::core::ffi::c_ulong as uint32_t,
        0x60000004 as ::core::ffi::c_ulong as uint32_t,
        0x38000004 as ::core::ffi::c_ulong as uint32_t,
        0x8000004 as ::core::ffi::c_ulong as uint32_t,
        0x28000004 as ::core::ffi::c_ulong as uint32_t,
        0x78000004 as ::core::ffi::c_ulong as uint32_t,
        0x68000004 as ::core::ffi::c_ulong as uint32_t,
        0x40000004 as ::core::ffi::c_ulong as uint32_t,
        0x20000004 as ::core::ffi::c_ulong as uint32_t,
        0x50000004 as ::core::ffi::c_ulong as uint32_t,
        0x48000004 as ::core::ffi::c_ulong as uint32_t,
        0x70000004 as ::core::ffi::c_ulong as uint32_t,
        0x4 as ::core::ffi::c_ulong as uint32_t,
        0x18000004 as ::core::ffi::c_ulong as uint32_t,
        0x58000004 as ::core::ffi::c_ulong as uint32_t,
        0x10000004 as ::core::ffi::c_ulong as uint32_t,
        0xb0000002 as ::core::ffi::c_ulong as uint32_t,
        0xe0000002 as ::core::ffi::c_ulong as uint32_t,
        0xb8000002 as ::core::ffi::c_ulong as uint32_t,
        0x88000002 as ::core::ffi::c_ulong as uint32_t,
        0xa8000002 as ::core::ffi::c_ulong as uint32_t,
        0xf8000002 as ::core::ffi::c_ulong as uint32_t,
        0xe8000002 as ::core::ffi::c_ulong as uint32_t,
        0xc0000002 as ::core::ffi::c_ulong as uint32_t,
        0xa0000002 as ::core::ffi::c_ulong as uint32_t,
        0xd0000002 as ::core::ffi::c_ulong as uint32_t,
        0xc8000002 as ::core::ffi::c_ulong as uint32_t,
        0xf0000002 as ::core::ffi::c_ulong as uint32_t,
        0x80000002 as ::core::ffi::c_ulong as uint32_t,
        0x98000002 as ::core::ffi::c_ulong as uint32_t,
        0xd8000002 as ::core::ffi::c_ulong as uint32_t,
        0x90000002 as ::core::ffi::c_ulong as uint32_t,
        0xb0000004 as ::core::ffi::c_ulong as uint32_t,
        0xe0000004 as ::core::ffi::c_ulong as uint32_t,
        0xb8000004 as ::core::ffi::c_ulong as uint32_t,
        0x88000004 as ::core::ffi::c_ulong as uint32_t,
        0xa8000004 as ::core::ffi::c_ulong as uint32_t,
        0xf8000004 as ::core::ffi::c_ulong as uint32_t,
        0xe8000004 as ::core::ffi::c_ulong as uint32_t,
        0xc0000004 as ::core::ffi::c_ulong as uint32_t,
        0xa0000004 as ::core::ffi::c_ulong as uint32_t,
        0xd0000004 as ::core::ffi::c_ulong as uint32_t,
        0xc8000004 as ::core::ffi::c_ulong as uint32_t,
        0xf0000004 as ::core::ffi::c_ulong as uint32_t,
        0x80000004 as ::core::ffi::c_ulong as uint32_t,
        0x98000004 as ::core::ffi::c_ulong as uint32_t,
        0xd8000004 as ::core::ffi::c_ulong as uint32_t,
        0x90000004 as ::core::ffi::c_ulong as uint32_t,
        0x30000006 as ::core::ffi::c_ulong as uint32_t,
        0x60000006 as ::core::ffi::c_ulong as uint32_t,
        0x38000006 as ::core::ffi::c_ulong as uint32_t,
        0x8000006 as ::core::ffi::c_ulong as uint32_t,
        0x28000006 as ::core::ffi::c_ulong as uint32_t,
        0x78000006 as ::core::ffi::c_ulong as uint32_t,
        0x68000006 as ::core::ffi::c_ulong as uint32_t,
        0x40000006 as ::core::ffi::c_ulong as uint32_t,
        0x20000006 as ::core::ffi::c_ulong as uint32_t,
        0x50000006 as ::core::ffi::c_ulong as uint32_t,
        0x48000006 as ::core::ffi::c_ulong as uint32_t,
        0x70000006 as ::core::ffi::c_ulong as uint32_t,
        0x6 as ::core::ffi::c_ulong as uint32_t,
        0x18000006 as ::core::ffi::c_ulong as uint32_t,
        0x58000006 as ::core::ffi::c_ulong as uint32_t,
        0x10000006 as ::core::ffi::c_ulong as uint32_t,
        0xb0000007 as ::core::ffi::c_ulong as uint32_t,
        0xe0000007 as ::core::ffi::c_ulong as uint32_t,
        0xb8000007 as ::core::ffi::c_ulong as uint32_t,
        0x88000007 as ::core::ffi::c_ulong as uint32_t,
        0xa8000007 as ::core::ffi::c_ulong as uint32_t,
        0xf8000007 as ::core::ffi::c_ulong as uint32_t,
        0xe8000007 as ::core::ffi::c_ulong as uint32_t,
        0xc0000007 as ::core::ffi::c_ulong as uint32_t,
        0xa0000007 as ::core::ffi::c_ulong as uint32_t,
        0xd0000007 as ::core::ffi::c_ulong as uint32_t,
        0xc8000007 as ::core::ffi::c_ulong as uint32_t,
        0xf0000007 as ::core::ffi::c_ulong as uint32_t,
        0x80000007 as ::core::ffi::c_ulong as uint32_t,
        0x98000007 as ::core::ffi::c_ulong as uint32_t,
        0xd8000007 as ::core::ffi::c_ulong as uint32_t,
        0x90000007 as ::core::ffi::c_ulong as uint32_t,
        0x30000007 as ::core::ffi::c_ulong as uint32_t,
        0x60000007 as ::core::ffi::c_ulong as uint32_t,
        0x38000007 as ::core::ffi::c_ulong as uint32_t,
        0x8000007 as ::core::ffi::c_ulong as uint32_t,
        0x28000007 as ::core::ffi::c_ulong as uint32_t,
        0x78000007 as ::core::ffi::c_ulong as uint32_t,
        0x68000007 as ::core::ffi::c_ulong as uint32_t,
        0x40000007 as ::core::ffi::c_ulong as uint32_t,
        0x20000007 as ::core::ffi::c_ulong as uint32_t,
        0x50000007 as ::core::ffi::c_ulong as uint32_t,
        0x48000007 as ::core::ffi::c_ulong as uint32_t,
        0x70000007 as ::core::ffi::c_ulong as uint32_t,
        0x7 as ::core::ffi::c_ulong as uint32_t,
        0x18000007 as ::core::ffi::c_ulong as uint32_t,
        0x58000007 as ::core::ffi::c_ulong as uint32_t,
        0x10000007 as ::core::ffi::c_ulong as uint32_t,
    ],
    [
        0xe8 as ::core::ffi::c_ulong as uint32_t,
        0xd8 as ::core::ffi::c_ulong as uint32_t,
        0xa0 as ::core::ffi::c_ulong as uint32_t,
        0x88 as ::core::ffi::c_ulong as uint32_t,
        0x98 as ::core::ffi::c_ulong as uint32_t,
        0xf8 as ::core::ffi::c_ulong as uint32_t,
        0xa8 as ::core::ffi::c_ulong as uint32_t,
        0xc8 as ::core::ffi::c_ulong as uint32_t,
        0x80 as ::core::ffi::c_ulong as uint32_t,
        0xd0 as ::core::ffi::c_ulong as uint32_t,
        0xf0 as ::core::ffi::c_ulong as uint32_t,
        0xb8 as ::core::ffi::c_ulong as uint32_t,
        0xb0 as ::core::ffi::c_ulong as uint32_t,
        0xc0 as ::core::ffi::c_ulong as uint32_t,
        0x90 as ::core::ffi::c_ulong as uint32_t,
        0xe0 as ::core::ffi::c_ulong as uint32_t,
        0x7e8 as ::core::ffi::c_ulong as uint32_t,
        0x7d8 as ::core::ffi::c_ulong as uint32_t,
        0x7a0 as ::core::ffi::c_ulong as uint32_t,
        0x788 as ::core::ffi::c_ulong as uint32_t,
        0x798 as ::core::ffi::c_ulong as uint32_t,
        0x7f8 as ::core::ffi::c_ulong as uint32_t,
        0x7a8 as ::core::ffi::c_ulong as uint32_t,
        0x7c8 as ::core::ffi::c_ulong as uint32_t,
        0x780 as ::core::ffi::c_ulong as uint32_t,
        0x7d0 as ::core::ffi::c_ulong as uint32_t,
        0x7f0 as ::core::ffi::c_ulong as uint32_t,
        0x7b8 as ::core::ffi::c_ulong as uint32_t,
        0x7b0 as ::core::ffi::c_ulong as uint32_t,
        0x7c0 as ::core::ffi::c_ulong as uint32_t,
        0x790 as ::core::ffi::c_ulong as uint32_t,
        0x7e0 as ::core::ffi::c_ulong as uint32_t,
        0x6e8 as ::core::ffi::c_ulong as uint32_t,
        0x6d8 as ::core::ffi::c_ulong as uint32_t,
        0x6a0 as ::core::ffi::c_ulong as uint32_t,
        0x688 as ::core::ffi::c_ulong as uint32_t,
        0x698 as ::core::ffi::c_ulong as uint32_t,
        0x6f8 as ::core::ffi::c_ulong as uint32_t,
        0x6a8 as ::core::ffi::c_ulong as uint32_t,
        0x6c8 as ::core::ffi::c_ulong as uint32_t,
        0x680 as ::core::ffi::c_ulong as uint32_t,
        0x6d0 as ::core::ffi::c_ulong as uint32_t,
        0x6f0 as ::core::ffi::c_ulong as uint32_t,
        0x6b8 as ::core::ffi::c_ulong as uint32_t,
        0x6b0 as ::core::ffi::c_ulong as uint32_t,
        0x6c0 as ::core::ffi::c_ulong as uint32_t,
        0x690 as ::core::ffi::c_ulong as uint32_t,
        0x6e0 as ::core::ffi::c_ulong as uint32_t,
        0x68 as ::core::ffi::c_ulong as uint32_t,
        0x58 as ::core::ffi::c_ulong as uint32_t,
        0x20 as ::core::ffi::c_ulong as uint32_t,
        0x8 as ::core::ffi::c_ulong as uint32_t,
        0x18 as ::core::ffi::c_ulong as uint32_t,
        0x78 as ::core::ffi::c_ulong as uint32_t,
        0x28 as ::core::ffi::c_ulong as uint32_t,
        0x48 as ::core::ffi::c_ulong as uint32_t,
        0 as ::core::ffi::c_ulong as uint32_t,
        0x50 as ::core::ffi::c_ulong as uint32_t,
        0x70 as ::core::ffi::c_ulong as uint32_t,
        0x38 as ::core::ffi::c_ulong as uint32_t,
        0x30 as ::core::ffi::c_ulong as uint32_t,
        0x40 as ::core::ffi::c_ulong as uint32_t,
        0x10 as ::core::ffi::c_ulong as uint32_t,
        0x60 as ::core::ffi::c_ulong as uint32_t,
        0x2e8 as ::core::ffi::c_ulong as uint32_t,
        0x2d8 as ::core::ffi::c_ulong as uint32_t,
        0x2a0 as ::core::ffi::c_ulong as uint32_t,
        0x288 as ::core::ffi::c_ulong as uint32_t,
        0x298 as ::core::ffi::c_ulong as uint32_t,
        0x2f8 as ::core::ffi::c_ulong as uint32_t,
        0x2a8 as ::core::ffi::c_ulong as uint32_t,
        0x2c8 as ::core::ffi::c_ulong as uint32_t,
        0x280 as ::core::ffi::c_ulong as uint32_t,
        0x2d0 as ::core::ffi::c_ulong as uint32_t,
        0x2f0 as ::core::ffi::c_ulong as uint32_t,
        0x2b8 as ::core::ffi::c_ulong as uint32_t,
        0x2b0 as ::core::ffi::c_ulong as uint32_t,
        0x2c0 as ::core::ffi::c_ulong as uint32_t,
        0x290 as ::core::ffi::c_ulong as uint32_t,
        0x2e0 as ::core::ffi::c_ulong as uint32_t,
        0x3e8 as ::core::ffi::c_ulong as uint32_t,
        0x3d8 as ::core::ffi::c_ulong as uint32_t,
        0x3a0 as ::core::ffi::c_ulong as uint32_t,
        0x388 as ::core::ffi::c_ulong as uint32_t,
        0x398 as ::core::ffi::c_ulong as uint32_t,
        0x3f8 as ::core::ffi::c_ulong as uint32_t,
        0x3a8 as ::core::ffi::c_ulong as uint32_t,
        0x3c8 as ::core::ffi::c_ulong as uint32_t,
        0x380 as ::core::ffi::c_ulong as uint32_t,
        0x3d0 as ::core::ffi::c_ulong as uint32_t,
        0x3f0 as ::core::ffi::c_ulong as uint32_t,
        0x3b8 as ::core::ffi::c_ulong as uint32_t,
        0x3b0 as ::core::ffi::c_ulong as uint32_t,
        0x3c0 as ::core::ffi::c_ulong as uint32_t,
        0x390 as ::core::ffi::c_ulong as uint32_t,
        0x3e0 as ::core::ffi::c_ulong as uint32_t,
        0x568 as ::core::ffi::c_ulong as uint32_t,
        0x558 as ::core::ffi::c_ulong as uint32_t,
        0x520 as ::core::ffi::c_ulong as uint32_t,
        0x508 as ::core::ffi::c_ulong as uint32_t,
        0x518 as ::core::ffi::c_ulong as uint32_t,
        0x578 as ::core::ffi::c_ulong as uint32_t,
        0x528 as ::core::ffi::c_ulong as uint32_t,
        0x548 as ::core::ffi::c_ulong as uint32_t,
        0x500 as ::core::ffi::c_ulong as uint32_t,
        0x550 as ::core::ffi::c_ulong as uint32_t,
        0x570 as ::core::ffi::c_ulong as uint32_t,
        0x538 as ::core::ffi::c_ulong as uint32_t,
        0x530 as ::core::ffi::c_ulong as uint32_t,
        0x540 as ::core::ffi::c_ulong as uint32_t,
        0x510 as ::core::ffi::c_ulong as uint32_t,
        0x560 as ::core::ffi::c_ulong as uint32_t,
        0x268 as ::core::ffi::c_ulong as uint32_t,
        0x258 as ::core::ffi::c_ulong as uint32_t,
        0x220 as ::core::ffi::c_ulong as uint32_t,
        0x208 as ::core::ffi::c_ulong as uint32_t,
        0x218 as ::core::ffi::c_ulong as uint32_t,
        0x278 as ::core::ffi::c_ulong as uint32_t,
        0x228 as ::core::ffi::c_ulong as uint32_t,
        0x248 as ::core::ffi::c_ulong as uint32_t,
        0x200 as ::core::ffi::c_ulong as uint32_t,
        0x250 as ::core::ffi::c_ulong as uint32_t,
        0x270 as ::core::ffi::c_ulong as uint32_t,
        0x238 as ::core::ffi::c_ulong as uint32_t,
        0x230 as ::core::ffi::c_ulong as uint32_t,
        0x240 as ::core::ffi::c_ulong as uint32_t,
        0x210 as ::core::ffi::c_ulong as uint32_t,
        0x260 as ::core::ffi::c_ulong as uint32_t,
        0x4e8 as ::core::ffi::c_ulong as uint32_t,
        0x4d8 as ::core::ffi::c_ulong as uint32_t,
        0x4a0 as ::core::ffi::c_ulong as uint32_t,
        0x488 as ::core::ffi::c_ulong as uint32_t,
        0x498 as ::core::ffi::c_ulong as uint32_t,
        0x4f8 as ::core::ffi::c_ulong as uint32_t,
        0x4a8 as ::core::ffi::c_ulong as uint32_t,
        0x4c8 as ::core::ffi::c_ulong as uint32_t,
        0x480 as ::core::ffi::c_ulong as uint32_t,
        0x4d0 as ::core::ffi::c_ulong as uint32_t,
        0x4f0 as ::core::ffi::c_ulong as uint32_t,
        0x4b8 as ::core::ffi::c_ulong as uint32_t,
        0x4b0 as ::core::ffi::c_ulong as uint32_t,
        0x4c0 as ::core::ffi::c_ulong as uint32_t,
        0x490 as ::core::ffi::c_ulong as uint32_t,
        0x4e0 as ::core::ffi::c_ulong as uint32_t,
        0x168 as ::core::ffi::c_ulong as uint32_t,
        0x158 as ::core::ffi::c_ulong as uint32_t,
        0x120 as ::core::ffi::c_ulong as uint32_t,
        0x108 as ::core::ffi::c_ulong as uint32_t,
        0x118 as ::core::ffi::c_ulong as uint32_t,
        0x178 as ::core::ffi::c_ulong as uint32_t,
        0x128 as ::core::ffi::c_ulong as uint32_t,
        0x148 as ::core::ffi::c_ulong as uint32_t,
        0x100 as ::core::ffi::c_ulong as uint32_t,
        0x150 as ::core::ffi::c_ulong as uint32_t,
        0x170 as ::core::ffi::c_ulong as uint32_t,
        0x138 as ::core::ffi::c_ulong as uint32_t,
        0x130 as ::core::ffi::c_ulong as uint32_t,
        0x140 as ::core::ffi::c_ulong as uint32_t,
        0x110 as ::core::ffi::c_ulong as uint32_t,
        0x160 as ::core::ffi::c_ulong as uint32_t,
        0x1e8 as ::core::ffi::c_ulong as uint32_t,
        0x1d8 as ::core::ffi::c_ulong as uint32_t,
        0x1a0 as ::core::ffi::c_ulong as uint32_t,
        0x188 as ::core::ffi::c_ulong as uint32_t,
        0x198 as ::core::ffi::c_ulong as uint32_t,
        0x1f8 as ::core::ffi::c_ulong as uint32_t,
        0x1a8 as ::core::ffi::c_ulong as uint32_t,
        0x1c8 as ::core::ffi::c_ulong as uint32_t,
        0x180 as ::core::ffi::c_ulong as uint32_t,
        0x1d0 as ::core::ffi::c_ulong as uint32_t,
        0x1f0 as ::core::ffi::c_ulong as uint32_t,
        0x1b8 as ::core::ffi::c_ulong as uint32_t,
        0x1b0 as ::core::ffi::c_ulong as uint32_t,
        0x1c0 as ::core::ffi::c_ulong as uint32_t,
        0x190 as ::core::ffi::c_ulong as uint32_t,
        0x1e0 as ::core::ffi::c_ulong as uint32_t,
        0x768 as ::core::ffi::c_ulong as uint32_t,
        0x758 as ::core::ffi::c_ulong as uint32_t,
        0x720 as ::core::ffi::c_ulong as uint32_t,
        0x708 as ::core::ffi::c_ulong as uint32_t,
        0x718 as ::core::ffi::c_ulong as uint32_t,
        0x778 as ::core::ffi::c_ulong as uint32_t,
        0x728 as ::core::ffi::c_ulong as uint32_t,
        0x748 as ::core::ffi::c_ulong as uint32_t,
        0x700 as ::core::ffi::c_ulong as uint32_t,
        0x750 as ::core::ffi::c_ulong as uint32_t,
        0x770 as ::core::ffi::c_ulong as uint32_t,
        0x738 as ::core::ffi::c_ulong as uint32_t,
        0x730 as ::core::ffi::c_ulong as uint32_t,
        0x740 as ::core::ffi::c_ulong as uint32_t,
        0x710 as ::core::ffi::c_ulong as uint32_t,
        0x760 as ::core::ffi::c_ulong as uint32_t,
        0x368 as ::core::ffi::c_ulong as uint32_t,
        0x358 as ::core::ffi::c_ulong as uint32_t,
        0x320 as ::core::ffi::c_ulong as uint32_t,
        0x308 as ::core::ffi::c_ulong as uint32_t,
        0x318 as ::core::ffi::c_ulong as uint32_t,
        0x378 as ::core::ffi::c_ulong as uint32_t,
        0x328 as ::core::ffi::c_ulong as uint32_t,
        0x348 as ::core::ffi::c_ulong as uint32_t,
        0x300 as ::core::ffi::c_ulong as uint32_t,
        0x350 as ::core::ffi::c_ulong as uint32_t,
        0x370 as ::core::ffi::c_ulong as uint32_t,
        0x338 as ::core::ffi::c_ulong as uint32_t,
        0x330 as ::core::ffi::c_ulong as uint32_t,
        0x340 as ::core::ffi::c_ulong as uint32_t,
        0x310 as ::core::ffi::c_ulong as uint32_t,
        0x360 as ::core::ffi::c_ulong as uint32_t,
        0x5e8 as ::core::ffi::c_ulong as uint32_t,
        0x5d8 as ::core::ffi::c_ulong as uint32_t,
        0x5a0 as ::core::ffi::c_ulong as uint32_t,
        0x588 as ::core::ffi::c_ulong as uint32_t,
        0x598 as ::core::ffi::c_ulong as uint32_t,
        0x5f8 as ::core::ffi::c_ulong as uint32_t,
        0x5a8 as ::core::ffi::c_ulong as uint32_t,
        0x5c8 as ::core::ffi::c_ulong as uint32_t,
        0x580 as ::core::ffi::c_ulong as uint32_t,
        0x5d0 as ::core::ffi::c_ulong as uint32_t,
        0x5f0 as ::core::ffi::c_ulong as uint32_t,
        0x5b8 as ::core::ffi::c_ulong as uint32_t,
        0x5b0 as ::core::ffi::c_ulong as uint32_t,
        0x5c0 as ::core::ffi::c_ulong as uint32_t,
        0x590 as ::core::ffi::c_ulong as uint32_t,
        0x5e0 as ::core::ffi::c_ulong as uint32_t,
        0x468 as ::core::ffi::c_ulong as uint32_t,
        0x458 as ::core::ffi::c_ulong as uint32_t,
        0x420 as ::core::ffi::c_ulong as uint32_t,
        0x408 as ::core::ffi::c_ulong as uint32_t,
        0x418 as ::core::ffi::c_ulong as uint32_t,
        0x478 as ::core::ffi::c_ulong as uint32_t,
        0x428 as ::core::ffi::c_ulong as uint32_t,
        0x448 as ::core::ffi::c_ulong as uint32_t,
        0x400 as ::core::ffi::c_ulong as uint32_t,
        0x450 as ::core::ffi::c_ulong as uint32_t,
        0x470 as ::core::ffi::c_ulong as uint32_t,
        0x438 as ::core::ffi::c_ulong as uint32_t,
        0x430 as ::core::ffi::c_ulong as uint32_t,
        0x440 as ::core::ffi::c_ulong as uint32_t,
        0x410 as ::core::ffi::c_ulong as uint32_t,
        0x460 as ::core::ffi::c_ulong as uint32_t,
        0x668 as ::core::ffi::c_ulong as uint32_t,
        0x658 as ::core::ffi::c_ulong as uint32_t,
        0x620 as ::core::ffi::c_ulong as uint32_t,
        0x608 as ::core::ffi::c_ulong as uint32_t,
        0x618 as ::core::ffi::c_ulong as uint32_t,
        0x678 as ::core::ffi::c_ulong as uint32_t,
        0x628 as ::core::ffi::c_ulong as uint32_t,
        0x648 as ::core::ffi::c_ulong as uint32_t,
        0x600 as ::core::ffi::c_ulong as uint32_t,
        0x650 as ::core::ffi::c_ulong as uint32_t,
        0x670 as ::core::ffi::c_ulong as uint32_t,
        0x638 as ::core::ffi::c_ulong as uint32_t,
        0x630 as ::core::ffi::c_ulong as uint32_t,
        0x640 as ::core::ffi::c_ulong as uint32_t,
        0x610 as ::core::ffi::c_ulong as uint32_t,
        0x660 as ::core::ffi::c_ulong as uint32_t,
    ],
];
static mut tables_crypto: [[uint32_t; 256]; 4] = [
    [
        0x2d000 as ::core::ffi::c_ulong as uint32_t,
        0x2a000 as ::core::ffi::c_ulong as uint32_t,
        0x2a800 as ::core::ffi::c_ulong as uint32_t,
        0x2b000 as ::core::ffi::c_ulong as uint32_t,
        0x2c000 as ::core::ffi::c_ulong as uint32_t,
        0x28800 as ::core::ffi::c_ulong as uint32_t,
        0x29800 as ::core::ffi::c_ulong as uint32_t,
        0x2b800 as ::core::ffi::c_ulong as uint32_t,
        0x2e800 as ::core::ffi::c_ulong as uint32_t,
        0x2e000 as ::core::ffi::c_ulong as uint32_t,
        0x2f000 as ::core::ffi::c_ulong as uint32_t,
        0x28000 as ::core::ffi::c_ulong as uint32_t,
        0x2c800 as ::core::ffi::c_ulong as uint32_t,
        0x29000 as ::core::ffi::c_ulong as uint32_t,
        0x2d800 as ::core::ffi::c_ulong as uint32_t,
        0x2f800 as ::core::ffi::c_ulong as uint32_t,
        0x7d000 as ::core::ffi::c_ulong as uint32_t,
        0x7a000 as ::core::ffi::c_ulong as uint32_t,
        0x7a800 as ::core::ffi::c_ulong as uint32_t,
        0x7b000 as ::core::ffi::c_ulong as uint32_t,
        0x7c000 as ::core::ffi::c_ulong as uint32_t,
        0x78800 as ::core::ffi::c_ulong as uint32_t,
        0x79800 as ::core::ffi::c_ulong as uint32_t,
        0x7b800 as ::core::ffi::c_ulong as uint32_t,
        0x7e800 as ::core::ffi::c_ulong as uint32_t,
        0x7e000 as ::core::ffi::c_ulong as uint32_t,
        0x7f000 as ::core::ffi::c_ulong as uint32_t,
        0x78000 as ::core::ffi::c_ulong as uint32_t,
        0x7c800 as ::core::ffi::c_ulong as uint32_t,
        0x79000 as ::core::ffi::c_ulong as uint32_t,
        0x7d800 as ::core::ffi::c_ulong as uint32_t,
        0x7f800 as ::core::ffi::c_ulong as uint32_t,
        0x25000 as ::core::ffi::c_ulong as uint32_t,
        0x22000 as ::core::ffi::c_ulong as uint32_t,
        0x22800 as ::core::ffi::c_ulong as uint32_t,
        0x23000 as ::core::ffi::c_ulong as uint32_t,
        0x24000 as ::core::ffi::c_ulong as uint32_t,
        0x20800 as ::core::ffi::c_ulong as uint32_t,
        0x21800 as ::core::ffi::c_ulong as uint32_t,
        0x23800 as ::core::ffi::c_ulong as uint32_t,
        0x26800 as ::core::ffi::c_ulong as uint32_t,
        0x26000 as ::core::ffi::c_ulong as uint32_t,
        0x27000 as ::core::ffi::c_ulong as uint32_t,
        0x20000 as ::core::ffi::c_ulong as uint32_t,
        0x24800 as ::core::ffi::c_ulong as uint32_t,
        0x21000 as ::core::ffi::c_ulong as uint32_t,
        0x25800 as ::core::ffi::c_ulong as uint32_t,
        0x27800 as ::core::ffi::c_ulong as uint32_t,
        0x5000 as ::core::ffi::c_ulong as uint32_t,
        0x2000 as ::core::ffi::c_ulong as uint32_t,
        0x2800 as ::core::ffi::c_ulong as uint32_t,
        0x3000 as ::core::ffi::c_ulong as uint32_t,
        0x4000 as ::core::ffi::c_ulong as uint32_t,
        0x800 as ::core::ffi::c_ulong as uint32_t,
        0x1800 as ::core::ffi::c_ulong as uint32_t,
        0x3800 as ::core::ffi::c_ulong as uint32_t,
        0x6800 as ::core::ffi::c_ulong as uint32_t,
        0x6000 as ::core::ffi::c_ulong as uint32_t,
        0x7000 as ::core::ffi::c_ulong as uint32_t,
        0 as ::core::ffi::c_ulong as uint32_t,
        0x4800 as ::core::ffi::c_ulong as uint32_t,
        0x1000 as ::core::ffi::c_ulong as uint32_t,
        0x5800 as ::core::ffi::c_ulong as uint32_t,
        0x7800 as ::core::ffi::c_ulong as uint32_t,
        0x15000 as ::core::ffi::c_ulong as uint32_t,
        0x12000 as ::core::ffi::c_ulong as uint32_t,
        0x12800 as ::core::ffi::c_ulong as uint32_t,
        0x13000 as ::core::ffi::c_ulong as uint32_t,
        0x14000 as ::core::ffi::c_ulong as uint32_t,
        0x10800 as ::core::ffi::c_ulong as uint32_t,
        0x11800 as ::core::ffi::c_ulong as uint32_t,
        0x13800 as ::core::ffi::c_ulong as uint32_t,
        0x16800 as ::core::ffi::c_ulong as uint32_t,
        0x16000 as ::core::ffi::c_ulong as uint32_t,
        0x17000 as ::core::ffi::c_ulong as uint32_t,
        0x10000 as ::core::ffi::c_ulong as uint32_t,
        0x14800 as ::core::ffi::c_ulong as uint32_t,
        0x11000 as ::core::ffi::c_ulong as uint32_t,
        0x15800 as ::core::ffi::c_ulong as uint32_t,
        0x17800 as ::core::ffi::c_ulong as uint32_t,
        0x6d000 as ::core::ffi::c_ulong as uint32_t,
        0x6a000 as ::core::ffi::c_ulong as uint32_t,
        0x6a800 as ::core::ffi::c_ulong as uint32_t,
        0x6b000 as ::core::ffi::c_ulong as uint32_t,
        0x6c000 as ::core::ffi::c_ulong as uint32_t,
        0x68800 as ::core::ffi::c_ulong as uint32_t,
        0x69800 as ::core::ffi::c_ulong as uint32_t,
        0x6b800 as ::core::ffi::c_ulong as uint32_t,
        0x6e800 as ::core::ffi::c_ulong as uint32_t,
        0x6e000 as ::core::ffi::c_ulong as uint32_t,
        0x6f000 as ::core::ffi::c_ulong as uint32_t,
        0x68000 as ::core::ffi::c_ulong as uint32_t,
        0x6c800 as ::core::ffi::c_ulong as uint32_t,
        0x69000 as ::core::ffi::c_ulong as uint32_t,
        0x6d800 as ::core::ffi::c_ulong as uint32_t,
        0x6f800 as ::core::ffi::c_ulong as uint32_t,
        0x5d000 as ::core::ffi::c_ulong as uint32_t,
        0x5a000 as ::core::ffi::c_ulong as uint32_t,
        0x5a800 as ::core::ffi::c_ulong as uint32_t,
        0x5b000 as ::core::ffi::c_ulong as uint32_t,
        0x5c000 as ::core::ffi::c_ulong as uint32_t,
        0x58800 as ::core::ffi::c_ulong as uint32_t,
        0x59800 as ::core::ffi::c_ulong as uint32_t,
        0x5b800 as ::core::ffi::c_ulong as uint32_t,
        0x5e800 as ::core::ffi::c_ulong as uint32_t,
        0x5e000 as ::core::ffi::c_ulong as uint32_t,
        0x5f000 as ::core::ffi::c_ulong as uint32_t,
        0x58000 as ::core::ffi::c_ulong as uint32_t,
        0x5c800 as ::core::ffi::c_ulong as uint32_t,
        0x59000 as ::core::ffi::c_ulong as uint32_t,
        0x5d800 as ::core::ffi::c_ulong as uint32_t,
        0x5f800 as ::core::ffi::c_ulong as uint32_t,
        0x4d000 as ::core::ffi::c_ulong as uint32_t,
        0x4a000 as ::core::ffi::c_ulong as uint32_t,
        0x4a800 as ::core::ffi::c_ulong as uint32_t,
        0x4b000 as ::core::ffi::c_ulong as uint32_t,
        0x4c000 as ::core::ffi::c_ulong as uint32_t,
        0x48800 as ::core::ffi::c_ulong as uint32_t,
        0x49800 as ::core::ffi::c_ulong as uint32_t,
        0x4b800 as ::core::ffi::c_ulong as uint32_t,
        0x4e800 as ::core::ffi::c_ulong as uint32_t,
        0x4e000 as ::core::ffi::c_ulong as uint32_t,
        0x4f000 as ::core::ffi::c_ulong as uint32_t,
        0x48000 as ::core::ffi::c_ulong as uint32_t,
        0x4c800 as ::core::ffi::c_ulong as uint32_t,
        0x49000 as ::core::ffi::c_ulong as uint32_t,
        0x4d800 as ::core::ffi::c_ulong as uint32_t,
        0x4f800 as ::core::ffi::c_ulong as uint32_t,
        0xd000 as ::core::ffi::c_ulong as uint32_t,
        0xa000 as ::core::ffi::c_ulong as uint32_t,
        0xa800 as ::core::ffi::c_ulong as uint32_t,
        0xb000 as ::core::ffi::c_ulong as uint32_t,
        0xc000 as ::core::ffi::c_ulong as uint32_t,
        0x8800 as ::core::ffi::c_ulong as uint32_t,
        0x9800 as ::core::ffi::c_ulong as uint32_t,
        0xb800 as ::core::ffi::c_ulong as uint32_t,
        0xe800 as ::core::ffi::c_ulong as uint32_t,
        0xe000 as ::core::ffi::c_ulong as uint32_t,
        0xf000 as ::core::ffi::c_ulong as uint32_t,
        0x8000 as ::core::ffi::c_ulong as uint32_t,
        0xc800 as ::core::ffi::c_ulong as uint32_t,
        0x9000 as ::core::ffi::c_ulong as uint32_t,
        0xd800 as ::core::ffi::c_ulong as uint32_t,
        0xf800 as ::core::ffi::c_ulong as uint32_t,
        0x3d000 as ::core::ffi::c_ulong as uint32_t,
        0x3a000 as ::core::ffi::c_ulong as uint32_t,
        0x3a800 as ::core::ffi::c_ulong as uint32_t,
        0x3b000 as ::core::ffi::c_ulong as uint32_t,
        0x3c000 as ::core::ffi::c_ulong as uint32_t,
        0x38800 as ::core::ffi::c_ulong as uint32_t,
        0x39800 as ::core::ffi::c_ulong as uint32_t,
        0x3b800 as ::core::ffi::c_ulong as uint32_t,
        0x3e800 as ::core::ffi::c_ulong as uint32_t,
        0x3e000 as ::core::ffi::c_ulong as uint32_t,
        0x3f000 as ::core::ffi::c_ulong as uint32_t,
        0x38000 as ::core::ffi::c_ulong as uint32_t,
        0x3c800 as ::core::ffi::c_ulong as uint32_t,
        0x39000 as ::core::ffi::c_ulong as uint32_t,
        0x3d800 as ::core::ffi::c_ulong as uint32_t,
        0x3f800 as ::core::ffi::c_ulong as uint32_t,
        0x35000 as ::core::ffi::c_ulong as uint32_t,
        0x32000 as ::core::ffi::c_ulong as uint32_t,
        0x32800 as ::core::ffi::c_ulong as uint32_t,
        0x33000 as ::core::ffi::c_ulong as uint32_t,
        0x34000 as ::core::ffi::c_ulong as uint32_t,
        0x30800 as ::core::ffi::c_ulong as uint32_t,
        0x31800 as ::core::ffi::c_ulong as uint32_t,
        0x33800 as ::core::ffi::c_ulong as uint32_t,
        0x36800 as ::core::ffi::c_ulong as uint32_t,
        0x36000 as ::core::ffi::c_ulong as uint32_t,
        0x37000 as ::core::ffi::c_ulong as uint32_t,
        0x30000 as ::core::ffi::c_ulong as uint32_t,
        0x34800 as ::core::ffi::c_ulong as uint32_t,
        0x31000 as ::core::ffi::c_ulong as uint32_t,
        0x35800 as ::core::ffi::c_ulong as uint32_t,
        0x37800 as ::core::ffi::c_ulong as uint32_t,
        0x1d000 as ::core::ffi::c_ulong as uint32_t,
        0x1a000 as ::core::ffi::c_ulong as uint32_t,
        0x1a800 as ::core::ffi::c_ulong as uint32_t,
        0x1b000 as ::core::ffi::c_ulong as uint32_t,
        0x1c000 as ::core::ffi::c_ulong as uint32_t,
        0x18800 as ::core::ffi::c_ulong as uint32_t,
        0x19800 as ::core::ffi::c_ulong as uint32_t,
        0x1b800 as ::core::ffi::c_ulong as uint32_t,
        0x1e800 as ::core::ffi::c_ulong as uint32_t,
        0x1e000 as ::core::ffi::c_ulong as uint32_t,
        0x1f000 as ::core::ffi::c_ulong as uint32_t,
        0x18000 as ::core::ffi::c_ulong as uint32_t,
        0x1c800 as ::core::ffi::c_ulong as uint32_t,
        0x19000 as ::core::ffi::c_ulong as uint32_t,
        0x1d800 as ::core::ffi::c_ulong as uint32_t,
        0x1f800 as ::core::ffi::c_ulong as uint32_t,
        0x65000 as ::core::ffi::c_ulong as uint32_t,
        0x62000 as ::core::ffi::c_ulong as uint32_t,
        0x62800 as ::core::ffi::c_ulong as uint32_t,
        0x63000 as ::core::ffi::c_ulong as uint32_t,
        0x64000 as ::core::ffi::c_ulong as uint32_t,
        0x60800 as ::core::ffi::c_ulong as uint32_t,
        0x61800 as ::core::ffi::c_ulong as uint32_t,
        0x63800 as ::core::ffi::c_ulong as uint32_t,
        0x66800 as ::core::ffi::c_ulong as uint32_t,
        0x66000 as ::core::ffi::c_ulong as uint32_t,
        0x67000 as ::core::ffi::c_ulong as uint32_t,
        0x60000 as ::core::ffi::c_ulong as uint32_t,
        0x64800 as ::core::ffi::c_ulong as uint32_t,
        0x61000 as ::core::ffi::c_ulong as uint32_t,
        0x65800 as ::core::ffi::c_ulong as uint32_t,
        0x67800 as ::core::ffi::c_ulong as uint32_t,
        0x75000 as ::core::ffi::c_ulong as uint32_t,
        0x72000 as ::core::ffi::c_ulong as uint32_t,
        0x72800 as ::core::ffi::c_ulong as uint32_t,
        0x73000 as ::core::ffi::c_ulong as uint32_t,
        0x74000 as ::core::ffi::c_ulong as uint32_t,
        0x70800 as ::core::ffi::c_ulong as uint32_t,
        0x71800 as ::core::ffi::c_ulong as uint32_t,
        0x73800 as ::core::ffi::c_ulong as uint32_t,
        0x76800 as ::core::ffi::c_ulong as uint32_t,
        0x76000 as ::core::ffi::c_ulong as uint32_t,
        0x77000 as ::core::ffi::c_ulong as uint32_t,
        0x70000 as ::core::ffi::c_ulong as uint32_t,
        0x74800 as ::core::ffi::c_ulong as uint32_t,
        0x71000 as ::core::ffi::c_ulong as uint32_t,
        0x75800 as ::core::ffi::c_ulong as uint32_t,
        0x77800 as ::core::ffi::c_ulong as uint32_t,
        0x55000 as ::core::ffi::c_ulong as uint32_t,
        0x52000 as ::core::ffi::c_ulong as uint32_t,
        0x52800 as ::core::ffi::c_ulong as uint32_t,
        0x53000 as ::core::ffi::c_ulong as uint32_t,
        0x54000 as ::core::ffi::c_ulong as uint32_t,
        0x50800 as ::core::ffi::c_ulong as uint32_t,
        0x51800 as ::core::ffi::c_ulong as uint32_t,
        0x53800 as ::core::ffi::c_ulong as uint32_t,
        0x56800 as ::core::ffi::c_ulong as uint32_t,
        0x56000 as ::core::ffi::c_ulong as uint32_t,
        0x57000 as ::core::ffi::c_ulong as uint32_t,
        0x50000 as ::core::ffi::c_ulong as uint32_t,
        0x54800 as ::core::ffi::c_ulong as uint32_t,
        0x51000 as ::core::ffi::c_ulong as uint32_t,
        0x55800 as ::core::ffi::c_ulong as uint32_t,
        0x57800 as ::core::ffi::c_ulong as uint32_t,
        0x45000 as ::core::ffi::c_ulong as uint32_t,
        0x42000 as ::core::ffi::c_ulong as uint32_t,
        0x42800 as ::core::ffi::c_ulong as uint32_t,
        0x43000 as ::core::ffi::c_ulong as uint32_t,
        0x44000 as ::core::ffi::c_ulong as uint32_t,
        0x40800 as ::core::ffi::c_ulong as uint32_t,
        0x41800 as ::core::ffi::c_ulong as uint32_t,
        0x43800 as ::core::ffi::c_ulong as uint32_t,
        0x46800 as ::core::ffi::c_ulong as uint32_t,
        0x46000 as ::core::ffi::c_ulong as uint32_t,
        0x47000 as ::core::ffi::c_ulong as uint32_t,
        0x40000 as ::core::ffi::c_ulong as uint32_t,
        0x44800 as ::core::ffi::c_ulong as uint32_t,
        0x41000 as ::core::ffi::c_ulong as uint32_t,
        0x45800 as ::core::ffi::c_ulong as uint32_t,
        0x47800 as ::core::ffi::c_ulong as uint32_t,
    ],
    [
        0x2380000 as ::core::ffi::c_ulong as uint32_t,
        0x2780000 as ::core::ffi::c_ulong as uint32_t,
        0x2600000 as ::core::ffi::c_ulong as uint32_t,
        0x2700000 as ::core::ffi::c_ulong as uint32_t,
        0x2480000 as ::core::ffi::c_ulong as uint32_t,
        0x2200000 as ::core::ffi::c_ulong as uint32_t,
        0x2080000 as ::core::ffi::c_ulong as uint32_t,
        0x2000000 as ::core::ffi::c_ulong as uint32_t,
        0x2180000 as ::core::ffi::c_ulong as uint32_t,
        0x2580000 as ::core::ffi::c_ulong as uint32_t,
        0x2280000 as ::core::ffi::c_ulong as uint32_t,
        0x2100000 as ::core::ffi::c_ulong as uint32_t,
        0x2300000 as ::core::ffi::c_ulong as uint32_t,
        0x2500000 as ::core::ffi::c_ulong as uint32_t,
        0x2400000 as ::core::ffi::c_ulong as uint32_t,
        0x2680000 as ::core::ffi::c_ulong as uint32_t,
        0x5380000 as ::core::ffi::c_ulong as uint32_t,
        0x5780000 as ::core::ffi::c_ulong as uint32_t,
        0x5600000 as ::core::ffi::c_ulong as uint32_t,
        0x5700000 as ::core::ffi::c_ulong as uint32_t,
        0x5480000 as ::core::ffi::c_ulong as uint32_t,
        0x5200000 as ::core::ffi::c_ulong as uint32_t,
        0x5080000 as ::core::ffi::c_ulong as uint32_t,
        0x5000000 as ::core::ffi::c_ulong as uint32_t,
        0x5180000 as ::core::ffi::c_ulong as uint32_t,
        0x5580000 as ::core::ffi::c_ulong as uint32_t,
        0x5280000 as ::core::ffi::c_ulong as uint32_t,
        0x5100000 as ::core::ffi::c_ulong as uint32_t,
        0x5300000 as ::core::ffi::c_ulong as uint32_t,
        0x5500000 as ::core::ffi::c_ulong as uint32_t,
        0x5400000 as ::core::ffi::c_ulong as uint32_t,
        0x5680000 as ::core::ffi::c_ulong as uint32_t,
        0x3b80000 as ::core::ffi::c_ulong as uint32_t,
        0x3f80000 as ::core::ffi::c_ulong as uint32_t,
        0x3e00000 as ::core::ffi::c_ulong as uint32_t,
        0x3f00000 as ::core::ffi::c_ulong as uint32_t,
        0x3c80000 as ::core::ffi::c_ulong as uint32_t,
        0x3a00000 as ::core::ffi::c_ulong as uint32_t,
        0x3880000 as ::core::ffi::c_ulong as uint32_t,
        0x3800000 as ::core::ffi::c_ulong as uint32_t,
        0x3980000 as ::core::ffi::c_ulong as uint32_t,
        0x3d80000 as ::core::ffi::c_ulong as uint32_t,
        0x3a80000 as ::core::ffi::c_ulong as uint32_t,
        0x3900000 as ::core::ffi::c_ulong as uint32_t,
        0x3b00000 as ::core::ffi::c_ulong as uint32_t,
        0x3d00000 as ::core::ffi::c_ulong as uint32_t,
        0x3c00000 as ::core::ffi::c_ulong as uint32_t,
        0x3e80000 as ::core::ffi::c_ulong as uint32_t,
        0x6380000 as ::core::ffi::c_ulong as uint32_t,
        0x6780000 as ::core::ffi::c_ulong as uint32_t,
        0x6600000 as ::core::ffi::c_ulong as uint32_t,
        0x6700000 as ::core::ffi::c_ulong as uint32_t,
        0x6480000 as ::core::ffi::c_ulong as uint32_t,
        0x6200000 as ::core::ffi::c_ulong as uint32_t,
        0x6080000 as ::core::ffi::c_ulong as uint32_t,
        0x6000000 as ::core::ffi::c_ulong as uint32_t,
        0x6180000 as ::core::ffi::c_ulong as uint32_t,
        0x6580000 as ::core::ffi::c_ulong as uint32_t,
        0x6280000 as ::core::ffi::c_ulong as uint32_t,
        0x6100000 as ::core::ffi::c_ulong as uint32_t,
        0x6300000 as ::core::ffi::c_ulong as uint32_t,
        0x6500000 as ::core::ffi::c_ulong as uint32_t,
        0x6400000 as ::core::ffi::c_ulong as uint32_t,
        0x6680000 as ::core::ffi::c_ulong as uint32_t,
        0x380000 as ::core::ffi::c_ulong as uint32_t,
        0x780000 as ::core::ffi::c_ulong as uint32_t,
        0x600000 as ::core::ffi::c_ulong as uint32_t,
        0x700000 as ::core::ffi::c_ulong as uint32_t,
        0x480000 as ::core::ffi::c_ulong as uint32_t,
        0x200000 as ::core::ffi::c_ulong as uint32_t,
        0x80000 as ::core::ffi::c_ulong as uint32_t,
        0 as ::core::ffi::c_ulong as uint32_t,
        0x180000 as ::core::ffi::c_ulong as uint32_t,
        0x580000 as ::core::ffi::c_ulong as uint32_t,
        0x280000 as ::core::ffi::c_ulong as uint32_t,
        0x100000 as ::core::ffi::c_ulong as uint32_t,
        0x300000 as ::core::ffi::c_ulong as uint32_t,
        0x500000 as ::core::ffi::c_ulong as uint32_t,
        0x400000 as ::core::ffi::c_ulong as uint32_t,
        0x680000 as ::core::ffi::c_ulong as uint32_t,
        0x7b80000 as ::core::ffi::c_ulong as uint32_t,
        0x7f80000 as ::core::ffi::c_ulong as uint32_t,
        0x7e00000 as ::core::ffi::c_ulong as uint32_t,
        0x7f00000 as ::core::ffi::c_ulong as uint32_t,
        0x7c80000 as ::core::ffi::c_ulong as uint32_t,
        0x7a00000 as ::core::ffi::c_ulong as uint32_t,
        0x7880000 as ::core::ffi::c_ulong as uint32_t,
        0x7800000 as ::core::ffi::c_ulong as uint32_t,
        0x7980000 as ::core::ffi::c_ulong as uint32_t,
        0x7d80000 as ::core::ffi::c_ulong as uint32_t,
        0x7a80000 as ::core::ffi::c_ulong as uint32_t,
        0x7900000 as ::core::ffi::c_ulong as uint32_t,
        0x7b00000 as ::core::ffi::c_ulong as uint32_t,
        0x7d00000 as ::core::ffi::c_ulong as uint32_t,
        0x7c00000 as ::core::ffi::c_ulong as uint32_t,
        0x7e80000 as ::core::ffi::c_ulong as uint32_t,
        0x1380000 as ::core::ffi::c_ulong as uint32_t,
        0x1780000 as ::core::ffi::c_ulong as uint32_t,
        0x1600000 as ::core::ffi::c_ulong as uint32_t,
        0x1700000 as ::core::ffi::c_ulong as uint32_t,
        0x1480000 as ::core::ffi::c_ulong as uint32_t,
        0x1200000 as ::core::ffi::c_ulong as uint32_t,
        0x1080000 as ::core::ffi::c_ulong as uint32_t,
        0x1000000 as ::core::ffi::c_ulong as uint32_t,
        0x1180000 as ::core::ffi::c_ulong as uint32_t,
        0x1580000 as ::core::ffi::c_ulong as uint32_t,
        0x1280000 as ::core::ffi::c_ulong as uint32_t,
        0x1100000 as ::core::ffi::c_ulong as uint32_t,
        0x1300000 as ::core::ffi::c_ulong as uint32_t,
        0x1500000 as ::core::ffi::c_ulong as uint32_t,
        0x1400000 as ::core::ffi::c_ulong as uint32_t,
        0x1680000 as ::core::ffi::c_ulong as uint32_t,
        0x4380000 as ::core::ffi::c_ulong as uint32_t,
        0x4780000 as ::core::ffi::c_ulong as uint32_t,
        0x4600000 as ::core::ffi::c_ulong as uint32_t,
        0x4700000 as ::core::ffi::c_ulong as uint32_t,
        0x4480000 as ::core::ffi::c_ulong as uint32_t,
        0x4200000 as ::core::ffi::c_ulong as uint32_t,
        0x4080000 as ::core::ffi::c_ulong as uint32_t,
        0x4000000 as ::core::ffi::c_ulong as uint32_t,
        0x4180000 as ::core::ffi::c_ulong as uint32_t,
        0x4580000 as ::core::ffi::c_ulong as uint32_t,
        0x4280000 as ::core::ffi::c_ulong as uint32_t,
        0x4100000 as ::core::ffi::c_ulong as uint32_t,
        0x4300000 as ::core::ffi::c_ulong as uint32_t,
        0x4500000 as ::core::ffi::c_ulong as uint32_t,
        0x4400000 as ::core::ffi::c_ulong as uint32_t,
        0x4680000 as ::core::ffi::c_ulong as uint32_t,
        0x7380000 as ::core::ffi::c_ulong as uint32_t,
        0x7780000 as ::core::ffi::c_ulong as uint32_t,
        0x7600000 as ::core::ffi::c_ulong as uint32_t,
        0x7700000 as ::core::ffi::c_ulong as uint32_t,
        0x7480000 as ::core::ffi::c_ulong as uint32_t,
        0x7200000 as ::core::ffi::c_ulong as uint32_t,
        0x7080000 as ::core::ffi::c_ulong as uint32_t,
        0x7000000 as ::core::ffi::c_ulong as uint32_t,
        0x7180000 as ::core::ffi::c_ulong as uint32_t,
        0x7580000 as ::core::ffi::c_ulong as uint32_t,
        0x7280000 as ::core::ffi::c_ulong as uint32_t,
        0x7100000 as ::core::ffi::c_ulong as uint32_t,
        0x7300000 as ::core::ffi::c_ulong as uint32_t,
        0x7500000 as ::core::ffi::c_ulong as uint32_t,
        0x7400000 as ::core::ffi::c_ulong as uint32_t,
        0x7680000 as ::core::ffi::c_ulong as uint32_t,
        0xb80000 as ::core::ffi::c_ulong as uint32_t,
        0xf80000 as ::core::ffi::c_ulong as uint32_t,
        0xe00000 as ::core::ffi::c_ulong as uint32_t,
        0xf00000 as ::core::ffi::c_ulong as uint32_t,
        0xc80000 as ::core::ffi::c_ulong as uint32_t,
        0xa00000 as ::core::ffi::c_ulong as uint32_t,
        0x880000 as ::core::ffi::c_ulong as uint32_t,
        0x800000 as ::core::ffi::c_ulong as uint32_t,
        0x980000 as ::core::ffi::c_ulong as uint32_t,
        0xd80000 as ::core::ffi::c_ulong as uint32_t,
        0xa80000 as ::core::ffi::c_ulong as uint32_t,
        0x900000 as ::core::ffi::c_ulong as uint32_t,
        0xb00000 as ::core::ffi::c_ulong as uint32_t,
        0xd00000 as ::core::ffi::c_ulong as uint32_t,
        0xc00000 as ::core::ffi::c_ulong as uint32_t,
        0xe80000 as ::core::ffi::c_ulong as uint32_t,
        0x3380000 as ::core::ffi::c_ulong as uint32_t,
        0x3780000 as ::core::ffi::c_ulong as uint32_t,
        0x3600000 as ::core::ffi::c_ulong as uint32_t,
        0x3700000 as ::core::ffi::c_ulong as uint32_t,
        0x3480000 as ::core::ffi::c_ulong as uint32_t,
        0x3200000 as ::core::ffi::c_ulong as uint32_t,
        0x3080000 as ::core::ffi::c_ulong as uint32_t,
        0x3000000 as ::core::ffi::c_ulong as uint32_t,
        0x3180000 as ::core::ffi::c_ulong as uint32_t,
        0x3580000 as ::core::ffi::c_ulong as uint32_t,
        0x3280000 as ::core::ffi::c_ulong as uint32_t,
        0x3100000 as ::core::ffi::c_ulong as uint32_t,
        0x3300000 as ::core::ffi::c_ulong as uint32_t,
        0x3500000 as ::core::ffi::c_ulong as uint32_t,
        0x3400000 as ::core::ffi::c_ulong as uint32_t,
        0x3680000 as ::core::ffi::c_ulong as uint32_t,
        0x2b80000 as ::core::ffi::c_ulong as uint32_t,
        0x2f80000 as ::core::ffi::c_ulong as uint32_t,
        0x2e00000 as ::core::ffi::c_ulong as uint32_t,
        0x2f00000 as ::core::ffi::c_ulong as uint32_t,
        0x2c80000 as ::core::ffi::c_ulong as uint32_t,
        0x2a00000 as ::core::ffi::c_ulong as uint32_t,
        0x2880000 as ::core::ffi::c_ulong as uint32_t,
        0x2800000 as ::core::ffi::c_ulong as uint32_t,
        0x2980000 as ::core::ffi::c_ulong as uint32_t,
        0x2d80000 as ::core::ffi::c_ulong as uint32_t,
        0x2a80000 as ::core::ffi::c_ulong as uint32_t,
        0x2900000 as ::core::ffi::c_ulong as uint32_t,
        0x2b00000 as ::core::ffi::c_ulong as uint32_t,
        0x2d00000 as ::core::ffi::c_ulong as uint32_t,
        0x2c00000 as ::core::ffi::c_ulong as uint32_t,
        0x2e80000 as ::core::ffi::c_ulong as uint32_t,
        0x6b80000 as ::core::ffi::c_ulong as uint32_t,
        0x6f80000 as ::core::ffi::c_ulong as uint32_t,
        0x6e00000 as ::core::ffi::c_ulong as uint32_t,
        0x6f00000 as ::core::ffi::c_ulong as uint32_t,
        0x6c80000 as ::core::ffi::c_ulong as uint32_t,
        0x6a00000 as ::core::ffi::c_ulong as uint32_t,
        0x6880000 as ::core::ffi::c_ulong as uint32_t,
        0x6800000 as ::core::ffi::c_ulong as uint32_t,
        0x6980000 as ::core::ffi::c_ulong as uint32_t,
        0x6d80000 as ::core::ffi::c_ulong as uint32_t,
        0x6a80000 as ::core::ffi::c_ulong as uint32_t,
        0x6900000 as ::core::ffi::c_ulong as uint32_t,
        0x6b00000 as ::core::ffi::c_ulong as uint32_t,
        0x6d00000 as ::core::ffi::c_ulong as uint32_t,
        0x6c00000 as ::core::ffi::c_ulong as uint32_t,
        0x6e80000 as ::core::ffi::c_ulong as uint32_t,
        0x5b80000 as ::core::ffi::c_ulong as uint32_t,
        0x5f80000 as ::core::ffi::c_ulong as uint32_t,
        0x5e00000 as ::core::ffi::c_ulong as uint32_t,
        0x5f00000 as ::core::ffi::c_ulong as uint32_t,
        0x5c80000 as ::core::ffi::c_ulong as uint32_t,
        0x5a00000 as ::core::ffi::c_ulong as uint32_t,
        0x5880000 as ::core::ffi::c_ulong as uint32_t,
        0x5800000 as ::core::ffi::c_ulong as uint32_t,
        0x5980000 as ::core::ffi::c_ulong as uint32_t,
        0x5d80000 as ::core::ffi::c_ulong as uint32_t,
        0x5a80000 as ::core::ffi::c_ulong as uint32_t,
        0x5900000 as ::core::ffi::c_ulong as uint32_t,
        0x5b00000 as ::core::ffi::c_ulong as uint32_t,
        0x5d00000 as ::core::ffi::c_ulong as uint32_t,
        0x5c00000 as ::core::ffi::c_ulong as uint32_t,
        0x5e80000 as ::core::ffi::c_ulong as uint32_t,
        0x4b80000 as ::core::ffi::c_ulong as uint32_t,
        0x4f80000 as ::core::ffi::c_ulong as uint32_t,
        0x4e00000 as ::core::ffi::c_ulong as uint32_t,
        0x4f00000 as ::core::ffi::c_ulong as uint32_t,
        0x4c80000 as ::core::ffi::c_ulong as uint32_t,
        0x4a00000 as ::core::ffi::c_ulong as uint32_t,
        0x4880000 as ::core::ffi::c_ulong as uint32_t,
        0x4800000 as ::core::ffi::c_ulong as uint32_t,
        0x4980000 as ::core::ffi::c_ulong as uint32_t,
        0x4d80000 as ::core::ffi::c_ulong as uint32_t,
        0x4a80000 as ::core::ffi::c_ulong as uint32_t,
        0x4900000 as ::core::ffi::c_ulong as uint32_t,
        0x4b00000 as ::core::ffi::c_ulong as uint32_t,
        0x4d00000 as ::core::ffi::c_ulong as uint32_t,
        0x4c00000 as ::core::ffi::c_ulong as uint32_t,
        0x4e80000 as ::core::ffi::c_ulong as uint32_t,
        0x1b80000 as ::core::ffi::c_ulong as uint32_t,
        0x1f80000 as ::core::ffi::c_ulong as uint32_t,
        0x1e00000 as ::core::ffi::c_ulong as uint32_t,
        0x1f00000 as ::core::ffi::c_ulong as uint32_t,
        0x1c80000 as ::core::ffi::c_ulong as uint32_t,
        0x1a00000 as ::core::ffi::c_ulong as uint32_t,
        0x1880000 as ::core::ffi::c_ulong as uint32_t,
        0x1800000 as ::core::ffi::c_ulong as uint32_t,
        0x1980000 as ::core::ffi::c_ulong as uint32_t,
        0x1d80000 as ::core::ffi::c_ulong as uint32_t,
        0x1a80000 as ::core::ffi::c_ulong as uint32_t,
        0x1900000 as ::core::ffi::c_ulong as uint32_t,
        0x1b00000 as ::core::ffi::c_ulong as uint32_t,
        0x1d00000 as ::core::ffi::c_ulong as uint32_t,
        0x1c00000 as ::core::ffi::c_ulong as uint32_t,
        0x1e80000 as ::core::ffi::c_ulong as uint32_t,
    ],
    [
        0xb8000003 as ::core::ffi::c_ulong as uint32_t,
        0xb0000003 as ::core::ffi::c_ulong as uint32_t,
        0xa0000003 as ::core::ffi::c_ulong as uint32_t,
        0xd8000003 as ::core::ffi::c_ulong as uint32_t,
        0xc8000003 as ::core::ffi::c_ulong as uint32_t,
        0xe0000003 as ::core::ffi::c_ulong as uint32_t,
        0x90000003 as ::core::ffi::c_ulong as uint32_t,
        0xd0000003 as ::core::ffi::c_ulong as uint32_t,
        0x88000003 as ::core::ffi::c_ulong as uint32_t,
        0xc0000003 as ::core::ffi::c_ulong as uint32_t,
        0x80000003 as ::core::ffi::c_ulong as uint32_t,
        0xf0000003 as ::core::ffi::c_ulong as uint32_t,
        0xf8000003 as ::core::ffi::c_ulong as uint32_t,
        0xe8000003 as ::core::ffi::c_ulong as uint32_t,
        0x98000003 as ::core::ffi::c_ulong as uint32_t,
        0xa8000003 as ::core::ffi::c_ulong as uint32_t,
        0x38000003 as ::core::ffi::c_ulong as uint32_t,
        0x30000003 as ::core::ffi::c_ulong as uint32_t,
        0x20000003 as ::core::ffi::c_ulong as uint32_t,
        0x58000003 as ::core::ffi::c_ulong as uint32_t,
        0x48000003 as ::core::ffi::c_ulong as uint32_t,
        0x60000003 as ::core::ffi::c_ulong as uint32_t,
        0x10000003 as ::core::ffi::c_ulong as uint32_t,
        0x50000003 as ::core::ffi::c_ulong as uint32_t,
        0x8000003 as ::core::ffi::c_ulong as uint32_t,
        0x40000003 as ::core::ffi::c_ulong as uint32_t,
        0x3 as ::core::ffi::c_ulong as uint32_t,
        0x70000003 as ::core::ffi::c_ulong as uint32_t,
        0x78000003 as ::core::ffi::c_ulong as uint32_t,
        0x68000003 as ::core::ffi::c_ulong as uint32_t,
        0x18000003 as ::core::ffi::c_ulong as uint32_t,
        0x28000003 as ::core::ffi::c_ulong as uint32_t,
        0x38000001 as ::core::ffi::c_ulong as uint32_t,
        0x30000001 as ::core::ffi::c_ulong as uint32_t,
        0x20000001 as ::core::ffi::c_ulong as uint32_t,
        0x58000001 as ::core::ffi::c_ulong as uint32_t,
        0x48000001 as ::core::ffi::c_ulong as uint32_t,
        0x60000001 as ::core::ffi::c_ulong as uint32_t,
        0x10000001 as ::core::ffi::c_ulong as uint32_t,
        0x50000001 as ::core::ffi::c_ulong as uint32_t,
        0x8000001 as ::core::ffi::c_ulong as uint32_t,
        0x40000001 as ::core::ffi::c_ulong as uint32_t,
        0x1 as ::core::ffi::c_ulong as uint32_t,
        0x70000001 as ::core::ffi::c_ulong as uint32_t,
        0x78000001 as ::core::ffi::c_ulong as uint32_t,
        0x68000001 as ::core::ffi::c_ulong as uint32_t,
        0x18000001 as ::core::ffi::c_ulong as uint32_t,
        0x28000001 as ::core::ffi::c_ulong as uint32_t,
        0x38000002 as ::core::ffi::c_ulong as uint32_t,
        0x30000002 as ::core::ffi::c_ulong as uint32_t,
        0x20000002 as ::core::ffi::c_ulong as uint32_t,
        0x58000002 as ::core::ffi::c_ulong as uint32_t,
        0x48000002 as ::core::ffi::c_ulong as uint32_t,
        0x60000002 as ::core::ffi::c_ulong as uint32_t,
        0x10000002 as ::core::ffi::c_ulong as uint32_t,
        0x50000002 as ::core::ffi::c_ulong as uint32_t,
        0x8000002 as ::core::ffi::c_ulong as uint32_t,
        0x40000002 as ::core::ffi::c_ulong as uint32_t,
        0x2 as ::core::ffi::c_ulong as uint32_t,
        0x70000002 as ::core::ffi::c_ulong as uint32_t,
        0x78000002 as ::core::ffi::c_ulong as uint32_t,
        0x68000002 as ::core::ffi::c_ulong as uint32_t,
        0x18000002 as ::core::ffi::c_ulong as uint32_t,
        0x28000002 as ::core::ffi::c_ulong as uint32_t,
        0xb8000006 as ::core::ffi::c_ulong as uint32_t,
        0xb0000006 as ::core::ffi::c_ulong as uint32_t,
        0xa0000006 as ::core::ffi::c_ulong as uint32_t,
        0xd8000006 as ::core::ffi::c_ulong as uint32_t,
        0xc8000006 as ::core::ffi::c_ulong as uint32_t,
        0xe0000006 as ::core::ffi::c_ulong as uint32_t,
        0x90000006 as ::core::ffi::c_ulong as uint32_t,
        0xd0000006 as ::core::ffi::c_ulong as uint32_t,
        0x88000006 as ::core::ffi::c_ulong as uint32_t,
        0xc0000006 as ::core::ffi::c_ulong as uint32_t,
        0x80000006 as ::core::ffi::c_ulong as uint32_t,
        0xf0000006 as ::core::ffi::c_ulong as uint32_t,
        0xf8000006 as ::core::ffi::c_ulong as uint32_t,
        0xe8000006 as ::core::ffi::c_ulong as uint32_t,
        0x98000006 as ::core::ffi::c_ulong as uint32_t,
        0xa8000006 as ::core::ffi::c_ulong as uint32_t,
        0xb8000004 as ::core::ffi::c_ulong as uint32_t,
        0xb0000004 as ::core::ffi::c_ulong as uint32_t,
        0xa0000004 as ::core::ffi::c_ulong as uint32_t,
        0xd8000004 as ::core::ffi::c_ulong as uint32_t,
        0xc8000004 as ::core::ffi::c_ulong as uint32_t,
        0xe0000004 as ::core::ffi::c_ulong as uint32_t,
        0x90000004 as ::core::ffi::c_ulong as uint32_t,
        0xd0000004 as ::core::ffi::c_ulong as uint32_t,
        0x88000004 as ::core::ffi::c_ulong as uint32_t,
        0xc0000004 as ::core::ffi::c_ulong as uint32_t,
        0x80000004 as ::core::ffi::c_ulong as uint32_t,
        0xf0000004 as ::core::ffi::c_ulong as uint32_t,
        0xf8000004 as ::core::ffi::c_ulong as uint32_t,
        0xe8000004 as ::core::ffi::c_ulong as uint32_t,
        0x98000004 as ::core::ffi::c_ulong as uint32_t,
        0xa8000004 as ::core::ffi::c_ulong as uint32_t,
        0xb8000007 as ::core::ffi::c_ulong as uint32_t,
        0xb0000007 as ::core::ffi::c_ulong as uint32_t,
        0xa0000007 as ::core::ffi::c_ulong as uint32_t,
        0xd8000007 as ::core::ffi::c_ulong as uint32_t,
        0xc8000007 as ::core::ffi::c_ulong as uint32_t,
        0xe0000007 as ::core::ffi::c_ulong as uint32_t,
        0x90000007 as ::core::ffi::c_ulong as uint32_t,
        0xd0000007 as ::core::ffi::c_ulong as uint32_t,
        0x88000007 as ::core::ffi::c_ulong as uint32_t,
        0xc0000007 as ::core::ffi::c_ulong as uint32_t,
        0x80000007 as ::core::ffi::c_ulong as uint32_t,
        0xf0000007 as ::core::ffi::c_ulong as uint32_t,
        0xf8000007 as ::core::ffi::c_ulong as uint32_t,
        0xe8000007 as ::core::ffi::c_ulong as uint32_t,
        0x98000007 as ::core::ffi::c_ulong as uint32_t,
        0xa8000007 as ::core::ffi::c_ulong as uint32_t,
        0x38000000 as ::core::ffi::c_ulong as uint32_t,
        0x30000000 as ::core::ffi::c_ulong as uint32_t,
        0x20000000 as ::core::ffi::c_ulong as uint32_t,
        0x58000000 as ::core::ffi::c_ulong as uint32_t,
        0x48000000 as ::core::ffi::c_ulong as uint32_t,
        0x60000000 as ::core::ffi::c_ulong as uint32_t,
        0x10000000 as ::core::ffi::c_ulong as uint32_t,
        0x50000000 as ::core::ffi::c_ulong as uint32_t,
        0x8000000 as ::core::ffi::c_ulong as uint32_t,
        0x40000000 as ::core::ffi::c_ulong as uint32_t,
        0 as ::core::ffi::c_ulong as uint32_t,
        0x70000000 as ::core::ffi::c_ulong as uint32_t,
        0x78000000 as ::core::ffi::c_ulong as uint32_t,
        0x68000000 as ::core::ffi::c_ulong as uint32_t,
        0x18000000 as ::core::ffi::c_ulong as uint32_t,
        0x28000000 as ::core::ffi::c_ulong as uint32_t,
        0x38000005 as ::core::ffi::c_ulong as uint32_t,
        0x30000005 as ::core::ffi::c_ulong as uint32_t,
        0x20000005 as ::core::ffi::c_ulong as uint32_t,
        0x58000005 as ::core::ffi::c_ulong as uint32_t,
        0x48000005 as ::core::ffi::c_ulong as uint32_t,
        0x60000005 as ::core::ffi::c_ulong as uint32_t,
        0x10000005 as ::core::ffi::c_ulong as uint32_t,
        0x50000005 as ::core::ffi::c_ulong as uint32_t,
        0x8000005 as ::core::ffi::c_ulong as uint32_t,
        0x40000005 as ::core::ffi::c_ulong as uint32_t,
        0x5 as ::core::ffi::c_ulong as uint32_t,
        0x70000005 as ::core::ffi::c_ulong as uint32_t,
        0x78000005 as ::core::ffi::c_ulong as uint32_t,
        0x68000005 as ::core::ffi::c_ulong as uint32_t,
        0x18000005 as ::core::ffi::c_ulong as uint32_t,
        0x28000005 as ::core::ffi::c_ulong as uint32_t,
        0xb8000000 as ::core::ffi::c_ulong as uint32_t,
        0xb0000000 as ::core::ffi::c_ulong as uint32_t,
        0xa0000000 as ::core::ffi::c_ulong as uint32_t,
        0xd8000000 as ::core::ffi::c_ulong as uint32_t,
        0xc8000000 as ::core::ffi::c_ulong as uint32_t,
        0xe0000000 as ::core::ffi::c_ulong as uint32_t,
        0x90000000 as ::core::ffi::c_ulong as uint32_t,
        0xd0000000 as ::core::ffi::c_ulong as uint32_t,
        0x88000000 as ::core::ffi::c_ulong as uint32_t,
        0xc0000000 as ::core::ffi::c_ulong as uint32_t,
        0x80000000 as ::core::ffi::c_ulong as uint32_t,
        0xf0000000 as ::core::ffi::c_ulong as uint32_t,
        0xf8000000 as ::core::ffi::c_ulong as uint32_t,
        0xe8000000 as ::core::ffi::c_ulong as uint32_t,
        0x98000000 as ::core::ffi::c_ulong as uint32_t,
        0xa8000000 as ::core::ffi::c_ulong as uint32_t,
        0xb8000002 as ::core::ffi::c_ulong as uint32_t,
        0xb0000002 as ::core::ffi::c_ulong as uint32_t,
        0xa0000002 as ::core::ffi::c_ulong as uint32_t,
        0xd8000002 as ::core::ffi::c_ulong as uint32_t,
        0xc8000002 as ::core::ffi::c_ulong as uint32_t,
        0xe0000002 as ::core::ffi::c_ulong as uint32_t,
        0x90000002 as ::core::ffi::c_ulong as uint32_t,
        0xd0000002 as ::core::ffi::c_ulong as uint32_t,
        0x88000002 as ::core::ffi::c_ulong as uint32_t,
        0xc0000002 as ::core::ffi::c_ulong as uint32_t,
        0x80000002 as ::core::ffi::c_ulong as uint32_t,
        0xf0000002 as ::core::ffi::c_ulong as uint32_t,
        0xf8000002 as ::core::ffi::c_ulong as uint32_t,
        0xe8000002 as ::core::ffi::c_ulong as uint32_t,
        0x98000002 as ::core::ffi::c_ulong as uint32_t,
        0xa8000002 as ::core::ffi::c_ulong as uint32_t,
        0xb8000005 as ::core::ffi::c_ulong as uint32_t,
        0xb0000005 as ::core::ffi::c_ulong as uint32_t,
        0xa0000005 as ::core::ffi::c_ulong as uint32_t,
        0xd8000005 as ::core::ffi::c_ulong as uint32_t,
        0xc8000005 as ::core::ffi::c_ulong as uint32_t,
        0xe0000005 as ::core::ffi::c_ulong as uint32_t,
        0x90000005 as ::core::ffi::c_ulong as uint32_t,
        0xd0000005 as ::core::ffi::c_ulong as uint32_t,
        0x88000005 as ::core::ffi::c_ulong as uint32_t,
        0xc0000005 as ::core::ffi::c_ulong as uint32_t,
        0x80000005 as ::core::ffi::c_ulong as uint32_t,
        0xf0000005 as ::core::ffi::c_ulong as uint32_t,
        0xf8000005 as ::core::ffi::c_ulong as uint32_t,
        0xe8000005 as ::core::ffi::c_ulong as uint32_t,
        0x98000005 as ::core::ffi::c_ulong as uint32_t,
        0xa8000005 as ::core::ffi::c_ulong as uint32_t,
        0x38000004 as ::core::ffi::c_ulong as uint32_t,
        0x30000004 as ::core::ffi::c_ulong as uint32_t,
        0x20000004 as ::core::ffi::c_ulong as uint32_t,
        0x58000004 as ::core::ffi::c_ulong as uint32_t,
        0x48000004 as ::core::ffi::c_ulong as uint32_t,
        0x60000004 as ::core::ffi::c_ulong as uint32_t,
        0x10000004 as ::core::ffi::c_ulong as uint32_t,
        0x50000004 as ::core::ffi::c_ulong as uint32_t,
        0x8000004 as ::core::ffi::c_ulong as uint32_t,
        0x40000004 as ::core::ffi::c_ulong as uint32_t,
        0x4 as ::core::ffi::c_ulong as uint32_t,
        0x70000004 as ::core::ffi::c_ulong as uint32_t,
        0x78000004 as ::core::ffi::c_ulong as uint32_t,
        0x68000004 as ::core::ffi::c_ulong as uint32_t,
        0x18000004 as ::core::ffi::c_ulong as uint32_t,
        0x28000004 as ::core::ffi::c_ulong as uint32_t,
        0x38000007 as ::core::ffi::c_ulong as uint32_t,
        0x30000007 as ::core::ffi::c_ulong as uint32_t,
        0x20000007 as ::core::ffi::c_ulong as uint32_t,
        0x58000007 as ::core::ffi::c_ulong as uint32_t,
        0x48000007 as ::core::ffi::c_ulong as uint32_t,
        0x60000007 as ::core::ffi::c_ulong as uint32_t,
        0x10000007 as ::core::ffi::c_ulong as uint32_t,
        0x50000007 as ::core::ffi::c_ulong as uint32_t,
        0x8000007 as ::core::ffi::c_ulong as uint32_t,
        0x40000007 as ::core::ffi::c_ulong as uint32_t,
        0x7 as ::core::ffi::c_ulong as uint32_t,
        0x70000007 as ::core::ffi::c_ulong as uint32_t,
        0x78000007 as ::core::ffi::c_ulong as uint32_t,
        0x68000007 as ::core::ffi::c_ulong as uint32_t,
        0x18000007 as ::core::ffi::c_ulong as uint32_t,
        0x28000007 as ::core::ffi::c_ulong as uint32_t,
        0x38000006 as ::core::ffi::c_ulong as uint32_t,
        0x30000006 as ::core::ffi::c_ulong as uint32_t,
        0x20000006 as ::core::ffi::c_ulong as uint32_t,
        0x58000006 as ::core::ffi::c_ulong as uint32_t,
        0x48000006 as ::core::ffi::c_ulong as uint32_t,
        0x60000006 as ::core::ffi::c_ulong as uint32_t,
        0x10000006 as ::core::ffi::c_ulong as uint32_t,
        0x50000006 as ::core::ffi::c_ulong as uint32_t,
        0x8000006 as ::core::ffi::c_ulong as uint32_t,
        0x40000006 as ::core::ffi::c_ulong as uint32_t,
        0x6 as ::core::ffi::c_ulong as uint32_t,
        0x70000006 as ::core::ffi::c_ulong as uint32_t,
        0x78000006 as ::core::ffi::c_ulong as uint32_t,
        0x68000006 as ::core::ffi::c_ulong as uint32_t,
        0x18000006 as ::core::ffi::c_ulong as uint32_t,
        0x28000006 as ::core::ffi::c_ulong as uint32_t,
        0xb8000001 as ::core::ffi::c_ulong as uint32_t,
        0xb0000001 as ::core::ffi::c_ulong as uint32_t,
        0xa0000001 as ::core::ffi::c_ulong as uint32_t,
        0xd8000001 as ::core::ffi::c_ulong as uint32_t,
        0xc8000001 as ::core::ffi::c_ulong as uint32_t,
        0xe0000001 as ::core::ffi::c_ulong as uint32_t,
        0x90000001 as ::core::ffi::c_ulong as uint32_t,
        0xd0000001 as ::core::ffi::c_ulong as uint32_t,
        0x88000001 as ::core::ffi::c_ulong as uint32_t,
        0xc0000001 as ::core::ffi::c_ulong as uint32_t,
        0x80000001 as ::core::ffi::c_ulong as uint32_t,
        0xf0000001 as ::core::ffi::c_ulong as uint32_t,
        0xf8000001 as ::core::ffi::c_ulong as uint32_t,
        0xe8000001 as ::core::ffi::c_ulong as uint32_t,
        0x98000001 as ::core::ffi::c_ulong as uint32_t,
        0xa8000001 as ::core::ffi::c_ulong as uint32_t,
    ],
    [
        0xe8 as ::core::ffi::c_ulong as uint32_t,
        0xf0 as ::core::ffi::c_ulong as uint32_t,
        0xa0 as ::core::ffi::c_ulong as uint32_t,
        0x88 as ::core::ffi::c_ulong as uint32_t,
        0xb8 as ::core::ffi::c_ulong as uint32_t,
        0x80 as ::core::ffi::c_ulong as uint32_t,
        0xa8 as ::core::ffi::c_ulong as uint32_t,
        0xd0 as ::core::ffi::c_ulong as uint32_t,
        0x98 as ::core::ffi::c_ulong as uint32_t,
        0xe0 as ::core::ffi::c_ulong as uint32_t,
        0xc0 as ::core::ffi::c_ulong as uint32_t,
        0xf8 as ::core::ffi::c_ulong as uint32_t,
        0xb0 as ::core::ffi::c_ulong as uint32_t,
        0x90 as ::core::ffi::c_ulong as uint32_t,
        0xc8 as ::core::ffi::c_ulong as uint32_t,
        0xd8 as ::core::ffi::c_ulong as uint32_t,
        0x1e8 as ::core::ffi::c_ulong as uint32_t,
        0x1f0 as ::core::ffi::c_ulong as uint32_t,
        0x1a0 as ::core::ffi::c_ulong as uint32_t,
        0x188 as ::core::ffi::c_ulong as uint32_t,
        0x1b8 as ::core::ffi::c_ulong as uint32_t,
        0x180 as ::core::ffi::c_ulong as uint32_t,
        0x1a8 as ::core::ffi::c_ulong as uint32_t,
        0x1d0 as ::core::ffi::c_ulong as uint32_t,
        0x198 as ::core::ffi::c_ulong as uint32_t,
        0x1e0 as ::core::ffi::c_ulong as uint32_t,
        0x1c0 as ::core::ffi::c_ulong as uint32_t,
        0x1f8 as ::core::ffi::c_ulong as uint32_t,
        0x1b0 as ::core::ffi::c_ulong as uint32_t,
        0x190 as ::core::ffi::c_ulong as uint32_t,
        0x1c8 as ::core::ffi::c_ulong as uint32_t,
        0x1d8 as ::core::ffi::c_ulong as uint32_t,
        0x568 as ::core::ffi::c_ulong as uint32_t,
        0x570 as ::core::ffi::c_ulong as uint32_t,
        0x520 as ::core::ffi::c_ulong as uint32_t,
        0x508 as ::core::ffi::c_ulong as uint32_t,
        0x538 as ::core::ffi::c_ulong as uint32_t,
        0x500 as ::core::ffi::c_ulong as uint32_t,
        0x528 as ::core::ffi::c_ulong as uint32_t,
        0x550 as ::core::ffi::c_ulong as uint32_t,
        0x518 as ::core::ffi::c_ulong as uint32_t,
        0x560 as ::core::ffi::c_ulong as uint32_t,
        0x540 as ::core::ffi::c_ulong as uint32_t,
        0x578 as ::core::ffi::c_ulong as uint32_t,
        0x530 as ::core::ffi::c_ulong as uint32_t,
        0x510 as ::core::ffi::c_ulong as uint32_t,
        0x548 as ::core::ffi::c_ulong as uint32_t,
        0x558 as ::core::ffi::c_ulong as uint32_t,
        0x4e8 as ::core::ffi::c_ulong as uint32_t,
        0x4f0 as ::core::ffi::c_ulong as uint32_t,
        0x4a0 as ::core::ffi::c_ulong as uint32_t,
        0x488 as ::core::ffi::c_ulong as uint32_t,
        0x4b8 as ::core::ffi::c_ulong as uint32_t,
        0x480 as ::core::ffi::c_ulong as uint32_t,
        0x4a8 as ::core::ffi::c_ulong as uint32_t,
        0x4d0 as ::core::ffi::c_ulong as uint32_t,
        0x498 as ::core::ffi::c_ulong as uint32_t,
        0x4e0 as ::core::ffi::c_ulong as uint32_t,
        0x4c0 as ::core::ffi::c_ulong as uint32_t,
        0x4f8 as ::core::ffi::c_ulong as uint32_t,
        0x4b0 as ::core::ffi::c_ulong as uint32_t,
        0x490 as ::core::ffi::c_ulong as uint32_t,
        0x4c8 as ::core::ffi::c_ulong as uint32_t,
        0x4d8 as ::core::ffi::c_ulong as uint32_t,
        0x2e8 as ::core::ffi::c_ulong as uint32_t,
        0x2f0 as ::core::ffi::c_ulong as uint32_t,
        0x2a0 as ::core::ffi::c_ulong as uint32_t,
        0x288 as ::core::ffi::c_ulong as uint32_t,
        0x2b8 as ::core::ffi::c_ulong as uint32_t,
        0x280 as ::core::ffi::c_ulong as uint32_t,
        0x2a8 as ::core::ffi::c_ulong as uint32_t,
        0x2d0 as ::core::ffi::c_ulong as uint32_t,
        0x298 as ::core::ffi::c_ulong as uint32_t,
        0x2e0 as ::core::ffi::c_ulong as uint32_t,
        0x2c0 as ::core::ffi::c_ulong as uint32_t,
        0x2f8 as ::core::ffi::c_ulong as uint32_t,
        0x2b0 as ::core::ffi::c_ulong as uint32_t,
        0x290 as ::core::ffi::c_ulong as uint32_t,
        0x2c8 as ::core::ffi::c_ulong as uint32_t,
        0x2d8 as ::core::ffi::c_ulong as uint32_t,
        0x5e8 as ::core::ffi::c_ulong as uint32_t,
        0x5f0 as ::core::ffi::c_ulong as uint32_t,
        0x5a0 as ::core::ffi::c_ulong as uint32_t,
        0x588 as ::core::ffi::c_ulong as uint32_t,
        0x5b8 as ::core::ffi::c_ulong as uint32_t,
        0x580 as ::core::ffi::c_ulong as uint32_t,
        0x5a8 as ::core::ffi::c_ulong as uint32_t,
        0x5d0 as ::core::ffi::c_ulong as uint32_t,
        0x598 as ::core::ffi::c_ulong as uint32_t,
        0x5e0 as ::core::ffi::c_ulong as uint32_t,
        0x5c0 as ::core::ffi::c_ulong as uint32_t,
        0x5f8 as ::core::ffi::c_ulong as uint32_t,
        0x5b0 as ::core::ffi::c_ulong as uint32_t,
        0x590 as ::core::ffi::c_ulong as uint32_t,
        0x5c8 as ::core::ffi::c_ulong as uint32_t,
        0x5d8 as ::core::ffi::c_ulong as uint32_t,
        0x268 as ::core::ffi::c_ulong as uint32_t,
        0x270 as ::core::ffi::c_ulong as uint32_t,
        0x220 as ::core::ffi::c_ulong as uint32_t,
        0x208 as ::core::ffi::c_ulong as uint32_t,
        0x238 as ::core::ffi::c_ulong as uint32_t,
        0x200 as ::core::ffi::c_ulong as uint32_t,
        0x228 as ::core::ffi::c_ulong as uint32_t,
        0x250 as ::core::ffi::c_ulong as uint32_t,
        0x218 as ::core::ffi::c_ulong as uint32_t,
        0x260 as ::core::ffi::c_ulong as uint32_t,
        0x240 as ::core::ffi::c_ulong as uint32_t,
        0x278 as ::core::ffi::c_ulong as uint32_t,
        0x230 as ::core::ffi::c_ulong as uint32_t,
        0x210 as ::core::ffi::c_ulong as uint32_t,
        0x248 as ::core::ffi::c_ulong as uint32_t,
        0x258 as ::core::ffi::c_ulong as uint32_t,
        0x7e8 as ::core::ffi::c_ulong as uint32_t,
        0x7f0 as ::core::ffi::c_ulong as uint32_t,
        0x7a0 as ::core::ffi::c_ulong as uint32_t,
        0x788 as ::core::ffi::c_ulong as uint32_t,
        0x7b8 as ::core::ffi::c_ulong as uint32_t,
        0x780 as ::core::ffi::c_ulong as uint32_t,
        0x7a8 as ::core::ffi::c_ulong as uint32_t,
        0x7d0 as ::core::ffi::c_ulong as uint32_t,
        0x798 as ::core::ffi::c_ulong as uint32_t,
        0x7e0 as ::core::ffi::c_ulong as uint32_t,
        0x7c0 as ::core::ffi::c_ulong as uint32_t,
        0x7f8 as ::core::ffi::c_ulong as uint32_t,
        0x7b0 as ::core::ffi::c_ulong as uint32_t,
        0x790 as ::core::ffi::c_ulong as uint32_t,
        0x7c8 as ::core::ffi::c_ulong as uint32_t,
        0x7d8 as ::core::ffi::c_ulong as uint32_t,
        0x468 as ::core::ffi::c_ulong as uint32_t,
        0x470 as ::core::ffi::c_ulong as uint32_t,
        0x420 as ::core::ffi::c_ulong as uint32_t,
        0x408 as ::core::ffi::c_ulong as uint32_t,
        0x438 as ::core::ffi::c_ulong as uint32_t,
        0x400 as ::core::ffi::c_ulong as uint32_t,
        0x428 as ::core::ffi::c_ulong as uint32_t,
        0x450 as ::core::ffi::c_ulong as uint32_t,
        0x418 as ::core::ffi::c_ulong as uint32_t,
        0x460 as ::core::ffi::c_ulong as uint32_t,
        0x440 as ::core::ffi::c_ulong as uint32_t,
        0x478 as ::core::ffi::c_ulong as uint32_t,
        0x430 as ::core::ffi::c_ulong as uint32_t,
        0x410 as ::core::ffi::c_ulong as uint32_t,
        0x448 as ::core::ffi::c_ulong as uint32_t,
        0x458 as ::core::ffi::c_ulong as uint32_t,
        0x368 as ::core::ffi::c_ulong as uint32_t,
        0x370 as ::core::ffi::c_ulong as uint32_t,
        0x320 as ::core::ffi::c_ulong as uint32_t,
        0x308 as ::core::ffi::c_ulong as uint32_t,
        0x338 as ::core::ffi::c_ulong as uint32_t,
        0x300 as ::core::ffi::c_ulong as uint32_t,
        0x328 as ::core::ffi::c_ulong as uint32_t,
        0x350 as ::core::ffi::c_ulong as uint32_t,
        0x318 as ::core::ffi::c_ulong as uint32_t,
        0x360 as ::core::ffi::c_ulong as uint32_t,
        0x340 as ::core::ffi::c_ulong as uint32_t,
        0x378 as ::core::ffi::c_ulong as uint32_t,
        0x330 as ::core::ffi::c_ulong as uint32_t,
        0x310 as ::core::ffi::c_ulong as uint32_t,
        0x348 as ::core::ffi::c_ulong as uint32_t,
        0x358 as ::core::ffi::c_ulong as uint32_t,
        0x3e8 as ::core::ffi::c_ulong as uint32_t,
        0x3f0 as ::core::ffi::c_ulong as uint32_t,
        0x3a0 as ::core::ffi::c_ulong as uint32_t,
        0x388 as ::core::ffi::c_ulong as uint32_t,
        0x3b8 as ::core::ffi::c_ulong as uint32_t,
        0x380 as ::core::ffi::c_ulong as uint32_t,
        0x3a8 as ::core::ffi::c_ulong as uint32_t,
        0x3d0 as ::core::ffi::c_ulong as uint32_t,
        0x398 as ::core::ffi::c_ulong as uint32_t,
        0x3e0 as ::core::ffi::c_ulong as uint32_t,
        0x3c0 as ::core::ffi::c_ulong as uint32_t,
        0x3f8 as ::core::ffi::c_ulong as uint32_t,
        0x3b0 as ::core::ffi::c_ulong as uint32_t,
        0x390 as ::core::ffi::c_ulong as uint32_t,
        0x3c8 as ::core::ffi::c_ulong as uint32_t,
        0x3d8 as ::core::ffi::c_ulong as uint32_t,
        0x768 as ::core::ffi::c_ulong as uint32_t,
        0x770 as ::core::ffi::c_ulong as uint32_t,
        0x720 as ::core::ffi::c_ulong as uint32_t,
        0x708 as ::core::ffi::c_ulong as uint32_t,
        0x738 as ::core::ffi::c_ulong as uint32_t,
        0x700 as ::core::ffi::c_ulong as uint32_t,
        0x728 as ::core::ffi::c_ulong as uint32_t,
        0x750 as ::core::ffi::c_ulong as uint32_t,
        0x718 as ::core::ffi::c_ulong as uint32_t,
        0x760 as ::core::ffi::c_ulong as uint32_t,
        0x740 as ::core::ffi::c_ulong as uint32_t,
        0x778 as ::core::ffi::c_ulong as uint32_t,
        0x730 as ::core::ffi::c_ulong as uint32_t,
        0x710 as ::core::ffi::c_ulong as uint32_t,
        0x748 as ::core::ffi::c_ulong as uint32_t,
        0x758 as ::core::ffi::c_ulong as uint32_t,
        0x6e8 as ::core::ffi::c_ulong as uint32_t,
        0x6f0 as ::core::ffi::c_ulong as uint32_t,
        0x6a0 as ::core::ffi::c_ulong as uint32_t,
        0x688 as ::core::ffi::c_ulong as uint32_t,
        0x6b8 as ::core::ffi::c_ulong as uint32_t,
        0x680 as ::core::ffi::c_ulong as uint32_t,
        0x6a8 as ::core::ffi::c_ulong as uint32_t,
        0x6d0 as ::core::ffi::c_ulong as uint32_t,
        0x698 as ::core::ffi::c_ulong as uint32_t,
        0x6e0 as ::core::ffi::c_ulong as uint32_t,
        0x6c0 as ::core::ffi::c_ulong as uint32_t,
        0x6f8 as ::core::ffi::c_ulong as uint32_t,
        0x6b0 as ::core::ffi::c_ulong as uint32_t,
        0x690 as ::core::ffi::c_ulong as uint32_t,
        0x6c8 as ::core::ffi::c_ulong as uint32_t,
        0x6d8 as ::core::ffi::c_ulong as uint32_t,
        0x68 as ::core::ffi::c_ulong as uint32_t,
        0x70 as ::core::ffi::c_ulong as uint32_t,
        0x20 as ::core::ffi::c_ulong as uint32_t,
        0x8 as ::core::ffi::c_ulong as uint32_t,
        0x38 as ::core::ffi::c_ulong as uint32_t,
        0 as ::core::ffi::c_ulong as uint32_t,
        0x28 as ::core::ffi::c_ulong as uint32_t,
        0x50 as ::core::ffi::c_ulong as uint32_t,
        0x18 as ::core::ffi::c_ulong as uint32_t,
        0x60 as ::core::ffi::c_ulong as uint32_t,
        0x40 as ::core::ffi::c_ulong as uint32_t,
        0x78 as ::core::ffi::c_ulong as uint32_t,
        0x30 as ::core::ffi::c_ulong as uint32_t,
        0x10 as ::core::ffi::c_ulong as uint32_t,
        0x48 as ::core::ffi::c_ulong as uint32_t,
        0x58 as ::core::ffi::c_ulong as uint32_t,
        0x168 as ::core::ffi::c_ulong as uint32_t,
        0x170 as ::core::ffi::c_ulong as uint32_t,
        0x120 as ::core::ffi::c_ulong as uint32_t,
        0x108 as ::core::ffi::c_ulong as uint32_t,
        0x138 as ::core::ffi::c_ulong as uint32_t,
        0x100 as ::core::ffi::c_ulong as uint32_t,
        0x128 as ::core::ffi::c_ulong as uint32_t,
        0x150 as ::core::ffi::c_ulong as uint32_t,
        0x118 as ::core::ffi::c_ulong as uint32_t,
        0x160 as ::core::ffi::c_ulong as uint32_t,
        0x140 as ::core::ffi::c_ulong as uint32_t,
        0x178 as ::core::ffi::c_ulong as uint32_t,
        0x130 as ::core::ffi::c_ulong as uint32_t,
        0x110 as ::core::ffi::c_ulong as uint32_t,
        0x148 as ::core::ffi::c_ulong as uint32_t,
        0x158 as ::core::ffi::c_ulong as uint32_t,
        0x668 as ::core::ffi::c_ulong as uint32_t,
        0x670 as ::core::ffi::c_ulong as uint32_t,
        0x620 as ::core::ffi::c_ulong as uint32_t,
        0x608 as ::core::ffi::c_ulong as uint32_t,
        0x638 as ::core::ffi::c_ulong as uint32_t,
        0x600 as ::core::ffi::c_ulong as uint32_t,
        0x628 as ::core::ffi::c_ulong as uint32_t,
        0x650 as ::core::ffi::c_ulong as uint32_t,
        0x618 as ::core::ffi::c_ulong as uint32_t,
        0x660 as ::core::ffi::c_ulong as uint32_t,
        0x640 as ::core::ffi::c_ulong as uint32_t,
        0x678 as ::core::ffi::c_ulong as uint32_t,
        0x630 as ::core::ffi::c_ulong as uint32_t,
        0x610 as ::core::ffi::c_ulong as uint32_t,
        0x648 as ::core::ffi::c_ulong as uint32_t,
        0x658 as ::core::ffi::c_ulong as uint32_t,
    ],
];
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
unsafe extern "C" fn run_static_initializers() {
    php_hash_gost_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"gost\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_GOST_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_GOSTInit as unsafe extern "C" fn(*mut PHP_GOST_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_GOST_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_GOSTUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_GOST_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_GOST_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_GOSTFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_GOST_CTX) -> (),
            )),
            hash_copy: Some(
                php_hash_copy
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> zend_result,
            ),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_gost_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_GOST_SPEC.as_ptr(),
            digest_size: 32 as size_t,
            block_size: 32 as size_t,
            context_size: ::core::mem::size_of::<PHP_GOST_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_gost_crypto_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"gost-crypto\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_GOST_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_GOSTInitCrypto as unsafe extern "C" fn(*mut PHP_GOST_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_GOST_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_GOSTUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_GOST_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_GOST_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_GOSTFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_GOST_CTX) -> (),
            )),
            hash_copy: Some(
                php_hash_copy
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> zend_result,
            ),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_gost_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_GOST_SPEC.as_ptr(),
            digest_size: 32 as size_t,
            block_size: 32 as size_t,
            context_size: ::core::mem::size_of::<PHP_GOST_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
