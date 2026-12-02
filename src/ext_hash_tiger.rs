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
pub struct PHP_TIGER_CTX {
    pub state: [uint64_t; 3],
    pub passed: uint64_t,
    pub buffer: [::core::ffi::c_uchar; 64],
    pub length: uint32_t,
    pub passes: [u8; 1],
    pub c2rust_padding: [u8; 3],
}

impl PHP_TIGER_CTX {
    /// Bitfield accessors (c2rust-bitfields is not a dependency):
    /// the C field is `unsigned int passes:1`, bit 0 of this byte.
    pub fn passes(&self) -> ::core::ffi::c_uint {
        (self.passes[0] & 1) as ::core::ffi::c_uint
    }
    pub fn set_passes(&mut self, v: ::core::ffi::c_uint) {
        self.passes[0] = (self.passes[0] & !1) | (v as u8 & 1);
    }
}
pub const PHP_HASH_SERIALIZE_MAGIC_SPEC: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn TigerFinalize(mut context: *mut PHP_TIGER_CTX) {
    (*context).passed = (*context)
        .passed
        .wrapping_add(((*context).length as uint64_t) << 3 as ::core::ffi::c_int);
    let fresh0 = (*context).length;
    (*context).length = (*context).length.wrapping_add(1);
    (*context).buffer[fresh0 as usize] = 0x1 as ::core::ffi::c_uchar;
    if (*context).length.wrapping_rem(8 as uint32_t) != 0 {
        memset(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
                .offset((*context).length as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (8 as uint32_t).wrapping_sub((*context).length.wrapping_rem(8 as uint32_t)) as size_t,
        );
        (*context).length = (*context).length.wrapping_add(
            (8 as uint32_t).wrapping_sub((*context).length.wrapping_rem(8 as uint32_t)),
        );
    }
    if (*context).length > 56 as uint32_t {
        memset(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
                .offset((*context).length as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (64 as uint32_t).wrapping_sub((*context).length) as size_t,
        );
        let mut a: uint64_t = 0;
        let mut b: uint64_t = 0;
        let mut c: uint64_t = 0;
        let mut tmpa: uint64_t = 0;
        let mut x0: uint64_t = 0;
        let mut x1: uint64_t = 0;
        let mut x2: uint64_t = 0;
        let mut x3: uint64_t = 0;
        let mut x4: uint64_t = 0;
        let mut x5: uint64_t = 0;
        let mut x6: uint64_t = 0;
        let mut x7: uint64_t = 0;
        let mut aa: uint64_t = 0;
        let mut bb: uint64_t = 0;
        let mut cc: uint64_t = 0;
        let mut pass_no: ::core::ffi::c_uint = 0;
        a = (*context).state[0 as ::core::ffi::c_int as usize];
        b = (*context).state[1 as ::core::ffi::c_int as usize];
        c = (*context).state[2 as ::core::ffi::c_int as usize];
        x0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
            .offset(0 as ::core::ffi::c_int as isize);
        x1 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
            .offset(1 as ::core::ffi::c_int as isize);
        x2 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
            .offset(2 as ::core::ffi::c_int as isize);
        x3 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
            .offset(3 as ::core::ffi::c_int as isize);
        x4 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
            .offset(4 as ::core::ffi::c_int as isize);
        x5 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
            .offset(5 as ::core::ffi::c_int as isize);
        x6 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
            .offset(6 as ::core::ffi::c_int as isize);
        x7 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
            .offset(7 as ::core::ffi::c_int as isize);
        aa = a;
        bb = b;
        cc = c;
        c ^= x0;
        a = a.wrapping_sub(
            table[c as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b = b.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b = b.wrapping_mul(5 as uint64_t);
        a ^= x1;
        b = b.wrapping_sub(
            table[a as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c = c.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c = c.wrapping_mul(5 as uint64_t);
        b ^= x2;
        c = c.wrapping_sub(
            table[b as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a = a.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a = a.wrapping_mul(5 as uint64_t);
        c ^= x3;
        a = a.wrapping_sub(
            table[c as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b = b.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b = b.wrapping_mul(5 as uint64_t);
        a ^= x4;
        b = b.wrapping_sub(
            table[a as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c = c.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c = c.wrapping_mul(5 as uint64_t);
        b ^= x5;
        c = c.wrapping_sub(
            table[b as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a = a.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a = a.wrapping_mul(5 as uint64_t);
        c ^= x6;
        a = a.wrapping_sub(
            table[c as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b = b.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b = b.wrapping_mul(5 as uint64_t);
        a ^= x7;
        b = b.wrapping_sub(
            table[a as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c = c.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c = c.wrapping_mul(5 as uint64_t);
        x0 = (x0 as ::core::ffi::c_ulong)
            .wrapping_sub((x7 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
            as uint64_t as uint64_t;
        x1 ^= x0;
        x2 = x2.wrapping_add(x1);
        x3 = x3.wrapping_sub(x2 ^ !x1 << 19 as ::core::ffi::c_int);
        x4 ^= x3;
        x5 = x5.wrapping_add(x4);
        x6 = x6.wrapping_sub(x5 ^ !x4 >> 23 as ::core::ffi::c_int);
        x7 ^= x6;
        x0 = x0.wrapping_add(x7);
        x1 = x1.wrapping_sub(x0 ^ !x7 << 19 as ::core::ffi::c_int);
        x2 ^= x1;
        x3 = x3.wrapping_add(x2);
        x4 = x4.wrapping_sub(x3 ^ !x2 >> 23 as ::core::ffi::c_int);
        x5 ^= x4;
        x6 = x6.wrapping_add(x5);
        x7 = x7.wrapping_sub(x6 ^ 0x123456789abcdef as uint64_t);
        b ^= x0;
        c = c.wrapping_sub(
            table[b as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a = a.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a = a.wrapping_mul(7 as uint64_t);
        c ^= x1;
        a = a.wrapping_sub(
            table[c as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b = b.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b = b.wrapping_mul(7 as uint64_t);
        a ^= x2;
        b = b.wrapping_sub(
            table[a as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c = c.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c = c.wrapping_mul(7 as uint64_t);
        b ^= x3;
        c = c.wrapping_sub(
            table[b as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a = a.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a = a.wrapping_mul(7 as uint64_t);
        c ^= x4;
        a = a.wrapping_sub(
            table[c as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b = b.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b = b.wrapping_mul(7 as uint64_t);
        a ^= x5;
        b = b.wrapping_sub(
            table[a as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c = c.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c = c.wrapping_mul(7 as uint64_t);
        b ^= x6;
        c = c.wrapping_sub(
            table[b as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a = a.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a = a.wrapping_mul(7 as uint64_t);
        c ^= x7;
        a = a.wrapping_sub(
            table[c as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b = b.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b = b.wrapping_mul(7 as uint64_t);
        x0 = (x0 as ::core::ffi::c_ulong)
            .wrapping_sub((x7 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
            as uint64_t as uint64_t;
        x1 ^= x0;
        x2 = x2.wrapping_add(x1);
        x3 = x3.wrapping_sub(x2 ^ !x1 << 19 as ::core::ffi::c_int);
        x4 ^= x3;
        x5 = x5.wrapping_add(x4);
        x6 = x6.wrapping_sub(x5 ^ !x4 >> 23 as ::core::ffi::c_int);
        x7 ^= x6;
        x0 = x0.wrapping_add(x7);
        x1 = x1.wrapping_sub(x0 ^ !x7 << 19 as ::core::ffi::c_int);
        x2 ^= x1;
        x3 = x3.wrapping_add(x2);
        x4 = x4.wrapping_sub(x3 ^ !x2 >> 23 as ::core::ffi::c_int);
        x5 ^= x4;
        x6 = x6.wrapping_add(x5);
        x7 = x7.wrapping_sub(x6 ^ 0x123456789abcdef as uint64_t);
        a ^= x0;
        b = b.wrapping_sub(
            table[a as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c = c.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c = c.wrapping_mul(9 as uint64_t);
        b ^= x1;
        c = c.wrapping_sub(
            table[b as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a = a.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a = a.wrapping_mul(9 as uint64_t);
        c ^= x2;
        a = a.wrapping_sub(
            table[c as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b = b.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b = b.wrapping_mul(9 as uint64_t);
        a ^= x3;
        b = b.wrapping_sub(
            table[a as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c = c.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c = c.wrapping_mul(9 as uint64_t);
        b ^= x4;
        c = c.wrapping_sub(
            table[b as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a = a.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a = a.wrapping_mul(9 as uint64_t);
        c ^= x5;
        a = a.wrapping_sub(
            table[c as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b = b.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b = b.wrapping_mul(9 as uint64_t);
        a ^= x6;
        b = b.wrapping_sub(
            table[a as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c = c.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c = c.wrapping_mul(9 as uint64_t);
        b ^= x7;
        c = c.wrapping_sub(
            table[b as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a = a.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a = a.wrapping_mul(9 as uint64_t);
        pass_no = 0 as ::core::ffi::c_uint;
        while pass_no < (*context).passes() {
            x0 = (x0 as ::core::ffi::c_ulong)
                .wrapping_sub((x7 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
                as uint64_t as uint64_t;
            x1 ^= x0;
            x2 = x2.wrapping_add(x1);
            x3 = x3.wrapping_sub(x2 ^ !x1 << 19 as ::core::ffi::c_int);
            x4 ^= x3;
            x5 = x5.wrapping_add(x4);
            x6 = x6.wrapping_sub(x5 ^ !x4 >> 23 as ::core::ffi::c_int);
            x7 ^= x6;
            x0 = x0.wrapping_add(x7);
            x1 = x1.wrapping_sub(x0 ^ !x7 << 19 as ::core::ffi::c_int);
            x2 ^= x1;
            x3 = x3.wrapping_add(x2);
            x4 = x4.wrapping_sub(x3 ^ !x2 >> 23 as ::core::ffi::c_int);
            x5 ^= x4;
            x6 = x6.wrapping_add(x5);
            x7 = x7.wrapping_sub(x6 ^ 0x123456789abcdef as uint64_t);
            c ^= x0;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(9 as uint64_t);
            a ^= x1;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(9 as uint64_t);
            b ^= x2;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(9 as uint64_t);
            c ^= x3;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(9 as uint64_t);
            a ^= x4;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(9 as uint64_t);
            b ^= x5;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(9 as uint64_t);
            c ^= x6;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(9 as uint64_t);
            a ^= x7;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(9 as uint64_t);
            tmpa = a;
            a = c;
            c = b;
            b = tmpa;
            pass_no = pass_no.wrapping_add(1);
        }
        a ^= aa;
        b = b.wrapping_sub(bb);
        c = c.wrapping_add(cc);
        (*context).state[0 as ::core::ffi::c_int as usize] = a;
        (*context).state[1 as ::core::ffi::c_int as usize] = b;
        (*context).state[2 as ::core::ffi::c_int as usize] = c;
        memset(
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            56 as size_t,
        );
    } else {
        memset(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
                .offset((*context).length as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (56 as uint32_t).wrapping_sub((*context).length) as size_t,
        );
    }
    memcpy(
        (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
            .offset(56 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
            as *mut ::core::ffi::c_void,
        &raw mut (*context).passed as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint64_t>() as size_t,
    );
    let mut a_0: uint64_t = 0;
    let mut b_0: uint64_t = 0;
    let mut c_0: uint64_t = 0;
    let mut tmpa_0: uint64_t = 0;
    let mut x0_0: uint64_t = 0;
    let mut x1_0: uint64_t = 0;
    let mut x2_0: uint64_t = 0;
    let mut x3_0: uint64_t = 0;
    let mut x4_0: uint64_t = 0;
    let mut x5_0: uint64_t = 0;
    let mut x6_0: uint64_t = 0;
    let mut x7_0: uint64_t = 0;
    let mut aa_0: uint64_t = 0;
    let mut bb_0: uint64_t = 0;
    let mut cc_0: uint64_t = 0;
    let mut pass_no_0: ::core::ffi::c_uint = 0;
    a_0 = (*context).state[0 as ::core::ffi::c_int as usize];
    b_0 = (*context).state[1 as ::core::ffi::c_int as usize];
    c_0 = (*context).state[2 as ::core::ffi::c_int as usize];
    x0_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
        .offset(0 as ::core::ffi::c_int as isize);
    x1_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
        .offset(1 as ::core::ffi::c_int as isize);
    x2_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
        .offset(2 as ::core::ffi::c_int as isize);
    x3_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
        .offset(3 as ::core::ffi::c_int as isize);
    x4_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
        .offset(4 as ::core::ffi::c_int as isize);
    x5_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
        .offset(5 as ::core::ffi::c_int as isize);
    x6_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
        .offset(6 as ::core::ffi::c_int as isize);
    x7_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut uint64_t)
        .offset(7 as ::core::ffi::c_int as isize);
    aa_0 = a_0;
    bb_0 = b_0;
    cc_0 = c_0;
    c_0 ^= x0_0;
    a_0 = a_0.wrapping_sub(
        table[c_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    b_0 = b_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    b_0 = b_0.wrapping_mul(5 as uint64_t);
    a_0 ^= x1_0;
    b_0 = b_0.wrapping_sub(
        table[a_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    c_0 = c_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    c_0 = c_0.wrapping_mul(5 as uint64_t);
    b_0 ^= x2_0;
    c_0 = c_0.wrapping_sub(
        table[b_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    a_0 = a_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    a_0 = a_0.wrapping_mul(5 as uint64_t);
    c_0 ^= x3_0;
    a_0 = a_0.wrapping_sub(
        table[c_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    b_0 = b_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    b_0 = b_0.wrapping_mul(5 as uint64_t);
    a_0 ^= x4_0;
    b_0 = b_0.wrapping_sub(
        table[a_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    c_0 = c_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    c_0 = c_0.wrapping_mul(5 as uint64_t);
    b_0 ^= x5_0;
    c_0 = c_0.wrapping_sub(
        table[b_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    a_0 = a_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    a_0 = a_0.wrapping_mul(5 as uint64_t);
    c_0 ^= x6_0;
    a_0 = a_0.wrapping_sub(
        table[c_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    b_0 = b_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    b_0 = b_0.wrapping_mul(5 as uint64_t);
    a_0 ^= x7_0;
    b_0 = b_0.wrapping_sub(
        table[a_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    c_0 = c_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    c_0 = c_0.wrapping_mul(5 as uint64_t);
    x0_0 = (x0_0 as ::core::ffi::c_ulong)
        .wrapping_sub((x7_0 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
        as uint64_t as uint64_t;
    x1_0 ^= x0_0;
    x2_0 = x2_0.wrapping_add(x1_0);
    x3_0 = x3_0.wrapping_sub(x2_0 ^ !x1_0 << 19 as ::core::ffi::c_int);
    x4_0 ^= x3_0;
    x5_0 = x5_0.wrapping_add(x4_0);
    x6_0 = x6_0.wrapping_sub(x5_0 ^ !x4_0 >> 23 as ::core::ffi::c_int);
    x7_0 ^= x6_0;
    x0_0 = x0_0.wrapping_add(x7_0);
    x1_0 = x1_0.wrapping_sub(x0_0 ^ !x7_0 << 19 as ::core::ffi::c_int);
    x2_0 ^= x1_0;
    x3_0 = x3_0.wrapping_add(x2_0);
    x4_0 = x4_0.wrapping_sub(x3_0 ^ !x2_0 >> 23 as ::core::ffi::c_int);
    x5_0 ^= x4_0;
    x6_0 = x6_0.wrapping_add(x5_0);
    x7_0 = x7_0.wrapping_sub(x6_0 ^ 0x123456789abcdef as uint64_t);
    b_0 ^= x0_0;
    c_0 = c_0.wrapping_sub(
        table[b_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    a_0 = a_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    a_0 = a_0.wrapping_mul(7 as uint64_t);
    c_0 ^= x1_0;
    a_0 = a_0.wrapping_sub(
        table[c_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    b_0 = b_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    b_0 = b_0.wrapping_mul(7 as uint64_t);
    a_0 ^= x2_0;
    b_0 = b_0.wrapping_sub(
        table[a_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    c_0 = c_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    c_0 = c_0.wrapping_mul(7 as uint64_t);
    b_0 ^= x3_0;
    c_0 = c_0.wrapping_sub(
        table[b_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    a_0 = a_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    a_0 = a_0.wrapping_mul(7 as uint64_t);
    c_0 ^= x4_0;
    a_0 = a_0.wrapping_sub(
        table[c_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    b_0 = b_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    b_0 = b_0.wrapping_mul(7 as uint64_t);
    a_0 ^= x5_0;
    b_0 = b_0.wrapping_sub(
        table[a_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    c_0 = c_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    c_0 = c_0.wrapping_mul(7 as uint64_t);
    b_0 ^= x6_0;
    c_0 = c_0.wrapping_sub(
        table[b_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    a_0 = a_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    a_0 = a_0.wrapping_mul(7 as uint64_t);
    c_0 ^= x7_0;
    a_0 = a_0.wrapping_sub(
        table[c_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    b_0 = b_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    b_0 = b_0.wrapping_mul(7 as uint64_t);
    x0_0 = (x0_0 as ::core::ffi::c_ulong)
        .wrapping_sub((x7_0 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
        as uint64_t as uint64_t;
    x1_0 ^= x0_0;
    x2_0 = x2_0.wrapping_add(x1_0);
    x3_0 = x3_0.wrapping_sub(x2_0 ^ !x1_0 << 19 as ::core::ffi::c_int);
    x4_0 ^= x3_0;
    x5_0 = x5_0.wrapping_add(x4_0);
    x6_0 = x6_0.wrapping_sub(x5_0 ^ !x4_0 >> 23 as ::core::ffi::c_int);
    x7_0 ^= x6_0;
    x0_0 = x0_0.wrapping_add(x7_0);
    x1_0 = x1_0.wrapping_sub(x0_0 ^ !x7_0 << 19 as ::core::ffi::c_int);
    x2_0 ^= x1_0;
    x3_0 = x3_0.wrapping_add(x2_0);
    x4_0 = x4_0.wrapping_sub(x3_0 ^ !x2_0 >> 23 as ::core::ffi::c_int);
    x5_0 ^= x4_0;
    x6_0 = x6_0.wrapping_add(x5_0);
    x7_0 = x7_0.wrapping_sub(x6_0 ^ 0x123456789abcdef as uint64_t);
    a_0 ^= x0_0;
    b_0 = b_0.wrapping_sub(
        table[a_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    c_0 = c_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    c_0 = c_0.wrapping_mul(9 as uint64_t);
    b_0 ^= x1_0;
    c_0 = c_0.wrapping_sub(
        table[b_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    a_0 = a_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    a_0 = a_0.wrapping_mul(9 as uint64_t);
    c_0 ^= x2_0;
    a_0 = a_0.wrapping_sub(
        table[c_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    b_0 = b_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    b_0 = b_0.wrapping_mul(9 as uint64_t);
    a_0 ^= x3_0;
    b_0 = b_0.wrapping_sub(
        table[a_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    c_0 = c_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    c_0 = c_0.wrapping_mul(9 as uint64_t);
    b_0 ^= x4_0;
    c_0 = c_0.wrapping_sub(
        table[b_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    a_0 = a_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    a_0 = a_0.wrapping_mul(9 as uint64_t);
    c_0 ^= x5_0;
    a_0 = a_0.wrapping_sub(
        table[c_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    b_0 = b_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    b_0 = b_0.wrapping_mul(9 as uint64_t);
    a_0 ^= x6_0;
    b_0 = b_0.wrapping_sub(
        table[a_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    c_0 = c_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    c_0 = c_0.wrapping_mul(9 as uint64_t);
    b_0 ^= x7_0;
    c_0 = c_0.wrapping_sub(
        table[b_0 as ::core::ffi::c_uchar as usize]
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                ),
    );
    a_0 = a_0.wrapping_add(
        *(&raw const table as *const uint64_t)
            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
            .offset(
                (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as isize,
            )
            ^ *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ *(&raw const table as *const uint64_t)
                .offset(256 as ::core::ffi::c_int as isize)
                .offset(
                    ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
            ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                as ::core::ffi::c_uchar as usize],
    );
    a_0 = a_0.wrapping_mul(9 as uint64_t);
    pass_no_0 = 0 as ::core::ffi::c_uint;
    while pass_no_0 < (*context).passes() {
        x0_0 = (x0_0 as ::core::ffi::c_ulong)
            .wrapping_sub((x7_0 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
            as uint64_t as uint64_t;
        x1_0 ^= x0_0;
        x2_0 = x2_0.wrapping_add(x1_0);
        x3_0 = x3_0.wrapping_sub(x2_0 ^ !x1_0 << 19 as ::core::ffi::c_int);
        x4_0 ^= x3_0;
        x5_0 = x5_0.wrapping_add(x4_0);
        x6_0 = x6_0.wrapping_sub(x5_0 ^ !x4_0 >> 23 as ::core::ffi::c_int);
        x7_0 ^= x6_0;
        x0_0 = x0_0.wrapping_add(x7_0);
        x1_0 = x1_0.wrapping_sub(x0_0 ^ !x7_0 << 19 as ::core::ffi::c_int);
        x2_0 ^= x1_0;
        x3_0 = x3_0.wrapping_add(x2_0);
        x4_0 = x4_0.wrapping_sub(x3_0 ^ !x2_0 >> 23 as ::core::ffi::c_int);
        x5_0 ^= x4_0;
        x6_0 = x6_0.wrapping_add(x5_0);
        x7_0 = x7_0.wrapping_sub(x6_0 ^ 0x123456789abcdef as uint64_t);
        c_0 ^= x0_0;
        a_0 = a_0.wrapping_sub(
            table[c_0 as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b_0 = b_0.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b_0 = b_0.wrapping_mul(9 as uint64_t);
        a_0 ^= x1_0;
        b_0 = b_0.wrapping_sub(
            table[a_0 as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c_0 = c_0.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c_0 = c_0.wrapping_mul(9 as uint64_t);
        b_0 ^= x2_0;
        c_0 = c_0.wrapping_sub(
            table[b_0 as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a_0 = a_0.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a_0 = a_0.wrapping_mul(9 as uint64_t);
        c_0 ^= x3_0;
        a_0 = a_0.wrapping_sub(
            table[c_0 as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b_0 = b_0.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b_0 = b_0.wrapping_mul(9 as uint64_t);
        a_0 ^= x4_0;
        b_0 = b_0.wrapping_sub(
            table[a_0 as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c_0 = c_0.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c_0 = c_0.wrapping_mul(9 as uint64_t);
        b_0 ^= x5_0;
        c_0 = c_0.wrapping_sub(
            table[b_0 as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        a_0 = a_0.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        a_0 = a_0.wrapping_mul(9 as uint64_t);
        c_0 ^= x6_0;
        a_0 = a_0.wrapping_sub(
            table[c_0 as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        b_0 = b_0.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        b_0 = b_0.wrapping_mul(9 as uint64_t);
        a_0 ^= x7_0;
        b_0 = b_0.wrapping_sub(
            table[a_0 as ::core::ffi::c_uchar as usize]
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    ),
        );
        c_0 = c_0.wrapping_add(
            *(&raw const table as *const uint64_t)
                .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                .offset(
                    (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as isize,
                )
                ^ *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ *(&raw const table as *const uint64_t)
                    .offset(256 as ::core::ffi::c_int as isize)
                    .offset(
                        ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                            >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as usize],
        );
        c_0 = c_0.wrapping_mul(9 as uint64_t);
        tmpa_0 = a_0;
        a_0 = c_0;
        c_0 = b_0;
        b_0 = tmpa_0;
        pass_no_0 = pass_no_0.wrapping_add(1);
    }
    a_0 ^= aa_0;
    b_0 = b_0.wrapping_sub(bb_0);
    c_0 = c_0.wrapping_add(cc_0);
    (*context).state[0 as ::core::ffi::c_int as usize] = a_0;
    (*context).state[1 as ::core::ffi::c_int as usize] = b_0;
    (*context).state[2 as ::core::ffi::c_int as usize] = c_0;
}
#[inline]
unsafe extern "C" fn TigerDigest(
    mut digest_str: *mut ::core::ffi::c_uchar,
    mut digest_len: ::core::ffi::c_uint,
    mut context: *mut PHP_TIGER_CTX,
) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < digest_len {
        *digest_str.offset(i as isize) = ((*context).state
            [i.wrapping_div(8 as ::core::ffi::c_uint) as usize]
            >> (8 as ::core::ffi::c_uint).wrapping_mul(i.wrapping_rem(8 as ::core::ffi::c_uint))
            & 0xff as uint64_t) as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn PHP_3TIGERInit(mut context: *mut PHP_TIGER_CTX, mut args: *mut HashTable) {
    memset(
        context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
    );
    (*context).state[0 as ::core::ffi::c_int as usize] = 0x123456789abcdef as uint64_t;
    (*context).state[1 as ::core::ffi::c_int as usize] =
        0xfedcba9876543210 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[2 as ::core::ffi::c_int as usize] =
        0xf096a5b4c3b2e187 as ::core::ffi::c_ulong as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_4TIGERInit(mut context: *mut PHP_TIGER_CTX, mut args: *mut HashTable) {
    memset(
        context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
    );
    (*context).set_passes(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*context).state[0 as ::core::ffi::c_int as usize] = 0x123456789abcdef as uint64_t;
    (*context).state[1 as ::core::ffi::c_int as usize] =
        0xfedcba9876543210 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[2 as ::core::ffi::c_int as usize] =
        0xf096a5b4c3b2e187 as ::core::ffi::c_ulong as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_TIGERUpdate(
    mut context: *mut PHP_TIGER_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    if ((*context).length as size_t).wrapping_add(len) < 64 as size_t {
        memcpy(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
                .offset((*context).length as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            input as *const ::core::ffi::c_void,
            len,
        );
        (*context).length = ((*context).length as size_t).wrapping_add(len) as uint32_t as uint32_t;
    } else {
        let mut i: size_t = 0 as size_t;
        let mut r: size_t = ((*context).length as size_t)
            .wrapping_add(len)
            .wrapping_rem(64 as size_t);
        if (*context).length != 0 {
            i = (64 as uint32_t).wrapping_sub((*context).length) as size_t;
            memcpy(
                (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
                    .offset((*context).length as isize) as *mut ::core::ffi::c_uchar
                    as *mut ::core::ffi::c_void,
                input as *const ::core::ffi::c_void,
                i,
            );
            let mut a: uint64_t = 0;
            let mut b: uint64_t = 0;
            let mut c: uint64_t = 0;
            let mut tmpa: uint64_t = 0;
            let mut x0: uint64_t = 0;
            let mut x1: uint64_t = 0;
            let mut x2: uint64_t = 0;
            let mut x3: uint64_t = 0;
            let mut x4: uint64_t = 0;
            let mut x5: uint64_t = 0;
            let mut x6: uint64_t = 0;
            let mut x7: uint64_t = 0;
            let mut aa: uint64_t = 0;
            let mut bb: uint64_t = 0;
            let mut cc: uint64_t = 0;
            let mut pass_no: ::core::ffi::c_uint = 0;
            a = (*context).state[0 as ::core::ffi::c_int as usize];
            b = (*context).state[1 as ::core::ffi::c_int as usize];
            c = (*context).state[2 as ::core::ffi::c_int as usize];
            x0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(0 as ::core::ffi::c_int as isize);
            x1 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(1 as ::core::ffi::c_int as isize);
            x2 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(2 as ::core::ffi::c_int as isize);
            x3 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(3 as ::core::ffi::c_int as isize);
            x4 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(4 as ::core::ffi::c_int as isize);
            x5 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(5 as ::core::ffi::c_int as isize);
            x6 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(6 as ::core::ffi::c_int as isize);
            x7 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(7 as ::core::ffi::c_int as isize);
            aa = a;
            bb = b;
            cc = c;
            c ^= x0;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(5 as uint64_t);
            a ^= x1;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(5 as uint64_t);
            b ^= x2;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(5 as uint64_t);
            c ^= x3;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(5 as uint64_t);
            a ^= x4;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(5 as uint64_t);
            b ^= x5;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(5 as uint64_t);
            c ^= x6;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(5 as uint64_t);
            a ^= x7;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(5 as uint64_t);
            x0 = (x0 as ::core::ffi::c_ulong)
                .wrapping_sub((x7 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
                as uint64_t as uint64_t;
            x1 ^= x0;
            x2 = x2.wrapping_add(x1);
            x3 = x3.wrapping_sub(x2 ^ !x1 << 19 as ::core::ffi::c_int);
            x4 ^= x3;
            x5 = x5.wrapping_add(x4);
            x6 = x6.wrapping_sub(x5 ^ !x4 >> 23 as ::core::ffi::c_int);
            x7 ^= x6;
            x0 = x0.wrapping_add(x7);
            x1 = x1.wrapping_sub(x0 ^ !x7 << 19 as ::core::ffi::c_int);
            x2 ^= x1;
            x3 = x3.wrapping_add(x2);
            x4 = x4.wrapping_sub(x3 ^ !x2 >> 23 as ::core::ffi::c_int);
            x5 ^= x4;
            x6 = x6.wrapping_add(x5);
            x7 = x7.wrapping_sub(x6 ^ 0x123456789abcdef as uint64_t);
            b ^= x0;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(7 as uint64_t);
            c ^= x1;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(7 as uint64_t);
            a ^= x2;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(7 as uint64_t);
            b ^= x3;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(7 as uint64_t);
            c ^= x4;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(7 as uint64_t);
            a ^= x5;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(7 as uint64_t);
            b ^= x6;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(7 as uint64_t);
            c ^= x7;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(7 as uint64_t);
            x0 = (x0 as ::core::ffi::c_ulong)
                .wrapping_sub((x7 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
                as uint64_t as uint64_t;
            x1 ^= x0;
            x2 = x2.wrapping_add(x1);
            x3 = x3.wrapping_sub(x2 ^ !x1 << 19 as ::core::ffi::c_int);
            x4 ^= x3;
            x5 = x5.wrapping_add(x4);
            x6 = x6.wrapping_sub(x5 ^ !x4 >> 23 as ::core::ffi::c_int);
            x7 ^= x6;
            x0 = x0.wrapping_add(x7);
            x1 = x1.wrapping_sub(x0 ^ !x7 << 19 as ::core::ffi::c_int);
            x2 ^= x1;
            x3 = x3.wrapping_add(x2);
            x4 = x4.wrapping_sub(x3 ^ !x2 >> 23 as ::core::ffi::c_int);
            x5 ^= x4;
            x6 = x6.wrapping_add(x5);
            x7 = x7.wrapping_sub(x6 ^ 0x123456789abcdef as uint64_t);
            a ^= x0;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(9 as uint64_t);
            b ^= x1;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(9 as uint64_t);
            c ^= x2;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(9 as uint64_t);
            a ^= x3;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(9 as uint64_t);
            b ^= x4;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(9 as uint64_t);
            c ^= x5;
            a = a.wrapping_sub(
                table[c as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b = b.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b = b.wrapping_mul(9 as uint64_t);
            a ^= x6;
            b = b.wrapping_sub(
                table[a as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c = c.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c = c.wrapping_mul(9 as uint64_t);
            b ^= x7;
            c = c.wrapping_sub(
                table[b as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a = a.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a = a.wrapping_mul(9 as uint64_t);
            pass_no = 0 as ::core::ffi::c_uint;
            while pass_no < (*context).passes() {
                x0 = (x0 as ::core::ffi::c_ulong)
                    .wrapping_sub((x7 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
                    as uint64_t as uint64_t;
                x1 ^= x0;
                x2 = x2.wrapping_add(x1);
                x3 = x3.wrapping_sub(x2 ^ !x1 << 19 as ::core::ffi::c_int);
                x4 ^= x3;
                x5 = x5.wrapping_add(x4);
                x6 = x6.wrapping_sub(x5 ^ !x4 >> 23 as ::core::ffi::c_int);
                x7 ^= x6;
                x0 = x0.wrapping_add(x7);
                x1 = x1.wrapping_sub(x0 ^ !x7 << 19 as ::core::ffi::c_int);
                x2 ^= x1;
                x3 = x3.wrapping_add(x2);
                x4 = x4.wrapping_sub(x3 ^ !x2 >> 23 as ::core::ffi::c_int);
                x5 ^= x4;
                x6 = x6.wrapping_add(x5);
                x7 = x7.wrapping_sub(x6 ^ 0x123456789abcdef as uint64_t);
                c ^= x0;
                a = a.wrapping_sub(
                    table[c as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                b = b.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                b = b.wrapping_mul(9 as uint64_t);
                a ^= x1;
                b = b.wrapping_sub(
                    table[a as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                c = c.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                c = c.wrapping_mul(9 as uint64_t);
                b ^= x2;
                c = c.wrapping_sub(
                    table[b as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                a = a.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                a = a.wrapping_mul(9 as uint64_t);
                c ^= x3;
                a = a.wrapping_sub(
                    table[c as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                b = b.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                b = b.wrapping_mul(9 as uint64_t);
                a ^= x4;
                b = b.wrapping_sub(
                    table[a as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                c = c.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                c = c.wrapping_mul(9 as uint64_t);
                b ^= x5;
                c = c.wrapping_sub(
                    table[b as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (b as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                a = a.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (b as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((b >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                a = a.wrapping_mul(9 as uint64_t);
                c ^= x6;
                a = a.wrapping_sub(
                    table[c as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (c as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                b = b.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((c >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                b = b.wrapping_mul(9 as uint64_t);
                a ^= x7;
                b = b.wrapping_sub(
                    table[a as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (a as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                c = c.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((a >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                c = c.wrapping_mul(9 as uint64_t);
                tmpa = a;
                a = c;
                c = b;
                b = tmpa;
                pass_no = pass_no.wrapping_add(1);
            }
            a ^= aa;
            b = b.wrapping_sub(bb);
            c = c.wrapping_add(cc);
            (*context).state[0 as ::core::ffi::c_int as usize] = a;
            (*context).state[1 as ::core::ffi::c_int as usize] = b;
            (*context).state[2 as ::core::ffi::c_int as usize] = c;
            explicit_bzero(
                &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
                64 as size_t,
            );
            (*context).passed = (*context).passed.wrapping_add(512 as uint64_t);
        }
        while i.wrapping_add(64 as size_t) <= len {
            memcpy(
                &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
                input.offset(i as isize) as *const ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                64 as size_t,
            );
            let mut a_0: uint64_t = 0;
            let mut b_0: uint64_t = 0;
            let mut c_0: uint64_t = 0;
            let mut tmpa_0: uint64_t = 0;
            let mut x0_0: uint64_t = 0;
            let mut x1_0: uint64_t = 0;
            let mut x2_0: uint64_t = 0;
            let mut x3_0: uint64_t = 0;
            let mut x4_0: uint64_t = 0;
            let mut x5_0: uint64_t = 0;
            let mut x6_0: uint64_t = 0;
            let mut x7_0: uint64_t = 0;
            let mut aa_0: uint64_t = 0;
            let mut bb_0: uint64_t = 0;
            let mut cc_0: uint64_t = 0;
            let mut pass_no_0: ::core::ffi::c_uint = 0;
            a_0 = (*context).state[0 as ::core::ffi::c_int as usize];
            b_0 = (*context).state[1 as ::core::ffi::c_int as usize];
            c_0 = (*context).state[2 as ::core::ffi::c_int as usize];
            x0_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(0 as ::core::ffi::c_int as isize);
            x1_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(1 as ::core::ffi::c_int as isize);
            x2_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(2 as ::core::ffi::c_int as isize);
            x3_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(3 as ::core::ffi::c_int as isize);
            x4_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(4 as ::core::ffi::c_int as isize);
            x5_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(5 as ::core::ffi::c_int as isize);
            x6_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(6 as ::core::ffi::c_int as isize);
            x7_0 = *(&raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const uint64_t)
                .offset(7 as ::core::ffi::c_int as isize);
            aa_0 = a_0;
            bb_0 = b_0;
            cc_0 = c_0;
            c_0 ^= x0_0;
            a_0 = a_0.wrapping_sub(
                table[c_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b_0 = b_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b_0 = b_0.wrapping_mul(5 as uint64_t);
            a_0 ^= x1_0;
            b_0 = b_0.wrapping_sub(
                table[a_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c_0 = c_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c_0 = c_0.wrapping_mul(5 as uint64_t);
            b_0 ^= x2_0;
            c_0 = c_0.wrapping_sub(
                table[b_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a_0 = a_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a_0 = a_0.wrapping_mul(5 as uint64_t);
            c_0 ^= x3_0;
            a_0 = a_0.wrapping_sub(
                table[c_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b_0 = b_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b_0 = b_0.wrapping_mul(5 as uint64_t);
            a_0 ^= x4_0;
            b_0 = b_0.wrapping_sub(
                table[a_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c_0 = c_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c_0 = c_0.wrapping_mul(5 as uint64_t);
            b_0 ^= x5_0;
            c_0 = c_0.wrapping_sub(
                table[b_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a_0 = a_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a_0 = a_0.wrapping_mul(5 as uint64_t);
            c_0 ^= x6_0;
            a_0 = a_0.wrapping_sub(
                table[c_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b_0 = b_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b_0 = b_0.wrapping_mul(5 as uint64_t);
            a_0 ^= x7_0;
            b_0 = b_0.wrapping_sub(
                table[a_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c_0 = c_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c_0 = c_0.wrapping_mul(5 as uint64_t);
            x0_0 = (x0_0 as ::core::ffi::c_ulong)
                .wrapping_sub((x7_0 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
                as uint64_t as uint64_t;
            x1_0 ^= x0_0;
            x2_0 = x2_0.wrapping_add(x1_0);
            x3_0 = x3_0.wrapping_sub(x2_0 ^ !x1_0 << 19 as ::core::ffi::c_int);
            x4_0 ^= x3_0;
            x5_0 = x5_0.wrapping_add(x4_0);
            x6_0 = x6_0.wrapping_sub(x5_0 ^ !x4_0 >> 23 as ::core::ffi::c_int);
            x7_0 ^= x6_0;
            x0_0 = x0_0.wrapping_add(x7_0);
            x1_0 = x1_0.wrapping_sub(x0_0 ^ !x7_0 << 19 as ::core::ffi::c_int);
            x2_0 ^= x1_0;
            x3_0 = x3_0.wrapping_add(x2_0);
            x4_0 = x4_0.wrapping_sub(x3_0 ^ !x2_0 >> 23 as ::core::ffi::c_int);
            x5_0 ^= x4_0;
            x6_0 = x6_0.wrapping_add(x5_0);
            x7_0 = x7_0.wrapping_sub(x6_0 ^ 0x123456789abcdef as uint64_t);
            b_0 ^= x0_0;
            c_0 = c_0.wrapping_sub(
                table[b_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a_0 = a_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a_0 = a_0.wrapping_mul(7 as uint64_t);
            c_0 ^= x1_0;
            a_0 = a_0.wrapping_sub(
                table[c_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b_0 = b_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b_0 = b_0.wrapping_mul(7 as uint64_t);
            a_0 ^= x2_0;
            b_0 = b_0.wrapping_sub(
                table[a_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c_0 = c_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c_0 = c_0.wrapping_mul(7 as uint64_t);
            b_0 ^= x3_0;
            c_0 = c_0.wrapping_sub(
                table[b_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a_0 = a_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a_0 = a_0.wrapping_mul(7 as uint64_t);
            c_0 ^= x4_0;
            a_0 = a_0.wrapping_sub(
                table[c_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b_0 = b_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b_0 = b_0.wrapping_mul(7 as uint64_t);
            a_0 ^= x5_0;
            b_0 = b_0.wrapping_sub(
                table[a_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c_0 = c_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c_0 = c_0.wrapping_mul(7 as uint64_t);
            b_0 ^= x6_0;
            c_0 = c_0.wrapping_sub(
                table[b_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a_0 = a_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a_0 = a_0.wrapping_mul(7 as uint64_t);
            c_0 ^= x7_0;
            a_0 = a_0.wrapping_sub(
                table[c_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b_0 = b_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b_0 = b_0.wrapping_mul(7 as uint64_t);
            x0_0 = (x0_0 as ::core::ffi::c_ulong)
                .wrapping_sub((x7_0 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
                as uint64_t as uint64_t;
            x1_0 ^= x0_0;
            x2_0 = x2_0.wrapping_add(x1_0);
            x3_0 = x3_0.wrapping_sub(x2_0 ^ !x1_0 << 19 as ::core::ffi::c_int);
            x4_0 ^= x3_0;
            x5_0 = x5_0.wrapping_add(x4_0);
            x6_0 = x6_0.wrapping_sub(x5_0 ^ !x4_0 >> 23 as ::core::ffi::c_int);
            x7_0 ^= x6_0;
            x0_0 = x0_0.wrapping_add(x7_0);
            x1_0 = x1_0.wrapping_sub(x0_0 ^ !x7_0 << 19 as ::core::ffi::c_int);
            x2_0 ^= x1_0;
            x3_0 = x3_0.wrapping_add(x2_0);
            x4_0 = x4_0.wrapping_sub(x3_0 ^ !x2_0 >> 23 as ::core::ffi::c_int);
            x5_0 ^= x4_0;
            x6_0 = x6_0.wrapping_add(x5_0);
            x7_0 = x7_0.wrapping_sub(x6_0 ^ 0x123456789abcdef as uint64_t);
            a_0 ^= x0_0;
            b_0 = b_0.wrapping_sub(
                table[a_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c_0 = c_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c_0 = c_0.wrapping_mul(9 as uint64_t);
            b_0 ^= x1_0;
            c_0 = c_0.wrapping_sub(
                table[b_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a_0 = a_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a_0 = a_0.wrapping_mul(9 as uint64_t);
            c_0 ^= x2_0;
            a_0 = a_0.wrapping_sub(
                table[c_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b_0 = b_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b_0 = b_0.wrapping_mul(9 as uint64_t);
            a_0 ^= x3_0;
            b_0 = b_0.wrapping_sub(
                table[a_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c_0 = c_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c_0 = c_0.wrapping_mul(9 as uint64_t);
            b_0 ^= x4_0;
            c_0 = c_0.wrapping_sub(
                table[b_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a_0 = a_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a_0 = a_0.wrapping_mul(9 as uint64_t);
            c_0 ^= x5_0;
            a_0 = a_0.wrapping_sub(
                table[c_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (c_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            b_0 = b_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            b_0 = b_0.wrapping_mul(9 as uint64_t);
            a_0 ^= x6_0;
            b_0 = b_0.wrapping_sub(
                table[a_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (a_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            c_0 = c_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            c_0 = c_0.wrapping_mul(9 as uint64_t);
            b_0 ^= x7_0;
            c_0 = c_0.wrapping_sub(
                table[b_0 as ::core::ffi::c_uchar as usize]
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            (b_0 as uint32_t >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        ),
            );
            a_0 = a_0.wrapping_add(
                *(&raw const table as *const uint64_t)
                    .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                    .offset(
                        (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as isize,
                    )
                    ^ *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ *(&raw const table as *const uint64_t)
                        .offset(256 as ::core::ffi::c_int as isize)
                        .offset(
                            ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                                >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                    ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as uint32_t
                        >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as usize],
            );
            a_0 = a_0.wrapping_mul(9 as uint64_t);
            pass_no_0 = 0 as ::core::ffi::c_uint;
            while pass_no_0 < (*context).passes() {
                x0_0 = (x0_0 as ::core::ffi::c_ulong)
                    .wrapping_sub((x7_0 ^ 0xa5a5a5a5a5a5a5a5 as uint64_t) as ::core::ffi::c_ulong)
                    as uint64_t as uint64_t;
                x1_0 ^= x0_0;
                x2_0 = x2_0.wrapping_add(x1_0);
                x3_0 = x3_0.wrapping_sub(x2_0 ^ !x1_0 << 19 as ::core::ffi::c_int);
                x4_0 ^= x3_0;
                x5_0 = x5_0.wrapping_add(x4_0);
                x6_0 = x6_0.wrapping_sub(x5_0 ^ !x4_0 >> 23 as ::core::ffi::c_int);
                x7_0 ^= x6_0;
                x0_0 = x0_0.wrapping_add(x7_0);
                x1_0 = x1_0.wrapping_sub(x0_0 ^ !x7_0 << 19 as ::core::ffi::c_int);
                x2_0 ^= x1_0;
                x3_0 = x3_0.wrapping_add(x2_0);
                x4_0 = x4_0.wrapping_sub(x3_0 ^ !x2_0 >> 23 as ::core::ffi::c_int);
                x5_0 ^= x4_0;
                x6_0 = x6_0.wrapping_add(x5_0);
                x7_0 = x7_0.wrapping_sub(x6_0 ^ 0x123456789abcdef as uint64_t);
                c_0 ^= x0_0;
                a_0 = a_0.wrapping_sub(
                    table[c_0 as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (c_0 as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                b_0 = b_0.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c_0 as uint32_t
                                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                b_0 = b_0.wrapping_mul(9 as uint64_t);
                a_0 ^= x1_0;
                b_0 = b_0.wrapping_sub(
                    table[a_0 as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (a_0 as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                c_0 = c_0.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a_0 as uint32_t
                                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                c_0 = c_0.wrapping_mul(9 as uint64_t);
                b_0 ^= x2_0;
                c_0 = c_0.wrapping_sub(
                    table[b_0 as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (b_0 as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                a_0 = a_0.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (b_0 as uint32_t
                                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                a_0 = a_0.wrapping_mul(9 as uint64_t);
                c_0 ^= x3_0;
                a_0 = a_0.wrapping_sub(
                    table[c_0 as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (c_0 as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                b_0 = b_0.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c_0 as uint32_t
                                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                b_0 = b_0.wrapping_mul(9 as uint64_t);
                a_0 ^= x4_0;
                b_0 = b_0.wrapping_sub(
                    table[a_0 as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (a_0 as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                c_0 = c_0.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a_0 as uint32_t
                                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                c_0 = c_0.wrapping_mul(9 as uint64_t);
                b_0 ^= x5_0;
                c_0 = c_0.wrapping_sub(
                    table[b_0 as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (b_0 as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                a_0 = a_0.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (b_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (b_0 as uint32_t
                                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((b_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                a_0 = a_0.wrapping_mul(9 as uint64_t);
                c_0 ^= x6_0;
                a_0 = a_0.wrapping_sub(
                    table[c_0 as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (c_0 as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                b_0 = b_0.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (c_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (c_0 as uint32_t
                                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((c_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                b_0 = b_0.wrapping_mul(9 as uint64_t);
                a_0 ^= x7_0;
                b_0 = b_0.wrapping_sub(
                    table[a_0 as ::core::ffi::c_uchar as usize]
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                (a_0 as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                            .offset(
                                ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 2 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            ),
                );
                c_0 = c_0.wrapping_add(
                    *(&raw const table as *const uint64_t)
                        .offset((256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize)
                        .offset(
                            (a_0 as uint32_t >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_uchar as isize,
                        )
                        ^ *(&raw const table as *const uint64_t)
                            .offset((256 as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as isize)
                            .offset(
                                (a_0 as uint32_t
                                    >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ *(&raw const table as *const uint64_t)
                            .offset(256 as ::core::ffi::c_int as isize)
                            .offset(
                                ((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as uint32_t
                                    >> 1 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as isize,
                            )
                        ^ table[((a_0 >> 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as uint32_t
                            >> 3 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as usize],
                );
                c_0 = c_0.wrapping_mul(9 as uint64_t);
                tmpa_0 = a_0;
                a_0 = c_0;
                c_0 = b_0;
                b_0 = tmpa_0;
                pass_no_0 = pass_no_0.wrapping_add(1);
            }
            a_0 ^= aa_0;
            b_0 = b_0.wrapping_sub(bb_0);
            c_0 = c_0.wrapping_add(cc_0);
            (*context).state[0 as ::core::ffi::c_int as usize] = a_0;
            (*context).state[1 as ::core::ffi::c_int as usize] = b_0;
            (*context).state[2 as ::core::ffi::c_int as usize] = c_0;
            (*context).passed = (*context).passed.wrapping_add(512 as uint64_t);
            i = i.wrapping_add(64 as size_t);
        }
        explicit_bzero(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(r as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            (64 as size_t).wrapping_sub(r),
        );
        memcpy(
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            input.offset(i as isize) as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            r,
        );
        (*context).length = r as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn PHP_TIGER128Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_TIGER_CTX,
) {
    TigerFinalize(context);
    TigerDigest(
        digest as *mut ::core::ffi::c_uchar,
        16 as ::core::ffi::c_uint,
        context,
    );
    explicit_bzero(
        context as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_TIGER160Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_TIGER_CTX,
) {
    TigerFinalize(context);
    TigerDigest(
        digest as *mut ::core::ffi::c_uchar,
        20 as ::core::ffi::c_uint,
        context,
    );
    explicit_bzero(
        context as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_TIGER192Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_TIGER_CTX,
) {
    TigerFinalize(context);
    TigerDigest(
        digest as *mut ::core::ffi::c_uchar,
        24 as ::core::ffi::c_uint,
        context,
    );
    explicit_bzero(
        context as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
    );
}
unsafe extern "C" fn php_tiger_unserialize(
    mut hash: *mut php_hashcontext_object,
    mut magic: zend_long,
    mut zv: *const zval,
) -> hash_spec_result {
    let mut ctx: *mut PHP_TIGER_CTX = (*hash).context as *mut PHP_TIGER_CTX;
    let mut r: hash_spec_result = HASH_SPEC_FAILURE;
    if magic == PHP_HASH_SERIALIZE_MAGIC_SPEC as zend_long
        && {
            r = php_hash_unserialize_spec(hash, zv, PHP_TIGER_SPEC.as_ptr());
            r as ::core::ffi::c_int == HASH_SPEC_SUCCESS as ::core::ffi::c_int
        }
        && ((*ctx).length as usize) < ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as usize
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
pub static mut php_hash_3tiger128_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_3tiger160_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_3tiger192_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_4tiger128_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_4tiger160_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_4tiger192_ops: php_hash_ops = _php_hash_ops {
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
pub const PHP_TIGER_SPEC: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"q3qb64l\0") };
static mut table: [uint64_t; 1024] = [
    0x2aab17cf7e90c5e as ::core::ffi::c_long as uint64_t,
    0xac424b03e243a8ec as ::core::ffi::c_ulong,
    0x72cd5be30dd5fcd3 as ::core::ffi::c_long as uint64_t,
    0x6d019b93f6f97f3a as ::core::ffi::c_long as uint64_t,
    0xcd9978ffd21f9193 as ::core::ffi::c_ulong,
    0x7573a1c9708029e2 as ::core::ffi::c_long as uint64_t,
    0xb164326b922a83c3 as ::core::ffi::c_ulong,
    0x46883eee04915870 as ::core::ffi::c_long as uint64_t,
    0xeaace3057103ece6 as ::core::ffi::c_ulong,
    0xc54169b808a3535c as ::core::ffi::c_ulong,
    0x4ce754918ddec47c as ::core::ffi::c_long as uint64_t,
    0xaa2f4dfdc0df40c as ::core::ffi::c_long as uint64_t,
    0x10b76f18a74dbefa as ::core::ffi::c_long as uint64_t,
    0xc6ccb6235ad1ab6a as ::core::ffi::c_ulong,
    0x13726121572fe2ff as ::core::ffi::c_long as uint64_t,
    0x1a488c6f199d921e as ::core::ffi::c_long as uint64_t,
    0x4bc9f9f4da0007ca as ::core::ffi::c_long as uint64_t,
    0x26f5e6f6e85241c7 as ::core::ffi::c_long as uint64_t,
    0x859079dbea5947b6 as ::core::ffi::c_ulong,
    0x4f1885c5c99e8c92 as ::core::ffi::c_long as uint64_t,
    0xd78e761ea96f864b as ::core::ffi::c_ulong,
    0x8e36428c52b5c17d as ::core::ffi::c_ulong,
    0x69cf6827373063c1 as ::core::ffi::c_long as uint64_t,
    0xb607c93d9bb4c56e as ::core::ffi::c_ulong,
    0x7d820e760e76b5ea as ::core::ffi::c_long as uint64_t,
    0x645c9cc6f07fdc42 as ::core::ffi::c_long as uint64_t,
    0xbf38a078243342e0 as ::core::ffi::c_ulong,
    0x5f6b343c9d2e7d04 as ::core::ffi::c_long as uint64_t,
    0xf2c28aeb600b0ec6 as ::core::ffi::c_ulong,
    0x6c0ed85f7254bcac as ::core::ffi::c_long as uint64_t,
    0x71592281a4db4fe5 as ::core::ffi::c_long as uint64_t,
    0x1967fa69ce0fed9f as ::core::ffi::c_long as uint64_t,
    0xfd5293f8b96545db as ::core::ffi::c_ulong,
    0xc879e9d7f2a7600b as ::core::ffi::c_ulong,
    0x860248920193194e as ::core::ffi::c_ulong,
    0xa4f9533b2d9cc0b3 as ::core::ffi::c_ulong,
    0x9053836c15957613 as ::core::ffi::c_ulong,
    0xdb6dcf8afc357bf1 as ::core::ffi::c_ulong,
    0x18beea7a7a370f57 as ::core::ffi::c_long as uint64_t,
    0x37117ca50b99066 as ::core::ffi::c_long as uint64_t,
    0x6ab30a9774424a35 as ::core::ffi::c_long as uint64_t,
    0xf4e92f02e325249b as ::core::ffi::c_ulong,
    0x7739db07061ccae1 as ::core::ffi::c_long as uint64_t,
    0xd8f3b49ceca42a05 as ::core::ffi::c_ulong,
    0xbd56be3f51382f73 as ::core::ffi::c_ulong,
    0x45faed5843b0bb28 as ::core::ffi::c_long as uint64_t,
    0x1c813d5c11bf1f83 as ::core::ffi::c_long as uint64_t,
    0x8af0e4b6d75fa169 as ::core::ffi::c_ulong,
    0x33ee18a487ad9999 as ::core::ffi::c_long as uint64_t,
    0x3c26e8eab1c94410 as ::core::ffi::c_long as uint64_t,
    0xb510102bc0a822f9 as ::core::ffi::c_ulong,
    0x141eef310ce6123b as ::core::ffi::c_long as uint64_t,
    0xfc65b90059ddb154 as ::core::ffi::c_ulong,
    0xe0158640c5e0e607 as ::core::ffi::c_ulong,
    0x884e079826c3a3cf as ::core::ffi::c_ulong,
    0x930d0d9523c535fd as ::core::ffi::c_ulong,
    0x35638d754e9a2b00 as ::core::ffi::c_long as uint64_t,
    0x4085fccf40469dd5 as ::core::ffi::c_long as uint64_t,
    0xc4b17ad28be23a4c as ::core::ffi::c_ulong,
    0xcab2f0fc6a3e6a2e as ::core::ffi::c_ulong,
    0x2860971a6b943fcd as ::core::ffi::c_long as uint64_t,
    0x3dde6ee212e30446 as ::core::ffi::c_long as uint64_t,
    0x6222f32ae01765ae as ::core::ffi::c_long as uint64_t,
    0x5d550bb5478308fe as ::core::ffi::c_long as uint64_t,
    0xa9efa98da0eda22a as ::core::ffi::c_ulong,
    0xc351a71686c40da7 as ::core::ffi::c_ulong,
    0x1105586d9c867c84 as ::core::ffi::c_long as uint64_t,
    0xdcffee85fda22853 as ::core::ffi::c_ulong,
    0xccfbd0262c5eef76 as ::core::ffi::c_ulong,
    0xbaf294cb8990d201 as ::core::ffi::c_ulong,
    0xe69464f52afad975 as ::core::ffi::c_ulong,
    0x94b013afdf133e14 as ::core::ffi::c_ulong,
    0x6a7d1a32823c958 as ::core::ffi::c_long as uint64_t,
    0x6f95fe5130f61119 as ::core::ffi::c_long as uint64_t,
    0xd92ab34e462c06c0 as ::core::ffi::c_ulong,
    0xed7bde33887c71d2 as ::core::ffi::c_ulong,
    0x79746d6e6518393e as ::core::ffi::c_long as uint64_t,
    0x5ba419385d713329 as ::core::ffi::c_long as uint64_t,
    0x7c1ba6b948a97564 as ::core::ffi::c_long as uint64_t,
    0x31987c197bfdac67 as ::core::ffi::c_long as uint64_t,
    0xde6c23c44b053d02 as ::core::ffi::c_ulong,
    0x581c49fed002d64d as ::core::ffi::c_long as uint64_t,
    0xdd474d6338261571 as ::core::ffi::c_ulong,
    0xaa4546c3e473d062 as ::core::ffi::c_ulong,
    0x928fce349455f860 as ::core::ffi::c_ulong,
    0x48161bbacaab94d9 as ::core::ffi::c_long as uint64_t,
    0x63912430770e6f68 as ::core::ffi::c_long as uint64_t,
    0x6ec8a5e602c6641c as ::core::ffi::c_long as uint64_t,
    0x87282515337ddd2b as ::core::ffi::c_ulong,
    0x2cda6b42034b701b as ::core::ffi::c_long as uint64_t,
    0xb03d37c181cb096d as ::core::ffi::c_ulong,
    0xe108438266c71c6f as ::core::ffi::c_ulong,
    0x2b3180c7eb51b255 as ::core::ffi::c_long as uint64_t,
    0xdf92b82f96c08bbc as ::core::ffi::c_ulong,
    0x5c68c8c0a632f3ba as ::core::ffi::c_long as uint64_t,
    0x5504cc861c3d0556 as ::core::ffi::c_long as uint64_t,
    0xabbfa4e55fb26b8f as ::core::ffi::c_ulong,
    0x41848b0ab3baceb4 as ::core::ffi::c_long as uint64_t,
    0xb334a273aa445d32 as ::core::ffi::c_ulong,
    0xbca696f0a85ad881 as ::core::ffi::c_ulong,
    0x24f6ec65b528d56c as ::core::ffi::c_long as uint64_t,
    0xce1512e90f4524a as ::core::ffi::c_long as uint64_t,
    0x4e9dd79d5506d35a as ::core::ffi::c_long as uint64_t,
    0x258905fac6ce9779 as ::core::ffi::c_long as uint64_t,
    0x2019295b3e109b33 as ::core::ffi::c_long as uint64_t,
    0xf8a9478b73a054cc as ::core::ffi::c_ulong,
    0x2924f2f934417eb0 as ::core::ffi::c_long as uint64_t,
    0x3993357d536d1bc4 as ::core::ffi::c_long as uint64_t,
    0x38a81ac21db6ff8b as ::core::ffi::c_long as uint64_t,
    0x47c4fbf17d6016bf as ::core::ffi::c_long as uint64_t,
    0x1e0faadd7667e3f5 as ::core::ffi::c_long as uint64_t,
    0x7abcff62938beb96 as ::core::ffi::c_long as uint64_t,
    0xa78dad948fc179c9 as ::core::ffi::c_ulong,
    0x8f1f98b72911e50d as ::core::ffi::c_ulong,
    0x61e48eae27121a91 as ::core::ffi::c_long as uint64_t,
    0x4d62f7ad31859808 as ::core::ffi::c_long as uint64_t,
    0xeceba345ef5ceaeb as ::core::ffi::c_ulong,
    0xf5ceb25ebc9684ce as ::core::ffi::c_ulong,
    0xf633e20cb7f76221 as ::core::ffi::c_ulong,
    0xa32cdf06ab8293e4 as ::core::ffi::c_ulong,
    0x985a202ca5ee2ca4 as ::core::ffi::c_ulong,
    0xcf0b8447cc8a8fb1 as ::core::ffi::c_ulong,
    0x9f765244979859a3 as ::core::ffi::c_ulong,
    0xa8d516b1a1240017 as ::core::ffi::c_ulong,
    0xbd7ba3ebb5dc726 as ::core::ffi::c_long as uint64_t,
    0xe54bca55b86adb39 as ::core::ffi::c_ulong,
    0x1d7a3afd6c478063 as ::core::ffi::c_long as uint64_t,
    0x519ec608e7669edd as ::core::ffi::c_long as uint64_t,
    0xe5715a2d149aa23 as ::core::ffi::c_long as uint64_t,
    0x177d4571848ff194 as ::core::ffi::c_long as uint64_t,
    0xeeb55f3241014c22 as ::core::ffi::c_ulong,
    0xf5e5ca13a6e2ec2 as ::core::ffi::c_long as uint64_t,
    0x8029927b75f5c361 as ::core::ffi::c_ulong,
    0xad139fabc3d6e436 as ::core::ffi::c_ulong,
    0xd5df1a94ccf402f as ::core::ffi::c_long as uint64_t,
    0x3e8bd948bea5dfc8 as ::core::ffi::c_long as uint64_t,
    0xa5a0d357bd3ff77e as ::core::ffi::c_ulong,
    0xa2d12e251f74f645 as ::core::ffi::c_ulong,
    0x66fd9e525e81a082 as ::core::ffi::c_long as uint64_t,
    0x2e0c90ce7f687a49 as ::core::ffi::c_long as uint64_t,
    0xc2e8bcbeba973bc5 as ::core::ffi::c_ulong,
    0x1bce509745f as ::core::ffi::c_long as uint64_t,
    0x423777bbe6dab3d6 as ::core::ffi::c_long as uint64_t,
    0xd1661c7eaef06eb5 as ::core::ffi::c_ulong,
    0xa1781f354daacfd8 as ::core::ffi::c_ulong,
    0x2d11284a2b16affc as ::core::ffi::c_long as uint64_t,
    0xf1fc4f67fa891d1f as ::core::ffi::c_ulong,
    0x73ecc25dcb920ada as ::core::ffi::c_long as uint64_t,
    0xae610c22c2a12651 as ::core::ffi::c_ulong,
    0x96e0a810d356b78a as ::core::ffi::c_ulong,
    0x5a9a381f2fe7870f as ::core::ffi::c_long as uint64_t,
    0xd5ad62ede94e5530 as ::core::ffi::c_ulong,
    0xd225e5e8368d1427 as ::core::ffi::c_ulong,
    0x65977b70c7af4631 as ::core::ffi::c_long as uint64_t,
    0x99f889b2de39d74f as ::core::ffi::c_ulong,
    0x233f30bf54e1d143 as ::core::ffi::c_long as uint64_t,
    0x9a9675d3d9a63c97 as ::core::ffi::c_ulong,
    0x5470554ff334f9a8 as ::core::ffi::c_long as uint64_t,
    0x166acb744a4f5688 as ::core::ffi::c_long as uint64_t,
    0x70c74caab2e4aead as ::core::ffi::c_long as uint64_t,
    0xf0d091646f294d12 as ::core::ffi::c_ulong,
    0x57b82a89684031d1 as ::core::ffi::c_long as uint64_t,
    0xefd95a5a61be0b6b as ::core::ffi::c_ulong,
    0x2fbd12e969f2f29a as ::core::ffi::c_long as uint64_t,
    0x9bd37013feff9fe8 as ::core::ffi::c_ulong,
    0x3f9b0404d6085a06 as ::core::ffi::c_long as uint64_t,
    0x4940c1f3166cfe15 as ::core::ffi::c_long as uint64_t,
    0x9542c4dcdf3defb as ::core::ffi::c_long as uint64_t,
    0xb4c5218385cd5ce3 as ::core::ffi::c_ulong,
    0xc935b7dc4462a641 as ::core::ffi::c_ulong,
    0x3417f8a68ed3b63f as ::core::ffi::c_long as uint64_t,
    0xb80959295b215b40 as ::core::ffi::c_ulong,
    0xf99cdaef3b8c8572 as ::core::ffi::c_ulong,
    0x18c0614f8fcb95d as ::core::ffi::c_long as uint64_t,
    0x1b14accd1a3acdf3 as ::core::ffi::c_long as uint64_t,
    0x84d471f200bb732d as ::core::ffi::c_ulong,
    0xc1a3110e95e8da16 as ::core::ffi::c_ulong,
    0x430a7220bf1a82b8 as ::core::ffi::c_long as uint64_t,
    0xb77e090d39df210e as ::core::ffi::c_ulong,
    0x5ef4bd9f3cd05e9d as ::core::ffi::c_long as uint64_t,
    0x9d4ff6da7e57a444 as ::core::ffi::c_ulong,
    0xda1d60e183d4a5f8 as ::core::ffi::c_ulong,
    0xb287c38417998e47 as ::core::ffi::c_ulong,
    0xfe3edc121bb31886 as ::core::ffi::c_ulong,
    0xc7fe3ccc980ccbef as ::core::ffi::c_ulong,
    0xe46fb590189bfd03 as ::core::ffi::c_ulong,
    0x3732fd469a4c57dc as ::core::ffi::c_long as uint64_t,
    0x7ef700a07cf1ad65 as ::core::ffi::c_long as uint64_t,
    0x59c64468a31d8859 as ::core::ffi::c_long as uint64_t,
    0x762fb0b4d45b61f6 as ::core::ffi::c_long as uint64_t,
    0x155baed099047718 as ::core::ffi::c_long as uint64_t,
    0x68755e4c3d50baa6 as ::core::ffi::c_long as uint64_t,
    0xe9214e7f22d8b4df as ::core::ffi::c_ulong,
    0x2addbf532eac95f4 as ::core::ffi::c_long as uint64_t,
    0x32ae3909b4bd0109 as ::core::ffi::c_long as uint64_t,
    0x834df537b08e3450 as ::core::ffi::c_ulong,
    0xfa209da84220728d as ::core::ffi::c_ulong,
    0x9e691d9b9efe23f7 as ::core::ffi::c_ulong,
    0x446d288c4ae8d7f as ::core::ffi::c_long as uint64_t,
    0x7b4cc524e169785b as ::core::ffi::c_long as uint64_t,
    0x21d87f0135ca1385 as ::core::ffi::c_long as uint64_t,
    0xcebb400f137b8aa5 as ::core::ffi::c_ulong,
    0x272e2b66580796be as ::core::ffi::c_long as uint64_t,
    0x3612264125c2b0de as ::core::ffi::c_long as uint64_t,
    0x57702bdad1efbb2 as ::core::ffi::c_long as uint64_t,
    0xd4babb8eacf84be9 as ::core::ffi::c_ulong,
    0x91583139641bc67b as ::core::ffi::c_ulong,
    0x8bdc2de08036e024 as ::core::ffi::c_ulong,
    0x603c8156f49f68ed as ::core::ffi::c_long as uint64_t,
    0xf7d236f7dbef5111 as ::core::ffi::c_ulong,
    0x9727c4598ad21e80 as ::core::ffi::c_ulong,
    0xa08a0896670a5fd7 as ::core::ffi::c_ulong,
    0xcb4a8f4309eba9cb as ::core::ffi::c_ulong,
    0x81af564b0f7036a1 as ::core::ffi::c_ulong,
    0xc0b99aa778199abd as ::core::ffi::c_ulong,
    0x959f1ec83fc8e952 as ::core::ffi::c_ulong,
    0x8c505077794a81b9 as ::core::ffi::c_ulong,
    0x3acaaf8f056338f0 as ::core::ffi::c_long as uint64_t,
    0x7b43f50627a6778 as ::core::ffi::c_long as uint64_t,
    0x4a44ab49f5eccc77 as ::core::ffi::c_long as uint64_t,
    0x3bc3d6e4b679ee98 as ::core::ffi::c_long as uint64_t,
    0x9cc0d4d1cf14108c as ::core::ffi::c_ulong,
    0x4406c00b206bc8a0 as ::core::ffi::c_long as uint64_t,
    0x82a18854c8d72d89 as ::core::ffi::c_ulong,
    0x67e366b35c3c432c as ::core::ffi::c_long as uint64_t,
    0xb923dd61102b37f2 as ::core::ffi::c_ulong,
    0x56ab2779d884271d as ::core::ffi::c_long as uint64_t,
    0xbe83e1b0ff1525af as ::core::ffi::c_ulong,
    0xfb7c65d4217e49a9 as ::core::ffi::c_ulong,
    0x6bdbe0e76d48e7d4 as ::core::ffi::c_long as uint64_t,
    0x8df828745d9179e as ::core::ffi::c_long as uint64_t,
    0x22ea6a9add53bd34 as ::core::ffi::c_long as uint64_t,
    0xe36e141c5622200a as ::core::ffi::c_ulong,
    0x7f805d1b8cb750ee as ::core::ffi::c_long as uint64_t,
    0xafe5c7a59f58e837 as ::core::ffi::c_ulong,
    0xe27f996a4fb1c23c as ::core::ffi::c_ulong,
    0xd3867dfb0775f0d0 as ::core::ffi::c_ulong,
    0xd0e673de6e88891a as ::core::ffi::c_ulong,
    0x123aeb9eafb86c25 as ::core::ffi::c_long as uint64_t,
    0x30f1d5d5c145b895 as ::core::ffi::c_long as uint64_t,
    0xbb434a2dee7269e7 as ::core::ffi::c_ulong,
    0x78cb67ecf931fa38 as ::core::ffi::c_long as uint64_t,
    0xf33b0372323bbf9c as ::core::ffi::c_ulong,
    0x52d66336fb279c74 as ::core::ffi::c_long as uint64_t,
    0x505f33ac0afb4eaa as ::core::ffi::c_long as uint64_t,
    0xe8a5cd99a2cce187 as ::core::ffi::c_ulong,
    0x534974801e2d30bb as ::core::ffi::c_long as uint64_t,
    0x8d2d5711d5876d90 as ::core::ffi::c_ulong,
    0x1f1a412891bc038e as ::core::ffi::c_long as uint64_t,
    0xd6e2e71d82e56648 as ::core::ffi::c_ulong,
    0x74036c3a497732b7 as ::core::ffi::c_long as uint64_t,
    0x89b67ed96361f5ab as ::core::ffi::c_ulong,
    0xffed95d8f1ea02a2 as ::core::ffi::c_ulong,
    0xe72b3bd61464d43d as ::core::ffi::c_ulong,
    0xa6300f170bdc4820 as ::core::ffi::c_ulong,
    0xebc18760ed78a77a as ::core::ffi::c_ulong,
    0xe6a6be5a05a12138 as ::core::ffi::c_ulong,
    0xb5a122a5b4f87c98 as ::core::ffi::c_ulong,
    0x563c6089140b6990 as ::core::ffi::c_long as uint64_t,
    0x4c46cb2e391f5dd5 as ::core::ffi::c_long as uint64_t,
    0xd932addbc9b79434 as ::core::ffi::c_ulong,
    0x8ea70e42015aff5 as ::core::ffi::c_long as uint64_t,
    0xd765a6673e478cf1 as ::core::ffi::c_ulong,
    0xc4fb757eab278d99 as ::core::ffi::c_ulong,
    0xdf11c6862d6e0692 as ::core::ffi::c_ulong,
    0xddeb84f10d7f3b16 as ::core::ffi::c_ulong,
    0x6f2ef604a665ea04 as ::core::ffi::c_long as uint64_t,
    0x4a8e0f0ff0e0dfb3 as ::core::ffi::c_long as uint64_t,
    0xa5edeef83dbcba51 as ::core::ffi::c_ulong,
    0xfc4f0a2a0ea4371e as ::core::ffi::c_ulong,
    0xe83e1da85cb38429 as ::core::ffi::c_ulong,
    0xdc8ff882ba1b1ce2 as ::core::ffi::c_ulong,
    0xcd45505e8353e80d as ::core::ffi::c_ulong,
    0x18d19a00d4db0717 as ::core::ffi::c_long as uint64_t,
    0x34a0cfeda5f38101 as ::core::ffi::c_long as uint64_t,
    0xbe77e518887caf2 as ::core::ffi::c_long as uint64_t,
    0x1e341438b3c45136 as ::core::ffi::c_long as uint64_t,
    0xe05797f49089ccf9 as ::core::ffi::c_ulong,
    0xffd23f9df2591d14 as ::core::ffi::c_ulong,
    0x543dda228595c5cd as ::core::ffi::c_long as uint64_t,
    0x661f81fd99052a33 as ::core::ffi::c_long as uint64_t,
    0x8736e641db0f7b76 as ::core::ffi::c_ulong,
    0x15227725418e5307 as ::core::ffi::c_long as uint64_t,
    0xe25f7f46162eb2fa as ::core::ffi::c_ulong,
    0x48a8b2126c13d9fe as ::core::ffi::c_long as uint64_t,
    0xafdc541792e76eea as ::core::ffi::c_ulong,
    0x3d912bfc6d1898f as ::core::ffi::c_long as uint64_t,
    0x31b1aafa1b83f51b as ::core::ffi::c_long as uint64_t,
    0xf1ac2796e42ab7d9 as ::core::ffi::c_ulong,
    0x40a3a7d7fcd2ebac as ::core::ffi::c_long as uint64_t,
    0x1056136d0afbbcc5 as ::core::ffi::c_long as uint64_t,
    0x7889e1dd9a6d0c85 as ::core::ffi::c_long as uint64_t,
    0xd33525782a7974aa as ::core::ffi::c_ulong,
    0xa7e25d09078ac09b as ::core::ffi::c_ulong,
    0xbd4138b3eac6edd0 as ::core::ffi::c_ulong,
    0x920abfbe71eb9e70 as ::core::ffi::c_ulong,
    0xa2a5d0f54fc2625c as ::core::ffi::c_ulong,
    0xc054e36b0b1290a3 as ::core::ffi::c_ulong,
    0xf6dd59ff62fe932b as ::core::ffi::c_ulong,
    0x3537354511a8ac7d as ::core::ffi::c_long as uint64_t,
    0xca845e9172fadcd4 as ::core::ffi::c_ulong,
    0x84f82b60329d20dc as ::core::ffi::c_ulong,
    0x79c62ce1cd672f18 as ::core::ffi::c_long as uint64_t,
    0x8b09a2add124642c as ::core::ffi::c_ulong,
    0xd0c1e96a19d9e726 as ::core::ffi::c_ulong,
    0x5a786a9b4ba9500c as ::core::ffi::c_long as uint64_t,
    0xe020336634c43f3 as ::core::ffi::c_long as uint64_t,
    0xc17b474aeb66d822 as ::core::ffi::c_ulong,
    0x6a731ae3ec9baac2 as ::core::ffi::c_long as uint64_t,
    0x8226667ae0840258 as ::core::ffi::c_ulong,
    0x67d4567691caeca5 as ::core::ffi::c_long as uint64_t,
    0x1d94155c4875adb5 as ::core::ffi::c_long as uint64_t,
    0x6d00fd985b813fdf as ::core::ffi::c_long as uint64_t,
    0x51286efcb774cd06 as ::core::ffi::c_long as uint64_t,
    0x5e8834471fa744af as ::core::ffi::c_long as uint64_t,
    0xf72ca0aee761ae2e as ::core::ffi::c_ulong,
    0xbe40e4cdaee8e09a as ::core::ffi::c_ulong,
    0xe9970bbb5118f665 as ::core::ffi::c_ulong,
    0x726e4beb33df1964 as ::core::ffi::c_long as uint64_t,
    0x703b000729199762 as ::core::ffi::c_long as uint64_t,
    0x4631d816f5ef30a7 as ::core::ffi::c_long as uint64_t,
    0xb880b5b51504a6be as ::core::ffi::c_ulong,
    0x641793c37ed84b6c as ::core::ffi::c_long as uint64_t,
    0x7b21ed77f6e97d96 as ::core::ffi::c_long as uint64_t,
    0x776306312ef96b73 as ::core::ffi::c_long as uint64_t,
    0xae528948e86ff3f4 as ::core::ffi::c_ulong,
    0x53dbd7f286a3f8f8 as ::core::ffi::c_long as uint64_t,
    0x16cadce74cfc1063 as ::core::ffi::c_long as uint64_t,
    0x5c19bdfa52c6dd as ::core::ffi::c_long as uint64_t,
    0x68868f5d64d46ad3 as ::core::ffi::c_long as uint64_t,
    0x3a9d512ccf1e186a as ::core::ffi::c_long as uint64_t,
    0x367e62c2385660ae as ::core::ffi::c_long as uint64_t,
    0xe359e7ea77dcb1d7 as ::core::ffi::c_ulong,
    0x526c0773749abe6e as ::core::ffi::c_long as uint64_t,
    0x735ae5f9d09f734b as ::core::ffi::c_long as uint64_t,
    0x493fc7cc8a558ba8 as ::core::ffi::c_long as uint64_t,
    0xb0b9c1533041ab45 as ::core::ffi::c_ulong,
    0x321958ba470a59bd as ::core::ffi::c_long as uint64_t,
    0x852db00b5f46c393 as ::core::ffi::c_ulong,
    0x91209b2bd336b0e5 as ::core::ffi::c_ulong,
    0x6e604f7d659ef19f as ::core::ffi::c_long as uint64_t,
    0xb99a8ae2782ccb24 as ::core::ffi::c_ulong,
    0xccf52ab6c814c4c7 as ::core::ffi::c_ulong,
    0x4727d9afbe11727b as ::core::ffi::c_long as uint64_t,
    0x7e950d0c0121b34d as ::core::ffi::c_long as uint64_t,
    0x756f435670ad471f as ::core::ffi::c_long as uint64_t,
    0xf5add442615a6849 as ::core::ffi::c_ulong,
    0x4e87e09980b9957a as ::core::ffi::c_long as uint64_t,
    0x2acfa1df50aee355 as ::core::ffi::c_long as uint64_t,
    0xd898263afd2fd556 as ::core::ffi::c_ulong,
    0xc8f4924dd80c8fd6 as ::core::ffi::c_ulong,
    0xcf99ca3d754a173a as ::core::ffi::c_ulong,
    0xfe477bacaf91bf3c as ::core::ffi::c_ulong,
    0xed5371f6d690c12d as ::core::ffi::c_ulong,
    0x831a5c285e687094 as ::core::ffi::c_ulong,
    0xc5d3c90a3708a0a4 as ::core::ffi::c_ulong,
    0xf7f903717d06580 as ::core::ffi::c_long as uint64_t,
    0x19f9bb13b8fdf27f as ::core::ffi::c_long as uint64_t,
    0xb1bd6f1b4d502843 as ::core::ffi::c_ulong,
    0x1c761ba38fff4012 as ::core::ffi::c_long as uint64_t,
    0xd1530c4e2e21f3b as ::core::ffi::c_long as uint64_t,
    0x8943ce69a7372c8a as ::core::ffi::c_ulong,
    0xe5184e11feb5ce66 as ::core::ffi::c_ulong,
    0x618bdb80bd736621 as ::core::ffi::c_long as uint64_t,
    0x7d29bad68b574d0b as ::core::ffi::c_long as uint64_t,
    0x81bb613e25e6fe5b as ::core::ffi::c_ulong,
    0x71c9c10bc07913f as ::core::ffi::c_long as uint64_t,
    0xc7beeb7909ac2d97 as ::core::ffi::c_ulong,
    0xc3e58d353bc5d757 as ::core::ffi::c_ulong,
    0xeb017892f38f61e8 as ::core::ffi::c_ulong,
    0xd4effb9c9b1cc21a as ::core::ffi::c_ulong,
    0x99727d26f494f7ab as ::core::ffi::c_ulong,
    0xa3e063a2956b3e03 as ::core::ffi::c_ulong,
    0x9d4a8b9a4aa09c30 as ::core::ffi::c_ulong,
    0x3f6ab7d500090fb4 as ::core::ffi::c_long as uint64_t,
    0x9cc0f2a057268ac0 as ::core::ffi::c_ulong,
    0x3dee9d2dedbf42d1 as ::core::ffi::c_long as uint64_t,
    0x330f49c87960a972 as ::core::ffi::c_long as uint64_t,
    0xc6b2720287421b41 as ::core::ffi::c_ulong,
    0xac59ec07c00369c as ::core::ffi::c_long as uint64_t,
    0xef4eac49cb353425 as ::core::ffi::c_ulong,
    0xf450244eef0129d8 as ::core::ffi::c_ulong,
    0x8acc46e5caf4deb6 as ::core::ffi::c_ulong,
    0x2ffeab63989263f7 as ::core::ffi::c_long as uint64_t,
    0x8f7cb9fe5d7a4578 as ::core::ffi::c_ulong,
    0x5bd8f7644e634635 as ::core::ffi::c_long as uint64_t,
    0x427a7315bf2dc900 as ::core::ffi::c_long as uint64_t,
    0x17d0c4aa2125261c as ::core::ffi::c_long as uint64_t,
    0x3992486c93518e50 as ::core::ffi::c_long as uint64_t,
    0xb4cbfee0a2d7d4c3 as ::core::ffi::c_ulong,
    0x7c75d6202c5ddd8d as ::core::ffi::c_long as uint64_t,
    0xdbc295d8e35b6c61 as ::core::ffi::c_ulong,
    0x60b369d302032b19 as ::core::ffi::c_long as uint64_t,
    0xce42685fdce44132 as ::core::ffi::c_ulong,
    0x6f3ddb9ddf65610 as ::core::ffi::c_long as uint64_t,
    0x8ea4d21db5e148f0 as ::core::ffi::c_ulong,
    0x20b0fce62fcd496f as ::core::ffi::c_long as uint64_t,
    0x2c1b912358b0ee31 as ::core::ffi::c_long as uint64_t,
    0xb28317b818f5a308 as ::core::ffi::c_ulong,
    0xa89c1e189ca6d2cf as ::core::ffi::c_ulong,
    0xc6b18576aaadbc8 as ::core::ffi::c_long as uint64_t,
    0xb65deaa91299fae3 as ::core::ffi::c_ulong,
    0xfb2b794b7f1027e7 as ::core::ffi::c_ulong,
    0x4e4317f443b5beb as ::core::ffi::c_long as uint64_t,
    0x4b852d325939d0a6 as ::core::ffi::c_long as uint64_t,
    0xd5ae6beefb207ffc as ::core::ffi::c_ulong,
    0x309682b281c7d374 as ::core::ffi::c_long as uint64_t,
    0xbae309a194c3b475 as ::core::ffi::c_ulong,
    0x8cc3f97b13b49f05 as ::core::ffi::c_ulong,
    0x98a9422ff8293967 as ::core::ffi::c_ulong,
    0x244b16b01076ff7c as ::core::ffi::c_long as uint64_t,
    0xf8bf571c663d67ee as ::core::ffi::c_ulong,
    0x1f0d6758eee30da1 as ::core::ffi::c_long as uint64_t,
    0xc9b611d97adeb9b7 as ::core::ffi::c_ulong,
    0xb7afd5887b6c57a2 as ::core::ffi::c_ulong,
    0x6290ae846b984fe1 as ::core::ffi::c_long as uint64_t,
    0x94df4cdeacc1a5fd as ::core::ffi::c_ulong,
    0x58a5bd1c5483aff as ::core::ffi::c_long as uint64_t,
    0x63166cc142ba3c37 as ::core::ffi::c_long as uint64_t,
    0x8db8526eb2f76f40 as ::core::ffi::c_ulong,
    0xe10880036f0d6d4e as ::core::ffi::c_ulong,
    0x9e0523c9971d311d as ::core::ffi::c_ulong,
    0x45ec2824cc7cd691 as ::core::ffi::c_long as uint64_t,
    0x575b8359e62382c9 as ::core::ffi::c_long as uint64_t,
    0xfa9e400dc4889995 as ::core::ffi::c_ulong,
    0xd1823ecb45721568 as ::core::ffi::c_ulong,
    0xdafd983b8206082f as ::core::ffi::c_ulong,
    0xaa7d29082386a8cb as ::core::ffi::c_ulong,
    0x269fcd4403b87588 as ::core::ffi::c_long as uint64_t,
    0x1b91f5f728bdd1e0 as ::core::ffi::c_long as uint64_t,
    0xe4669f39040201f6 as ::core::ffi::c_ulong,
    0x7a1d7c218cf04ade as ::core::ffi::c_long as uint64_t,
    0x65623c29d79ce5ce as ::core::ffi::c_long as uint64_t,
    0x2368449096c00bb1 as ::core::ffi::c_long as uint64_t,
    0xab9bf1879da503ba as ::core::ffi::c_ulong,
    0xbc23ecb1a458058e as ::core::ffi::c_ulong,
    0x9a58df01bb401ecc as ::core::ffi::c_ulong,
    0xa070e868a85f143d as ::core::ffi::c_ulong,
    0x4ff188307df2239e as ::core::ffi::c_long as uint64_t,
    0x14d565b41a641183 as ::core::ffi::c_long as uint64_t,
    0xee13337452701602 as ::core::ffi::c_ulong,
    0x950e3dcf3f285e09 as ::core::ffi::c_ulong,
    0x59930254b9c80953 as ::core::ffi::c_long as uint64_t,
    0x3bf299408930da6d as ::core::ffi::c_long as uint64_t,
    0xa955943f53691387 as ::core::ffi::c_ulong,
    0xa15edecaa9cb8784 as ::core::ffi::c_ulong,
    0x29142127352be9a0 as ::core::ffi::c_long as uint64_t,
    0x76f0371fff4e7afb as ::core::ffi::c_long as uint64_t,
    0x239f450274f2228 as ::core::ffi::c_long as uint64_t,
    0xbb073af01d5e868b as ::core::ffi::c_ulong,
    0xbfc80571c10e96c1 as ::core::ffi::c_ulong,
    0xd267088568222e23 as ::core::ffi::c_ulong,
    0x9671a3d48e80b5b0 as ::core::ffi::c_ulong,
    0x55b5d38ae193bb81 as ::core::ffi::c_long as uint64_t,
    0x693ae2d0a18b04b8 as ::core::ffi::c_long as uint64_t,
    0x5c48b4ecadd5335f as ::core::ffi::c_long as uint64_t,
    0xfd743b194916a1ca as ::core::ffi::c_ulong,
    0x2577018134be98c4 as ::core::ffi::c_long as uint64_t,
    0xe77987e83c54a4ad as ::core::ffi::c_ulong,
    0x28e11014da33e1b9 as ::core::ffi::c_long as uint64_t,
    0x270cc59e226aa213 as ::core::ffi::c_long as uint64_t,
    0x71495f756d1a5f60 as ::core::ffi::c_long as uint64_t,
    0x9be853fb60afef77 as ::core::ffi::c_ulong,
    0xadc786a7f7443dbf as ::core::ffi::c_ulong,
    0x904456173b29a82 as ::core::ffi::c_long as uint64_t,
    0x58bc7a66c232bd5e as ::core::ffi::c_long as uint64_t,
    0xf306558c673ac8b2 as ::core::ffi::c_ulong,
    0x41f639c6b6c9772a as ::core::ffi::c_long as uint64_t,
    0x216defe99fda35da as ::core::ffi::c_long as uint64_t,
    0x11640cc71c7be615 as ::core::ffi::c_long as uint64_t,
    0x93c43694565c5527 as ::core::ffi::c_ulong,
    0xea038e6246777839 as ::core::ffi::c_ulong,
    0xf9abf3ce5a3e2469 as ::core::ffi::c_ulong,
    0x741e768d0fd312d2 as ::core::ffi::c_long as uint64_t,
    0x144b883ced652c6 as ::core::ffi::c_long as uint64_t,
    0xc20b5a5ba33f8552 as ::core::ffi::c_ulong,
    0x1ae69633c3435a9d as ::core::ffi::c_long as uint64_t,
    0x97a28ca4088cfdec as ::core::ffi::c_ulong,
    0x8824a43c1e96f420 as ::core::ffi::c_ulong,
    0x37612fa66eeea746 as ::core::ffi::c_long as uint64_t,
    0x6b4cb165f9cf0e5a as ::core::ffi::c_long as uint64_t,
    0x43aa1c06a0abfb4a as ::core::ffi::c_long as uint64_t,
    0x7f4dc26ff162796b as ::core::ffi::c_long as uint64_t,
    0x6cbacc8e54ed9b0f as ::core::ffi::c_long as uint64_t,
    0xa6b7ffefd2bb253e as ::core::ffi::c_ulong,
    0x2e25bc95b0a29d4f as ::core::ffi::c_long as uint64_t,
    0x86d6a58bdef1388c as ::core::ffi::c_ulong,
    0xded74ac576b6f054 as ::core::ffi::c_ulong,
    0x8030bdbc2b45805d as ::core::ffi::c_ulong,
    0x3c81af70e94d9289 as ::core::ffi::c_long as uint64_t,
    0x3eff6dda9e3100db as ::core::ffi::c_long as uint64_t,
    0xb38dc39fdfcc8847 as ::core::ffi::c_ulong,
    0x123885528d17b87e as ::core::ffi::c_long as uint64_t,
    0xf2da0ed240b1b642 as ::core::ffi::c_ulong,
    0x44cefadcd54bf9a9 as ::core::ffi::c_long as uint64_t,
    0x1312200e433c7ee6 as ::core::ffi::c_long as uint64_t,
    0x9ffcc84f3a78c748 as ::core::ffi::c_ulong,
    0xf0cd1f72248576bb as ::core::ffi::c_ulong,
    0xec6974053638cfe4 as ::core::ffi::c_ulong,
    0x2ba7b67c0cec4e4c as ::core::ffi::c_long as uint64_t,
    0xac2f4df3e5ce32ed as ::core::ffi::c_ulong,
    0xcb33d14326ea4c11 as ::core::ffi::c_ulong,
    0xa4e9044cc77e58bc as ::core::ffi::c_ulong,
    0x5f513293d934fcef as ::core::ffi::c_long as uint64_t,
    0x5dc9645506e55444 as ::core::ffi::c_long as uint64_t,
    0x50de418f317de40a as ::core::ffi::c_long as uint64_t,
    0x388cb31a69dde259 as ::core::ffi::c_long as uint64_t,
    0x2db4a83455820a86 as ::core::ffi::c_long as uint64_t,
    0x9010a91e84711ae9 as ::core::ffi::c_ulong,
    0x4df7f0b7b1498371 as ::core::ffi::c_long as uint64_t,
    0xd62a2eabc0977179 as ::core::ffi::c_ulong,
    0x22fac097aa8d5c0e as ::core::ffi::c_long as uint64_t,
    0xf49fcc2ff1daf39b as ::core::ffi::c_ulong,
    0x487fd5c66ff29281 as ::core::ffi::c_long as uint64_t,
    0xe8a30667fcdca83f as ::core::ffi::c_ulong,
    0x2c9b4be3d2fcce63 as ::core::ffi::c_long as uint64_t,
    0xda3ff74b93fbbbc2 as ::core::ffi::c_ulong,
    0x2fa165d2fe70ba66 as ::core::ffi::c_long as uint64_t,
    0xa103e279970e93d4 as ::core::ffi::c_ulong,
    0xbecdec77b0e45e71 as ::core::ffi::c_ulong,
    0xcfb41e723985e497 as ::core::ffi::c_ulong,
    0xb70aaa025ef75017 as ::core::ffi::c_ulong,
    0xd42309f03840b8e0 as ::core::ffi::c_ulong,
    0x8efc1ad035898579 as ::core::ffi::c_ulong,
    0x96c6920be2b2abc5 as ::core::ffi::c_ulong,
    0x66af4163375a9172 as ::core::ffi::c_long as uint64_t,
    0x2174abdcca7127fb as ::core::ffi::c_long as uint64_t,
    0xb33ccea64a72ff41 as ::core::ffi::c_ulong,
    0xf04a4933083066a5 as ::core::ffi::c_ulong,
    0x8d970acdd7289af5 as ::core::ffi::c_ulong,
    0x8f96e8e031c8c25e as ::core::ffi::c_ulong,
    0xf3fec02276875d47 as ::core::ffi::c_ulong,
    0xec7bf310056190dd as ::core::ffi::c_ulong,
    0xf5adb0aebb0f1491 as ::core::ffi::c_ulong,
    0x9b50f8850fd58892 as ::core::ffi::c_ulong,
    0x4975488358b74de8 as ::core::ffi::c_long as uint64_t,
    0xa3354ff691531c61 as ::core::ffi::c_ulong,
    0x702bbe481d2c6ee as ::core::ffi::c_long as uint64_t,
    0x89fb24057deded98 as ::core::ffi::c_ulong,
    0xac3075138596e902 as ::core::ffi::c_ulong,
    0x1d2d3580172772ed as ::core::ffi::c_long as uint64_t,
    0xeb738fc28e6bc30d as ::core::ffi::c_ulong,
    0x5854ef8f63044326 as ::core::ffi::c_long as uint64_t,
    0x9e5c52325add3bbe as ::core::ffi::c_ulong,
    0x90aa53cf325c4623 as ::core::ffi::c_ulong,
    0xc1d24d51349dd067 as ::core::ffi::c_ulong,
    0x2051cfeea69ea624 as ::core::ffi::c_long as uint64_t,
    0x13220f0a862e7e4f as ::core::ffi::c_long as uint64_t,
    0xce39399404e04864 as ::core::ffi::c_ulong,
    0xd9c42ca47086fcb7 as ::core::ffi::c_ulong,
    0x685ad2238a03e7cc as ::core::ffi::c_long as uint64_t,
    0x66484b2ab2ff1db as ::core::ffi::c_long as uint64_t,
    0xfe9d5d70efbf79ec as ::core::ffi::c_ulong,
    0x5b13b9dd9c481854 as ::core::ffi::c_long as uint64_t,
    0x15f0d475ed1509ad as ::core::ffi::c_long as uint64_t,
    0xbebcd060ec79851 as ::core::ffi::c_long as uint64_t,
    0xd58c6791183ab7f8 as ::core::ffi::c_ulong,
    0xd1187c5052f3eee4 as ::core::ffi::c_ulong,
    0xc95d1192e54e82ff as ::core::ffi::c_ulong,
    0x86eea14cb9ac6ca2 as ::core::ffi::c_ulong,
    0x3485beb153677d5d as ::core::ffi::c_long as uint64_t,
    0xdd191d781f8c492a as ::core::ffi::c_ulong,
    0xf60866baa784ebf9 as ::core::ffi::c_ulong,
    0x518f643ba2d08c74 as ::core::ffi::c_long as uint64_t,
    0x8852e956e1087c22 as ::core::ffi::c_ulong,
    0xa768cb8dc410ae8d as ::core::ffi::c_ulong,
    0x38047726bfec8e1a as ::core::ffi::c_long as uint64_t,
    0xa67738b4cd3b45aa as ::core::ffi::c_ulong,
    0xad16691cec0dde19 as ::core::ffi::c_ulong,
    0xc6d4319380462e07 as ::core::ffi::c_ulong,
    0xc5a5876d0ba61938 as ::core::ffi::c_ulong,
    0x16b9fa1fa58fd840 as ::core::ffi::c_long as uint64_t,
    0x188ab1173ca74f18 as ::core::ffi::c_long as uint64_t,
    0xabda2f98c99c021f as ::core::ffi::c_ulong,
    0x3e0580ab134ae816 as ::core::ffi::c_long as uint64_t,
    0x5f3b05b773645abb as ::core::ffi::c_long as uint64_t,
    0x2501a2be5575f2f6 as ::core::ffi::c_long as uint64_t,
    0x1b2f74004e7e8ba9 as ::core::ffi::c_long as uint64_t,
    0x1cd7580371e8d953 as ::core::ffi::c_long as uint64_t,
    0x7f6ed89562764e30 as ::core::ffi::c_long as uint64_t,
    0xb15926ff596f003d as ::core::ffi::c_ulong,
    0x9f65293da8c5d6b9 as ::core::ffi::c_ulong,
    0x6ecef04dd690f84c as ::core::ffi::c_long as uint64_t,
    0x4782275fff33af88 as ::core::ffi::c_long as uint64_t,
    0xe41433083f820801 as ::core::ffi::c_ulong,
    0xfd0dfe409a1af9b5 as ::core::ffi::c_ulong,
    0x4325a3342cdb396b as ::core::ffi::c_long as uint64_t,
    0x8ae77e62b301b252 as ::core::ffi::c_ulong,
    0xc36f9e9f6655615a as ::core::ffi::c_ulong,
    0x85455a2d92d32c09 as ::core::ffi::c_ulong,
    0xf2c7dea949477485 as ::core::ffi::c_ulong,
    0x63cfb4c133a39eba as ::core::ffi::c_long as uint64_t,
    0x83b040cc6ebc5462 as ::core::ffi::c_ulong,
    0x3b9454c8fdb326b0 as ::core::ffi::c_long as uint64_t,
    0x56f56a9e87ffd78c as ::core::ffi::c_long as uint64_t,
    0x2dc2940d99f42bc6 as ::core::ffi::c_long as uint64_t,
    0x98f7df096b096e2d as ::core::ffi::c_ulong,
    0x19a6e01e3ad852bf as ::core::ffi::c_long as uint64_t,
    0x42a99ccbdbd4b40b as ::core::ffi::c_long as uint64_t,
    0xa59998af45e9c559 as ::core::ffi::c_ulong,
    0x366295e807d93186 as ::core::ffi::c_long as uint64_t,
    0x6b48181bfaa1f773 as ::core::ffi::c_long as uint64_t,
    0x1fec57e2157a0a1d as ::core::ffi::c_long as uint64_t,
    0x4667446af6201ad5 as ::core::ffi::c_long as uint64_t,
    0xe615ebcacfb0f075 as ::core::ffi::c_ulong,
    0xb8f31f4f68290778 as ::core::ffi::c_ulong,
    0x22713ed6ce22d11e as ::core::ffi::c_long as uint64_t,
    0x3057c1a72ec3c93b as ::core::ffi::c_long as uint64_t,
    0xcb46acc37c3f1f2f as ::core::ffi::c_ulong,
    0xdbb893fd02aaf50e as ::core::ffi::c_ulong,
    0x331fd92e600b9fcf as ::core::ffi::c_long as uint64_t,
    0xa498f96148ea3ad6 as ::core::ffi::c_ulong,
    0xa8d8426e8b6a83ea as ::core::ffi::c_ulong,
    0xa089b274b7735cdc as ::core::ffi::c_ulong,
    0x87f6b3731e524a11 as ::core::ffi::c_ulong,
    0x118808e5cbc96749 as ::core::ffi::c_long as uint64_t,
    0x9906e4c7b19bd394 as ::core::ffi::c_ulong,
    0xafed7f7e9b24a20c as ::core::ffi::c_ulong,
    0x6509eadeeb3644a7 as ::core::ffi::c_long as uint64_t,
    0x6c1ef1d3e8ef0ede as ::core::ffi::c_long as uint64_t,
    0xb9c97d43e9798fb4 as ::core::ffi::c_ulong,
    0xa2f2d784740c28a3 as ::core::ffi::c_ulong,
    0x7b8496476197566f as ::core::ffi::c_long as uint64_t,
    0x7a5be3e6b65f069d as ::core::ffi::c_long as uint64_t,
    0xf96330ed78be6f10 as ::core::ffi::c_ulong,
    0xeee60de77a076a15 as ::core::ffi::c_ulong,
    0x2b4bee4aa08b9bd0 as ::core::ffi::c_long as uint64_t,
    0x6a56a63ec7b8894e as ::core::ffi::c_long as uint64_t,
    0x2121359ba34fef4 as ::core::ffi::c_long as uint64_t,
    0x4cbf99f8283703fc as ::core::ffi::c_long as uint64_t,
    0x398071350caf30c8 as ::core::ffi::c_long as uint64_t,
    0xd0a77a89f017687a as ::core::ffi::c_ulong,
    0xf1c1a9eb9e423569 as ::core::ffi::c_ulong,
    0x8c7976282dee8199 as ::core::ffi::c_ulong,
    0x5d1737a5dd1f7abd as ::core::ffi::c_long as uint64_t,
    0x4f53433c09a9fa80 as ::core::ffi::c_long as uint64_t,
    0xfa8b0c53df7ca1d9 as ::core::ffi::c_ulong,
    0x3fd9dcbc886ccb77 as ::core::ffi::c_long as uint64_t,
    0xc040917ca91b4720 as ::core::ffi::c_ulong,
    0x7dd00142f9d1dcdf as ::core::ffi::c_long as uint64_t,
    0x8476fc1d4f387b58 as ::core::ffi::c_ulong,
    0x23f8e7c5f3316503 as ::core::ffi::c_long as uint64_t,
    0x32a2244e7e37339 as ::core::ffi::c_long as uint64_t,
    0x5c87a5d750f5a74b as ::core::ffi::c_long as uint64_t,
    0x82b4cc43698992e as ::core::ffi::c_long as uint64_t,
    0xdf917becb858f63c as ::core::ffi::c_ulong,
    0x3270b8fc5bf86dda as ::core::ffi::c_long as uint64_t,
    0x10ae72bb29b5dd76 as ::core::ffi::c_long as uint64_t,
    0x576ac94e7700362b as ::core::ffi::c_long as uint64_t,
    0x1ad112dac61efb8f as ::core::ffi::c_long as uint64_t,
    0x691bc30ec5faa427 as ::core::ffi::c_long as uint64_t,
    0xff246311cc327143 as ::core::ffi::c_ulong,
    0x3142368e30e53206 as ::core::ffi::c_long as uint64_t,
    0x71380e31e02ca396 as ::core::ffi::c_long as uint64_t,
    0x958d5c960aad76f1 as ::core::ffi::c_ulong,
    0xf8d6f430c16da536 as ::core::ffi::c_ulong,
    0xc8ffd13f1be7e1d2 as ::core::ffi::c_ulong,
    0x7578ae66004ddbe1 as ::core::ffi::c_long as uint64_t,
    0x5833f01067be646 as ::core::ffi::c_long as uint64_t,
    0xbb34b5ad3bfe586d as ::core::ffi::c_ulong,
    0x95f34c9a12b97f0 as ::core::ffi::c_long as uint64_t,
    0x247ab64525d60ca8 as ::core::ffi::c_long as uint64_t,
    0xdcdbc6f3017477d1 as ::core::ffi::c_ulong,
    0x4a2e14d4decad24d as ::core::ffi::c_long as uint64_t,
    0xbdb5e6d9be0a1eeb as ::core::ffi::c_ulong,
    0x2a7e70f7794301ab as ::core::ffi::c_long as uint64_t,
    0xdef42d8a270540fd as ::core::ffi::c_ulong,
    0x1078ec0a34c22c1 as ::core::ffi::c_long as uint64_t,
    0xe5de511af4c16387 as ::core::ffi::c_ulong,
    0x7ebb3a52bd9a330a as ::core::ffi::c_long as uint64_t,
    0x77697857aa7d6435 as ::core::ffi::c_long as uint64_t,
    0x4e831603ae4c32 as ::core::ffi::c_long as uint64_t,
    0xe7a21020ad78e312 as ::core::ffi::c_ulong,
    0x9d41a70c6ab420f2 as ::core::ffi::c_ulong,
    0x28e06c18ea1141e6 as ::core::ffi::c_long as uint64_t,
    0xd2b28cbd984f6b28 as ::core::ffi::c_ulong,
    0x26b75f6c446e9d83 as ::core::ffi::c_long as uint64_t,
    0xba47568c4d418d7f as ::core::ffi::c_ulong,
    0xd80badbfe6183d8e as ::core::ffi::c_ulong,
    0xe206d7f5f166044 as ::core::ffi::c_long as uint64_t,
    0xe258a43911cbca3e as ::core::ffi::c_ulong,
    0x723a1746b21dc0bc as ::core::ffi::c_long as uint64_t,
    0xc7caa854f5d7cdd3 as ::core::ffi::c_ulong,
    0x7cac32883d261d9c as ::core::ffi::c_long as uint64_t,
    0x7690c26423ba942c as ::core::ffi::c_long as uint64_t,
    0x17e55524478042b8 as ::core::ffi::c_long as uint64_t,
    0xe0be477656a2389f as ::core::ffi::c_ulong,
    0x4d289b5e67ab2da0 as ::core::ffi::c_long as uint64_t,
    0x44862b9c8fbbfd31 as ::core::ffi::c_long as uint64_t,
    0xb47cc8049d141365 as ::core::ffi::c_ulong,
    0x822c1b362b91c793 as ::core::ffi::c_ulong,
    0x4eb14655fb13dfd8 as ::core::ffi::c_long as uint64_t,
    0x1ecbba0714e2a97b as ::core::ffi::c_long as uint64_t,
    0x6143459d5cde5f14 as ::core::ffi::c_long as uint64_t,
    0x53a8fbf1d5f0ac89 as ::core::ffi::c_long as uint64_t,
    0x97ea04d81c5e5b00 as ::core::ffi::c_ulong,
    0x622181a8d4fdb3f3 as ::core::ffi::c_long as uint64_t,
    0xe9bcd341572a1208 as ::core::ffi::c_ulong,
    0x1411258643cce58a as ::core::ffi::c_long as uint64_t,
    0x9144c5fea4c6e0a4 as ::core::ffi::c_ulong,
    0xd33d06565cf620f as ::core::ffi::c_long as uint64_t,
    0x54a48d489f219ca1 as ::core::ffi::c_long as uint64_t,
    0xc43e5eac6d63c821 as ::core::ffi::c_ulong,
    0xa9728b3a72770daf as ::core::ffi::c_ulong,
    0xd7934e7b20df87ef as ::core::ffi::c_ulong,
    0xe35503b61a3e86e5 as ::core::ffi::c_ulong,
    0xcae321fbc819d504 as ::core::ffi::c_ulong,
    0x129a50b3ac60bfa6 as ::core::ffi::c_long as uint64_t,
    0xcd5e68ea7e9fb6c3 as ::core::ffi::c_ulong,
    0xb01c90199483b1c7 as ::core::ffi::c_ulong,
    0x3de93cd5c295376c as ::core::ffi::c_long as uint64_t,
    0xaed52edf2ab9ad13 as ::core::ffi::c_ulong,
    0x2e60f512c0a07884 as ::core::ffi::c_long as uint64_t,
    0xbc3d86a3e36210c9 as ::core::ffi::c_ulong,
    0x35269d9b163951ce as ::core::ffi::c_long as uint64_t,
    0xc7d6e2ad0cdb5fa as ::core::ffi::c_long as uint64_t,
    0x59e86297d87f5733 as ::core::ffi::c_long as uint64_t,
    0x298ef221898db0e7 as ::core::ffi::c_long as uint64_t,
    0x55000029d1a5aa7e as ::core::ffi::c_long as uint64_t,
    0x8bc08ae1b5061b45 as ::core::ffi::c_ulong,
    0xc2c31c2b6c92703a as ::core::ffi::c_ulong,
    0x94cc596baf25ef42 as ::core::ffi::c_ulong,
    0xa1d73db22540456 as ::core::ffi::c_long as uint64_t,
    0x4b6a0f9d9c4179a as ::core::ffi::c_long as uint64_t,
    0xeffdafa2ae3d3c60 as ::core::ffi::c_ulong,
    0xf7c8075bb49496c4 as ::core::ffi::c_ulong,
    0x9cc5c7141d1cd4e3 as ::core::ffi::c_ulong,
    0x78bd1638218e5534 as ::core::ffi::c_long as uint64_t,
    0xb2f11568f850246a as ::core::ffi::c_ulong,
    0xedfabcfa9502bc29 as ::core::ffi::c_ulong,
    0x796ce5f2da23051b as ::core::ffi::c_long as uint64_t,
    0xaae128b0dc93537c as ::core::ffi::c_ulong,
    0x3a493da0ee4b29ae as ::core::ffi::c_long as uint64_t,
    0xb5df6b2c416895d7 as ::core::ffi::c_ulong,
    0xfcabbd25122d7f37 as ::core::ffi::c_ulong,
    0x70810b58105dc4b1 as ::core::ffi::c_long as uint64_t,
    0xe10fdd37f7882a90 as ::core::ffi::c_ulong,
    0x524dcab5518a3f5c as ::core::ffi::c_long as uint64_t,
    0x3c9e85878451255b as ::core::ffi::c_long as uint64_t,
    0x4029828119bd34e2 as ::core::ffi::c_long as uint64_t,
    0x74a05b6f5d3ceccb as ::core::ffi::c_long as uint64_t,
    0xb610021542e13eca as ::core::ffi::c_ulong,
    0xff979d12f59e2ac as ::core::ffi::c_long as uint64_t,
    0x6037da27e4f9cc50 as ::core::ffi::c_long as uint64_t,
    0x5e92975a0df1847d as ::core::ffi::c_long as uint64_t,
    0xd66de190d3e623fe as ::core::ffi::c_ulong,
    0x5032d6b87b568048 as ::core::ffi::c_long as uint64_t,
    0x9a36b7ce8235216e as ::core::ffi::c_ulong,
    0x80272a7a24f64b4a as ::core::ffi::c_ulong,
    0x93efed8b8c6916f7 as ::core::ffi::c_ulong,
    0x37ddbff44cce1555 as ::core::ffi::c_long as uint64_t,
    0x4b95db5d4b99bd25 as ::core::ffi::c_long as uint64_t,
    0x92d3fda169812fc0 as ::core::ffi::c_ulong,
    0xfb1a4a9a90660bb6 as ::core::ffi::c_ulong,
    0x730c196946a4b9b2 as ::core::ffi::c_long as uint64_t,
    0x81e289aa7f49da68 as ::core::ffi::c_ulong,
    0x64669a0f83b1a05f as ::core::ffi::c_long as uint64_t,
    0x27b3ff7d9644f48b as ::core::ffi::c_long as uint64_t,
    0xcc6b615c8db675b3 as ::core::ffi::c_ulong,
    0x674f20b9bcebbe95 as ::core::ffi::c_long as uint64_t,
    0x6f31238275655982 as ::core::ffi::c_long as uint64_t,
    0x5ae488713e45cf05 as ::core::ffi::c_long as uint64_t,
    0xbf619f9954c21157 as ::core::ffi::c_ulong,
    0xeabac46040a8eae9 as ::core::ffi::c_ulong,
    0x454c6fe9f2c0c1cd as ::core::ffi::c_long as uint64_t,
    0x419cf6496412691c as ::core::ffi::c_long as uint64_t,
    0xd3dc3bef265b0f70 as ::core::ffi::c_ulong,
    0x6d0e60f5c3578a9e as ::core::ffi::c_long as uint64_t,
    0x5b0e608526323c55 as ::core::ffi::c_long as uint64_t,
    0x1a46c1a9fa1b59f5 as ::core::ffi::c_long as uint64_t,
    0xa9e245a17c4c8ffa as ::core::ffi::c_ulong,
    0x65ca5159db2955d7 as ::core::ffi::c_long as uint64_t,
    0x5db0a76ce35afc2 as ::core::ffi::c_long as uint64_t,
    0x81eac77ea9113d45 as ::core::ffi::c_ulong,
    0x528ef88ab6ac0a0d as ::core::ffi::c_long as uint64_t,
    0xa09ea253597be3ff as ::core::ffi::c_ulong,
    0x430ddfb3ac48cd56 as ::core::ffi::c_long as uint64_t,
    0xc4b3a67af45ce46f as ::core::ffi::c_ulong,
    0x4ececfd8fbe2d05e as ::core::ffi::c_long as uint64_t,
    0x3ef56f10b39935f0 as ::core::ffi::c_long as uint64_t,
    0xb22d6829cd619c6 as ::core::ffi::c_long as uint64_t,
    0x17fd460a74df2069 as ::core::ffi::c_long as uint64_t,
    0x6cf8cc8e8510ed40 as ::core::ffi::c_long as uint64_t,
    0xd6c824bf3a6ecaa7 as ::core::ffi::c_ulong,
    0x61243d581a817049 as ::core::ffi::c_long as uint64_t,
    0x48bacb6bbc163a2 as ::core::ffi::c_long as uint64_t,
    0xd9a38ac27d44cc32 as ::core::ffi::c_ulong,
    0x7fddff5baaf410ab as ::core::ffi::c_long as uint64_t,
    0xad6d495aa804824b as ::core::ffi::c_ulong,
    0xe1a6a74f2d8c9f94 as ::core::ffi::c_ulong,
    0xd4f7851235dee8e3 as ::core::ffi::c_ulong,
    0xfd4b7f886540d893 as ::core::ffi::c_ulong,
    0x247c20042aa4bfda as ::core::ffi::c_long as uint64_t,
    0x96ea1c517d1327c as ::core::ffi::c_long as uint64_t,
    0xd56966b4361a6685 as ::core::ffi::c_ulong,
    0x277da5c31221057d as ::core::ffi::c_long as uint64_t,
    0x94d59893a43acff7 as ::core::ffi::c_ulong,
    0x64f0c51ccdc02281 as ::core::ffi::c_long as uint64_t,
    0x3d33bcc4ff6189db as ::core::ffi::c_long as uint64_t,
    0xe005cb184ce66af1 as ::core::ffi::c_ulong,
    0xff5ccd1d1db99bea as ::core::ffi::c_ulong,
    0xb0b854a7fe42980f as ::core::ffi::c_ulong,
    0x7bd46a6a718d4b9f as ::core::ffi::c_long as uint64_t,
    0xd10fa8cc22a5fd8c as ::core::ffi::c_ulong,
    0xd31484952be4bd31 as ::core::ffi::c_ulong,
    0xc7fa975fcb243847 as ::core::ffi::c_ulong,
    0x4886ed1e5846c407 as ::core::ffi::c_long as uint64_t,
    0x28cddb791eb70b04 as ::core::ffi::c_long as uint64_t,
    0xc2b00be2f573417f as ::core::ffi::c_ulong,
    0x5c9590452180f877 as ::core::ffi::c_long as uint64_t,
    0x7a6bddfff370eb00 as ::core::ffi::c_long as uint64_t,
    0xce509e38d6d9d6a4 as ::core::ffi::c_ulong,
    0xebeb0f00647fa702 as ::core::ffi::c_ulong,
    0x1dcc06cf76606f06 as ::core::ffi::c_long as uint64_t,
    0xe4d9f28ba286ff0a as ::core::ffi::c_ulong,
    0xd85a305dc918c262 as ::core::ffi::c_ulong,
    0x475b1d8732225f54 as ::core::ffi::c_long as uint64_t,
    0x2d4fb51668ccb5fe as ::core::ffi::c_long as uint64_t,
    0xa679b9d9d72bba20 as ::core::ffi::c_ulong,
    0x53841c0d912d43a5 as ::core::ffi::c_long as uint64_t,
    0x3b7eaa48bf12a4e8 as ::core::ffi::c_long as uint64_t,
    0x781e0e47f22f1ddf as ::core::ffi::c_long as uint64_t,
    0xeff20ce60ab50973 as ::core::ffi::c_ulong,
    0x20d261d19dffb742 as ::core::ffi::c_long as uint64_t,
    0x16a12b03062a2e39 as ::core::ffi::c_long as uint64_t,
    0x1960eb2239650495 as ::core::ffi::c_long as uint64_t,
    0x251c16fed50eb8b8 as ::core::ffi::c_long as uint64_t,
    0x9ac0c330f826016e as ::core::ffi::c_ulong,
    0xed152665953e7671 as ::core::ffi::c_ulong,
    0x2d63194a6369570 as ::core::ffi::c_long as uint64_t,
    0x5074f08394b1c987 as ::core::ffi::c_long as uint64_t,
    0x70ba598c90b25ce1 as ::core::ffi::c_long as uint64_t,
    0x794a15810b9742f6 as ::core::ffi::c_long as uint64_t,
    0xd5925e9fcaf8c6c as ::core::ffi::c_long as uint64_t,
    0x3067716cd868744e as ::core::ffi::c_long as uint64_t,
    0x910ab077e8d7731b as ::core::ffi::c_ulong,
    0x6a61bbdb5ac42f61 as ::core::ffi::c_long as uint64_t,
    0x93513efbf0851567 as ::core::ffi::c_ulong,
    0xf494724b9e83e9d5 as ::core::ffi::c_ulong,
    0xe887e1985c09648d as ::core::ffi::c_ulong,
    0x34b1d3c675370cfd as ::core::ffi::c_long as uint64_t,
    0xdc35e433bc0d255d as ::core::ffi::c_ulong,
    0xd0aab84234131be0 as ::core::ffi::c_ulong,
    0x8042a50b48b7eaf as ::core::ffi::c_long as uint64_t,
    0x9997c4ee44a3ab35 as ::core::ffi::c_ulong,
    0x829a7b49201799d0 as ::core::ffi::c_ulong,
    0x263b8307b7c54441 as ::core::ffi::c_long as uint64_t,
    0x752f95f4fd6a6ca6 as ::core::ffi::c_long as uint64_t,
    0x927217402c08c6e5 as ::core::ffi::c_ulong,
    0x2a8ab754a795d9ee as ::core::ffi::c_long as uint64_t,
    0xa442f7552f72943d as ::core::ffi::c_ulong,
    0x2c31334e19781208 as ::core::ffi::c_long as uint64_t,
    0x4fa98d7ceaee6291 as ::core::ffi::c_long as uint64_t,
    0x55c3862f665db309 as ::core::ffi::c_long as uint64_t,
    0xbd0610175d53b1f3 as ::core::ffi::c_ulong,
    0x46fe6cb840413f27 as ::core::ffi::c_long as uint64_t,
    0x3fe03792df0cfa59 as ::core::ffi::c_long as uint64_t,
    0xcfe700372eb85e8f as ::core::ffi::c_ulong,
    0xa7be29e7adbce118 as ::core::ffi::c_ulong,
    0xe544ee5cde8431dd as ::core::ffi::c_ulong,
    0x8a781b1b41f1873e as ::core::ffi::c_ulong,
    0xa5c94c78a0d2f0e7 as ::core::ffi::c_ulong,
    0x39412e2877b60728 as ::core::ffi::c_long as uint64_t,
    0xa1265ef3afc9a62c as ::core::ffi::c_ulong,
    0xbcc2770c6a2506c5 as ::core::ffi::c_ulong,
    0x3ab66dd5dce1ce12 as ::core::ffi::c_long as uint64_t,
    0xe65499d04a675b37 as ::core::ffi::c_ulong,
    0x7d8f523481bfd216 as ::core::ffi::c_long as uint64_t,
    0xf6f64fcec15f389 as ::core::ffi::c_long as uint64_t,
    0x74efbe618b5b13c8 as ::core::ffi::c_long as uint64_t,
    0xacdc82b714273e1d as ::core::ffi::c_ulong,
    0xdd40bfe003199d17 as ::core::ffi::c_ulong,
    0x37e99257e7e061f8 as ::core::ffi::c_long as uint64_t,
    0xfa52626904775aaa as ::core::ffi::c_ulong,
    0x8bbbf63a463d56f9 as ::core::ffi::c_ulong,
    0xf0013f1543a26e64 as ::core::ffi::c_ulong,
    0xa8307e9f879ec898 as ::core::ffi::c_ulong,
    0xcc4c27a4150177cc as ::core::ffi::c_ulong,
    0x1b432f2cca1d3348 as ::core::ffi::c_long as uint64_t,
    0xde1d1f8f9f6fa013 as ::core::ffi::c_ulong,
    0x606602a047a7ddd6 as ::core::ffi::c_long as uint64_t,
    0xd237ab64cc1cb2c7 as ::core::ffi::c_ulong,
    0x9b938e7225fcd1d3 as ::core::ffi::c_ulong,
    0xec4e03708e0ff476 as ::core::ffi::c_ulong,
    0xfeb2fbda3d03c12d as ::core::ffi::c_ulong,
    0xae0bced2ee43889a as ::core::ffi::c_ulong,
    0x22cb8923ebfb4f43 as ::core::ffi::c_long as uint64_t,
    0x69360d013cf7396d as ::core::ffi::c_long as uint64_t,
    0x855e3602d2d4e022 as ::core::ffi::c_ulong,
    0x73805bad01f784c as ::core::ffi::c_long as uint64_t,
    0x33e17a133852f546 as ::core::ffi::c_long as uint64_t,
    0xdf4874058ac7b638 as ::core::ffi::c_ulong,
    0xba92b29c678aa14a as ::core::ffi::c_ulong,
    0xce89fc76cfaadcd as ::core::ffi::c_long as uint64_t,
    0x5f9d4e0908339e34 as ::core::ffi::c_long as uint64_t,
    0xf1afe9291f5923b9 as ::core::ffi::c_ulong,
    0x6e3480f60f4a265f as ::core::ffi::c_long as uint64_t,
    0xeebf3a2ab29b841c as ::core::ffi::c_ulong,
    0xe21938a88f91b4ad as ::core::ffi::c_ulong,
    0x57dfeff845c6d3c3 as ::core::ffi::c_long as uint64_t,
    0x2f006b0bf62caaf2 as ::core::ffi::c_long as uint64_t,
    0x62f479ef6f75ee78 as ::core::ffi::c_long as uint64_t,
    0x11a55ad41c8916a9 as ::core::ffi::c_long as uint64_t,
    0xf229d29084fed453 as ::core::ffi::c_ulong,
    0x42f1c27b16b000e6 as ::core::ffi::c_long as uint64_t,
    0x2b1f76749823c074 as ::core::ffi::c_long as uint64_t,
    0x4b76eca3c2745360 as ::core::ffi::c_long as uint64_t,
    0x8c98f463b91691bd as ::core::ffi::c_ulong,
    0x14bcc93cf1ade66a as ::core::ffi::c_long as uint64_t,
    0x8885213e6d458397 as ::core::ffi::c_ulong,
    0x8e177df0274d4711 as ::core::ffi::c_ulong,
    0xb49b73b5503f2951 as ::core::ffi::c_ulong,
    0x10168168c3f96b6b as ::core::ffi::c_long as uint64_t,
    0xe3d963b63cab0ae as ::core::ffi::c_long as uint64_t,
    0x8dfc4b5655a1db14 as ::core::ffi::c_ulong,
    0xf789f1356e14de5c as ::core::ffi::c_ulong,
    0x683e68af4e51dac1 as ::core::ffi::c_long as uint64_t,
    0xc9a84f9d8d4b0fd9 as ::core::ffi::c_ulong,
    0x3691e03f52a0f9d1 as ::core::ffi::c_long as uint64_t,
    0x5ed86e46e1878e80 as ::core::ffi::c_long as uint64_t,
    0x3c711a0e99d07150 as ::core::ffi::c_long as uint64_t,
    0x5a0865b20c4e9310 as ::core::ffi::c_long as uint64_t,
    0x56fbfc1fe4f0682e as ::core::ffi::c_long as uint64_t,
    0xea8d5de3105edf9b as ::core::ffi::c_ulong,
    0x71abfdb12379187a as ::core::ffi::c_long as uint64_t,
    0x2eb99de1bee77b9c as ::core::ffi::c_long as uint64_t,
    0x21ecc0ea33cf4523 as ::core::ffi::c_long as uint64_t,
    0x59a4d7521805c7a1 as ::core::ffi::c_long as uint64_t,
    0x3896f5eb56ae7c72 as ::core::ffi::c_long as uint64_t,
    0xaa638f3db18f75dc as ::core::ffi::c_ulong,
    0x9f39358dabe9808e as ::core::ffi::c_ulong,
    0xb7defa91c00b72ac as ::core::ffi::c_ulong,
    0x6b5541fd62492d92 as ::core::ffi::c_long as uint64_t,
    0x6dc6dee8f92e4d5b as ::core::ffi::c_long as uint64_t,
    0x353f57abc4beea7e as ::core::ffi::c_long as uint64_t,
    0x735769d6da5690ce as ::core::ffi::c_long as uint64_t,
    0xa234aa642391484 as ::core::ffi::c_long as uint64_t,
    0xf6f9508028f80d9d as ::core::ffi::c_ulong,
    0xb8e319a27ab3f215 as ::core::ffi::c_ulong,
    0x31ad9c1151341a4d as ::core::ffi::c_long as uint64_t,
    0x773c22a57bef5805 as ::core::ffi::c_long as uint64_t,
    0x45c7561a07968633 as ::core::ffi::c_long as uint64_t,
    0xf913da9e249dbe36 as ::core::ffi::c_ulong,
    0xda652d9b78a64c68 as ::core::ffi::c_ulong,
    0x4c27a97f3bc334ef as ::core::ffi::c_long as uint64_t,
    0x76621220e66b17f4 as ::core::ffi::c_long as uint64_t,
    0x967743899acd7d0b as ::core::ffi::c_ulong,
    0xf3ee5bcae0ed6782 as ::core::ffi::c_ulong,
    0x409f753600c879fc as ::core::ffi::c_long as uint64_t,
    0x6d09a39b5926db6 as ::core::ffi::c_long as uint64_t,
    0x6f83aeb0317ac588 as ::core::ffi::c_long as uint64_t,
    0x1e6ca4a86381f21 as ::core::ffi::c_long as uint64_t,
    0x66ff3462d19f3025 as ::core::ffi::c_long as uint64_t,
    0x72207c24ddfd3bfb as ::core::ffi::c_long as uint64_t,
    0x4af6b6d3e2ece2eb as ::core::ffi::c_long as uint64_t,
    0x9c994dbec7ea08de as ::core::ffi::c_ulong,
    0x49ace597b09a8bc4 as ::core::ffi::c_long as uint64_t,
    0xb38c4766cf0797ba as ::core::ffi::c_ulong,
    0x131b9373c57c2a75 as ::core::ffi::c_long as uint64_t,
    0xb1822cce61931e58 as ::core::ffi::c_ulong,
    0x9d7555b909ba1c0c as ::core::ffi::c_ulong,
    0x127fafdd937d11d2 as ::core::ffi::c_long as uint64_t,
    0x29da3badc66d92e4 as ::core::ffi::c_long as uint64_t,
    0xa2c1d57154c2ecbc as ::core::ffi::c_ulong,
    0x58c5134d82f6fe24 as ::core::ffi::c_long as uint64_t,
    0x1c3ae3515b62274f as ::core::ffi::c_long as uint64_t,
    0xe907c82e01cb8126 as ::core::ffi::c_ulong,
    0xf8ed091913e37fcb as ::core::ffi::c_ulong,
    0x3249d8f9c80046c9 as ::core::ffi::c_long as uint64_t,
    0x80cf9bede388fb63 as ::core::ffi::c_ulong,
    0x1881539a116cf19e as ::core::ffi::c_long as uint64_t,
    0x5103f3f76bd52457 as ::core::ffi::c_long as uint64_t,
    0x15b7e6f5ae47f7a8 as ::core::ffi::c_long as uint64_t,
    0xdbd7c6ded47e9ccf as ::core::ffi::c_ulong,
    0x44e55c410228bb1a as ::core::ffi::c_long as uint64_t,
    0xb647d4255edb4e99 as ::core::ffi::c_ulong,
    0x5d11882bb8aafc30 as ::core::ffi::c_long as uint64_t,
    0xf5098bbb29d3212a as ::core::ffi::c_ulong,
    0x8fb5ea14e90296b3 as ::core::ffi::c_ulong,
    0x677b942157dd025a as ::core::ffi::c_long as uint64_t,
    0xfb58e7c0a390acb5 as ::core::ffi::c_ulong,
    0x89d3674c83bd4a01 as ::core::ffi::c_ulong,
    0x9e2da4df4bf3b93b as ::core::ffi::c_ulong,
    0xfcc41e328cab4829 as ::core::ffi::c_ulong,
    0x3f38c96ba582c52 as ::core::ffi::c_long as uint64_t,
    0xcad1bdbd7fd85db2 as ::core::ffi::c_ulong,
    0xbbb442c16082ae83 as ::core::ffi::c_ulong,
    0xb95fe86ba5da9ab0 as ::core::ffi::c_ulong,
    0xb22e04673771a93f as ::core::ffi::c_ulong,
    0x845358c9493152d8 as ::core::ffi::c_ulong,
    0xbe2a488697b4541e as ::core::ffi::c_ulong,
    0x95a2dc2dd38e6966 as ::core::ffi::c_ulong,
    0xc02c11ac923c852b as ::core::ffi::c_ulong,
    0x2388b1990df2a87b as ::core::ffi::c_long as uint64_t,
    0x7c8008fa1b4f37be as ::core::ffi::c_long as uint64_t,
    0x1f70d0c84d54e503 as ::core::ffi::c_long as uint64_t,
    0x5490adec7ece57d4 as ::core::ffi::c_long as uint64_t,
    0x2b3c27d9063a3a as ::core::ffi::c_long as uint64_t,
    0x7eaea3848030a2bf as ::core::ffi::c_long as uint64_t,
    0xc602326ded2003c0 as ::core::ffi::c_ulong,
    0x83a7287d69a94086 as ::core::ffi::c_ulong,
    0xc57a5fcb30f57a8a as ::core::ffi::c_ulong,
    0xb56844e479ebe779 as ::core::ffi::c_ulong,
    0xa373b40f05dcbce9 as ::core::ffi::c_ulong,
    0xd71a786e88570ee2 as ::core::ffi::c_ulong,
    0x879cbacdbde8f6a0 as ::core::ffi::c_ulong,
    0x976ad1bcc164a32f as ::core::ffi::c_ulong,
    0xab21e25e9666d78b as ::core::ffi::c_ulong,
    0x901063aae5e5c33c as ::core::ffi::c_ulong,
    0x9818b34448698d90 as ::core::ffi::c_ulong,
    0xe36487ae3e1e8abb as ::core::ffi::c_ulong,
    0xafbdf931893bdcb4 as ::core::ffi::c_ulong,
    0x6345a0dc5fbbd519 as ::core::ffi::c_long as uint64_t,
    0x8628fe269b9465ca as ::core::ffi::c_ulong,
    0x1e5d01603f9c51ec as ::core::ffi::c_long as uint64_t,
    0x4de44006a15049b7 as ::core::ffi::c_long as uint64_t,
    0xbf6c70e5f776cbb1 as ::core::ffi::c_ulong,
    0x411218f2ef552bed as ::core::ffi::c_long as uint64_t,
    0xcb0c0708705a36a3 as ::core::ffi::c_ulong,
    0xe74d14754f986044 as ::core::ffi::c_ulong,
    0xcd56d9430ea8280e as ::core::ffi::c_ulong,
    0xc12591d7535f5065 as ::core::ffi::c_ulong,
    0xc83223f1720aef96 as ::core::ffi::c_ulong,
    0xc3a0396f7363a51f as ::core::ffi::c_ulong,
];
unsafe extern "C" fn run_static_initializers() {
    php_hash_3tiger128_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"tiger128,3\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_3TIGERInit as unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_TIGERUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_TIGER128Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> (),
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
                php_tiger_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_TIGER_SPEC.as_ptr(),
            digest_size: (128 as ::core::ffi::c_int / 8 as ::core::ffi::c_int) as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_3tiger160_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"tiger160,3\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_3TIGERInit as unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_TIGERUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_TIGER160Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> (),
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
                php_tiger_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_TIGER_SPEC.as_ptr(),
            digest_size: (160 as ::core::ffi::c_int / 8 as ::core::ffi::c_int) as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_3tiger192_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"tiger192,3\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_3TIGERInit as unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_TIGERUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_TIGER192Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> (),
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
                php_tiger_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_TIGER_SPEC.as_ptr(),
            digest_size: (192 as ::core::ffi::c_int / 8 as ::core::ffi::c_int) as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_4tiger128_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"tiger128,4\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_4TIGERInit as unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_TIGERUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_TIGER128Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> (),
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
                php_tiger_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_TIGER_SPEC.as_ptr(),
            digest_size: (128 as ::core::ffi::c_int / 8 as ::core::ffi::c_int) as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_4tiger160_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"tiger160,4\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_4TIGERInit as unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_TIGERUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_TIGER160Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> (),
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
                php_tiger_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_TIGER_SPEC.as_ptr(),
            digest_size: (160 as ::core::ffi::c_int / 8 as ::core::ffi::c_int) as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_4tiger192_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"tiger192,4\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_4TIGERInit as unsafe extern "C" fn(*mut PHP_TIGER_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_TIGERUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_TIGER_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_TIGER192Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_TIGER_CTX) -> (),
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
                php_tiger_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_TIGER_SPEC.as_ptr(),
            digest_size: (192 as ::core::ffi::c_int / 8 as ::core::ffi::c_int) as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_TIGER_CTX>() as size_t,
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
