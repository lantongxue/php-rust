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
pub struct PHP_WHIRLPOOL_CTX {
    pub state: [uint64_t; 8],
    pub bitlength: [::core::ffi::c_uchar; 32],
    pub buffer: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub pos: ::core::ffi::c_int,
    pub bits: ::core::ffi::c_int,
    pub data: [::core::ffi::c_uchar; 64],
}
pub const PHP_HASH_SERIALIZE_MAGIC_SPEC: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DIGESTBYTES: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const DIGESTBITS: ::core::ffi::c_int = 8 as ::core::ffi::c_int * DIGESTBYTES;
pub const WBLOCKBYTES: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const LENGTHBYTES: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
unsafe extern "C" fn WhirlpoolTransform(mut context: *mut PHP_WHIRLPOOL_CTX) {
    let mut i: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_int = 0;
    let mut K: [uint64_t; 8] = [0; 8];
    let mut block: [uint64_t; 8] = [0; 8];
    let mut state: [uint64_t; 8] = [0; 8];
    let mut L: [uint64_t; 8] = [0; 8];
    let mut buffer: *mut ::core::ffi::c_uchar =
        &raw mut (*context).buffer.data as *mut ::core::ffi::c_uchar;
    i = 0 as ::core::ffi::c_int;
    while i < 8 as ::core::ffi::c_int {
        block[i as usize] = (*buffer.offset(0 as ::core::ffi::c_int as isize) as uint64_t)
            << 56 as ::core::ffi::c_int
            ^ (*buffer.offset(1 as ::core::ffi::c_int as isize) as uint64_t & 0xff as uint64_t)
                << 48 as ::core::ffi::c_int
            ^ (*buffer.offset(2 as ::core::ffi::c_int as isize) as uint64_t & 0xff as uint64_t)
                << 40 as ::core::ffi::c_int
            ^ (*buffer.offset(3 as ::core::ffi::c_int as isize) as uint64_t & 0xff as uint64_t)
                << 32 as ::core::ffi::c_int
            ^ (*buffer.offset(4 as ::core::ffi::c_int as isize) as uint64_t & 0xff as uint64_t)
                << 24 as ::core::ffi::c_int
            ^ (*buffer.offset(5 as ::core::ffi::c_int as isize) as uint64_t & 0xff as uint64_t)
                << 16 as ::core::ffi::c_int
            ^ (*buffer.offset(6 as ::core::ffi::c_int as isize) as uint64_t & 0xff as uint64_t)
                << 8 as ::core::ffi::c_int
            ^ *buffer.offset(7 as ::core::ffi::c_int as isize) as uint64_t & 0xff as uint64_t;
        i += 1;
        buffer = buffer.offset(8 as ::core::ffi::c_int as isize);
    }
    K[0 as ::core::ffi::c_int as usize] = (*context).state[0 as ::core::ffi::c_int as usize];
    state[0 as ::core::ffi::c_int as usize] =
        block[0 as ::core::ffi::c_int as usize] ^ K[0 as ::core::ffi::c_int as usize];
    K[1 as ::core::ffi::c_int as usize] = (*context).state[1 as ::core::ffi::c_int as usize];
    state[1 as ::core::ffi::c_int as usize] =
        block[1 as ::core::ffi::c_int as usize] ^ K[1 as ::core::ffi::c_int as usize];
    K[2 as ::core::ffi::c_int as usize] = (*context).state[2 as ::core::ffi::c_int as usize];
    state[2 as ::core::ffi::c_int as usize] =
        block[2 as ::core::ffi::c_int as usize] ^ K[2 as ::core::ffi::c_int as usize];
    K[3 as ::core::ffi::c_int as usize] = (*context).state[3 as ::core::ffi::c_int as usize];
    state[3 as ::core::ffi::c_int as usize] =
        block[3 as ::core::ffi::c_int as usize] ^ K[3 as ::core::ffi::c_int as usize];
    K[4 as ::core::ffi::c_int as usize] = (*context).state[4 as ::core::ffi::c_int as usize];
    state[4 as ::core::ffi::c_int as usize] =
        block[4 as ::core::ffi::c_int as usize] ^ K[4 as ::core::ffi::c_int as usize];
    K[5 as ::core::ffi::c_int as usize] = (*context).state[5 as ::core::ffi::c_int as usize];
    state[5 as ::core::ffi::c_int as usize] =
        block[5 as ::core::ffi::c_int as usize] ^ K[5 as ::core::ffi::c_int as usize];
    K[6 as ::core::ffi::c_int as usize] = (*context).state[6 as ::core::ffi::c_int as usize];
    state[6 as ::core::ffi::c_int as usize] =
        block[6 as ::core::ffi::c_int as usize] ^ K[6 as ::core::ffi::c_int as usize];
    K[7 as ::core::ffi::c_int as usize] = (*context).state[7 as ::core::ffi::c_int as usize];
    state[7 as ::core::ffi::c_int as usize] =
        block[7 as ::core::ffi::c_int as usize] ^ K[7 as ::core::ffi::c_int as usize];
    r = 1 as ::core::ffi::c_int;
    while r <= R {
        L[0 as ::core::ffi::c_int as usize] = C0[(K[0 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((K[7 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((K[6 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((K[5 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((K[4 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((K[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((K[2 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(K[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ rc[r as usize];
        L[1 as ::core::ffi::c_int as usize] = C0[(K[1 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((K[0 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((K[7 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((K[6 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((K[5 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((K[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((K[3 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(K[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize];
        L[2 as ::core::ffi::c_int as usize] = C0[(K[2 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((K[1 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((K[0 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((K[7 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((K[6 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((K[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((K[4 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(K[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize];
        L[3 as ::core::ffi::c_int as usize] = C0[(K[3 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((K[2 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((K[1 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((K[0 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((K[7 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((K[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((K[5 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(K[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize];
        L[4 as ::core::ffi::c_int as usize] = C0[(K[4 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((K[3 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((K[2 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((K[1 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((K[0 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((K[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((K[6 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(K[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize];
        L[5 as ::core::ffi::c_int as usize] = C0[(K[5 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((K[4 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((K[3 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((K[2 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((K[1 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((K[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((K[7 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(K[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize];
        L[6 as ::core::ffi::c_int as usize] = C0[(K[6 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((K[5 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((K[4 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((K[3 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((K[2 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((K[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((K[0 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(K[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize];
        L[7 as ::core::ffi::c_int as usize] = C0[(K[7 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((K[6 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((K[5 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((K[4 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((K[3 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((K[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((K[1 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(K[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize];
        K[0 as ::core::ffi::c_int as usize] = L[0 as ::core::ffi::c_int as usize];
        K[1 as ::core::ffi::c_int as usize] = L[1 as ::core::ffi::c_int as usize];
        K[2 as ::core::ffi::c_int as usize] = L[2 as ::core::ffi::c_int as usize];
        K[3 as ::core::ffi::c_int as usize] = L[3 as ::core::ffi::c_int as usize];
        K[4 as ::core::ffi::c_int as usize] = L[4 as ::core::ffi::c_int as usize];
        K[5 as ::core::ffi::c_int as usize] = L[5 as ::core::ffi::c_int as usize];
        K[6 as ::core::ffi::c_int as usize] = L[6 as ::core::ffi::c_int as usize];
        K[7 as ::core::ffi::c_int as usize] = L[7 as ::core::ffi::c_int as usize];
        L[0 as ::core::ffi::c_int as usize] = C0[(state[0 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((state[7 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((state[6 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((state[5 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((state[4 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((state[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((state[2 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(state[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ K[0 as ::core::ffi::c_int as usize];
        L[1 as ::core::ffi::c_int as usize] = C0[(state[1 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((state[0 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((state[7 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((state[6 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((state[5 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((state[4 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((state[3 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(state[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ K[1 as ::core::ffi::c_int as usize];
        L[2 as ::core::ffi::c_int as usize] = C0[(state[2 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((state[1 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((state[0 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((state[7 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((state[6 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((state[5 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((state[4 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(state[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ K[2 as ::core::ffi::c_int as usize];
        L[3 as ::core::ffi::c_int as usize] = C0[(state[3 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((state[2 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((state[1 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((state[0 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((state[7 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((state[6 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((state[5 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(state[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ K[3 as ::core::ffi::c_int as usize];
        L[4 as ::core::ffi::c_int as usize] = C0[(state[4 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((state[3 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((state[2 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((state[1 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((state[0 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((state[7 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((state[6 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(state[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ K[4 as ::core::ffi::c_int as usize];
        L[5 as ::core::ffi::c_int as usize] = C0[(state[5 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((state[4 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((state[3 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((state[2 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((state[1 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((state[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((state[7 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(state[6 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ K[5 as ::core::ffi::c_int as usize];
        L[6 as ::core::ffi::c_int as usize] = C0[(state[6 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((state[5 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((state[4 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((state[3 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((state[2 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((state[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((state[0 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(state[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ K[6 as ::core::ffi::c_int as usize];
        L[7 as ::core::ffi::c_int as usize] = C0[(state[7 as ::core::ffi::c_int as usize]
            >> 56 as ::core::ffi::c_int)
            as ::core::ffi::c_int as usize]
            ^ C1[((state[6 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C2[((state[5 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C3[((state[4 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C4[((state[3 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C5[((state[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C6[((state[1 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ C7[(state[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as usize]
            ^ K[7 as ::core::ffi::c_int as usize];
        state[0 as ::core::ffi::c_int as usize] = L[0 as ::core::ffi::c_int as usize];
        state[1 as ::core::ffi::c_int as usize] = L[1 as ::core::ffi::c_int as usize];
        state[2 as ::core::ffi::c_int as usize] = L[2 as ::core::ffi::c_int as usize];
        state[3 as ::core::ffi::c_int as usize] = L[3 as ::core::ffi::c_int as usize];
        state[4 as ::core::ffi::c_int as usize] = L[4 as ::core::ffi::c_int as usize];
        state[5 as ::core::ffi::c_int as usize] = L[5 as ::core::ffi::c_int as usize];
        state[6 as ::core::ffi::c_int as usize] = L[6 as ::core::ffi::c_int as usize];
        state[7 as ::core::ffi::c_int as usize] = L[7 as ::core::ffi::c_int as usize];
        r += 1;
    }
    (*context).state[0 as ::core::ffi::c_int as usize] ^=
        state[0 as ::core::ffi::c_int as usize] ^ block[0 as ::core::ffi::c_int as usize];
    (*context).state[1 as ::core::ffi::c_int as usize] ^=
        state[1 as ::core::ffi::c_int as usize] ^ block[1 as ::core::ffi::c_int as usize];
    (*context).state[2 as ::core::ffi::c_int as usize] ^=
        state[2 as ::core::ffi::c_int as usize] ^ block[2 as ::core::ffi::c_int as usize];
    (*context).state[3 as ::core::ffi::c_int as usize] ^=
        state[3 as ::core::ffi::c_int as usize] ^ block[3 as ::core::ffi::c_int as usize];
    (*context).state[4 as ::core::ffi::c_int as usize] ^=
        state[4 as ::core::ffi::c_int as usize] ^ block[4 as ::core::ffi::c_int as usize];
    (*context).state[5 as ::core::ffi::c_int as usize] ^=
        state[5 as ::core::ffi::c_int as usize] ^ block[5 as ::core::ffi::c_int as usize];
    (*context).state[6 as ::core::ffi::c_int as usize] ^=
        state[6 as ::core::ffi::c_int as usize] ^ block[6 as ::core::ffi::c_int as usize];
    (*context).state[7 as ::core::ffi::c_int as usize] ^=
        state[7 as ::core::ffi::c_int as usize] ^ block[7 as ::core::ffi::c_int as usize];
    explicit_bzero(
        &raw mut state as *mut uint64_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint64_t; 8]>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_WHIRLPOOLInit(
    mut context: *mut PHP_WHIRLPOOL_CTX,
    mut args: *mut HashTable,
) {
    memset(
        context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<PHP_WHIRLPOOL_CTX>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_WHIRLPOOLUpdate(
    mut context: *mut PHP_WHIRLPOOL_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    let mut sourceBits: uint64_t = (len as uint64_t).wrapping_mul(8 as uint64_t);
    let mut sourcePos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sourceGap: ::core::ffi::c_int = 8 as ::core::ffi::c_int
        - (sourceBits as ::core::ffi::c_int & 7 as ::core::ffi::c_int)
        & 7 as ::core::ffi::c_int;
    let mut bufferRem: ::core::ffi::c_int = (*context).buffer.bits & 7 as ::core::ffi::c_int;
    let mut source: *const ::core::ffi::c_uchar = input;
    let mut buffer: *mut ::core::ffi::c_uchar =
        &raw mut (*context).buffer.data as *mut ::core::ffi::c_uchar;
    let mut bitLength: *mut ::core::ffi::c_uchar =
        &raw mut (*context).bitlength as *mut ::core::ffi::c_uchar;
    let mut bufferBits: ::core::ffi::c_int = (*context).buffer.bits;
    let mut bufferPos: ::core::ffi::c_int = (*context).buffer.pos;
    let mut b: uint32_t = 0;
    let mut carry: uint32_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut value: uint64_t = sourceBits;
    i = 31 as ::core::ffi::c_int;
    carry = 0 as uint32_t;
    while i >= 0 as ::core::ffi::c_int && (carry != 0 as uint32_t || value != 0 as uint64_t) {
        carry = carry.wrapping_add(
            (*bitLength.offset(i as isize) as uint32_t)
                .wrapping_add(value as uint32_t & 0xff as uint32_t),
        );
        *bitLength.offset(i as isize) = carry as ::core::ffi::c_uchar;
        carry >>= 8 as ::core::ffi::c_int;
        value >>= 8 as ::core::ffi::c_int;
        i -= 1;
    }
    while sourceBits > 8 as uint64_t {
        b = ((*source.offset(sourcePos as isize) as ::core::ffi::c_int) << sourceGap
            & 0xff as ::core::ffi::c_int
            | (*source.offset((sourcePos + 1 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int)
                >> 8 as ::core::ffi::c_int - sourceGap) as uint32_t;
        let fresh1 = bufferPos;
        bufferPos = bufferPos + 1;
        let ref mut fresh2 = *buffer.offset(fresh1 as isize);
        *fresh2 = (*fresh2 as ::core::ffi::c_int
            | (b >> bufferRem) as ::core::ffi::c_uchar as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
        bufferBits += 8 as ::core::ffi::c_int - bufferRem;
        if bufferBits == DIGESTBITS {
            WhirlpoolTransform(context);
            bufferPos = 0 as ::core::ffi::c_int;
            bufferBits = bufferPos;
        }
        *buffer.offset(bufferPos as isize) =
            (b << 8 as ::core::ffi::c_int - bufferRem) as ::core::ffi::c_uchar;
        bufferBits += bufferRem;
        sourceBits = sourceBits.wrapping_sub(8 as uint64_t);
        sourcePos += 1;
    }
    if sourceBits > 0 as uint64_t {
        b = ((*source.offset(sourcePos as isize) as ::core::ffi::c_int) << sourceGap
            & 0xff as ::core::ffi::c_int) as uint32_t;
        let ref mut fresh3 = *buffer.offset(bufferPos as isize);
        *fresh3 = (*fresh3 as uint32_t | b >> bufferRem) as ::core::ffi::c_uchar;
    } else {
        b = 0 as uint32_t;
    }
    if (bufferRem as uint64_t).wrapping_add(sourceBits) < 8 as uint64_t {
        bufferBits += sourceBits as ::core::ffi::c_int;
    } else {
        bufferPos += 1;
        bufferBits += 8 as ::core::ffi::c_int - bufferRem;
        sourceBits = sourceBits.wrapping_sub((8 as ::core::ffi::c_int - bufferRem) as uint64_t);
        if bufferBits == DIGESTBITS {
            WhirlpoolTransform(context);
            bufferPos = 0 as ::core::ffi::c_int;
            bufferBits = bufferPos;
        }
        *buffer.offset(bufferPos as isize) =
            (b << 8 as ::core::ffi::c_int - bufferRem) as ::core::ffi::c_uchar;
        bufferBits += sourceBits as ::core::ffi::c_int;
    }
    (*context).buffer.bits = bufferBits;
    (*context).buffer.pos = bufferPos;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_WHIRLPOOLFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_WHIRLPOOL_CTX,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut buffer: *mut ::core::ffi::c_uchar =
        &raw mut (*context).buffer.data as *mut ::core::ffi::c_uchar;
    let mut bitLength: *mut ::core::ffi::c_uchar =
        &raw mut (*context).bitlength as *mut ::core::ffi::c_uchar;
    let mut bufferBits: ::core::ffi::c_int = (*context).buffer.bits;
    let mut bufferPos: ::core::ffi::c_int = (*context).buffer.pos;
    let ref mut fresh0 = *buffer.offset(bufferPos as isize);
    *fresh0 = (*fresh0 as ::core::ffi::c_uint
        | 0x80 as ::core::ffi::c_uint >> (bufferBits & 7 as ::core::ffi::c_int))
        as ::core::ffi::c_uchar;
    bufferPos += 1;
    if bufferPos > WBLOCKBYTES - LENGTHBYTES {
        if bufferPos < WBLOCKBYTES {
            memset(
                buffer.offset(bufferPos as isize) as *mut ::core::ffi::c_uchar
                    as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                (WBLOCKBYTES - bufferPos) as size_t,
            );
        }
        WhirlpoolTransform(context);
        bufferPos = 0 as ::core::ffi::c_int;
    }
    if bufferPos < WBLOCKBYTES - LENGTHBYTES {
        memset(
            buffer.offset(bufferPos as isize) as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (WBLOCKBYTES - LENGTHBYTES - bufferPos) as size_t,
        );
    }
    bufferPos = WBLOCKBYTES - LENGTHBYTES;
    memcpy(
        buffer.offset((WBLOCKBYTES - LENGTHBYTES) as isize) as *mut ::core::ffi::c_uchar
            as *mut ::core::ffi::c_void,
        bitLength as *const ::core::ffi::c_void,
        LENGTHBYTES as size_t,
    );
    WhirlpoolTransform(context);
    i = 0 as ::core::ffi::c_int;
    while i < DIGESTBYTES / 8 as ::core::ffi::c_int {
        *digest.offset(0 as ::core::ffi::c_int as isize) =
            ((*context).state[i as usize] >> 56 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        *digest.offset(1 as ::core::ffi::c_int as isize) =
            ((*context).state[i as usize] >> 48 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        *digest.offset(2 as ::core::ffi::c_int as isize) =
            ((*context).state[i as usize] >> 40 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        *digest.offset(3 as ::core::ffi::c_int as isize) =
            ((*context).state[i as usize] >> 32 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        *digest.offset(4 as ::core::ffi::c_int as isize) =
            ((*context).state[i as usize] >> 24 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        *digest.offset(5 as ::core::ffi::c_int as isize) =
            ((*context).state[i as usize] >> 16 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        *digest.offset(6 as ::core::ffi::c_int as isize) =
            ((*context).state[i as usize] >> 8 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        *digest.offset(7 as ::core::ffi::c_int as isize) =
            (*context).state[i as usize] as ::core::ffi::c_uchar;
        digest = digest.offset(8 as ::core::ffi::c_int as isize);
        i += 1;
    }
    explicit_bzero(
        context as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_WHIRLPOOL_CTX>() as size_t,
    );
}
unsafe extern "C" fn php_whirlpool_unserialize(
    mut hash: *mut php_hashcontext_object,
    mut magic: zend_long,
    mut zv: *const zval,
) -> hash_spec_result {
    let mut ctx: *mut PHP_WHIRLPOOL_CTX = (*hash).context as *mut PHP_WHIRLPOOL_CTX;
    let mut r: hash_spec_result = HASH_SPEC_FAILURE;
    if magic == PHP_HASH_SERIALIZE_MAGIC_SPEC as zend_long
        && {
            r = php_hash_unserialize_spec(hash, zv, PHP_WHIRLPOOL_SPEC.as_ptr());
            r as ::core::ffi::c_int == HASH_SPEC_SUCCESS as ::core::ffi::c_int
        }
        && (*ctx).buffer.pos >= 0 as ::core::ffi::c_int
        && (*ctx).buffer.pos
            < ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as ::core::ffi::c_int
        && (*ctx).buffer.bits >= (*ctx).buffer.pos * 8 as ::core::ffi::c_int
        && (*ctx).buffer.bits
            < (*ctx).buffer.pos * 8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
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
pub static mut php_hash_whirlpool_ops: php_hash_ops = _php_hash_ops {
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
pub const PHP_WHIRLPOOL_SPEC: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"q8b32iib64.\0") };
pub const R: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
static mut rc: [uint64_t; 11] = [
    0 as ::core::ffi::c_long as uint64_t,
    0x1823c6e887b8014f as ::core::ffi::c_long as uint64_t,
    0x36a6d2f5796f9152 as ::core::ffi::c_long as uint64_t,
    0x60bc9b8ea30c7b35 as ::core::ffi::c_long as uint64_t,
    0x1de0d7c22e4bfe57 as ::core::ffi::c_long as uint64_t,
    0x157737e59ff04ada as ::core::ffi::c_long as uint64_t,
    0x58c9290ab1a06b85 as ::core::ffi::c_long as uint64_t,
    0xbd5d10f4cb3e0567 as ::core::ffi::c_ulong,
    0xe427418ba77d95d8 as ::core::ffi::c_ulong,
    0xfbee7c66dd17479e as ::core::ffi::c_ulong,
    0xca2dbf07ad5a8333 as ::core::ffi::c_ulong,
];
static mut C0: [uint64_t; 256] = [
    0x18186018c07830d8 as ::core::ffi::c_long as uint64_t,
    0x23238c2305af4626 as ::core::ffi::c_long as uint64_t,
    0xc6c63fc67ef991b8 as ::core::ffi::c_ulong,
    0xe8e887e8136fcdfb as ::core::ffi::c_ulong,
    0x878726874ca113cb as ::core::ffi::c_ulong,
    0xb8b8dab8a9626d11 as ::core::ffi::c_ulong,
    0x101040108050209 as ::core::ffi::c_long as uint64_t,
    0x4f4f214f426e9e0d as ::core::ffi::c_long as uint64_t,
    0x3636d836adee6c9b as ::core::ffi::c_long as uint64_t,
    0xa6a6a2a6590451ff as ::core::ffi::c_ulong,
    0xd2d26fd2debdb90c as ::core::ffi::c_ulong,
    0xf5f5f3f5fb06f70e as ::core::ffi::c_ulong,
    0x7979f979ef80f296 as ::core::ffi::c_long as uint64_t,
    0x6f6fa16f5fcede30 as ::core::ffi::c_long as uint64_t,
    0x91917e91fcef3f6d as ::core::ffi::c_ulong,
    0x52525552aa07a4f8 as ::core::ffi::c_long as uint64_t,
    0x60609d6027fdc047 as ::core::ffi::c_long as uint64_t,
    0xbcbccabc89766535 as ::core::ffi::c_ulong,
    0x9b9b569baccd2b37 as ::core::ffi::c_ulong,
    0x8e8e028e048c018a as ::core::ffi::c_ulong,
    0xa3a3b6a371155bd2 as ::core::ffi::c_ulong,
    0xc0c300c603c186c as ::core::ffi::c_long as uint64_t,
    0x7b7bf17bff8af684 as ::core::ffi::c_long as uint64_t,
    0x3535d435b5e16a80 as ::core::ffi::c_long as uint64_t,
    0x1d1d741de8693af5 as ::core::ffi::c_long as uint64_t,
    0xe0e0a7e05347ddb3 as ::core::ffi::c_ulong,
    0xd7d77bd7f6acb321 as ::core::ffi::c_ulong,
    0xc2c22fc25eed999c as ::core::ffi::c_ulong,
    0x2e2eb82e6d965c43 as ::core::ffi::c_long as uint64_t,
    0x4b4b314b627a9629 as ::core::ffi::c_long as uint64_t,
    0xfefedffea321e15d as ::core::ffi::c_ulong,
    0x575741578216aed5 as ::core::ffi::c_long as uint64_t,
    0x15155415a8412abd as ::core::ffi::c_long as uint64_t,
    0x7777c1779fb6eee8 as ::core::ffi::c_long as uint64_t,
    0x3737dc37a5eb6e92 as ::core::ffi::c_long as uint64_t,
    0xe5e5b3e57b56d79e as ::core::ffi::c_ulong,
    0x9f9f469f8cd92313 as ::core::ffi::c_ulong,
    0xf0f0e7f0d317fd23 as ::core::ffi::c_ulong,
    0x4a4a354a6a7f9420 as ::core::ffi::c_long as uint64_t,
    0xdada4fda9e95a944 as ::core::ffi::c_ulong,
    0x58587d58fa25b0a2 as ::core::ffi::c_long as uint64_t,
    0xc9c903c906ca8fcf as ::core::ffi::c_ulong,
    0x2929a429558d527c as ::core::ffi::c_long as uint64_t,
    0xa0a280a5022145a as ::core::ffi::c_long as uint64_t,
    0xb1b1feb1e14f7f50 as ::core::ffi::c_ulong,
    0xa0a0baa0691a5dc9 as ::core::ffi::c_ulong,
    0x6b6bb16b7fdad614 as ::core::ffi::c_long as uint64_t,
    0x85852e855cab17d9 as ::core::ffi::c_ulong,
    0xbdbdcebd8173673c as ::core::ffi::c_ulong,
    0x5d5d695dd234ba8f as ::core::ffi::c_long as uint64_t,
    0x1010401080502090 as ::core::ffi::c_long as uint64_t,
    0xf4f4f7f4f303f507 as ::core::ffi::c_ulong,
    0xcbcb0bcb16c08bdd as ::core::ffi::c_ulong,
    0x3e3ef83eedc67cd3 as ::core::ffi::c_long as uint64_t,
    0x505140528110a2d as ::core::ffi::c_long as uint64_t,
    0x676781671fe6ce78 as ::core::ffi::c_long as uint64_t,
    0xe4e4b7e47353d597 as ::core::ffi::c_ulong,
    0x27279c2725bb4e02 as ::core::ffi::c_long as uint64_t,
    0x4141194132588273 as ::core::ffi::c_long as uint64_t,
    0x8b8b168b2c9d0ba7 as ::core::ffi::c_ulong,
    0xa7a7a6a7510153f6 as ::core::ffi::c_ulong,
    0x7d7de97dcf94fab2 as ::core::ffi::c_long as uint64_t,
    0x95956e95dcfb3749 as ::core::ffi::c_ulong,
    0xd8d847d88e9fad56 as ::core::ffi::c_ulong,
    0xfbfbcbfb8b30eb70 as ::core::ffi::c_ulong,
    0xeeee9fee2371c1cd as ::core::ffi::c_ulong,
    0x7c7ced7cc791f8bb as ::core::ffi::c_long as uint64_t,
    0x6666856617e3cc71 as ::core::ffi::c_long as uint64_t,
    0xdddd53dda68ea77b as ::core::ffi::c_ulong,
    0x17175c17b84b2eaf as ::core::ffi::c_long as uint64_t,
    0x4747014702468e45 as ::core::ffi::c_long as uint64_t,
    0x9e9e429e84dc211a as ::core::ffi::c_ulong,
    0xcaca0fca1ec589d4 as ::core::ffi::c_ulong,
    0x2d2db42d75995a58 as ::core::ffi::c_long as uint64_t,
    0xbfbfc6bf9179632e as ::core::ffi::c_ulong,
    0x7071c07381b0e3f as ::core::ffi::c_long as uint64_t,
    0xadad8ead012347ac as ::core::ffi::c_ulong,
    0x5a5a755aea2fb4b0 as ::core::ffi::c_long as uint64_t,
    0x838336836cb51bef as ::core::ffi::c_ulong,
    0x3333cc3385ff66b6 as ::core::ffi::c_long as uint64_t,
    0x636391633ff2c65c as ::core::ffi::c_long as uint64_t,
    0x2020802100a0412 as ::core::ffi::c_long as uint64_t,
    0xaaaa92aa39384993 as ::core::ffi::c_ulong,
    0x7171d971afa8e2de as ::core::ffi::c_long as uint64_t,
    0xc8c807c80ecf8dc6 as ::core::ffi::c_ulong,
    0x19196419c87d32d1 as ::core::ffi::c_long as uint64_t,
    0x494939497270923b as ::core::ffi::c_long as uint64_t,
    0xd9d943d9869aaf5f as ::core::ffi::c_ulong,
    0xf2f2eff2c31df931 as ::core::ffi::c_ulong,
    0xe3e3abe34b48dba8 as ::core::ffi::c_ulong,
    0x5b5b715be22ab6b9 as ::core::ffi::c_long as uint64_t,
    0x88881a8834920dbc as ::core::ffi::c_ulong,
    0x9a9a529aa4c8293e as ::core::ffi::c_ulong,
    0x262698262dbe4c0b as ::core::ffi::c_long as uint64_t,
    0x3232c8328dfa64bf as ::core::ffi::c_long as uint64_t,
    0xb0b0fab0e94a7d59 as ::core::ffi::c_ulong,
    0xe9e983e91b6acff2 as ::core::ffi::c_ulong,
    0xf0f3c0f78331e77 as ::core::ffi::c_long as uint64_t,
    0xd5d573d5e6a6b733 as ::core::ffi::c_ulong,
    0x80803a8074ba1df4 as ::core::ffi::c_ulong,
    0xbebec2be997c6127 as ::core::ffi::c_ulong,
    0xcdcd13cd26de87eb as ::core::ffi::c_ulong,
    0x3434d034bde46889 as ::core::ffi::c_long as uint64_t,
    0x48483d487a759032 as ::core::ffi::c_long as uint64_t,
    0xffffdbffab24e354 as ::core::ffi::c_ulong,
    0x7a7af57af78ff48d as ::core::ffi::c_long as uint64_t,
    0x90907a90f4ea3d64 as ::core::ffi::c_ulong,
    0x5f5f615fc23ebe9d as ::core::ffi::c_long as uint64_t,
    0x202080201da0403d as ::core::ffi::c_long as uint64_t,
    0x6868bd6867d5d00f as ::core::ffi::c_long as uint64_t,
    0x1a1a681ad07234ca as ::core::ffi::c_long as uint64_t,
    0xaeae82ae192c41b7 as ::core::ffi::c_ulong,
    0xb4b4eab4c95e757d as ::core::ffi::c_ulong,
    0x54544d549a19a8ce as ::core::ffi::c_long as uint64_t,
    0x93937693ece53b7f as ::core::ffi::c_ulong,
    0x222288220daa442f as ::core::ffi::c_long as uint64_t,
    0x64648d6407e9c863 as ::core::ffi::c_long as uint64_t,
    0xf1f1e3f1db12ff2a as ::core::ffi::c_ulong,
    0x7373d173bfa2e6cc as ::core::ffi::c_long as uint64_t,
    0x12124812905a2482 as ::core::ffi::c_long as uint64_t,
    0x40401d403a5d807a as ::core::ffi::c_long as uint64_t,
    0x808200840281048 as ::core::ffi::c_long as uint64_t,
    0xc3c32bc356e89b95 as ::core::ffi::c_ulong,
    0xecec97ec337bc5df as ::core::ffi::c_ulong,
    0xdbdb4bdb9690ab4d as ::core::ffi::c_ulong,
    0xa1a1bea1611f5fc0 as ::core::ffi::c_ulong,
    0x8d8d0e8d1c830791 as ::core::ffi::c_ulong,
    0x3d3df43df5c97ac8 as ::core::ffi::c_long as uint64_t,
    0x97976697ccf1335b as ::core::ffi::c_ulong,
    0 as ::core::ffi::c_long as uint64_t,
    0xcfcf1bcf36d483f9 as ::core::ffi::c_ulong,
    0x2b2bac2b4587566e as ::core::ffi::c_long as uint64_t,
    0x7676c57697b3ece1 as ::core::ffi::c_long as uint64_t,
    0x8282328264b019e6 as ::core::ffi::c_ulong,
    0xd6d67fd6fea9b128 as ::core::ffi::c_ulong,
    0x1b1b6c1bd87736c3 as ::core::ffi::c_long as uint64_t,
    0xb5b5eeb5c15b7774 as ::core::ffi::c_ulong,
    0xafaf86af112943be as ::core::ffi::c_ulong,
    0x6a6ab56a77dfd41d as ::core::ffi::c_long as uint64_t,
    0x50505d50ba0da0ea as ::core::ffi::c_long as uint64_t,
    0x45450945124c8a57 as ::core::ffi::c_long as uint64_t,
    0xf3f3ebf3cb18fb38 as ::core::ffi::c_ulong,
    0x3030c0309df060ad as ::core::ffi::c_long as uint64_t,
    0xefef9bef2b74c3c4 as ::core::ffi::c_ulong,
    0x3f3ffc3fe5c37eda as ::core::ffi::c_long as uint64_t,
    0x55554955921caac7 as ::core::ffi::c_long as uint64_t,
    0xa2a2b2a2791059db as ::core::ffi::c_ulong,
    0xeaea8fea0365c9e9 as ::core::ffi::c_ulong,
    0x656589650fecca6a as ::core::ffi::c_long as uint64_t,
    0xbabad2bab9686903 as ::core::ffi::c_ulong,
    0x2f2fbc2f65935e4a as ::core::ffi::c_long as uint64_t,
    0xc0c027c04ee79d8e as ::core::ffi::c_ulong,
    0xdede5fdebe81a160 as ::core::ffi::c_ulong,
    0x1c1c701ce06c38fc as ::core::ffi::c_long as uint64_t,
    0xfdfdd3fdbb2ee746 as ::core::ffi::c_ulong,
    0x4d4d294d52649a1f as ::core::ffi::c_long as uint64_t,
    0x92927292e4e03976 as ::core::ffi::c_ulong,
    0x7575c9758fbceafa as ::core::ffi::c_long as uint64_t,
    0x6061806301e0c36 as ::core::ffi::c_long as uint64_t,
    0x8a8a128a249809ae as ::core::ffi::c_ulong,
    0xb2b2f2b2f940794b as ::core::ffi::c_ulong,
    0xe6e6bfe66359d185 as ::core::ffi::c_ulong,
    0xe0e380e70361c7e as ::core::ffi::c_long as uint64_t,
    0x1f1f7c1ff8633ee7 as ::core::ffi::c_long as uint64_t,
    0x6262956237f7c455 as ::core::ffi::c_long as uint64_t,
    0xd4d477d4eea3b53a as ::core::ffi::c_ulong,
    0xa8a89aa829324d81 as ::core::ffi::c_ulong,
    0x96966296c4f43152 as ::core::ffi::c_ulong,
    0xf9f9c3f99b3aef62 as ::core::ffi::c_ulong,
    0xc5c533c566f697a3 as ::core::ffi::c_ulong,
    0x2525942535b14a10 as ::core::ffi::c_long as uint64_t,
    0x59597959f220b2ab as ::core::ffi::c_long as uint64_t,
    0x84842a8454ae15d0 as ::core::ffi::c_ulong,
    0x7272d572b7a7e4c5 as ::core::ffi::c_long as uint64_t,
    0x3939e439d5dd72ec as ::core::ffi::c_long as uint64_t,
    0x4c4c2d4c5a619816 as ::core::ffi::c_long as uint64_t,
    0x5e5e655eca3bbc94 as ::core::ffi::c_long as uint64_t,
    0x7878fd78e785f09f as ::core::ffi::c_long as uint64_t,
    0x3838e038ddd870e5 as ::core::ffi::c_long as uint64_t,
    0x8c8c0a8c14860598 as ::core::ffi::c_ulong,
    0xd1d163d1c6b2bf17 as ::core::ffi::c_ulong,
    0xa5a5aea5410b57e4 as ::core::ffi::c_ulong,
    0xe2e2afe2434dd9a1 as ::core::ffi::c_ulong,
    0x616199612ff8c24e as ::core::ffi::c_long as uint64_t,
    0xb3b3f6b3f1457b42 as ::core::ffi::c_ulong,
    0x2121842115a54234 as ::core::ffi::c_long as uint64_t,
    0x9c9c4a9c94d62508 as ::core::ffi::c_ulong,
    0x1e1e781ef0663cee as ::core::ffi::c_long as uint64_t,
    0x4343114322528661 as ::core::ffi::c_long as uint64_t,
    0xc7c73bc776fc93b1 as ::core::ffi::c_ulong,
    0xfcfcd7fcb32be54f as ::core::ffi::c_ulong,
    0x404100420140824 as ::core::ffi::c_long as uint64_t,
    0x51515951b208a2e3 as ::core::ffi::c_long as uint64_t,
    0x99995e99bcc72f25 as ::core::ffi::c_ulong,
    0x6d6da96d4fc4da22 as ::core::ffi::c_long as uint64_t,
    0xd0d340d68391a65 as ::core::ffi::c_long as uint64_t,
    0xfafacffa8335e979 as ::core::ffi::c_ulong,
    0xdfdf5bdfb684a369 as ::core::ffi::c_ulong,
    0x7e7ee57ed79bfca9 as ::core::ffi::c_long as uint64_t,
    0x242490243db44819 as ::core::ffi::c_long as uint64_t,
    0x3b3bec3bc5d776fe as ::core::ffi::c_long as uint64_t,
    0xabab96ab313d4b9a as ::core::ffi::c_ulong,
    0xcece1fce3ed181f0 as ::core::ffi::c_ulong,
    0x1111441188552299 as ::core::ffi::c_long as uint64_t,
    0x8f8f068f0c890383 as ::core::ffi::c_ulong,
    0x4e4e254e4a6b9c04 as ::core::ffi::c_long as uint64_t,
    0xb7b7e6b7d1517366 as ::core::ffi::c_ulong,
    0xebeb8beb0b60cbe0 as ::core::ffi::c_ulong,
    0x3c3cf03cfdcc78c1 as ::core::ffi::c_long as uint64_t,
    0x81813e817cbf1ffd as ::core::ffi::c_ulong,
    0x94946a94d4fe3540 as ::core::ffi::c_ulong,
    0xf7f7fbf7eb0cf31c as ::core::ffi::c_ulong,
    0xb9b9deb9a1676f18 as ::core::ffi::c_ulong,
    0x13134c13985f268b as ::core::ffi::c_long as uint64_t,
    0x2c2cb02c7d9c5851 as ::core::ffi::c_long as uint64_t,
    0xd3d36bd3d6b8bb05 as ::core::ffi::c_ulong,
    0xe7e7bbe76b5cd38c as ::core::ffi::c_ulong,
    0x6e6ea56e57cbdc39 as ::core::ffi::c_long as uint64_t,
    0xc4c437c46ef395aa as ::core::ffi::c_ulong,
    0x3030c03180f061b as ::core::ffi::c_long as uint64_t,
    0x565645568a13acdc as ::core::ffi::c_long as uint64_t,
    0x44440d441a49885e as ::core::ffi::c_long as uint64_t,
    0x7f7fe17fdf9efea0 as ::core::ffi::c_long as uint64_t,
    0xa9a99ea921374f88 as ::core::ffi::c_ulong,
    0x2a2aa82a4d825467 as ::core::ffi::c_long as uint64_t,
    0xbbbbd6bbb16d6b0a as ::core::ffi::c_ulong,
    0xc1c123c146e29f87 as ::core::ffi::c_ulong,
    0x53535153a202a6f1 as ::core::ffi::c_long as uint64_t,
    0xdcdc57dcae8ba572 as ::core::ffi::c_ulong,
    0xb0b2c0b58271653 as ::core::ffi::c_long as uint64_t,
    0x9d9d4e9d9cd32701 as ::core::ffi::c_ulong,
    0x6c6cad6c47c1d82b as ::core::ffi::c_long as uint64_t,
    0x3131c43195f562a4 as ::core::ffi::c_long as uint64_t,
    0x7474cd7487b9e8f3 as ::core::ffi::c_long as uint64_t,
    0xf6f6fff6e309f115 as ::core::ffi::c_ulong,
    0x464605460a438c4c as ::core::ffi::c_long as uint64_t,
    0xacac8aac092645a5 as ::core::ffi::c_ulong,
    0x89891e893c970fb5 as ::core::ffi::c_ulong,
    0x14145014a04428b4 as ::core::ffi::c_long as uint64_t,
    0xe1e1a3e15b42dfba as ::core::ffi::c_ulong,
    0x16165816b04e2ca6 as ::core::ffi::c_long as uint64_t,
    0x3a3ae83acdd274f7 as ::core::ffi::c_long as uint64_t,
    0x6969b9696fd0d206 as ::core::ffi::c_long as uint64_t,
    0x9092409482d1241 as ::core::ffi::c_long as uint64_t,
    0x7070dd70a7ade0d7 as ::core::ffi::c_long as uint64_t,
    0xb6b6e2b6d954716f as ::core::ffi::c_ulong,
    0xd0d067d0ceb7bd1e as ::core::ffi::c_ulong,
    0xeded93ed3b7ec7d6 as ::core::ffi::c_ulong,
    0xcccc17cc2edb85e2 as ::core::ffi::c_ulong,
    0x424215422a578468 as ::core::ffi::c_long as uint64_t,
    0x98985a98b4c22d2c as ::core::ffi::c_ulong,
    0xa4a4aaa4490e55ed as ::core::ffi::c_ulong,
    0x2828a0285d885075 as ::core::ffi::c_long as uint64_t,
    0x5c5c6d5cda31b886 as ::core::ffi::c_long as uint64_t,
    0xf8f8c7f8933fed6b as ::core::ffi::c_ulong,
    0x8686228644a411c2 as ::core::ffi::c_ulong,
];
static mut C1: [uint64_t; 256] = [
    0xd818186018c07830 as ::core::ffi::c_ulong,
    0x2623238c2305af46 as ::core::ffi::c_long as uint64_t,
    0xb8c6c63fc67ef991 as ::core::ffi::c_ulong,
    0xfbe8e887e8136fcd as ::core::ffi::c_ulong,
    0xcb878726874ca113 as ::core::ffi::c_ulong,
    0x11b8b8dab8a9626d as ::core::ffi::c_long as uint64_t,
    0x901010401080502 as ::core::ffi::c_long as uint64_t,
    0xd4f4f214f426e9e as ::core::ffi::c_long as uint64_t,
    0x9b3636d836adee6c as ::core::ffi::c_ulong,
    0xffa6a6a2a6590451 as ::core::ffi::c_ulong,
    0xcd2d26fd2debdb9 as ::core::ffi::c_long as uint64_t,
    0xef5f5f3f5fb06f7 as ::core::ffi::c_long as uint64_t,
    0x967979f979ef80f2 as ::core::ffi::c_ulong,
    0x306f6fa16f5fcede as ::core::ffi::c_long as uint64_t,
    0x6d91917e91fcef3f as ::core::ffi::c_long as uint64_t,
    0xf852525552aa07a4 as ::core::ffi::c_ulong,
    0x4760609d6027fdc0 as ::core::ffi::c_long as uint64_t,
    0x35bcbccabc897665 as ::core::ffi::c_long as uint64_t,
    0x379b9b569baccd2b as ::core::ffi::c_long as uint64_t,
    0x8a8e8e028e048c01 as ::core::ffi::c_ulong,
    0xd2a3a3b6a371155b as ::core::ffi::c_ulong,
    0x6c0c0c300c603c18 as ::core::ffi::c_long as uint64_t,
    0x847b7bf17bff8af6 as ::core::ffi::c_ulong,
    0x803535d435b5e16a as ::core::ffi::c_ulong,
    0xf51d1d741de8693a as ::core::ffi::c_ulong,
    0xb3e0e0a7e05347dd as ::core::ffi::c_ulong,
    0x21d7d77bd7f6acb3 as ::core::ffi::c_long as uint64_t,
    0x9cc2c22fc25eed99 as ::core::ffi::c_ulong,
    0x432e2eb82e6d965c as ::core::ffi::c_long as uint64_t,
    0x294b4b314b627a96 as ::core::ffi::c_long as uint64_t,
    0x5dfefedffea321e1 as ::core::ffi::c_long as uint64_t,
    0xd5575741578216ae as ::core::ffi::c_ulong,
    0xbd15155415a8412a as ::core::ffi::c_ulong,
    0xe87777c1779fb6ee as ::core::ffi::c_ulong,
    0x923737dc37a5eb6e as ::core::ffi::c_ulong,
    0x9ee5e5b3e57b56d7 as ::core::ffi::c_ulong,
    0x139f9f469f8cd923 as ::core::ffi::c_long as uint64_t,
    0x23f0f0e7f0d317fd as ::core::ffi::c_long as uint64_t,
    0x204a4a354a6a7f94 as ::core::ffi::c_long as uint64_t,
    0x44dada4fda9e95a9 as ::core::ffi::c_long as uint64_t,
    0xa258587d58fa25b0 as ::core::ffi::c_ulong,
    0xcfc9c903c906ca8f as ::core::ffi::c_ulong,
    0x7c2929a429558d52 as ::core::ffi::c_long as uint64_t,
    0x5a0a0a280a502214 as ::core::ffi::c_long as uint64_t,
    0x50b1b1feb1e14f7f as ::core::ffi::c_long as uint64_t,
    0xc9a0a0baa0691a5d as ::core::ffi::c_ulong,
    0x146b6bb16b7fdad6 as ::core::ffi::c_long as uint64_t,
    0xd985852e855cab17 as ::core::ffi::c_ulong,
    0x3cbdbdcebd817367 as ::core::ffi::c_long as uint64_t,
    0x8f5d5d695dd234ba as ::core::ffi::c_ulong,
    0x9010104010805020 as ::core::ffi::c_ulong,
    0x7f4f4f7f4f303f5 as ::core::ffi::c_long as uint64_t,
    0xddcbcb0bcb16c08b as ::core::ffi::c_ulong,
    0xd33e3ef83eedc67c as ::core::ffi::c_ulong,
    0x2d0505140528110a as ::core::ffi::c_long as uint64_t,
    0x78676781671fe6ce as ::core::ffi::c_long as uint64_t,
    0x97e4e4b7e47353d5 as ::core::ffi::c_ulong,
    0x227279c2725bb4e as ::core::ffi::c_long as uint64_t,
    0x7341411941325882 as ::core::ffi::c_long as uint64_t,
    0xa78b8b168b2c9d0b as ::core::ffi::c_ulong,
    0xf6a7a7a6a7510153 as ::core::ffi::c_ulong,
    0xb27d7de97dcf94fa as ::core::ffi::c_ulong,
    0x4995956e95dcfb37 as ::core::ffi::c_long as uint64_t,
    0x56d8d847d88e9fad as ::core::ffi::c_long as uint64_t,
    0x70fbfbcbfb8b30eb as ::core::ffi::c_long as uint64_t,
    0xcdeeee9fee2371c1 as ::core::ffi::c_ulong,
    0xbb7c7ced7cc791f8 as ::core::ffi::c_ulong,
    0x716666856617e3cc as ::core::ffi::c_long as uint64_t,
    0x7bdddd53dda68ea7 as ::core::ffi::c_long as uint64_t,
    0xaf17175c17b84b2e as ::core::ffi::c_ulong,
    0x454747014702468e as ::core::ffi::c_long as uint64_t,
    0x1a9e9e429e84dc21 as ::core::ffi::c_long as uint64_t,
    0xd4caca0fca1ec589 as ::core::ffi::c_ulong,
    0x582d2db42d75995a as ::core::ffi::c_long as uint64_t,
    0x2ebfbfc6bf917963 as ::core::ffi::c_long as uint64_t,
    0x3f07071c07381b0e as ::core::ffi::c_long as uint64_t,
    0xacadad8ead012347 as ::core::ffi::c_ulong,
    0xb05a5a755aea2fb4 as ::core::ffi::c_ulong,
    0xef838336836cb51b as ::core::ffi::c_ulong,
    0xb63333cc3385ff66 as ::core::ffi::c_ulong,
    0x5c636391633ff2c6 as ::core::ffi::c_long as uint64_t,
    0x1202020802100a04 as ::core::ffi::c_long as uint64_t,
    0x93aaaa92aa393849 as ::core::ffi::c_ulong,
    0xde7171d971afa8e2 as ::core::ffi::c_ulong,
    0xc6c8c807c80ecf8d as ::core::ffi::c_ulong,
    0xd119196419c87d32 as ::core::ffi::c_ulong,
    0x3b49493949727092 as ::core::ffi::c_long as uint64_t,
    0x5fd9d943d9869aaf as ::core::ffi::c_long as uint64_t,
    0x31f2f2eff2c31df9 as ::core::ffi::c_long as uint64_t,
    0xa8e3e3abe34b48db as ::core::ffi::c_ulong,
    0xb95b5b715be22ab6 as ::core::ffi::c_ulong,
    0xbc88881a8834920d as ::core::ffi::c_ulong,
    0x3e9a9a529aa4c829 as ::core::ffi::c_long as uint64_t,
    0xb262698262dbe4c as ::core::ffi::c_long as uint64_t,
    0xbf3232c8328dfa64 as ::core::ffi::c_ulong,
    0x59b0b0fab0e94a7d as ::core::ffi::c_long as uint64_t,
    0xf2e9e983e91b6acf as ::core::ffi::c_ulong,
    0x770f0f3c0f78331e as ::core::ffi::c_long as uint64_t,
    0x33d5d573d5e6a6b7 as ::core::ffi::c_long as uint64_t,
    0xf480803a8074ba1d as ::core::ffi::c_ulong,
    0x27bebec2be997c61 as ::core::ffi::c_long as uint64_t,
    0xebcdcd13cd26de87 as ::core::ffi::c_ulong,
    0x893434d034bde468 as ::core::ffi::c_ulong,
    0x3248483d487a7590 as ::core::ffi::c_long as uint64_t,
    0x54ffffdbffab24e3 as ::core::ffi::c_long as uint64_t,
    0x8d7a7af57af78ff4 as ::core::ffi::c_ulong,
    0x6490907a90f4ea3d as ::core::ffi::c_long as uint64_t,
    0x9d5f5f615fc23ebe as ::core::ffi::c_ulong,
    0x3d202080201da040 as ::core::ffi::c_long as uint64_t,
    0xf6868bd6867d5d0 as ::core::ffi::c_long as uint64_t,
    0xca1a1a681ad07234 as ::core::ffi::c_ulong,
    0xb7aeae82ae192c41 as ::core::ffi::c_ulong,
    0x7db4b4eab4c95e75 as ::core::ffi::c_long as uint64_t,
    0xce54544d549a19a8 as ::core::ffi::c_ulong,
    0x7f93937693ece53b as ::core::ffi::c_long as uint64_t,
    0x2f222288220daa44 as ::core::ffi::c_long as uint64_t,
    0x6364648d6407e9c8 as ::core::ffi::c_long as uint64_t,
    0x2af1f1e3f1db12ff as ::core::ffi::c_long as uint64_t,
    0xcc7373d173bfa2e6 as ::core::ffi::c_ulong,
    0x8212124812905a24 as ::core::ffi::c_ulong,
    0x7a40401d403a5d80 as ::core::ffi::c_long as uint64_t,
    0x4808082008402810 as ::core::ffi::c_long as uint64_t,
    0x95c3c32bc356e89b as ::core::ffi::c_ulong,
    0xdfecec97ec337bc5 as ::core::ffi::c_ulong,
    0x4ddbdb4bdb9690ab as ::core::ffi::c_long as uint64_t,
    0xc0a1a1bea1611f5f as ::core::ffi::c_ulong,
    0x918d8d0e8d1c8307 as ::core::ffi::c_ulong,
    0xc83d3df43df5c97a as ::core::ffi::c_ulong,
    0x5b97976697ccf133 as ::core::ffi::c_long as uint64_t,
    0 as ::core::ffi::c_long as uint64_t,
    0xf9cfcf1bcf36d483 as ::core::ffi::c_ulong,
    0x6e2b2bac2b458756 as ::core::ffi::c_long as uint64_t,
    0xe17676c57697b3ec as ::core::ffi::c_ulong,
    0xe68282328264b019 as ::core::ffi::c_ulong,
    0x28d6d67fd6fea9b1 as ::core::ffi::c_long as uint64_t,
    0xc31b1b6c1bd87736 as ::core::ffi::c_ulong,
    0x74b5b5eeb5c15b77 as ::core::ffi::c_long as uint64_t,
    0xbeafaf86af112943 as ::core::ffi::c_ulong,
    0x1d6a6ab56a77dfd4 as ::core::ffi::c_long as uint64_t,
    0xea50505d50ba0da0 as ::core::ffi::c_ulong,
    0x5745450945124c8a as ::core::ffi::c_long as uint64_t,
    0x38f3f3ebf3cb18fb as ::core::ffi::c_long as uint64_t,
    0xad3030c0309df060 as ::core::ffi::c_ulong,
    0xc4efef9bef2b74c3 as ::core::ffi::c_ulong,
    0xda3f3ffc3fe5c37e as ::core::ffi::c_ulong,
    0xc755554955921caa as ::core::ffi::c_ulong,
    0xdba2a2b2a2791059 as ::core::ffi::c_ulong,
    0xe9eaea8fea0365c9 as ::core::ffi::c_ulong,
    0x6a656589650fecca as ::core::ffi::c_long as uint64_t,
    0x3babad2bab96869 as ::core::ffi::c_long as uint64_t,
    0x4a2f2fbc2f65935e as ::core::ffi::c_long as uint64_t,
    0x8ec0c027c04ee79d as ::core::ffi::c_ulong,
    0x60dede5fdebe81a1 as ::core::ffi::c_long as uint64_t,
    0xfc1c1c701ce06c38 as ::core::ffi::c_ulong,
    0x46fdfdd3fdbb2ee7 as ::core::ffi::c_long as uint64_t,
    0x1f4d4d294d52649a as ::core::ffi::c_long as uint64_t,
    0x7692927292e4e039 as ::core::ffi::c_long as uint64_t,
    0xfa7575c9758fbcea as ::core::ffi::c_ulong,
    0x3606061806301e0c as ::core::ffi::c_long as uint64_t,
    0xae8a8a128a249809 as ::core::ffi::c_ulong,
    0x4bb2b2f2b2f94079 as ::core::ffi::c_long as uint64_t,
    0x85e6e6bfe66359d1 as ::core::ffi::c_ulong,
    0x7e0e0e380e70361c as ::core::ffi::c_long as uint64_t,
    0xe71f1f7c1ff8633e as ::core::ffi::c_ulong,
    0x556262956237f7c4 as ::core::ffi::c_long as uint64_t,
    0x3ad4d477d4eea3b5 as ::core::ffi::c_long as uint64_t,
    0x81a8a89aa829324d as ::core::ffi::c_ulong,
    0x5296966296c4f431 as ::core::ffi::c_long as uint64_t,
    0x62f9f9c3f99b3aef as ::core::ffi::c_long as uint64_t,
    0xa3c5c533c566f697 as ::core::ffi::c_ulong,
    0x102525942535b14a as ::core::ffi::c_long as uint64_t,
    0xab59597959f220b2 as ::core::ffi::c_ulong,
    0xd084842a8454ae15 as ::core::ffi::c_ulong,
    0xc57272d572b7a7e4 as ::core::ffi::c_ulong,
    0xec3939e439d5dd72 as ::core::ffi::c_ulong,
    0x164c4c2d4c5a6198 as ::core::ffi::c_long as uint64_t,
    0x945e5e655eca3bbc as ::core::ffi::c_ulong,
    0x9f7878fd78e785f0 as ::core::ffi::c_ulong,
    0xe53838e038ddd870 as ::core::ffi::c_ulong,
    0x988c8c0a8c148605 as ::core::ffi::c_ulong,
    0x17d1d163d1c6b2bf as ::core::ffi::c_long as uint64_t,
    0xe4a5a5aea5410b57 as ::core::ffi::c_ulong,
    0xa1e2e2afe2434dd9 as ::core::ffi::c_ulong,
    0x4e616199612ff8c2 as ::core::ffi::c_long as uint64_t,
    0x42b3b3f6b3f1457b as ::core::ffi::c_long as uint64_t,
    0x342121842115a542 as ::core::ffi::c_long as uint64_t,
    0x89c9c4a9c94d625 as ::core::ffi::c_long as uint64_t,
    0xee1e1e781ef0663c as ::core::ffi::c_ulong,
    0x6143431143225286 as ::core::ffi::c_long as uint64_t,
    0xb1c7c73bc776fc93 as ::core::ffi::c_ulong,
    0x4ffcfcd7fcb32be5 as ::core::ffi::c_long as uint64_t,
    0x2404041004201408 as ::core::ffi::c_long as uint64_t,
    0xe351515951b208a2 as ::core::ffi::c_ulong,
    0x2599995e99bcc72f as ::core::ffi::c_long as uint64_t,
    0x226d6da96d4fc4da as ::core::ffi::c_long as uint64_t,
    0x650d0d340d68391a as ::core::ffi::c_long as uint64_t,
    0x79fafacffa8335e9 as ::core::ffi::c_long as uint64_t,
    0x69dfdf5bdfb684a3 as ::core::ffi::c_long as uint64_t,
    0xa97e7ee57ed79bfc as ::core::ffi::c_ulong,
    0x19242490243db448 as ::core::ffi::c_long as uint64_t,
    0xfe3b3bec3bc5d776 as ::core::ffi::c_ulong,
    0x9aabab96ab313d4b as ::core::ffi::c_ulong,
    0xf0cece1fce3ed181 as ::core::ffi::c_ulong,
    0x9911114411885522 as ::core::ffi::c_ulong,
    0x838f8f068f0c8903 as ::core::ffi::c_ulong,
    0x44e4e254e4a6b9c as ::core::ffi::c_long as uint64_t,
    0x66b7b7e6b7d15173 as ::core::ffi::c_long as uint64_t,
    0xe0ebeb8beb0b60cb as ::core::ffi::c_ulong,
    0xc13c3cf03cfdcc78 as ::core::ffi::c_ulong,
    0xfd81813e817cbf1f as ::core::ffi::c_ulong,
    0x4094946a94d4fe35 as ::core::ffi::c_long as uint64_t,
    0x1cf7f7fbf7eb0cf3 as ::core::ffi::c_long as uint64_t,
    0x18b9b9deb9a1676f as ::core::ffi::c_long as uint64_t,
    0x8b13134c13985f26 as ::core::ffi::c_ulong,
    0x512c2cb02c7d9c58 as ::core::ffi::c_long as uint64_t,
    0x5d3d36bd3d6b8bb as ::core::ffi::c_long as uint64_t,
    0x8ce7e7bbe76b5cd3 as ::core::ffi::c_ulong,
    0x396e6ea56e57cbdc as ::core::ffi::c_long as uint64_t,
    0xaac4c437c46ef395 as ::core::ffi::c_ulong,
    0x1b03030c03180f06 as ::core::ffi::c_long as uint64_t,
    0xdc565645568a13ac as ::core::ffi::c_ulong,
    0x5e44440d441a4988 as ::core::ffi::c_long as uint64_t,
    0xa07f7fe17fdf9efe as ::core::ffi::c_ulong,
    0x88a9a99ea921374f as ::core::ffi::c_ulong,
    0x672a2aa82a4d8254 as ::core::ffi::c_long as uint64_t,
    0xabbbbd6bbb16d6b as ::core::ffi::c_long as uint64_t,
    0x87c1c123c146e29f as ::core::ffi::c_ulong,
    0xf153535153a202a6 as ::core::ffi::c_ulong,
    0x72dcdc57dcae8ba5 as ::core::ffi::c_long as uint64_t,
    0x530b0b2c0b582716 as ::core::ffi::c_long as uint64_t,
    0x19d9d4e9d9cd327 as ::core::ffi::c_long as uint64_t,
    0x2b6c6cad6c47c1d8 as ::core::ffi::c_long as uint64_t,
    0xa43131c43195f562 as ::core::ffi::c_ulong,
    0xf37474cd7487b9e8 as ::core::ffi::c_ulong,
    0x15f6f6fff6e309f1 as ::core::ffi::c_long as uint64_t,
    0x4c464605460a438c as ::core::ffi::c_long as uint64_t,
    0xa5acac8aac092645 as ::core::ffi::c_ulong,
    0xb589891e893c970f as ::core::ffi::c_ulong,
    0xb414145014a04428 as ::core::ffi::c_ulong,
    0xbae1e1a3e15b42df as ::core::ffi::c_ulong,
    0xa616165816b04e2c as ::core::ffi::c_ulong,
    0xf73a3ae83acdd274 as ::core::ffi::c_ulong,
    0x66969b9696fd0d2 as ::core::ffi::c_long as uint64_t,
    0x4109092409482d12 as ::core::ffi::c_long as uint64_t,
    0xd77070dd70a7ade0 as ::core::ffi::c_ulong,
    0x6fb6b6e2b6d95471 as ::core::ffi::c_long as uint64_t,
    0x1ed0d067d0ceb7bd as ::core::ffi::c_long as uint64_t,
    0xd6eded93ed3b7ec7 as ::core::ffi::c_ulong,
    0xe2cccc17cc2edb85 as ::core::ffi::c_ulong,
    0x68424215422a5784 as ::core::ffi::c_long as uint64_t,
    0x2c98985a98b4c22d as ::core::ffi::c_long as uint64_t,
    0xeda4a4aaa4490e55 as ::core::ffi::c_ulong,
    0x752828a0285d8850 as ::core::ffi::c_long as uint64_t,
    0x865c5c6d5cda31b8 as ::core::ffi::c_ulong,
    0x6bf8f8c7f8933fed as ::core::ffi::c_long as uint64_t,
    0xc28686228644a411 as ::core::ffi::c_ulong,
];
static mut C2: [uint64_t; 256] = [
    0x30d818186018c078 as ::core::ffi::c_long as uint64_t,
    0x462623238c2305af as ::core::ffi::c_long as uint64_t,
    0x91b8c6c63fc67ef9 as ::core::ffi::c_ulong,
    0xcdfbe8e887e8136f as ::core::ffi::c_ulong,
    0x13cb878726874ca1 as ::core::ffi::c_long as uint64_t,
    0x6d11b8b8dab8a962 as ::core::ffi::c_long as uint64_t,
    0x209010104010805 as ::core::ffi::c_long as uint64_t,
    0x9e0d4f4f214f426e as ::core::ffi::c_ulong,
    0x6c9b3636d836adee as ::core::ffi::c_long as uint64_t,
    0x51ffa6a6a2a65904 as ::core::ffi::c_long as uint64_t,
    0xb90cd2d26fd2debd as ::core::ffi::c_ulong,
    0xf70ef5f5f3f5fb06 as ::core::ffi::c_ulong,
    0xf2967979f979ef80 as ::core::ffi::c_ulong,
    0xde306f6fa16f5fce as ::core::ffi::c_ulong,
    0x3f6d91917e91fcef as ::core::ffi::c_long as uint64_t,
    0xa4f852525552aa07 as ::core::ffi::c_ulong,
    0xc04760609d6027fd as ::core::ffi::c_ulong,
    0x6535bcbccabc8976 as ::core::ffi::c_long as uint64_t,
    0x2b379b9b569baccd as ::core::ffi::c_long as uint64_t,
    0x18a8e8e028e048c as ::core::ffi::c_long as uint64_t,
    0x5bd2a3a3b6a37115 as ::core::ffi::c_long as uint64_t,
    0x186c0c0c300c603c as ::core::ffi::c_long as uint64_t,
    0xf6847b7bf17bff8a as ::core::ffi::c_ulong,
    0x6a803535d435b5e1 as ::core::ffi::c_long as uint64_t,
    0x3af51d1d741de869 as ::core::ffi::c_long as uint64_t,
    0xddb3e0e0a7e05347 as ::core::ffi::c_ulong,
    0xb321d7d77bd7f6ac as ::core::ffi::c_ulong,
    0x999cc2c22fc25eed as ::core::ffi::c_ulong,
    0x5c432e2eb82e6d96 as ::core::ffi::c_long as uint64_t,
    0x96294b4b314b627a as ::core::ffi::c_ulong,
    0xe15dfefedffea321 as ::core::ffi::c_ulong,
    0xaed5575741578216 as ::core::ffi::c_ulong,
    0x2abd15155415a841 as ::core::ffi::c_long as uint64_t,
    0xeee87777c1779fb6 as ::core::ffi::c_ulong,
    0x6e923737dc37a5eb as ::core::ffi::c_long as uint64_t,
    0xd79ee5e5b3e57b56 as ::core::ffi::c_ulong,
    0x23139f9f469f8cd9 as ::core::ffi::c_long as uint64_t,
    0xfd23f0f0e7f0d317 as ::core::ffi::c_ulong,
    0x94204a4a354a6a7f as ::core::ffi::c_ulong,
    0xa944dada4fda9e95 as ::core::ffi::c_ulong,
    0xb0a258587d58fa25 as ::core::ffi::c_ulong,
    0x8fcfc9c903c906ca as ::core::ffi::c_ulong,
    0x527c2929a429558d as ::core::ffi::c_long as uint64_t,
    0x145a0a0a280a5022 as ::core::ffi::c_long as uint64_t,
    0x7f50b1b1feb1e14f as ::core::ffi::c_long as uint64_t,
    0x5dc9a0a0baa0691a as ::core::ffi::c_long as uint64_t,
    0xd6146b6bb16b7fda as ::core::ffi::c_ulong,
    0x17d985852e855cab as ::core::ffi::c_long as uint64_t,
    0x673cbdbdcebd8173 as ::core::ffi::c_long as uint64_t,
    0xba8f5d5d695dd234 as ::core::ffi::c_ulong,
    0x2090101040108050 as ::core::ffi::c_long as uint64_t,
    0xf507f4f4f7f4f303 as ::core::ffi::c_ulong,
    0x8bddcbcb0bcb16c0 as ::core::ffi::c_ulong,
    0x7cd33e3ef83eedc6 as ::core::ffi::c_long as uint64_t,
    0xa2d050514052811 as ::core::ffi::c_long as uint64_t,
    0xce78676781671fe6 as ::core::ffi::c_ulong,
    0xd597e4e4b7e47353 as ::core::ffi::c_ulong,
    0x4e0227279c2725bb as ::core::ffi::c_long as uint64_t,
    0x8273414119413258 as ::core::ffi::c_ulong,
    0xba78b8b168b2c9d as ::core::ffi::c_long as uint64_t,
    0x53f6a7a7a6a75101 as ::core::ffi::c_long as uint64_t,
    0xfab27d7de97dcf94 as ::core::ffi::c_ulong,
    0x374995956e95dcfb as ::core::ffi::c_long as uint64_t,
    0xad56d8d847d88e9f as ::core::ffi::c_ulong,
    0xeb70fbfbcbfb8b30 as ::core::ffi::c_ulong,
    0xc1cdeeee9fee2371 as ::core::ffi::c_ulong,
    0xf8bb7c7ced7cc791 as ::core::ffi::c_ulong,
    0xcc716666856617e3 as ::core::ffi::c_ulong,
    0xa77bdddd53dda68e as ::core::ffi::c_ulong,
    0x2eaf17175c17b84b as ::core::ffi::c_long as uint64_t,
    0x8e45474701470246 as ::core::ffi::c_ulong,
    0x211a9e9e429e84dc as ::core::ffi::c_long as uint64_t,
    0x89d4caca0fca1ec5 as ::core::ffi::c_ulong,
    0x5a582d2db42d7599 as ::core::ffi::c_long as uint64_t,
    0x632ebfbfc6bf9179 as ::core::ffi::c_long as uint64_t,
    0xe3f07071c07381b as ::core::ffi::c_long as uint64_t,
    0x47acadad8ead0123 as ::core::ffi::c_long as uint64_t,
    0xb4b05a5a755aea2f as ::core::ffi::c_ulong,
    0x1bef838336836cb5 as ::core::ffi::c_long as uint64_t,
    0x66b63333cc3385ff as ::core::ffi::c_long as uint64_t,
    0xc65c636391633ff2 as ::core::ffi::c_ulong,
    0x41202020802100a as ::core::ffi::c_long as uint64_t,
    0x4993aaaa92aa3938 as ::core::ffi::c_long as uint64_t,
    0xe2de7171d971afa8 as ::core::ffi::c_ulong,
    0x8dc6c8c807c80ecf as ::core::ffi::c_ulong,
    0x32d119196419c87d as ::core::ffi::c_long as uint64_t,
    0x923b494939497270 as ::core::ffi::c_ulong,
    0xaf5fd9d943d9869a as ::core::ffi::c_ulong,
    0xf931f2f2eff2c31d as ::core::ffi::c_ulong,
    0xdba8e3e3abe34b48 as ::core::ffi::c_ulong,
    0xb6b95b5b715be22a as ::core::ffi::c_ulong,
    0xdbc88881a883492 as ::core::ffi::c_long as uint64_t,
    0x293e9a9a529aa4c8 as ::core::ffi::c_long as uint64_t,
    0x4c0b262698262dbe as ::core::ffi::c_long as uint64_t,
    0x64bf3232c8328dfa as ::core::ffi::c_long as uint64_t,
    0x7d59b0b0fab0e94a as ::core::ffi::c_long as uint64_t,
    0xcff2e9e983e91b6a as ::core::ffi::c_ulong,
    0x1e770f0f3c0f7833 as ::core::ffi::c_long as uint64_t,
    0xb733d5d573d5e6a6 as ::core::ffi::c_ulong,
    0x1df480803a8074ba as ::core::ffi::c_long as uint64_t,
    0x6127bebec2be997c as ::core::ffi::c_long as uint64_t,
    0x87ebcdcd13cd26de as ::core::ffi::c_ulong,
    0x68893434d034bde4 as ::core::ffi::c_long as uint64_t,
    0x903248483d487a75 as ::core::ffi::c_ulong,
    0xe354ffffdbffab24 as ::core::ffi::c_ulong,
    0xf48d7a7af57af78f as ::core::ffi::c_ulong,
    0x3d6490907a90f4ea as ::core::ffi::c_long as uint64_t,
    0xbe9d5f5f615fc23e as ::core::ffi::c_ulong,
    0x403d202080201da0 as ::core::ffi::c_long as uint64_t,
    0xd00f6868bd6867d5 as ::core::ffi::c_ulong,
    0x34ca1a1a681ad072 as ::core::ffi::c_long as uint64_t,
    0x41b7aeae82ae192c as ::core::ffi::c_long as uint64_t,
    0x757db4b4eab4c95e as ::core::ffi::c_long as uint64_t,
    0xa8ce54544d549a19 as ::core::ffi::c_ulong,
    0x3b7f93937693ece5 as ::core::ffi::c_long as uint64_t,
    0x442f222288220daa as ::core::ffi::c_long as uint64_t,
    0xc86364648d6407e9 as ::core::ffi::c_ulong,
    0xff2af1f1e3f1db12 as ::core::ffi::c_ulong,
    0xe6cc7373d173bfa2 as ::core::ffi::c_ulong,
    0x248212124812905a as ::core::ffi::c_long as uint64_t,
    0x807a40401d403a5d as ::core::ffi::c_ulong,
    0x1048080820084028 as ::core::ffi::c_long as uint64_t,
    0x9b95c3c32bc356e8 as ::core::ffi::c_ulong,
    0xc5dfecec97ec337b as ::core::ffi::c_ulong,
    0xab4ddbdb4bdb9690 as ::core::ffi::c_ulong,
    0x5fc0a1a1bea1611f as ::core::ffi::c_long as uint64_t,
    0x7918d8d0e8d1c83 as ::core::ffi::c_long as uint64_t,
    0x7ac83d3df43df5c9 as ::core::ffi::c_long as uint64_t,
    0x335b97976697ccf1 as ::core::ffi::c_long as uint64_t,
    0 as ::core::ffi::c_long as uint64_t,
    0x83f9cfcf1bcf36d4 as ::core::ffi::c_ulong,
    0x566e2b2bac2b4587 as ::core::ffi::c_long as uint64_t,
    0xece17676c57697b3 as ::core::ffi::c_ulong,
    0x19e68282328264b0 as ::core::ffi::c_long as uint64_t,
    0xb128d6d67fd6fea9 as ::core::ffi::c_ulong,
    0x36c31b1b6c1bd877 as ::core::ffi::c_long as uint64_t,
    0x7774b5b5eeb5c15b as ::core::ffi::c_long as uint64_t,
    0x43beafaf86af1129 as ::core::ffi::c_long as uint64_t,
    0xd41d6a6ab56a77df as ::core::ffi::c_ulong,
    0xa0ea50505d50ba0d as ::core::ffi::c_ulong,
    0x8a5745450945124c as ::core::ffi::c_ulong,
    0xfb38f3f3ebf3cb18 as ::core::ffi::c_ulong,
    0x60ad3030c0309df0 as ::core::ffi::c_long as uint64_t,
    0xc3c4efef9bef2b74 as ::core::ffi::c_ulong,
    0x7eda3f3ffc3fe5c3 as ::core::ffi::c_long as uint64_t,
    0xaac755554955921c as ::core::ffi::c_ulong,
    0x59dba2a2b2a27910 as ::core::ffi::c_long as uint64_t,
    0xc9e9eaea8fea0365 as ::core::ffi::c_ulong,
    0xca6a656589650fec as ::core::ffi::c_ulong,
    0x6903babad2bab968 as ::core::ffi::c_long as uint64_t,
    0x5e4a2f2fbc2f6593 as ::core::ffi::c_long as uint64_t,
    0x9d8ec0c027c04ee7 as ::core::ffi::c_ulong,
    0xa160dede5fdebe81 as ::core::ffi::c_ulong,
    0x38fc1c1c701ce06c as ::core::ffi::c_long as uint64_t,
    0xe746fdfdd3fdbb2e as ::core::ffi::c_ulong,
    0x9a1f4d4d294d5264 as ::core::ffi::c_ulong,
    0x397692927292e4e0 as ::core::ffi::c_long as uint64_t,
    0xeafa7575c9758fbc as ::core::ffi::c_ulong,
    0xc3606061806301e as ::core::ffi::c_long as uint64_t,
    0x9ae8a8a128a2498 as ::core::ffi::c_long as uint64_t,
    0x794bb2b2f2b2f940 as ::core::ffi::c_long as uint64_t,
    0xd185e6e6bfe66359 as ::core::ffi::c_ulong,
    0x1c7e0e0e380e7036 as ::core::ffi::c_long as uint64_t,
    0x3ee71f1f7c1ff863 as ::core::ffi::c_long as uint64_t,
    0xc4556262956237f7 as ::core::ffi::c_ulong,
    0xb53ad4d477d4eea3 as ::core::ffi::c_ulong,
    0x4d81a8a89aa82932 as ::core::ffi::c_long as uint64_t,
    0x315296966296c4f4 as ::core::ffi::c_long as uint64_t,
    0xef62f9f9c3f99b3a as ::core::ffi::c_ulong,
    0x97a3c5c533c566f6 as ::core::ffi::c_ulong,
    0x4a102525942535b1 as ::core::ffi::c_long as uint64_t,
    0xb2ab59597959f220 as ::core::ffi::c_ulong,
    0x15d084842a8454ae as ::core::ffi::c_long as uint64_t,
    0xe4c57272d572b7a7 as ::core::ffi::c_ulong,
    0x72ec3939e439d5dd as ::core::ffi::c_long as uint64_t,
    0x98164c4c2d4c5a61 as ::core::ffi::c_ulong,
    0xbc945e5e655eca3b as ::core::ffi::c_ulong,
    0xf09f7878fd78e785 as ::core::ffi::c_ulong,
    0x70e53838e038ddd8 as ::core::ffi::c_long as uint64_t,
    0x5988c8c0a8c1486 as ::core::ffi::c_long as uint64_t,
    0xbf17d1d163d1c6b2 as ::core::ffi::c_ulong,
    0x57e4a5a5aea5410b as ::core::ffi::c_long as uint64_t,
    0xd9a1e2e2afe2434d as ::core::ffi::c_ulong,
    0xc24e616199612ff8 as ::core::ffi::c_ulong,
    0x7b42b3b3f6b3f145 as ::core::ffi::c_long as uint64_t,
    0x42342121842115a5 as ::core::ffi::c_long as uint64_t,
    0x25089c9c4a9c94d6 as ::core::ffi::c_long as uint64_t,
    0x3cee1e1e781ef066 as ::core::ffi::c_long as uint64_t,
    0x8661434311432252 as ::core::ffi::c_ulong,
    0x93b1c7c73bc776fc as ::core::ffi::c_ulong,
    0xe54ffcfcd7fcb32b as ::core::ffi::c_ulong,
    0x824040410042014 as ::core::ffi::c_long as uint64_t,
    0xa2e351515951b208 as ::core::ffi::c_ulong,
    0x2f2599995e99bcc7 as ::core::ffi::c_long as uint64_t,
    0xda226d6da96d4fc4 as ::core::ffi::c_ulong,
    0x1a650d0d340d6839 as ::core::ffi::c_long as uint64_t,
    0xe979fafacffa8335 as ::core::ffi::c_ulong,
    0xa369dfdf5bdfb684 as ::core::ffi::c_ulong,
    0xfca97e7ee57ed79b as ::core::ffi::c_ulong,
    0x4819242490243db4 as ::core::ffi::c_long as uint64_t,
    0x76fe3b3bec3bc5d7 as ::core::ffi::c_long as uint64_t,
    0x4b9aabab96ab313d as ::core::ffi::c_long as uint64_t,
    0x81f0cece1fce3ed1 as ::core::ffi::c_ulong,
    0x2299111144118855 as ::core::ffi::c_long as uint64_t,
    0x3838f8f068f0c89 as ::core::ffi::c_long as uint64_t,
    0x9c044e4e254e4a6b as ::core::ffi::c_ulong,
    0x7366b7b7e6b7d151 as ::core::ffi::c_long as uint64_t,
    0xcbe0ebeb8beb0b60 as ::core::ffi::c_ulong,
    0x78c13c3cf03cfdcc as ::core::ffi::c_long as uint64_t,
    0x1ffd81813e817cbf as ::core::ffi::c_long as uint64_t,
    0x354094946a94d4fe as ::core::ffi::c_long as uint64_t,
    0xf31cf7f7fbf7eb0c as ::core::ffi::c_ulong,
    0x6f18b9b9deb9a167 as ::core::ffi::c_long as uint64_t,
    0x268b13134c13985f as ::core::ffi::c_long as uint64_t,
    0x58512c2cb02c7d9c as ::core::ffi::c_long as uint64_t,
    0xbb05d3d36bd3d6b8 as ::core::ffi::c_ulong,
    0xd38ce7e7bbe76b5c as ::core::ffi::c_ulong,
    0xdc396e6ea56e57cb as ::core::ffi::c_ulong,
    0x95aac4c437c46ef3 as ::core::ffi::c_ulong,
    0x61b03030c03180f as ::core::ffi::c_long as uint64_t,
    0xacdc565645568a13 as ::core::ffi::c_ulong,
    0x885e44440d441a49 as ::core::ffi::c_ulong,
    0xfea07f7fe17fdf9e as ::core::ffi::c_ulong,
    0x4f88a9a99ea92137 as ::core::ffi::c_long as uint64_t,
    0x54672a2aa82a4d82 as ::core::ffi::c_long as uint64_t,
    0x6b0abbbbd6bbb16d as ::core::ffi::c_long as uint64_t,
    0x9f87c1c123c146e2 as ::core::ffi::c_ulong,
    0xa6f153535153a202 as ::core::ffi::c_ulong,
    0xa572dcdc57dcae8b as ::core::ffi::c_ulong,
    0x16530b0b2c0b5827 as ::core::ffi::c_long as uint64_t,
    0x27019d9d4e9d9cd3 as ::core::ffi::c_long as uint64_t,
    0xd82b6c6cad6c47c1 as ::core::ffi::c_ulong,
    0x62a43131c43195f5 as ::core::ffi::c_long as uint64_t,
    0xe8f37474cd7487b9 as ::core::ffi::c_ulong,
    0xf115f6f6fff6e309 as ::core::ffi::c_ulong,
    0x8c4c464605460a43 as ::core::ffi::c_ulong,
    0x45a5acac8aac0926 as ::core::ffi::c_long as uint64_t,
    0xfb589891e893c97 as ::core::ffi::c_long as uint64_t,
    0x28b414145014a044 as ::core::ffi::c_long as uint64_t,
    0xdfbae1e1a3e15b42 as ::core::ffi::c_ulong,
    0x2ca616165816b04e as ::core::ffi::c_long as uint64_t,
    0x74f73a3ae83acdd2 as ::core::ffi::c_long as uint64_t,
    0xd2066969b9696fd0 as ::core::ffi::c_ulong,
    0x124109092409482d as ::core::ffi::c_long as uint64_t,
    0xe0d77070dd70a7ad as ::core::ffi::c_ulong,
    0x716fb6b6e2b6d954 as ::core::ffi::c_long as uint64_t,
    0xbd1ed0d067d0ceb7 as ::core::ffi::c_ulong,
    0xc7d6eded93ed3b7e as ::core::ffi::c_ulong,
    0x85e2cccc17cc2edb as ::core::ffi::c_ulong,
    0x8468424215422a57 as ::core::ffi::c_ulong,
    0x2d2c98985a98b4c2 as ::core::ffi::c_long as uint64_t,
    0x55eda4a4aaa4490e as ::core::ffi::c_long as uint64_t,
    0x50752828a0285d88 as ::core::ffi::c_long as uint64_t,
    0xb8865c5c6d5cda31 as ::core::ffi::c_ulong,
    0xed6bf8f8c7f8933f as ::core::ffi::c_ulong,
    0x11c28686228644a4 as ::core::ffi::c_long as uint64_t,
];
static mut C3: [uint64_t; 256] = [
    0x7830d818186018c0 as ::core::ffi::c_long as uint64_t,
    0xaf462623238c2305 as ::core::ffi::c_ulong,
    0xf991b8c6c63fc67e as ::core::ffi::c_ulong,
    0x6fcdfbe8e887e813 as ::core::ffi::c_long as uint64_t,
    0xa113cb878726874c as ::core::ffi::c_ulong,
    0x626d11b8b8dab8a9 as ::core::ffi::c_long as uint64_t,
    0x502090101040108 as ::core::ffi::c_long as uint64_t,
    0x6e9e0d4f4f214f42 as ::core::ffi::c_long as uint64_t,
    0xee6c9b3636d836ad as ::core::ffi::c_ulong,
    0x451ffa6a6a2a659 as ::core::ffi::c_long as uint64_t,
    0xbdb90cd2d26fd2de as ::core::ffi::c_ulong,
    0x6f70ef5f5f3f5fb as ::core::ffi::c_long as uint64_t,
    0x80f2967979f979ef as ::core::ffi::c_ulong,
    0xcede306f6fa16f5f as ::core::ffi::c_ulong,
    0xef3f6d91917e91fc as ::core::ffi::c_ulong,
    0x7a4f852525552aa as ::core::ffi::c_long as uint64_t,
    0xfdc04760609d6027 as ::core::ffi::c_ulong,
    0x766535bcbccabc89 as ::core::ffi::c_long as uint64_t,
    0xcd2b379b9b569bac as ::core::ffi::c_ulong,
    0x8c018a8e8e028e04 as ::core::ffi::c_ulong,
    0x155bd2a3a3b6a371 as ::core::ffi::c_long as uint64_t,
    0x3c186c0c0c300c60 as ::core::ffi::c_long as uint64_t,
    0x8af6847b7bf17bff as ::core::ffi::c_ulong,
    0xe16a803535d435b5 as ::core::ffi::c_ulong,
    0x693af51d1d741de8 as ::core::ffi::c_long as uint64_t,
    0x47ddb3e0e0a7e053 as ::core::ffi::c_long as uint64_t,
    0xacb321d7d77bd7f6 as ::core::ffi::c_ulong,
    0xed999cc2c22fc25e as ::core::ffi::c_ulong,
    0x965c432e2eb82e6d as ::core::ffi::c_ulong,
    0x7a96294b4b314b62 as ::core::ffi::c_long as uint64_t,
    0x21e15dfefedffea3 as ::core::ffi::c_long as uint64_t,
    0x16aed55757415782 as ::core::ffi::c_long as uint64_t,
    0x412abd15155415a8 as ::core::ffi::c_long as uint64_t,
    0xb6eee87777c1779f as ::core::ffi::c_ulong,
    0xeb6e923737dc37a5 as ::core::ffi::c_ulong,
    0x56d79ee5e5b3e57b as ::core::ffi::c_long as uint64_t,
    0xd923139f9f469f8c as ::core::ffi::c_ulong,
    0x17fd23f0f0e7f0d3 as ::core::ffi::c_long as uint64_t,
    0x7f94204a4a354a6a as ::core::ffi::c_long as uint64_t,
    0x95a944dada4fda9e as ::core::ffi::c_ulong,
    0x25b0a258587d58fa as ::core::ffi::c_long as uint64_t,
    0xca8fcfc9c903c906 as ::core::ffi::c_ulong,
    0x8d527c2929a42955 as ::core::ffi::c_ulong,
    0x22145a0a0a280a50 as ::core::ffi::c_long as uint64_t,
    0x4f7f50b1b1feb1e1 as ::core::ffi::c_long as uint64_t,
    0x1a5dc9a0a0baa069 as ::core::ffi::c_long as uint64_t,
    0xdad6146b6bb16b7f as ::core::ffi::c_ulong,
    0xab17d985852e855c as ::core::ffi::c_ulong,
    0x73673cbdbdcebd81 as ::core::ffi::c_long as uint64_t,
    0x34ba8f5d5d695dd2 as ::core::ffi::c_long as uint64_t,
    0x5020901010401080 as ::core::ffi::c_long as uint64_t,
    0x3f507f4f4f7f4f3 as ::core::ffi::c_long as uint64_t,
    0xc08bddcbcb0bcb16 as ::core::ffi::c_ulong,
    0xc67cd33e3ef83eed as ::core::ffi::c_ulong,
    0x110a2d0505140528 as ::core::ffi::c_long as uint64_t,
    0xe6ce78676781671f as ::core::ffi::c_ulong,
    0x53d597e4e4b7e473 as ::core::ffi::c_long as uint64_t,
    0xbb4e0227279c2725 as ::core::ffi::c_ulong,
    0x5882734141194132 as ::core::ffi::c_long as uint64_t,
    0x9d0ba78b8b168b2c as ::core::ffi::c_ulong,
    0x153f6a7a7a6a751 as ::core::ffi::c_long as uint64_t,
    0x94fab27d7de97dcf as ::core::ffi::c_ulong,
    0xfb374995956e95dc as ::core::ffi::c_ulong,
    0x9fad56d8d847d88e as ::core::ffi::c_ulong,
    0x30eb70fbfbcbfb8b as ::core::ffi::c_long as uint64_t,
    0x71c1cdeeee9fee23 as ::core::ffi::c_long as uint64_t,
    0x91f8bb7c7ced7cc7 as ::core::ffi::c_ulong,
    0xe3cc716666856617 as ::core::ffi::c_ulong,
    0x8ea77bdddd53dda6 as ::core::ffi::c_ulong,
    0x4b2eaf17175c17b8 as ::core::ffi::c_long as uint64_t,
    0x468e454747014702 as ::core::ffi::c_long as uint64_t,
    0xdc211a9e9e429e84 as ::core::ffi::c_ulong,
    0xc589d4caca0fca1e as ::core::ffi::c_ulong,
    0x995a582d2db42d75 as ::core::ffi::c_ulong,
    0x79632ebfbfc6bf91 as ::core::ffi::c_long as uint64_t,
    0x1b0e3f07071c0738 as ::core::ffi::c_long as uint64_t,
    0x2347acadad8ead01 as ::core::ffi::c_long as uint64_t,
    0x2fb4b05a5a755aea as ::core::ffi::c_long as uint64_t,
    0xb51bef838336836c as ::core::ffi::c_ulong,
    0xff66b63333cc3385 as ::core::ffi::c_ulong,
    0xf2c65c636391633f as ::core::ffi::c_ulong,
    0xa04120202080210 as ::core::ffi::c_long as uint64_t,
    0x384993aaaa92aa39 as ::core::ffi::c_long as uint64_t,
    0xa8e2de7171d971af as ::core::ffi::c_ulong,
    0xcf8dc6c8c807c80e as ::core::ffi::c_ulong,
    0x7d32d119196419c8 as ::core::ffi::c_long as uint64_t,
    0x70923b4949394972 as ::core::ffi::c_long as uint64_t,
    0x9aaf5fd9d943d986 as ::core::ffi::c_ulong,
    0x1df931f2f2eff2c3 as ::core::ffi::c_long as uint64_t,
    0x48dba8e3e3abe34b as ::core::ffi::c_long as uint64_t,
    0x2ab6b95b5b715be2 as ::core::ffi::c_long as uint64_t,
    0x920dbc88881a8834 as ::core::ffi::c_ulong,
    0xc8293e9a9a529aa4 as ::core::ffi::c_ulong,
    0xbe4c0b262698262d as ::core::ffi::c_ulong,
    0xfa64bf3232c8328d as ::core::ffi::c_ulong,
    0x4a7d59b0b0fab0e9 as ::core::ffi::c_long as uint64_t,
    0x6acff2e9e983e91b as ::core::ffi::c_long as uint64_t,
    0x331e770f0f3c0f78 as ::core::ffi::c_long as uint64_t,
    0xa6b733d5d573d5e6 as ::core::ffi::c_ulong,
    0xba1df480803a8074 as ::core::ffi::c_ulong,
    0x7c6127bebec2be99 as ::core::ffi::c_long as uint64_t,
    0xde87ebcdcd13cd26 as ::core::ffi::c_ulong,
    0xe468893434d034bd as ::core::ffi::c_ulong,
    0x75903248483d487a as ::core::ffi::c_long as uint64_t,
    0x24e354ffffdbffab as ::core::ffi::c_long as uint64_t,
    0x8ff48d7a7af57af7 as ::core::ffi::c_ulong,
    0xea3d6490907a90f4 as ::core::ffi::c_ulong,
    0x3ebe9d5f5f615fc2 as ::core::ffi::c_long as uint64_t,
    0xa0403d202080201d as ::core::ffi::c_ulong,
    0xd5d00f6868bd6867 as ::core::ffi::c_ulong,
    0x7234ca1a1a681ad0 as ::core::ffi::c_long as uint64_t,
    0x2c41b7aeae82ae19 as ::core::ffi::c_long as uint64_t,
    0x5e757db4b4eab4c9 as ::core::ffi::c_long as uint64_t,
    0x19a8ce54544d549a as ::core::ffi::c_long as uint64_t,
    0xe53b7f93937693ec as ::core::ffi::c_ulong,
    0xaa442f222288220d as ::core::ffi::c_ulong,
    0xe9c86364648d6407 as ::core::ffi::c_ulong,
    0x12ff2af1f1e3f1db as ::core::ffi::c_long as uint64_t,
    0xa2e6cc7373d173bf as ::core::ffi::c_ulong,
    0x5a24821212481290 as ::core::ffi::c_long as uint64_t,
    0x5d807a40401d403a as ::core::ffi::c_long as uint64_t,
    0x2810480808200840 as ::core::ffi::c_long as uint64_t,
    0xe89b95c3c32bc356 as ::core::ffi::c_ulong,
    0x7bc5dfecec97ec33 as ::core::ffi::c_long as uint64_t,
    0x90ab4ddbdb4bdb96 as ::core::ffi::c_ulong,
    0x1f5fc0a1a1bea161 as ::core::ffi::c_long as uint64_t,
    0x8307918d8d0e8d1c as ::core::ffi::c_ulong,
    0xc97ac83d3df43df5 as ::core::ffi::c_ulong,
    0xf1335b97976697cc as ::core::ffi::c_ulong,
    0 as ::core::ffi::c_long as uint64_t,
    0xd483f9cfcf1bcf36 as ::core::ffi::c_ulong,
    0x87566e2b2bac2b45 as ::core::ffi::c_ulong,
    0xb3ece17676c57697 as ::core::ffi::c_ulong,
    0xb019e68282328264 as ::core::ffi::c_ulong,
    0xa9b128d6d67fd6fe as ::core::ffi::c_ulong,
    0x7736c31b1b6c1bd8 as ::core::ffi::c_long as uint64_t,
    0x5b7774b5b5eeb5c1 as ::core::ffi::c_long as uint64_t,
    0x2943beafaf86af11 as ::core::ffi::c_long as uint64_t,
    0xdfd41d6a6ab56a77 as ::core::ffi::c_ulong,
    0xda0ea50505d50ba as ::core::ffi::c_long as uint64_t,
    0x4c8a574545094512 as ::core::ffi::c_long as uint64_t,
    0x18fb38f3f3ebf3cb as ::core::ffi::c_long as uint64_t,
    0xf060ad3030c0309d as ::core::ffi::c_ulong,
    0x74c3c4efef9bef2b as ::core::ffi::c_long as uint64_t,
    0xc37eda3f3ffc3fe5 as ::core::ffi::c_ulong,
    0x1caac75555495592 as ::core::ffi::c_long as uint64_t,
    0x1059dba2a2b2a279 as ::core::ffi::c_long as uint64_t,
    0x65c9e9eaea8fea03 as ::core::ffi::c_long as uint64_t,
    0xecca6a656589650f as ::core::ffi::c_ulong,
    0x686903babad2bab9 as ::core::ffi::c_long as uint64_t,
    0x935e4a2f2fbc2f65 as ::core::ffi::c_ulong,
    0xe79d8ec0c027c04e as ::core::ffi::c_ulong,
    0x81a160dede5fdebe as ::core::ffi::c_ulong,
    0x6c38fc1c1c701ce0 as ::core::ffi::c_long as uint64_t,
    0x2ee746fdfdd3fdbb as ::core::ffi::c_long as uint64_t,
    0x649a1f4d4d294d52 as ::core::ffi::c_long as uint64_t,
    0xe0397692927292e4 as ::core::ffi::c_ulong,
    0xbceafa7575c9758f as ::core::ffi::c_ulong,
    0x1e0c360606180630 as ::core::ffi::c_long as uint64_t,
    0x9809ae8a8a128a24 as ::core::ffi::c_ulong,
    0x40794bb2b2f2b2f9 as ::core::ffi::c_long as uint64_t,
    0x59d185e6e6bfe663 as ::core::ffi::c_long as uint64_t,
    0x361c7e0e0e380e70 as ::core::ffi::c_long as uint64_t,
    0x633ee71f1f7c1ff8 as ::core::ffi::c_long as uint64_t,
    0xf7c4556262956237 as ::core::ffi::c_ulong,
    0xa3b53ad4d477d4ee as ::core::ffi::c_ulong,
    0x324d81a8a89aa829 as ::core::ffi::c_long as uint64_t,
    0xf4315296966296c4 as ::core::ffi::c_ulong,
    0x3aef62f9f9c3f99b as ::core::ffi::c_long as uint64_t,
    0xf697a3c5c533c566 as ::core::ffi::c_ulong,
    0xb14a102525942535 as ::core::ffi::c_ulong,
    0x20b2ab59597959f2 as ::core::ffi::c_long as uint64_t,
    0xae15d084842a8454 as ::core::ffi::c_ulong,
    0xa7e4c57272d572b7 as ::core::ffi::c_ulong,
    0xdd72ec3939e439d5 as ::core::ffi::c_ulong,
    0x6198164c4c2d4c5a as ::core::ffi::c_long as uint64_t,
    0x3bbc945e5e655eca as ::core::ffi::c_long as uint64_t,
    0x85f09f7878fd78e7 as ::core::ffi::c_ulong,
    0xd870e53838e038dd as ::core::ffi::c_ulong,
    0x8605988c8c0a8c14 as ::core::ffi::c_ulong,
    0xb2bf17d1d163d1c6 as ::core::ffi::c_ulong,
    0xb57e4a5a5aea541 as ::core::ffi::c_long as uint64_t,
    0x4dd9a1e2e2afe243 as ::core::ffi::c_long as uint64_t,
    0xf8c24e616199612f as ::core::ffi::c_ulong,
    0x457b42b3b3f6b3f1 as ::core::ffi::c_long as uint64_t,
    0xa542342121842115 as ::core::ffi::c_ulong,
    0xd625089c9c4a9c94 as ::core::ffi::c_ulong,
    0x663cee1e1e781ef0 as ::core::ffi::c_long as uint64_t,
    0x5286614343114322 as ::core::ffi::c_long as uint64_t,
    0xfc93b1c7c73bc776 as ::core::ffi::c_ulong,
    0x2be54ffcfcd7fcb3 as ::core::ffi::c_long as uint64_t,
    0x1408240404100420 as ::core::ffi::c_long as uint64_t,
    0x8a2e351515951b2 as ::core::ffi::c_long as uint64_t,
    0xc72f2599995e99bc as ::core::ffi::c_ulong,
    0xc4da226d6da96d4f as ::core::ffi::c_ulong,
    0x391a650d0d340d68 as ::core::ffi::c_long as uint64_t,
    0x35e979fafacffa83 as ::core::ffi::c_long as uint64_t,
    0x84a369dfdf5bdfb6 as ::core::ffi::c_ulong,
    0x9bfca97e7ee57ed7 as ::core::ffi::c_ulong,
    0xb44819242490243d as ::core::ffi::c_ulong,
    0xd776fe3b3bec3bc5 as ::core::ffi::c_ulong,
    0x3d4b9aabab96ab31 as ::core::ffi::c_long as uint64_t,
    0xd181f0cece1fce3e as ::core::ffi::c_ulong,
    0x5522991111441188 as ::core::ffi::c_long as uint64_t,
    0x8903838f8f068f0c as ::core::ffi::c_ulong,
    0x6b9c044e4e254e4a as ::core::ffi::c_long as uint64_t,
    0x517366b7b7e6b7d1 as ::core::ffi::c_long as uint64_t,
    0x60cbe0ebeb8beb0b as ::core::ffi::c_long as uint64_t,
    0xcc78c13c3cf03cfd as ::core::ffi::c_ulong,
    0xbf1ffd81813e817c as ::core::ffi::c_ulong,
    0xfe354094946a94d4 as ::core::ffi::c_ulong,
    0xcf31cf7f7fbf7eb as ::core::ffi::c_long as uint64_t,
    0x676f18b9b9deb9a1 as ::core::ffi::c_long as uint64_t,
    0x5f268b13134c1398 as ::core::ffi::c_long as uint64_t,
    0x9c58512c2cb02c7d as ::core::ffi::c_ulong,
    0xb8bb05d3d36bd3d6 as ::core::ffi::c_ulong,
    0x5cd38ce7e7bbe76b as ::core::ffi::c_long as uint64_t,
    0xcbdc396e6ea56e57 as ::core::ffi::c_ulong,
    0xf395aac4c437c46e as ::core::ffi::c_ulong,
    0xf061b03030c0318 as ::core::ffi::c_long as uint64_t,
    0x13acdc565645568a as ::core::ffi::c_long as uint64_t,
    0x49885e44440d441a as ::core::ffi::c_long as uint64_t,
    0x9efea07f7fe17fdf as ::core::ffi::c_ulong,
    0x374f88a9a99ea921 as ::core::ffi::c_long as uint64_t,
    0x8254672a2aa82a4d as ::core::ffi::c_ulong,
    0x6d6b0abbbbd6bbb1 as ::core::ffi::c_long as uint64_t,
    0xe29f87c1c123c146 as ::core::ffi::c_ulong,
    0x2a6f153535153a2 as ::core::ffi::c_long as uint64_t,
    0x8ba572dcdc57dcae as ::core::ffi::c_ulong,
    0x2716530b0b2c0b58 as ::core::ffi::c_long as uint64_t,
    0xd327019d9d4e9d9c as ::core::ffi::c_ulong,
    0xc1d82b6c6cad6c47 as ::core::ffi::c_ulong,
    0xf562a43131c43195 as ::core::ffi::c_ulong,
    0xb9e8f37474cd7487 as ::core::ffi::c_ulong,
    0x9f115f6f6fff6e3 as ::core::ffi::c_long as uint64_t,
    0x438c4c464605460a as ::core::ffi::c_long as uint64_t,
    0x2645a5acac8aac09 as ::core::ffi::c_long as uint64_t,
    0x970fb589891e893c as ::core::ffi::c_ulong,
    0x4428b414145014a0 as ::core::ffi::c_long as uint64_t,
    0x42dfbae1e1a3e15b as ::core::ffi::c_long as uint64_t,
    0x4e2ca616165816b0 as ::core::ffi::c_long as uint64_t,
    0xd274f73a3ae83acd as ::core::ffi::c_ulong,
    0xd0d2066969b9696f as ::core::ffi::c_ulong,
    0x2d12410909240948 as ::core::ffi::c_long as uint64_t,
    0xade0d77070dd70a7 as ::core::ffi::c_ulong,
    0x54716fb6b6e2b6d9 as ::core::ffi::c_long as uint64_t,
    0xb7bd1ed0d067d0ce as ::core::ffi::c_ulong,
    0x7ec7d6eded93ed3b as ::core::ffi::c_long as uint64_t,
    0xdb85e2cccc17cc2e as ::core::ffi::c_ulong,
    0x578468424215422a as ::core::ffi::c_long as uint64_t,
    0xc22d2c98985a98b4 as ::core::ffi::c_ulong,
    0xe55eda4a4aaa449 as ::core::ffi::c_long as uint64_t,
    0x8850752828a0285d as ::core::ffi::c_ulong,
    0x31b8865c5c6d5cda as ::core::ffi::c_long as uint64_t,
    0x3fed6bf8f8c7f893 as ::core::ffi::c_long as uint64_t,
    0xa411c28686228644 as ::core::ffi::c_ulong,
];
static mut C4: [uint64_t; 256] = [
    0xc07830d818186018 as ::core::ffi::c_ulong,
    0x5af462623238c23 as ::core::ffi::c_long as uint64_t,
    0x7ef991b8c6c63fc6 as ::core::ffi::c_long as uint64_t,
    0x136fcdfbe8e887e8 as ::core::ffi::c_long as uint64_t,
    0x4ca113cb87872687 as ::core::ffi::c_long as uint64_t,
    0xa9626d11b8b8dab8 as ::core::ffi::c_ulong,
    0x805020901010401 as ::core::ffi::c_long as uint64_t,
    0x426e9e0d4f4f214f as ::core::ffi::c_long as uint64_t,
    0xadee6c9b3636d836 as ::core::ffi::c_ulong,
    0x590451ffa6a6a2a6 as ::core::ffi::c_long as uint64_t,
    0xdebdb90cd2d26fd2 as ::core::ffi::c_ulong,
    0xfb06f70ef5f5f3f5 as ::core::ffi::c_ulong,
    0xef80f2967979f979 as ::core::ffi::c_ulong,
    0x5fcede306f6fa16f as ::core::ffi::c_long as uint64_t,
    0xfcef3f6d91917e91 as ::core::ffi::c_ulong,
    0xaa07a4f852525552 as ::core::ffi::c_ulong,
    0x27fdc04760609d60 as ::core::ffi::c_long as uint64_t,
    0x89766535bcbccabc as ::core::ffi::c_ulong,
    0xaccd2b379b9b569b as ::core::ffi::c_ulong,
    0x48c018a8e8e028e as ::core::ffi::c_long as uint64_t,
    0x71155bd2a3a3b6a3 as ::core::ffi::c_long as uint64_t,
    0x603c186c0c0c300c as ::core::ffi::c_long as uint64_t,
    0xff8af6847b7bf17b as ::core::ffi::c_ulong,
    0xb5e16a803535d435 as ::core::ffi::c_ulong,
    0xe8693af51d1d741d as ::core::ffi::c_ulong,
    0x5347ddb3e0e0a7e0 as ::core::ffi::c_long as uint64_t,
    0xf6acb321d7d77bd7 as ::core::ffi::c_ulong,
    0x5eed999cc2c22fc2 as ::core::ffi::c_long as uint64_t,
    0x6d965c432e2eb82e as ::core::ffi::c_long as uint64_t,
    0x627a96294b4b314b as ::core::ffi::c_long as uint64_t,
    0xa321e15dfefedffe as ::core::ffi::c_ulong,
    0x8216aed557574157 as ::core::ffi::c_ulong,
    0xa8412abd15155415 as ::core::ffi::c_ulong,
    0x9fb6eee87777c177 as ::core::ffi::c_ulong,
    0xa5eb6e923737dc37 as ::core::ffi::c_ulong,
    0x7b56d79ee5e5b3e5 as ::core::ffi::c_long as uint64_t,
    0x8cd923139f9f469f as ::core::ffi::c_ulong,
    0xd317fd23f0f0e7f0 as ::core::ffi::c_ulong,
    0x6a7f94204a4a354a as ::core::ffi::c_long as uint64_t,
    0x9e95a944dada4fda as ::core::ffi::c_ulong,
    0xfa25b0a258587d58 as ::core::ffi::c_ulong,
    0x6ca8fcfc9c903c9 as ::core::ffi::c_long as uint64_t,
    0x558d527c2929a429 as ::core::ffi::c_long as uint64_t,
    0x5022145a0a0a280a as ::core::ffi::c_long as uint64_t,
    0xe14f7f50b1b1feb1 as ::core::ffi::c_ulong,
    0x691a5dc9a0a0baa0 as ::core::ffi::c_long as uint64_t,
    0x7fdad6146b6bb16b as ::core::ffi::c_long as uint64_t,
    0x5cab17d985852e85 as ::core::ffi::c_long as uint64_t,
    0x8173673cbdbdcebd as ::core::ffi::c_ulong,
    0xd234ba8f5d5d695d as ::core::ffi::c_ulong,
    0x8050209010104010 as ::core::ffi::c_ulong,
    0xf303f507f4f4f7f4 as ::core::ffi::c_ulong,
    0x16c08bddcbcb0bcb as ::core::ffi::c_long as uint64_t,
    0xedc67cd33e3ef83e as ::core::ffi::c_ulong,
    0x28110a2d05051405 as ::core::ffi::c_long as uint64_t,
    0x1fe6ce7867678167 as ::core::ffi::c_long as uint64_t,
    0x7353d597e4e4b7e4 as ::core::ffi::c_long as uint64_t,
    0x25bb4e0227279c27 as ::core::ffi::c_long as uint64_t,
    0x3258827341411941 as ::core::ffi::c_long as uint64_t,
    0x2c9d0ba78b8b168b as ::core::ffi::c_long as uint64_t,
    0x510153f6a7a7a6a7 as ::core::ffi::c_long as uint64_t,
    0xcf94fab27d7de97d as ::core::ffi::c_ulong,
    0xdcfb374995956e95 as ::core::ffi::c_ulong,
    0x8e9fad56d8d847d8 as ::core::ffi::c_ulong,
    0x8b30eb70fbfbcbfb as ::core::ffi::c_ulong,
    0x2371c1cdeeee9fee as ::core::ffi::c_long as uint64_t,
    0xc791f8bb7c7ced7c as ::core::ffi::c_ulong,
    0x17e3cc7166668566 as ::core::ffi::c_long as uint64_t,
    0xa68ea77bdddd53dd as ::core::ffi::c_ulong,
    0xb84b2eaf17175c17 as ::core::ffi::c_ulong,
    0x2468e4547470147 as ::core::ffi::c_long as uint64_t,
    0x84dc211a9e9e429e as ::core::ffi::c_ulong,
    0x1ec589d4caca0fca as ::core::ffi::c_long as uint64_t,
    0x75995a582d2db42d as ::core::ffi::c_long as uint64_t,
    0x9179632ebfbfc6bf as ::core::ffi::c_ulong,
    0x381b0e3f07071c07 as ::core::ffi::c_long as uint64_t,
    0x12347acadad8ead as ::core::ffi::c_long as uint64_t,
    0xea2fb4b05a5a755a as ::core::ffi::c_ulong,
    0x6cb51bef83833683 as ::core::ffi::c_long as uint64_t,
    0x85ff66b63333cc33 as ::core::ffi::c_ulong,
    0x3ff2c65c63639163 as ::core::ffi::c_long as uint64_t,
    0x100a041202020802 as ::core::ffi::c_long as uint64_t,
    0x39384993aaaa92aa as ::core::ffi::c_long as uint64_t,
    0xafa8e2de7171d971 as ::core::ffi::c_ulong,
    0xecf8dc6c8c807c8 as ::core::ffi::c_long as uint64_t,
    0xc87d32d119196419 as ::core::ffi::c_ulong,
    0x7270923b49493949 as ::core::ffi::c_long as uint64_t,
    0x869aaf5fd9d943d9 as ::core::ffi::c_ulong,
    0xc31df931f2f2eff2 as ::core::ffi::c_ulong,
    0x4b48dba8e3e3abe3 as ::core::ffi::c_long as uint64_t,
    0xe22ab6b95b5b715b as ::core::ffi::c_ulong,
    0x34920dbc88881a88 as ::core::ffi::c_long as uint64_t,
    0xa4c8293e9a9a529a as ::core::ffi::c_ulong,
    0x2dbe4c0b26269826 as ::core::ffi::c_long as uint64_t,
    0x8dfa64bf3232c832 as ::core::ffi::c_ulong,
    0xe94a7d59b0b0fab0 as ::core::ffi::c_ulong,
    0x1b6acff2e9e983e9 as ::core::ffi::c_long as uint64_t,
    0x78331e770f0f3c0f as ::core::ffi::c_long as uint64_t,
    0xe6a6b733d5d573d5 as ::core::ffi::c_ulong,
    0x74ba1df480803a80 as ::core::ffi::c_long as uint64_t,
    0x997c6127bebec2be as ::core::ffi::c_ulong,
    0x26de87ebcdcd13cd as ::core::ffi::c_long as uint64_t,
    0xbde468893434d034 as ::core::ffi::c_ulong,
    0x7a75903248483d48 as ::core::ffi::c_long as uint64_t,
    0xab24e354ffffdbff as ::core::ffi::c_ulong,
    0xf78ff48d7a7af57a as ::core::ffi::c_ulong,
    0xf4ea3d6490907a90 as ::core::ffi::c_ulong,
    0xc23ebe9d5f5f615f as ::core::ffi::c_ulong,
    0x1da0403d20208020 as ::core::ffi::c_long as uint64_t,
    0x67d5d00f6868bd68 as ::core::ffi::c_long as uint64_t,
    0xd07234ca1a1a681a as ::core::ffi::c_ulong,
    0x192c41b7aeae82ae as ::core::ffi::c_long as uint64_t,
    0xc95e757db4b4eab4 as ::core::ffi::c_ulong,
    0x9a19a8ce54544d54 as ::core::ffi::c_ulong,
    0xece53b7f93937693 as ::core::ffi::c_ulong,
    0xdaa442f22228822 as ::core::ffi::c_long as uint64_t,
    0x7e9c86364648d64 as ::core::ffi::c_long as uint64_t,
    0xdb12ff2af1f1e3f1 as ::core::ffi::c_ulong,
    0xbfa2e6cc7373d173 as ::core::ffi::c_ulong,
    0x905a248212124812 as ::core::ffi::c_ulong,
    0x3a5d807a40401d40 as ::core::ffi::c_long as uint64_t,
    0x4028104808082008 as ::core::ffi::c_long as uint64_t,
    0x56e89b95c3c32bc3 as ::core::ffi::c_long as uint64_t,
    0x337bc5dfecec97ec as ::core::ffi::c_long as uint64_t,
    0x9690ab4ddbdb4bdb as ::core::ffi::c_ulong,
    0x611f5fc0a1a1bea1 as ::core::ffi::c_long as uint64_t,
    0x1c8307918d8d0e8d as ::core::ffi::c_long as uint64_t,
    0xf5c97ac83d3df43d as ::core::ffi::c_ulong,
    0xccf1335b97976697 as ::core::ffi::c_ulong,
    0 as ::core::ffi::c_long as uint64_t,
    0x36d483f9cfcf1bcf as ::core::ffi::c_long as uint64_t,
    0x4587566e2b2bac2b as ::core::ffi::c_long as uint64_t,
    0x97b3ece17676c576 as ::core::ffi::c_ulong,
    0x64b019e682823282 as ::core::ffi::c_long as uint64_t,
    0xfea9b128d6d67fd6 as ::core::ffi::c_ulong,
    0xd87736c31b1b6c1b as ::core::ffi::c_ulong,
    0xc15b7774b5b5eeb5 as ::core::ffi::c_ulong,
    0x112943beafaf86af as ::core::ffi::c_long as uint64_t,
    0x77dfd41d6a6ab56a as ::core::ffi::c_long as uint64_t,
    0xba0da0ea50505d50 as ::core::ffi::c_ulong,
    0x124c8a5745450945 as ::core::ffi::c_long as uint64_t,
    0xcb18fb38f3f3ebf3 as ::core::ffi::c_ulong,
    0x9df060ad3030c030 as ::core::ffi::c_ulong,
    0x2b74c3c4efef9bef as ::core::ffi::c_long as uint64_t,
    0xe5c37eda3f3ffc3f as ::core::ffi::c_ulong,
    0x921caac755554955 as ::core::ffi::c_ulong,
    0x791059dba2a2b2a2 as ::core::ffi::c_long as uint64_t,
    0x365c9e9eaea8fea as ::core::ffi::c_long as uint64_t,
    0xfecca6a65658965 as ::core::ffi::c_long as uint64_t,
    0xb9686903babad2ba as ::core::ffi::c_ulong,
    0x65935e4a2f2fbc2f as ::core::ffi::c_long as uint64_t,
    0x4ee79d8ec0c027c0 as ::core::ffi::c_long as uint64_t,
    0xbe81a160dede5fde as ::core::ffi::c_ulong,
    0xe06c38fc1c1c701c as ::core::ffi::c_ulong,
    0xbb2ee746fdfdd3fd as ::core::ffi::c_ulong,
    0x52649a1f4d4d294d as ::core::ffi::c_long as uint64_t,
    0xe4e0397692927292 as ::core::ffi::c_ulong,
    0x8fbceafa7575c975 as ::core::ffi::c_ulong,
    0x301e0c3606061806 as ::core::ffi::c_long as uint64_t,
    0x249809ae8a8a128a as ::core::ffi::c_long as uint64_t,
    0xf940794bb2b2f2b2 as ::core::ffi::c_ulong,
    0x6359d185e6e6bfe6 as ::core::ffi::c_long as uint64_t,
    0x70361c7e0e0e380e as ::core::ffi::c_long as uint64_t,
    0xf8633ee71f1f7c1f as ::core::ffi::c_ulong,
    0x37f7c45562629562 as ::core::ffi::c_long as uint64_t,
    0xeea3b53ad4d477d4 as ::core::ffi::c_ulong,
    0x29324d81a8a89aa8 as ::core::ffi::c_long as uint64_t,
    0xc4f4315296966296 as ::core::ffi::c_ulong,
    0x9b3aef62f9f9c3f9 as ::core::ffi::c_ulong,
    0x66f697a3c5c533c5 as ::core::ffi::c_long as uint64_t,
    0x35b14a1025259425 as ::core::ffi::c_long as uint64_t,
    0xf220b2ab59597959 as ::core::ffi::c_ulong,
    0x54ae15d084842a84 as ::core::ffi::c_long as uint64_t,
    0xb7a7e4c57272d572 as ::core::ffi::c_ulong,
    0xd5dd72ec3939e439 as ::core::ffi::c_ulong,
    0x5a6198164c4c2d4c as ::core::ffi::c_long as uint64_t,
    0xca3bbc945e5e655e as ::core::ffi::c_ulong,
    0xe785f09f7878fd78 as ::core::ffi::c_ulong,
    0xddd870e53838e038 as ::core::ffi::c_ulong,
    0x148605988c8c0a8c as ::core::ffi::c_long as uint64_t,
    0xc6b2bf17d1d163d1 as ::core::ffi::c_ulong,
    0x410b57e4a5a5aea5 as ::core::ffi::c_long as uint64_t,
    0x434dd9a1e2e2afe2 as ::core::ffi::c_long as uint64_t,
    0x2ff8c24e61619961 as ::core::ffi::c_long as uint64_t,
    0xf1457b42b3b3f6b3 as ::core::ffi::c_ulong,
    0x15a5423421218421 as ::core::ffi::c_long as uint64_t,
    0x94d625089c9c4a9c as ::core::ffi::c_ulong,
    0xf0663cee1e1e781e as ::core::ffi::c_ulong,
    0x2252866143431143 as ::core::ffi::c_long as uint64_t,
    0x76fc93b1c7c73bc7 as ::core::ffi::c_long as uint64_t,
    0xb32be54ffcfcd7fc as ::core::ffi::c_ulong,
    0x2014082404041004 as ::core::ffi::c_long as uint64_t,
    0xb208a2e351515951 as ::core::ffi::c_ulong,
    0xbcc72f2599995e99 as ::core::ffi::c_ulong,
    0x4fc4da226d6da96d as ::core::ffi::c_long as uint64_t,
    0x68391a650d0d340d as ::core::ffi::c_long as uint64_t,
    0x8335e979fafacffa as ::core::ffi::c_ulong,
    0xb684a369dfdf5bdf as ::core::ffi::c_ulong,
    0xd79bfca97e7ee57e as ::core::ffi::c_ulong,
    0x3db4481924249024 as ::core::ffi::c_long as uint64_t,
    0xc5d776fe3b3bec3b as ::core::ffi::c_ulong,
    0x313d4b9aabab96ab as ::core::ffi::c_long as uint64_t,
    0x3ed181f0cece1fce as ::core::ffi::c_long as uint64_t,
    0x8855229911114411 as ::core::ffi::c_ulong,
    0xc8903838f8f068f as ::core::ffi::c_long as uint64_t,
    0x4a6b9c044e4e254e as ::core::ffi::c_long as uint64_t,
    0xd1517366b7b7e6b7 as ::core::ffi::c_ulong,
    0xb60cbe0ebeb8beb as ::core::ffi::c_long as uint64_t,
    0xfdcc78c13c3cf03c as ::core::ffi::c_ulong,
    0x7cbf1ffd81813e81 as ::core::ffi::c_long as uint64_t,
    0xd4fe354094946a94 as ::core::ffi::c_ulong,
    0xeb0cf31cf7f7fbf7 as ::core::ffi::c_ulong,
    0xa1676f18b9b9deb9 as ::core::ffi::c_ulong,
    0x985f268b13134c13 as ::core::ffi::c_ulong,
    0x7d9c58512c2cb02c as ::core::ffi::c_long as uint64_t,
    0xd6b8bb05d3d36bd3 as ::core::ffi::c_ulong,
    0x6b5cd38ce7e7bbe7 as ::core::ffi::c_long as uint64_t,
    0x57cbdc396e6ea56e as ::core::ffi::c_long as uint64_t,
    0x6ef395aac4c437c4 as ::core::ffi::c_long as uint64_t,
    0x180f061b03030c03 as ::core::ffi::c_long as uint64_t,
    0x8a13acdc56564556 as ::core::ffi::c_ulong,
    0x1a49885e44440d44 as ::core::ffi::c_long as uint64_t,
    0xdf9efea07f7fe17f as ::core::ffi::c_ulong,
    0x21374f88a9a99ea9 as ::core::ffi::c_long as uint64_t,
    0x4d8254672a2aa82a as ::core::ffi::c_long as uint64_t,
    0xb16d6b0abbbbd6bb as ::core::ffi::c_ulong,
    0x46e29f87c1c123c1 as ::core::ffi::c_long as uint64_t,
    0xa202a6f153535153 as ::core::ffi::c_ulong,
    0xae8ba572dcdc57dc as ::core::ffi::c_ulong,
    0x582716530b0b2c0b as ::core::ffi::c_long as uint64_t,
    0x9cd327019d9d4e9d as ::core::ffi::c_ulong,
    0x47c1d82b6c6cad6c as ::core::ffi::c_long as uint64_t,
    0x95f562a43131c431 as ::core::ffi::c_ulong,
    0x87b9e8f37474cd74 as ::core::ffi::c_ulong,
    0xe309f115f6f6fff6 as ::core::ffi::c_ulong,
    0xa438c4c46460546 as ::core::ffi::c_long as uint64_t,
    0x92645a5acac8aac as ::core::ffi::c_long as uint64_t,
    0x3c970fb589891e89 as ::core::ffi::c_long as uint64_t,
    0xa04428b414145014 as ::core::ffi::c_ulong,
    0x5b42dfbae1e1a3e1 as ::core::ffi::c_long as uint64_t,
    0xb04e2ca616165816 as ::core::ffi::c_ulong,
    0xcdd274f73a3ae83a as ::core::ffi::c_ulong,
    0x6fd0d2066969b969 as ::core::ffi::c_long as uint64_t,
    0x482d124109092409 as ::core::ffi::c_long as uint64_t,
    0xa7ade0d77070dd70 as ::core::ffi::c_ulong,
    0xd954716fb6b6e2b6 as ::core::ffi::c_ulong,
    0xceb7bd1ed0d067d0 as ::core::ffi::c_ulong,
    0x3b7ec7d6eded93ed as ::core::ffi::c_long as uint64_t,
    0x2edb85e2cccc17cc as ::core::ffi::c_long as uint64_t,
    0x2a57846842421542 as ::core::ffi::c_long as uint64_t,
    0xb4c22d2c98985a98 as ::core::ffi::c_ulong,
    0x490e55eda4a4aaa4 as ::core::ffi::c_long as uint64_t,
    0x5d8850752828a028 as ::core::ffi::c_long as uint64_t,
    0xda31b8865c5c6d5c as ::core::ffi::c_ulong,
    0x933fed6bf8f8c7f8 as ::core::ffi::c_ulong,
    0x44a411c286862286 as ::core::ffi::c_long as uint64_t,
];
static mut C5: [uint64_t; 256] = [
    0x18c07830d8181860 as ::core::ffi::c_long as uint64_t,
    0x2305af462623238c as ::core::ffi::c_long as uint64_t,
    0xc67ef991b8c6c63f as ::core::ffi::c_ulong,
    0xe8136fcdfbe8e887 as ::core::ffi::c_ulong,
    0x874ca113cb878726 as ::core::ffi::c_ulong,
    0xb8a9626d11b8b8da as ::core::ffi::c_ulong,
    0x108050209010104 as ::core::ffi::c_long as uint64_t,
    0x4f426e9e0d4f4f21 as ::core::ffi::c_long as uint64_t,
    0x36adee6c9b3636d8 as ::core::ffi::c_long as uint64_t,
    0xa6590451ffa6a6a2 as ::core::ffi::c_ulong,
    0xd2debdb90cd2d26f as ::core::ffi::c_ulong,
    0xf5fb06f70ef5f5f3 as ::core::ffi::c_ulong,
    0x79ef80f2967979f9 as ::core::ffi::c_long as uint64_t,
    0x6f5fcede306f6fa1 as ::core::ffi::c_long as uint64_t,
    0x91fcef3f6d91917e as ::core::ffi::c_ulong,
    0x52aa07a4f8525255 as ::core::ffi::c_long as uint64_t,
    0x6027fdc04760609d as ::core::ffi::c_long as uint64_t,
    0xbc89766535bcbcca as ::core::ffi::c_ulong,
    0x9baccd2b379b9b56 as ::core::ffi::c_ulong,
    0x8e048c018a8e8e02 as ::core::ffi::c_ulong,
    0xa371155bd2a3a3b6 as ::core::ffi::c_ulong,
    0xc603c186c0c0c30 as ::core::ffi::c_long as uint64_t,
    0x7bff8af6847b7bf1 as ::core::ffi::c_long as uint64_t,
    0x35b5e16a803535d4 as ::core::ffi::c_long as uint64_t,
    0x1de8693af51d1d74 as ::core::ffi::c_long as uint64_t,
    0xe05347ddb3e0e0a7 as ::core::ffi::c_ulong,
    0xd7f6acb321d7d77b as ::core::ffi::c_ulong,
    0xc25eed999cc2c22f as ::core::ffi::c_ulong,
    0x2e6d965c432e2eb8 as ::core::ffi::c_long as uint64_t,
    0x4b627a96294b4b31 as ::core::ffi::c_long as uint64_t,
    0xfea321e15dfefedf as ::core::ffi::c_ulong,
    0x578216aed5575741 as ::core::ffi::c_long as uint64_t,
    0x15a8412abd151554 as ::core::ffi::c_long as uint64_t,
    0x779fb6eee87777c1 as ::core::ffi::c_long as uint64_t,
    0x37a5eb6e923737dc as ::core::ffi::c_long as uint64_t,
    0xe57b56d79ee5e5b3 as ::core::ffi::c_ulong,
    0x9f8cd923139f9f46 as ::core::ffi::c_ulong,
    0xf0d317fd23f0f0e7 as ::core::ffi::c_ulong,
    0x4a6a7f94204a4a35 as ::core::ffi::c_long as uint64_t,
    0xda9e95a944dada4f as ::core::ffi::c_ulong,
    0x58fa25b0a258587d as ::core::ffi::c_long as uint64_t,
    0xc906ca8fcfc9c903 as ::core::ffi::c_ulong,
    0x29558d527c2929a4 as ::core::ffi::c_long as uint64_t,
    0xa5022145a0a0a28 as ::core::ffi::c_long as uint64_t,
    0xb1e14f7f50b1b1fe as ::core::ffi::c_ulong,
    0xa0691a5dc9a0a0ba as ::core::ffi::c_ulong,
    0x6b7fdad6146b6bb1 as ::core::ffi::c_long as uint64_t,
    0x855cab17d985852e as ::core::ffi::c_ulong,
    0xbd8173673cbdbdce as ::core::ffi::c_ulong,
    0x5dd234ba8f5d5d69 as ::core::ffi::c_long as uint64_t,
    0x1080502090101040 as ::core::ffi::c_long as uint64_t,
    0xf4f303f507f4f4f7 as ::core::ffi::c_ulong,
    0xcb16c08bddcbcb0b as ::core::ffi::c_ulong,
    0x3eedc67cd33e3ef8 as ::core::ffi::c_long as uint64_t,
    0x528110a2d050514 as ::core::ffi::c_long as uint64_t,
    0x671fe6ce78676781 as ::core::ffi::c_long as uint64_t,
    0xe47353d597e4e4b7 as ::core::ffi::c_ulong,
    0x2725bb4e0227279c as ::core::ffi::c_long as uint64_t,
    0x4132588273414119 as ::core::ffi::c_long as uint64_t,
    0x8b2c9d0ba78b8b16 as ::core::ffi::c_ulong,
    0xa7510153f6a7a7a6 as ::core::ffi::c_ulong,
    0x7dcf94fab27d7de9 as ::core::ffi::c_long as uint64_t,
    0x95dcfb374995956e as ::core::ffi::c_ulong,
    0xd88e9fad56d8d847 as ::core::ffi::c_ulong,
    0xfb8b30eb70fbfbcb as ::core::ffi::c_ulong,
    0xee2371c1cdeeee9f as ::core::ffi::c_ulong,
    0x7cc791f8bb7c7ced as ::core::ffi::c_long as uint64_t,
    0x6617e3cc71666685 as ::core::ffi::c_long as uint64_t,
    0xdda68ea77bdddd53 as ::core::ffi::c_ulong,
    0x17b84b2eaf17175c as ::core::ffi::c_long as uint64_t,
    0x4702468e45474701 as ::core::ffi::c_long as uint64_t,
    0x9e84dc211a9e9e42 as ::core::ffi::c_ulong,
    0xca1ec589d4caca0f as ::core::ffi::c_ulong,
    0x2d75995a582d2db4 as ::core::ffi::c_long as uint64_t,
    0xbf9179632ebfbfc6 as ::core::ffi::c_ulong,
    0x7381b0e3f07071c as ::core::ffi::c_long as uint64_t,
    0xad012347acadad8e as ::core::ffi::c_ulong,
    0x5aea2fb4b05a5a75 as ::core::ffi::c_long as uint64_t,
    0x836cb51bef838336 as ::core::ffi::c_ulong,
    0x3385ff66b63333cc as ::core::ffi::c_long as uint64_t,
    0x633ff2c65c636391 as ::core::ffi::c_long as uint64_t,
    0x2100a0412020208 as ::core::ffi::c_long as uint64_t,
    0xaa39384993aaaa92 as ::core::ffi::c_ulong,
    0x71afa8e2de7171d9 as ::core::ffi::c_long as uint64_t,
    0xc80ecf8dc6c8c807 as ::core::ffi::c_ulong,
    0x19c87d32d1191964 as ::core::ffi::c_long as uint64_t,
    0x497270923b494939 as ::core::ffi::c_long as uint64_t,
    0xd9869aaf5fd9d943 as ::core::ffi::c_ulong,
    0xf2c31df931f2f2ef as ::core::ffi::c_ulong,
    0xe34b48dba8e3e3ab as ::core::ffi::c_ulong,
    0x5be22ab6b95b5b71 as ::core::ffi::c_long as uint64_t,
    0x8834920dbc88881a as ::core::ffi::c_ulong,
    0x9aa4c8293e9a9a52 as ::core::ffi::c_ulong,
    0x262dbe4c0b262698 as ::core::ffi::c_long as uint64_t,
    0x328dfa64bf3232c8 as ::core::ffi::c_long as uint64_t,
    0xb0e94a7d59b0b0fa as ::core::ffi::c_ulong,
    0xe91b6acff2e9e983 as ::core::ffi::c_ulong,
    0xf78331e770f0f3c as ::core::ffi::c_long as uint64_t,
    0xd5e6a6b733d5d573 as ::core::ffi::c_ulong,
    0x8074ba1df480803a as ::core::ffi::c_ulong,
    0xbe997c6127bebec2 as ::core::ffi::c_ulong,
    0xcd26de87ebcdcd13 as ::core::ffi::c_ulong,
    0x34bde468893434d0 as ::core::ffi::c_long as uint64_t,
    0x487a75903248483d as ::core::ffi::c_long as uint64_t,
    0xffab24e354ffffdb as ::core::ffi::c_ulong,
    0x7af78ff48d7a7af5 as ::core::ffi::c_long as uint64_t,
    0x90f4ea3d6490907a as ::core::ffi::c_ulong,
    0x5fc23ebe9d5f5f61 as ::core::ffi::c_long as uint64_t,
    0x201da0403d202080 as ::core::ffi::c_long as uint64_t,
    0x6867d5d00f6868bd as ::core::ffi::c_long as uint64_t,
    0x1ad07234ca1a1a68 as ::core::ffi::c_long as uint64_t,
    0xae192c41b7aeae82 as ::core::ffi::c_ulong,
    0xb4c95e757db4b4ea as ::core::ffi::c_ulong,
    0x549a19a8ce54544d as ::core::ffi::c_long as uint64_t,
    0x93ece53b7f939376 as ::core::ffi::c_ulong,
    0x220daa442f222288 as ::core::ffi::c_long as uint64_t,
    0x6407e9c86364648d as ::core::ffi::c_long as uint64_t,
    0xf1db12ff2af1f1e3 as ::core::ffi::c_ulong,
    0x73bfa2e6cc7373d1 as ::core::ffi::c_long as uint64_t,
    0x12905a2482121248 as ::core::ffi::c_long as uint64_t,
    0x403a5d807a40401d as ::core::ffi::c_long as uint64_t,
    0x840281048080820 as ::core::ffi::c_long as uint64_t,
    0xc356e89b95c3c32b as ::core::ffi::c_ulong,
    0xec337bc5dfecec97 as ::core::ffi::c_ulong,
    0xdb9690ab4ddbdb4b as ::core::ffi::c_ulong,
    0xa1611f5fc0a1a1be as ::core::ffi::c_ulong,
    0x8d1c8307918d8d0e as ::core::ffi::c_ulong,
    0x3df5c97ac83d3df4 as ::core::ffi::c_long as uint64_t,
    0x97ccf1335b979766 as ::core::ffi::c_ulong,
    0 as ::core::ffi::c_long as uint64_t,
    0xcf36d483f9cfcf1b as ::core::ffi::c_ulong,
    0x2b4587566e2b2bac as ::core::ffi::c_long as uint64_t,
    0x7697b3ece17676c5 as ::core::ffi::c_long as uint64_t,
    0x8264b019e6828232 as ::core::ffi::c_ulong,
    0xd6fea9b128d6d67f as ::core::ffi::c_ulong,
    0x1bd87736c31b1b6c as ::core::ffi::c_long as uint64_t,
    0xb5c15b7774b5b5ee as ::core::ffi::c_ulong,
    0xaf112943beafaf86 as ::core::ffi::c_ulong,
    0x6a77dfd41d6a6ab5 as ::core::ffi::c_long as uint64_t,
    0x50ba0da0ea50505d as ::core::ffi::c_long as uint64_t,
    0x45124c8a57454509 as ::core::ffi::c_long as uint64_t,
    0xf3cb18fb38f3f3eb as ::core::ffi::c_ulong,
    0x309df060ad3030c0 as ::core::ffi::c_long as uint64_t,
    0xef2b74c3c4efef9b as ::core::ffi::c_ulong,
    0x3fe5c37eda3f3ffc as ::core::ffi::c_long as uint64_t,
    0x55921caac7555549 as ::core::ffi::c_long as uint64_t,
    0xa2791059dba2a2b2 as ::core::ffi::c_ulong,
    0xea0365c9e9eaea8f as ::core::ffi::c_ulong,
    0x650fecca6a656589 as ::core::ffi::c_long as uint64_t,
    0xbab9686903babad2 as ::core::ffi::c_ulong,
    0x2f65935e4a2f2fbc as ::core::ffi::c_long as uint64_t,
    0xc04ee79d8ec0c027 as ::core::ffi::c_ulong,
    0xdebe81a160dede5f as ::core::ffi::c_ulong,
    0x1ce06c38fc1c1c70 as ::core::ffi::c_long as uint64_t,
    0xfdbb2ee746fdfdd3 as ::core::ffi::c_ulong,
    0x4d52649a1f4d4d29 as ::core::ffi::c_long as uint64_t,
    0x92e4e03976929272 as ::core::ffi::c_ulong,
    0x758fbceafa7575c9 as ::core::ffi::c_long as uint64_t,
    0x6301e0c36060618 as ::core::ffi::c_long as uint64_t,
    0x8a249809ae8a8a12 as ::core::ffi::c_ulong,
    0xb2f940794bb2b2f2 as ::core::ffi::c_ulong,
    0xe66359d185e6e6bf as ::core::ffi::c_ulong,
    0xe70361c7e0e0e38 as ::core::ffi::c_long as uint64_t,
    0x1ff8633ee71f1f7c as ::core::ffi::c_long as uint64_t,
    0x6237f7c455626295 as ::core::ffi::c_long as uint64_t,
    0xd4eea3b53ad4d477 as ::core::ffi::c_ulong,
    0xa829324d81a8a89a as ::core::ffi::c_ulong,
    0x96c4f43152969662 as ::core::ffi::c_ulong,
    0xf99b3aef62f9f9c3 as ::core::ffi::c_ulong,
    0xc566f697a3c5c533 as ::core::ffi::c_ulong,
    0x2535b14a10252594 as ::core::ffi::c_long as uint64_t,
    0x59f220b2ab595979 as ::core::ffi::c_long as uint64_t,
    0x8454ae15d084842a as ::core::ffi::c_ulong,
    0x72b7a7e4c57272d5 as ::core::ffi::c_long as uint64_t,
    0x39d5dd72ec3939e4 as ::core::ffi::c_long as uint64_t,
    0x4c5a6198164c4c2d as ::core::ffi::c_long as uint64_t,
    0x5eca3bbc945e5e65 as ::core::ffi::c_long as uint64_t,
    0x78e785f09f7878fd as ::core::ffi::c_long as uint64_t,
    0x38ddd870e53838e0 as ::core::ffi::c_long as uint64_t,
    0x8c148605988c8c0a as ::core::ffi::c_ulong,
    0xd1c6b2bf17d1d163 as ::core::ffi::c_ulong,
    0xa5410b57e4a5a5ae as ::core::ffi::c_ulong,
    0xe2434dd9a1e2e2af as ::core::ffi::c_ulong,
    0x612ff8c24e616199 as ::core::ffi::c_long as uint64_t,
    0xb3f1457b42b3b3f6 as ::core::ffi::c_ulong,
    0x2115a54234212184 as ::core::ffi::c_long as uint64_t,
    0x9c94d625089c9c4a as ::core::ffi::c_ulong,
    0x1ef0663cee1e1e78 as ::core::ffi::c_long as uint64_t,
    0x4322528661434311 as ::core::ffi::c_long as uint64_t,
    0xc776fc93b1c7c73b as ::core::ffi::c_ulong,
    0xfcb32be54ffcfcd7 as ::core::ffi::c_ulong,
    0x420140824040410 as ::core::ffi::c_long as uint64_t,
    0x51b208a2e3515159 as ::core::ffi::c_long as uint64_t,
    0x99bcc72f2599995e as ::core::ffi::c_ulong,
    0x6d4fc4da226d6da9 as ::core::ffi::c_long as uint64_t,
    0xd68391a650d0d34 as ::core::ffi::c_long as uint64_t,
    0xfa8335e979fafacf as ::core::ffi::c_ulong,
    0xdfb684a369dfdf5b as ::core::ffi::c_ulong,
    0x7ed79bfca97e7ee5 as ::core::ffi::c_long as uint64_t,
    0x243db44819242490 as ::core::ffi::c_long as uint64_t,
    0x3bc5d776fe3b3bec as ::core::ffi::c_long as uint64_t,
    0xab313d4b9aabab96 as ::core::ffi::c_ulong,
    0xce3ed181f0cece1f as ::core::ffi::c_ulong,
    0x1188552299111144 as ::core::ffi::c_long as uint64_t,
    0x8f0c8903838f8f06 as ::core::ffi::c_ulong,
    0x4e4a6b9c044e4e25 as ::core::ffi::c_long as uint64_t,
    0xb7d1517366b7b7e6 as ::core::ffi::c_ulong,
    0xeb0b60cbe0ebeb8b as ::core::ffi::c_ulong,
    0x3cfdcc78c13c3cf0 as ::core::ffi::c_long as uint64_t,
    0x817cbf1ffd81813e as ::core::ffi::c_ulong,
    0x94d4fe354094946a as ::core::ffi::c_ulong,
    0xf7eb0cf31cf7f7fb as ::core::ffi::c_ulong,
    0xb9a1676f18b9b9de as ::core::ffi::c_ulong,
    0x13985f268b13134c as ::core::ffi::c_long as uint64_t,
    0x2c7d9c58512c2cb0 as ::core::ffi::c_long as uint64_t,
    0xd3d6b8bb05d3d36b as ::core::ffi::c_ulong,
    0xe76b5cd38ce7e7bb as ::core::ffi::c_ulong,
    0x6e57cbdc396e6ea5 as ::core::ffi::c_long as uint64_t,
    0xc46ef395aac4c437 as ::core::ffi::c_ulong,
    0x3180f061b03030c as ::core::ffi::c_long as uint64_t,
    0x568a13acdc565645 as ::core::ffi::c_long as uint64_t,
    0x441a49885e44440d as ::core::ffi::c_long as uint64_t,
    0x7fdf9efea07f7fe1 as ::core::ffi::c_long as uint64_t,
    0xa921374f88a9a99e as ::core::ffi::c_ulong,
    0x2a4d8254672a2aa8 as ::core::ffi::c_long as uint64_t,
    0xbbb16d6b0abbbbd6 as ::core::ffi::c_ulong,
    0xc146e29f87c1c123 as ::core::ffi::c_ulong,
    0x53a202a6f1535351 as ::core::ffi::c_long as uint64_t,
    0xdcae8ba572dcdc57 as ::core::ffi::c_ulong,
    0xb582716530b0b2c as ::core::ffi::c_long as uint64_t,
    0x9d9cd327019d9d4e as ::core::ffi::c_ulong,
    0x6c47c1d82b6c6cad as ::core::ffi::c_long as uint64_t,
    0x3195f562a43131c4 as ::core::ffi::c_long as uint64_t,
    0x7487b9e8f37474cd as ::core::ffi::c_long as uint64_t,
    0xf6e309f115f6f6ff as ::core::ffi::c_ulong,
    0x460a438c4c464605 as ::core::ffi::c_long as uint64_t,
    0xac092645a5acac8a as ::core::ffi::c_ulong,
    0x893c970fb589891e as ::core::ffi::c_ulong,
    0x14a04428b4141450 as ::core::ffi::c_long as uint64_t,
    0xe15b42dfbae1e1a3 as ::core::ffi::c_ulong,
    0x16b04e2ca6161658 as ::core::ffi::c_long as uint64_t,
    0x3acdd274f73a3ae8 as ::core::ffi::c_long as uint64_t,
    0x696fd0d2066969b9 as ::core::ffi::c_long as uint64_t,
    0x9482d1241090924 as ::core::ffi::c_long as uint64_t,
    0x70a7ade0d77070dd as ::core::ffi::c_long as uint64_t,
    0xb6d954716fb6b6e2 as ::core::ffi::c_ulong,
    0xd0ceb7bd1ed0d067 as ::core::ffi::c_ulong,
    0xed3b7ec7d6eded93 as ::core::ffi::c_ulong,
    0xcc2edb85e2cccc17 as ::core::ffi::c_ulong,
    0x422a578468424215 as ::core::ffi::c_long as uint64_t,
    0x98b4c22d2c98985a as ::core::ffi::c_ulong,
    0xa4490e55eda4a4aa as ::core::ffi::c_ulong,
    0x285d8850752828a0 as ::core::ffi::c_long as uint64_t,
    0x5cda31b8865c5c6d as ::core::ffi::c_long as uint64_t,
    0xf8933fed6bf8f8c7 as ::core::ffi::c_ulong,
    0x8644a411c2868622 as ::core::ffi::c_ulong,
];
static mut C6: [uint64_t; 256] = [
    0x6018c07830d81818 as ::core::ffi::c_long as uint64_t,
    0x8c2305af46262323 as ::core::ffi::c_ulong,
    0x3fc67ef991b8c6c6 as ::core::ffi::c_long as uint64_t,
    0x87e8136fcdfbe8e8 as ::core::ffi::c_ulong,
    0x26874ca113cb8787 as ::core::ffi::c_long as uint64_t,
    0xdab8a9626d11b8b8 as ::core::ffi::c_ulong,
    0x401080502090101 as ::core::ffi::c_long as uint64_t,
    0x214f426e9e0d4f4f as ::core::ffi::c_long as uint64_t,
    0xd836adee6c9b3636 as ::core::ffi::c_ulong,
    0xa2a6590451ffa6a6 as ::core::ffi::c_ulong,
    0x6fd2debdb90cd2d2 as ::core::ffi::c_long as uint64_t,
    0xf3f5fb06f70ef5f5 as ::core::ffi::c_ulong,
    0xf979ef80f2967979 as ::core::ffi::c_ulong,
    0xa16f5fcede306f6f as ::core::ffi::c_ulong,
    0x7e91fcef3f6d9191 as ::core::ffi::c_long as uint64_t,
    0x5552aa07a4f85252 as ::core::ffi::c_long as uint64_t,
    0x9d6027fdc0476060 as ::core::ffi::c_ulong,
    0xcabc89766535bcbc as ::core::ffi::c_ulong,
    0x569baccd2b379b9b as ::core::ffi::c_long as uint64_t,
    0x28e048c018a8e8e as ::core::ffi::c_long as uint64_t,
    0xb6a371155bd2a3a3 as ::core::ffi::c_ulong,
    0x300c603c186c0c0c as ::core::ffi::c_long as uint64_t,
    0xf17bff8af6847b7b as ::core::ffi::c_ulong,
    0xd435b5e16a803535 as ::core::ffi::c_ulong,
    0x741de8693af51d1d as ::core::ffi::c_long as uint64_t,
    0xa7e05347ddb3e0e0 as ::core::ffi::c_ulong,
    0x7bd7f6acb321d7d7 as ::core::ffi::c_long as uint64_t,
    0x2fc25eed999cc2c2 as ::core::ffi::c_long as uint64_t,
    0xb82e6d965c432e2e as ::core::ffi::c_ulong,
    0x314b627a96294b4b as ::core::ffi::c_long as uint64_t,
    0xdffea321e15dfefe as ::core::ffi::c_ulong,
    0x41578216aed55757 as ::core::ffi::c_long as uint64_t,
    0x5415a8412abd1515 as ::core::ffi::c_long as uint64_t,
    0xc1779fb6eee87777 as ::core::ffi::c_ulong,
    0xdc37a5eb6e923737 as ::core::ffi::c_ulong,
    0xb3e57b56d79ee5e5 as ::core::ffi::c_ulong,
    0x469f8cd923139f9f as ::core::ffi::c_long as uint64_t,
    0xe7f0d317fd23f0f0 as ::core::ffi::c_ulong,
    0x354a6a7f94204a4a as ::core::ffi::c_long as uint64_t,
    0x4fda9e95a944dada as ::core::ffi::c_long as uint64_t,
    0x7d58fa25b0a25858 as ::core::ffi::c_long as uint64_t,
    0x3c906ca8fcfc9c9 as ::core::ffi::c_long as uint64_t,
    0xa429558d527c2929 as ::core::ffi::c_ulong,
    0x280a5022145a0a0a as ::core::ffi::c_long as uint64_t,
    0xfeb1e14f7f50b1b1 as ::core::ffi::c_ulong,
    0xbaa0691a5dc9a0a0 as ::core::ffi::c_ulong,
    0xb16b7fdad6146b6b as ::core::ffi::c_ulong,
    0x2e855cab17d98585 as ::core::ffi::c_long as uint64_t,
    0xcebd8173673cbdbd as ::core::ffi::c_ulong,
    0x695dd234ba8f5d5d as ::core::ffi::c_long as uint64_t,
    0x4010805020901010 as ::core::ffi::c_long as uint64_t,
    0xf7f4f303f507f4f4 as ::core::ffi::c_ulong,
    0xbcb16c08bddcbcb as ::core::ffi::c_long as uint64_t,
    0xf83eedc67cd33e3e as ::core::ffi::c_ulong,
    0x140528110a2d0505 as ::core::ffi::c_long as uint64_t,
    0x81671fe6ce786767 as ::core::ffi::c_ulong,
    0xb7e47353d597e4e4 as ::core::ffi::c_ulong,
    0x9c2725bb4e022727 as ::core::ffi::c_ulong,
    0x1941325882734141 as ::core::ffi::c_long as uint64_t,
    0x168b2c9d0ba78b8b as ::core::ffi::c_long as uint64_t,
    0xa6a7510153f6a7a7 as ::core::ffi::c_ulong,
    0xe97dcf94fab27d7d as ::core::ffi::c_ulong,
    0x6e95dcfb37499595 as ::core::ffi::c_long as uint64_t,
    0x47d88e9fad56d8d8 as ::core::ffi::c_long as uint64_t,
    0xcbfb8b30eb70fbfb as ::core::ffi::c_ulong,
    0x9fee2371c1cdeeee as ::core::ffi::c_ulong,
    0xed7cc791f8bb7c7c as ::core::ffi::c_ulong,
    0x856617e3cc716666 as ::core::ffi::c_ulong,
    0x53dda68ea77bdddd as ::core::ffi::c_long as uint64_t,
    0x5c17b84b2eaf1717 as ::core::ffi::c_long as uint64_t,
    0x14702468e454747 as ::core::ffi::c_long as uint64_t,
    0x429e84dc211a9e9e as ::core::ffi::c_long as uint64_t,
    0xfca1ec589d4caca as ::core::ffi::c_long as uint64_t,
    0xb42d75995a582d2d as ::core::ffi::c_ulong,
    0xc6bf9179632ebfbf as ::core::ffi::c_ulong,
    0x1c07381b0e3f0707 as ::core::ffi::c_long as uint64_t,
    0x8ead012347acadad as ::core::ffi::c_ulong,
    0x755aea2fb4b05a5a as ::core::ffi::c_long as uint64_t,
    0x36836cb51bef8383 as ::core::ffi::c_long as uint64_t,
    0xcc3385ff66b63333 as ::core::ffi::c_ulong,
    0x91633ff2c65c6363 as ::core::ffi::c_ulong,
    0x802100a04120202 as ::core::ffi::c_long as uint64_t,
    0x92aa39384993aaaa as ::core::ffi::c_ulong,
    0xd971afa8e2de7171 as ::core::ffi::c_ulong,
    0x7c80ecf8dc6c8c8 as ::core::ffi::c_long as uint64_t,
    0x6419c87d32d11919 as ::core::ffi::c_long as uint64_t,
    0x39497270923b4949 as ::core::ffi::c_long as uint64_t,
    0x43d9869aaf5fd9d9 as ::core::ffi::c_long as uint64_t,
    0xeff2c31df931f2f2 as ::core::ffi::c_ulong,
    0xabe34b48dba8e3e3 as ::core::ffi::c_ulong,
    0x715be22ab6b95b5b as ::core::ffi::c_long as uint64_t,
    0x1a8834920dbc8888 as ::core::ffi::c_long as uint64_t,
    0x529aa4c8293e9a9a as ::core::ffi::c_long as uint64_t,
    0x98262dbe4c0b2626 as ::core::ffi::c_ulong,
    0xc8328dfa64bf3232 as ::core::ffi::c_ulong,
    0xfab0e94a7d59b0b0 as ::core::ffi::c_ulong,
    0x83e91b6acff2e9e9 as ::core::ffi::c_ulong,
    0x3c0f78331e770f0f as ::core::ffi::c_long as uint64_t,
    0x73d5e6a6b733d5d5 as ::core::ffi::c_long as uint64_t,
    0x3a8074ba1df48080 as ::core::ffi::c_long as uint64_t,
    0xc2be997c6127bebe as ::core::ffi::c_ulong,
    0x13cd26de87ebcdcd as ::core::ffi::c_long as uint64_t,
    0xd034bde468893434 as ::core::ffi::c_ulong,
    0x3d487a7590324848 as ::core::ffi::c_long as uint64_t,
    0xdbffab24e354ffff as ::core::ffi::c_ulong,
    0xf57af78ff48d7a7a as ::core::ffi::c_ulong,
    0x7a90f4ea3d649090 as ::core::ffi::c_long as uint64_t,
    0x615fc23ebe9d5f5f as ::core::ffi::c_long as uint64_t,
    0x80201da0403d2020 as ::core::ffi::c_ulong,
    0xbd6867d5d00f6868 as ::core::ffi::c_ulong,
    0x681ad07234ca1a1a as ::core::ffi::c_long as uint64_t,
    0x82ae192c41b7aeae as ::core::ffi::c_ulong,
    0xeab4c95e757db4b4 as ::core::ffi::c_ulong,
    0x4d549a19a8ce5454 as ::core::ffi::c_long as uint64_t,
    0x7693ece53b7f9393 as ::core::ffi::c_long as uint64_t,
    0x88220daa442f2222 as ::core::ffi::c_ulong,
    0x8d6407e9c8636464 as ::core::ffi::c_ulong,
    0xe3f1db12ff2af1f1 as ::core::ffi::c_ulong,
    0xd173bfa2e6cc7373 as ::core::ffi::c_ulong,
    0x4812905a24821212 as ::core::ffi::c_long as uint64_t,
    0x1d403a5d807a4040 as ::core::ffi::c_long as uint64_t,
    0x2008402810480808 as ::core::ffi::c_long as uint64_t,
    0x2bc356e89b95c3c3 as ::core::ffi::c_long as uint64_t,
    0x97ec337bc5dfecec as ::core::ffi::c_ulong,
    0x4bdb9690ab4ddbdb as ::core::ffi::c_long as uint64_t,
    0xbea1611f5fc0a1a1 as ::core::ffi::c_ulong,
    0xe8d1c8307918d8d as ::core::ffi::c_long as uint64_t,
    0xf43df5c97ac83d3d as ::core::ffi::c_ulong,
    0x6697ccf1335b9797 as ::core::ffi::c_long as uint64_t,
    0 as ::core::ffi::c_long as uint64_t,
    0x1bcf36d483f9cfcf as ::core::ffi::c_long as uint64_t,
    0xac2b4587566e2b2b as ::core::ffi::c_ulong,
    0xc57697b3ece17676 as ::core::ffi::c_ulong,
    0x328264b019e68282 as ::core::ffi::c_long as uint64_t,
    0x7fd6fea9b128d6d6 as ::core::ffi::c_long as uint64_t,
    0x6c1bd87736c31b1b as ::core::ffi::c_long as uint64_t,
    0xeeb5c15b7774b5b5 as ::core::ffi::c_ulong,
    0x86af112943beafaf as ::core::ffi::c_ulong,
    0xb56a77dfd41d6a6a as ::core::ffi::c_ulong,
    0x5d50ba0da0ea5050 as ::core::ffi::c_long as uint64_t,
    0x945124c8a574545 as ::core::ffi::c_long as uint64_t,
    0xebf3cb18fb38f3f3 as ::core::ffi::c_ulong,
    0xc0309df060ad3030 as ::core::ffi::c_ulong,
    0x9bef2b74c3c4efef as ::core::ffi::c_ulong,
    0xfc3fe5c37eda3f3f as ::core::ffi::c_ulong,
    0x4955921caac75555 as ::core::ffi::c_long as uint64_t,
    0xb2a2791059dba2a2 as ::core::ffi::c_ulong,
    0x8fea0365c9e9eaea as ::core::ffi::c_ulong,
    0x89650fecca6a6565 as ::core::ffi::c_ulong,
    0xd2bab9686903baba as ::core::ffi::c_ulong,
    0xbc2f65935e4a2f2f as ::core::ffi::c_ulong,
    0x27c04ee79d8ec0c0 as ::core::ffi::c_long as uint64_t,
    0x5fdebe81a160dede as ::core::ffi::c_long as uint64_t,
    0x701ce06c38fc1c1c as ::core::ffi::c_long as uint64_t,
    0xd3fdbb2ee746fdfd as ::core::ffi::c_ulong,
    0x294d52649a1f4d4d as ::core::ffi::c_long as uint64_t,
    0x7292e4e039769292 as ::core::ffi::c_long as uint64_t,
    0xc9758fbceafa7575 as ::core::ffi::c_ulong,
    0x1806301e0c360606 as ::core::ffi::c_long as uint64_t,
    0x128a249809ae8a8a as ::core::ffi::c_long as uint64_t,
    0xf2b2f940794bb2b2 as ::core::ffi::c_ulong,
    0xbfe66359d185e6e6 as ::core::ffi::c_ulong,
    0x380e70361c7e0e0e as ::core::ffi::c_long as uint64_t,
    0x7c1ff8633ee71f1f as ::core::ffi::c_long as uint64_t,
    0x956237f7c4556262 as ::core::ffi::c_ulong,
    0x77d4eea3b53ad4d4 as ::core::ffi::c_long as uint64_t,
    0x9aa829324d81a8a8 as ::core::ffi::c_ulong,
    0x6296c4f431529696 as ::core::ffi::c_long as uint64_t,
    0xc3f99b3aef62f9f9 as ::core::ffi::c_ulong,
    0x33c566f697a3c5c5 as ::core::ffi::c_long as uint64_t,
    0x942535b14a102525 as ::core::ffi::c_ulong,
    0x7959f220b2ab5959 as ::core::ffi::c_long as uint64_t,
    0x2a8454ae15d08484 as ::core::ffi::c_long as uint64_t,
    0xd572b7a7e4c57272 as ::core::ffi::c_ulong,
    0xe439d5dd72ec3939 as ::core::ffi::c_ulong,
    0x2d4c5a6198164c4c as ::core::ffi::c_long as uint64_t,
    0x655eca3bbc945e5e as ::core::ffi::c_long as uint64_t,
    0xfd78e785f09f7878 as ::core::ffi::c_ulong,
    0xe038ddd870e53838 as ::core::ffi::c_ulong,
    0xa8c148605988c8c as ::core::ffi::c_long as uint64_t,
    0x63d1c6b2bf17d1d1 as ::core::ffi::c_long as uint64_t,
    0xaea5410b57e4a5a5 as ::core::ffi::c_ulong,
    0xafe2434dd9a1e2e2 as ::core::ffi::c_ulong,
    0x99612ff8c24e6161 as ::core::ffi::c_ulong,
    0xf6b3f1457b42b3b3 as ::core::ffi::c_ulong,
    0x842115a542342121 as ::core::ffi::c_ulong,
    0x4a9c94d625089c9c as ::core::ffi::c_long as uint64_t,
    0x781ef0663cee1e1e as ::core::ffi::c_long as uint64_t,
    0x1143225286614343 as ::core::ffi::c_long as uint64_t,
    0x3bc776fc93b1c7c7 as ::core::ffi::c_long as uint64_t,
    0xd7fcb32be54ffcfc as ::core::ffi::c_ulong,
    0x1004201408240404 as ::core::ffi::c_long as uint64_t,
    0x5951b208a2e35151 as ::core::ffi::c_long as uint64_t,
    0x5e99bcc72f259999 as ::core::ffi::c_long as uint64_t,
    0xa96d4fc4da226d6d as ::core::ffi::c_ulong,
    0x340d68391a650d0d as ::core::ffi::c_long as uint64_t,
    0xcffa8335e979fafa as ::core::ffi::c_ulong,
    0x5bdfb684a369dfdf as ::core::ffi::c_long as uint64_t,
    0xe57ed79bfca97e7e as ::core::ffi::c_ulong,
    0x90243db448192424 as ::core::ffi::c_ulong,
    0xec3bc5d776fe3b3b as ::core::ffi::c_ulong,
    0x96ab313d4b9aabab as ::core::ffi::c_ulong,
    0x1fce3ed181f0cece as ::core::ffi::c_long as uint64_t,
    0x4411885522991111 as ::core::ffi::c_long as uint64_t,
    0x68f0c8903838f8f as ::core::ffi::c_long as uint64_t,
    0x254e4a6b9c044e4e as ::core::ffi::c_long as uint64_t,
    0xe6b7d1517366b7b7 as ::core::ffi::c_ulong,
    0x8beb0b60cbe0ebeb as ::core::ffi::c_ulong,
    0xf03cfdcc78c13c3c as ::core::ffi::c_ulong,
    0x3e817cbf1ffd8181 as ::core::ffi::c_long as uint64_t,
    0x6a94d4fe35409494 as ::core::ffi::c_long as uint64_t,
    0xfbf7eb0cf31cf7f7 as ::core::ffi::c_ulong,
    0xdeb9a1676f18b9b9 as ::core::ffi::c_ulong,
    0x4c13985f268b1313 as ::core::ffi::c_long as uint64_t,
    0xb02c7d9c58512c2c as ::core::ffi::c_ulong,
    0x6bd3d6b8bb05d3d3 as ::core::ffi::c_long as uint64_t,
    0xbbe76b5cd38ce7e7 as ::core::ffi::c_ulong,
    0xa56e57cbdc396e6e as ::core::ffi::c_ulong,
    0x37c46ef395aac4c4 as ::core::ffi::c_long as uint64_t,
    0xc03180f061b0303 as ::core::ffi::c_long as uint64_t,
    0x45568a13acdc5656 as ::core::ffi::c_long as uint64_t,
    0xd441a49885e4444 as ::core::ffi::c_long as uint64_t,
    0xe17fdf9efea07f7f as ::core::ffi::c_ulong,
    0x9ea921374f88a9a9 as ::core::ffi::c_ulong,
    0xa82a4d8254672a2a as ::core::ffi::c_ulong,
    0xd6bbb16d6b0abbbb as ::core::ffi::c_ulong,
    0x23c146e29f87c1c1 as ::core::ffi::c_long as uint64_t,
    0x5153a202a6f15353 as ::core::ffi::c_long as uint64_t,
    0x57dcae8ba572dcdc as ::core::ffi::c_long as uint64_t,
    0x2c0b582716530b0b as ::core::ffi::c_long as uint64_t,
    0x4e9d9cd327019d9d as ::core::ffi::c_long as uint64_t,
    0xad6c47c1d82b6c6c as ::core::ffi::c_ulong,
    0xc43195f562a43131 as ::core::ffi::c_ulong,
    0xcd7487b9e8f37474 as ::core::ffi::c_ulong,
    0xfff6e309f115f6f6 as ::core::ffi::c_ulong,
    0x5460a438c4c4646 as ::core::ffi::c_long as uint64_t,
    0x8aac092645a5acac as ::core::ffi::c_ulong,
    0x1e893c970fb58989 as ::core::ffi::c_long as uint64_t,
    0x5014a04428b41414 as ::core::ffi::c_long as uint64_t,
    0xa3e15b42dfbae1e1 as ::core::ffi::c_ulong,
    0x5816b04e2ca61616 as ::core::ffi::c_long as uint64_t,
    0xe83acdd274f73a3a as ::core::ffi::c_ulong,
    0xb9696fd0d2066969 as ::core::ffi::c_ulong,
    0x2409482d12410909 as ::core::ffi::c_long as uint64_t,
    0xdd70a7ade0d77070 as ::core::ffi::c_ulong,
    0xe2b6d954716fb6b6 as ::core::ffi::c_ulong,
    0x67d0ceb7bd1ed0d0 as ::core::ffi::c_long as uint64_t,
    0x93ed3b7ec7d6eded as ::core::ffi::c_ulong,
    0x17cc2edb85e2cccc as ::core::ffi::c_long as uint64_t,
    0x15422a5784684242 as ::core::ffi::c_long as uint64_t,
    0x5a98b4c22d2c9898 as ::core::ffi::c_long as uint64_t,
    0xaaa4490e55eda4a4 as ::core::ffi::c_ulong,
    0xa0285d8850752828 as ::core::ffi::c_ulong,
    0x6d5cda31b8865c5c as ::core::ffi::c_long as uint64_t,
    0xc7f8933fed6bf8f8 as ::core::ffi::c_ulong,
    0x228644a411c28686 as ::core::ffi::c_long as uint64_t,
];
static mut C7: [uint64_t; 256] = [
    0x186018c07830d818 as ::core::ffi::c_long as uint64_t,
    0x238c2305af462623 as ::core::ffi::c_long as uint64_t,
    0xc63fc67ef991b8c6 as ::core::ffi::c_ulong,
    0xe887e8136fcdfbe8 as ::core::ffi::c_ulong,
    0x8726874ca113cb87 as ::core::ffi::c_ulong,
    0xb8dab8a9626d11b8 as ::core::ffi::c_ulong,
    0x104010805020901 as ::core::ffi::c_long as uint64_t,
    0x4f214f426e9e0d4f as ::core::ffi::c_long as uint64_t,
    0x36d836adee6c9b36 as ::core::ffi::c_long as uint64_t,
    0xa6a2a6590451ffa6 as ::core::ffi::c_ulong,
    0xd26fd2debdb90cd2 as ::core::ffi::c_ulong,
    0xf5f3f5fb06f70ef5 as ::core::ffi::c_ulong,
    0x79f979ef80f29679 as ::core::ffi::c_long as uint64_t,
    0x6fa16f5fcede306f as ::core::ffi::c_long as uint64_t,
    0x917e91fcef3f6d91 as ::core::ffi::c_ulong,
    0x525552aa07a4f852 as ::core::ffi::c_long as uint64_t,
    0x609d6027fdc04760 as ::core::ffi::c_long as uint64_t,
    0xbccabc89766535bc as ::core::ffi::c_ulong,
    0x9b569baccd2b379b as ::core::ffi::c_ulong,
    0x8e028e048c018a8e as ::core::ffi::c_ulong,
    0xa3b6a371155bd2a3 as ::core::ffi::c_ulong,
    0xc300c603c186c0c as ::core::ffi::c_long as uint64_t,
    0x7bf17bff8af6847b as ::core::ffi::c_long as uint64_t,
    0x35d435b5e16a8035 as ::core::ffi::c_long as uint64_t,
    0x1d741de8693af51d as ::core::ffi::c_long as uint64_t,
    0xe0a7e05347ddb3e0 as ::core::ffi::c_ulong,
    0xd77bd7f6acb321d7 as ::core::ffi::c_ulong,
    0xc22fc25eed999cc2 as ::core::ffi::c_ulong,
    0x2eb82e6d965c432e as ::core::ffi::c_long as uint64_t,
    0x4b314b627a96294b as ::core::ffi::c_long as uint64_t,
    0xfedffea321e15dfe as ::core::ffi::c_ulong,
    0x5741578216aed557 as ::core::ffi::c_long as uint64_t,
    0x155415a8412abd15 as ::core::ffi::c_long as uint64_t,
    0x77c1779fb6eee877 as ::core::ffi::c_long as uint64_t,
    0x37dc37a5eb6e9237 as ::core::ffi::c_long as uint64_t,
    0xe5b3e57b56d79ee5 as ::core::ffi::c_ulong,
    0x9f469f8cd923139f as ::core::ffi::c_ulong,
    0xf0e7f0d317fd23f0 as ::core::ffi::c_ulong,
    0x4a354a6a7f94204a as ::core::ffi::c_long as uint64_t,
    0xda4fda9e95a944da as ::core::ffi::c_ulong,
    0x587d58fa25b0a258 as ::core::ffi::c_long as uint64_t,
    0xc903c906ca8fcfc9 as ::core::ffi::c_ulong,
    0x29a429558d527c29 as ::core::ffi::c_long as uint64_t,
    0xa280a5022145a0a as ::core::ffi::c_long as uint64_t,
    0xb1feb1e14f7f50b1 as ::core::ffi::c_ulong,
    0xa0baa0691a5dc9a0 as ::core::ffi::c_ulong,
    0x6bb16b7fdad6146b as ::core::ffi::c_long as uint64_t,
    0x852e855cab17d985 as ::core::ffi::c_ulong,
    0xbdcebd8173673cbd as ::core::ffi::c_ulong,
    0x5d695dd234ba8f5d as ::core::ffi::c_long as uint64_t,
    0x1040108050209010 as ::core::ffi::c_long as uint64_t,
    0xf4f7f4f303f507f4 as ::core::ffi::c_ulong,
    0xcb0bcb16c08bddcb as ::core::ffi::c_ulong,
    0x3ef83eedc67cd33e as ::core::ffi::c_long as uint64_t,
    0x5140528110a2d05 as ::core::ffi::c_long as uint64_t,
    0x6781671fe6ce7867 as ::core::ffi::c_long as uint64_t,
    0xe4b7e47353d597e4 as ::core::ffi::c_ulong,
    0x279c2725bb4e0227 as ::core::ffi::c_long as uint64_t,
    0x4119413258827341 as ::core::ffi::c_long as uint64_t,
    0x8b168b2c9d0ba78b as ::core::ffi::c_ulong,
    0xa7a6a7510153f6a7 as ::core::ffi::c_ulong,
    0x7de97dcf94fab27d as ::core::ffi::c_long as uint64_t,
    0x956e95dcfb374995 as ::core::ffi::c_ulong,
    0xd847d88e9fad56d8 as ::core::ffi::c_ulong,
    0xfbcbfb8b30eb70fb as ::core::ffi::c_ulong,
    0xee9fee2371c1cdee as ::core::ffi::c_ulong,
    0x7ced7cc791f8bb7c as ::core::ffi::c_long as uint64_t,
    0x66856617e3cc7166 as ::core::ffi::c_long as uint64_t,
    0xdd53dda68ea77bdd as ::core::ffi::c_ulong,
    0x175c17b84b2eaf17 as ::core::ffi::c_long as uint64_t,
    0x47014702468e4547 as ::core::ffi::c_long as uint64_t,
    0x9e429e84dc211a9e as ::core::ffi::c_ulong,
    0xca0fca1ec589d4ca as ::core::ffi::c_ulong,
    0x2db42d75995a582d as ::core::ffi::c_long as uint64_t,
    0xbfc6bf9179632ebf as ::core::ffi::c_ulong,
    0x71c07381b0e3f07 as ::core::ffi::c_long as uint64_t,
    0xad8ead012347acad as ::core::ffi::c_ulong,
    0x5a755aea2fb4b05a as ::core::ffi::c_long as uint64_t,
    0x8336836cb51bef83 as ::core::ffi::c_ulong,
    0x33cc3385ff66b633 as ::core::ffi::c_long as uint64_t,
    0x6391633ff2c65c63 as ::core::ffi::c_long as uint64_t,
    0x20802100a041202 as ::core::ffi::c_long as uint64_t,
    0xaa92aa39384993aa as ::core::ffi::c_ulong,
    0x71d971afa8e2de71 as ::core::ffi::c_long as uint64_t,
    0xc807c80ecf8dc6c8 as ::core::ffi::c_ulong,
    0x196419c87d32d119 as ::core::ffi::c_long as uint64_t,
    0x4939497270923b49 as ::core::ffi::c_long as uint64_t,
    0xd943d9869aaf5fd9 as ::core::ffi::c_ulong,
    0xf2eff2c31df931f2 as ::core::ffi::c_ulong,
    0xe3abe34b48dba8e3 as ::core::ffi::c_ulong,
    0x5b715be22ab6b95b as ::core::ffi::c_long as uint64_t,
    0x881a8834920dbc88 as ::core::ffi::c_ulong,
    0x9a529aa4c8293e9a as ::core::ffi::c_ulong,
    0x2698262dbe4c0b26 as ::core::ffi::c_long as uint64_t,
    0x32c8328dfa64bf32 as ::core::ffi::c_long as uint64_t,
    0xb0fab0e94a7d59b0 as ::core::ffi::c_ulong,
    0xe983e91b6acff2e9 as ::core::ffi::c_ulong,
    0xf3c0f78331e770f as ::core::ffi::c_long as uint64_t,
    0xd573d5e6a6b733d5 as ::core::ffi::c_ulong,
    0x803a8074ba1df480 as ::core::ffi::c_ulong,
    0xbec2be997c6127be as ::core::ffi::c_ulong,
    0xcd13cd26de87ebcd as ::core::ffi::c_ulong,
    0x34d034bde4688934 as ::core::ffi::c_long as uint64_t,
    0x483d487a75903248 as ::core::ffi::c_long as uint64_t,
    0xffdbffab24e354ff as ::core::ffi::c_ulong,
    0x7af57af78ff48d7a as ::core::ffi::c_long as uint64_t,
    0x907a90f4ea3d6490 as ::core::ffi::c_ulong,
    0x5f615fc23ebe9d5f as ::core::ffi::c_long as uint64_t,
    0x2080201da0403d20 as ::core::ffi::c_long as uint64_t,
    0x68bd6867d5d00f68 as ::core::ffi::c_long as uint64_t,
    0x1a681ad07234ca1a as ::core::ffi::c_long as uint64_t,
    0xae82ae192c41b7ae as ::core::ffi::c_ulong,
    0xb4eab4c95e757db4 as ::core::ffi::c_ulong,
    0x544d549a19a8ce54 as ::core::ffi::c_long as uint64_t,
    0x937693ece53b7f93 as ::core::ffi::c_ulong,
    0x2288220daa442f22 as ::core::ffi::c_long as uint64_t,
    0x648d6407e9c86364 as ::core::ffi::c_long as uint64_t,
    0xf1e3f1db12ff2af1 as ::core::ffi::c_ulong,
    0x73d173bfa2e6cc73 as ::core::ffi::c_long as uint64_t,
    0x124812905a248212 as ::core::ffi::c_long as uint64_t,
    0x401d403a5d807a40 as ::core::ffi::c_long as uint64_t,
    0x820084028104808 as ::core::ffi::c_long as uint64_t,
    0xc32bc356e89b95c3 as ::core::ffi::c_ulong,
    0xec97ec337bc5dfec as ::core::ffi::c_ulong,
    0xdb4bdb9690ab4ddb as ::core::ffi::c_ulong,
    0xa1bea1611f5fc0a1 as ::core::ffi::c_ulong,
    0x8d0e8d1c8307918d as ::core::ffi::c_ulong,
    0x3df43df5c97ac83d as ::core::ffi::c_long as uint64_t,
    0x976697ccf1335b97 as ::core::ffi::c_ulong,
    0 as ::core::ffi::c_long as uint64_t,
    0xcf1bcf36d483f9cf as ::core::ffi::c_ulong,
    0x2bac2b4587566e2b as ::core::ffi::c_long as uint64_t,
    0x76c57697b3ece176 as ::core::ffi::c_long as uint64_t,
    0x82328264b019e682 as ::core::ffi::c_ulong,
    0xd67fd6fea9b128d6 as ::core::ffi::c_ulong,
    0x1b6c1bd87736c31b as ::core::ffi::c_long as uint64_t,
    0xb5eeb5c15b7774b5 as ::core::ffi::c_ulong,
    0xaf86af112943beaf as ::core::ffi::c_ulong,
    0x6ab56a77dfd41d6a as ::core::ffi::c_long as uint64_t,
    0x505d50ba0da0ea50 as ::core::ffi::c_long as uint64_t,
    0x450945124c8a5745 as ::core::ffi::c_long as uint64_t,
    0xf3ebf3cb18fb38f3 as ::core::ffi::c_ulong,
    0x30c0309df060ad30 as ::core::ffi::c_long as uint64_t,
    0xef9bef2b74c3c4ef as ::core::ffi::c_ulong,
    0x3ffc3fe5c37eda3f as ::core::ffi::c_long as uint64_t,
    0x554955921caac755 as ::core::ffi::c_long as uint64_t,
    0xa2b2a2791059dba2 as ::core::ffi::c_ulong,
    0xea8fea0365c9e9ea as ::core::ffi::c_ulong,
    0x6589650fecca6a65 as ::core::ffi::c_long as uint64_t,
    0xbad2bab9686903ba as ::core::ffi::c_ulong,
    0x2fbc2f65935e4a2f as ::core::ffi::c_long as uint64_t,
    0xc027c04ee79d8ec0 as ::core::ffi::c_ulong,
    0xde5fdebe81a160de as ::core::ffi::c_ulong,
    0x1c701ce06c38fc1c as ::core::ffi::c_long as uint64_t,
    0xfdd3fdbb2ee746fd as ::core::ffi::c_ulong,
    0x4d294d52649a1f4d as ::core::ffi::c_long as uint64_t,
    0x927292e4e0397692 as ::core::ffi::c_ulong,
    0x75c9758fbceafa75 as ::core::ffi::c_long as uint64_t,
    0x61806301e0c3606 as ::core::ffi::c_long as uint64_t,
    0x8a128a249809ae8a as ::core::ffi::c_ulong,
    0xb2f2b2f940794bb2 as ::core::ffi::c_ulong,
    0xe6bfe66359d185e6 as ::core::ffi::c_ulong,
    0xe380e70361c7e0e as ::core::ffi::c_long as uint64_t,
    0x1f7c1ff8633ee71f as ::core::ffi::c_long as uint64_t,
    0x62956237f7c45562 as ::core::ffi::c_long as uint64_t,
    0xd477d4eea3b53ad4 as ::core::ffi::c_ulong,
    0xa89aa829324d81a8 as ::core::ffi::c_ulong,
    0x966296c4f4315296 as ::core::ffi::c_ulong,
    0xf9c3f99b3aef62f9 as ::core::ffi::c_ulong,
    0xc533c566f697a3c5 as ::core::ffi::c_ulong,
    0x25942535b14a1025 as ::core::ffi::c_long as uint64_t,
    0x597959f220b2ab59 as ::core::ffi::c_long as uint64_t,
    0x842a8454ae15d084 as ::core::ffi::c_ulong,
    0x72d572b7a7e4c572 as ::core::ffi::c_long as uint64_t,
    0x39e439d5dd72ec39 as ::core::ffi::c_long as uint64_t,
    0x4c2d4c5a6198164c as ::core::ffi::c_long as uint64_t,
    0x5e655eca3bbc945e as ::core::ffi::c_long as uint64_t,
    0x78fd78e785f09f78 as ::core::ffi::c_long as uint64_t,
    0x38e038ddd870e538 as ::core::ffi::c_long as uint64_t,
    0x8c0a8c148605988c as ::core::ffi::c_ulong,
    0xd163d1c6b2bf17d1 as ::core::ffi::c_ulong,
    0xa5aea5410b57e4a5 as ::core::ffi::c_ulong,
    0xe2afe2434dd9a1e2 as ::core::ffi::c_ulong,
    0x6199612ff8c24e61 as ::core::ffi::c_long as uint64_t,
    0xb3f6b3f1457b42b3 as ::core::ffi::c_ulong,
    0x21842115a5423421 as ::core::ffi::c_long as uint64_t,
    0x9c4a9c94d625089c as ::core::ffi::c_ulong,
    0x1e781ef0663cee1e as ::core::ffi::c_long as uint64_t,
    0x4311432252866143 as ::core::ffi::c_long as uint64_t,
    0xc73bc776fc93b1c7 as ::core::ffi::c_ulong,
    0xfcd7fcb32be54ffc as ::core::ffi::c_ulong,
    0x410042014082404 as ::core::ffi::c_long as uint64_t,
    0x515951b208a2e351 as ::core::ffi::c_long as uint64_t,
    0x995e99bcc72f2599 as ::core::ffi::c_ulong,
    0x6da96d4fc4da226d as ::core::ffi::c_long as uint64_t,
    0xd340d68391a650d as ::core::ffi::c_long as uint64_t,
    0xfacffa8335e979fa as ::core::ffi::c_ulong,
    0xdf5bdfb684a369df as ::core::ffi::c_ulong,
    0x7ee57ed79bfca97e as ::core::ffi::c_long as uint64_t,
    0x2490243db4481924 as ::core::ffi::c_long as uint64_t,
    0x3bec3bc5d776fe3b as ::core::ffi::c_long as uint64_t,
    0xab96ab313d4b9aab as ::core::ffi::c_ulong,
    0xce1fce3ed181f0ce as ::core::ffi::c_ulong,
    0x1144118855229911 as ::core::ffi::c_long as uint64_t,
    0x8f068f0c8903838f as ::core::ffi::c_ulong,
    0x4e254e4a6b9c044e as ::core::ffi::c_long as uint64_t,
    0xb7e6b7d1517366b7 as ::core::ffi::c_ulong,
    0xeb8beb0b60cbe0eb as ::core::ffi::c_ulong,
    0x3cf03cfdcc78c13c as ::core::ffi::c_long as uint64_t,
    0x813e817cbf1ffd81 as ::core::ffi::c_ulong,
    0x946a94d4fe354094 as ::core::ffi::c_ulong,
    0xf7fbf7eb0cf31cf7 as ::core::ffi::c_ulong,
    0xb9deb9a1676f18b9 as ::core::ffi::c_ulong,
    0x134c13985f268b13 as ::core::ffi::c_long as uint64_t,
    0x2cb02c7d9c58512c as ::core::ffi::c_long as uint64_t,
    0xd36bd3d6b8bb05d3 as ::core::ffi::c_ulong,
    0xe7bbe76b5cd38ce7 as ::core::ffi::c_ulong,
    0x6ea56e57cbdc396e as ::core::ffi::c_long as uint64_t,
    0xc437c46ef395aac4 as ::core::ffi::c_ulong,
    0x30c03180f061b03 as ::core::ffi::c_long as uint64_t,
    0x5645568a13acdc56 as ::core::ffi::c_long as uint64_t,
    0x440d441a49885e44 as ::core::ffi::c_long as uint64_t,
    0x7fe17fdf9efea07f as ::core::ffi::c_long as uint64_t,
    0xa99ea921374f88a9 as ::core::ffi::c_ulong,
    0x2aa82a4d8254672a as ::core::ffi::c_long as uint64_t,
    0xbbd6bbb16d6b0abb as ::core::ffi::c_ulong,
    0xc123c146e29f87c1 as ::core::ffi::c_ulong,
    0x535153a202a6f153 as ::core::ffi::c_long as uint64_t,
    0xdc57dcae8ba572dc as ::core::ffi::c_ulong,
    0xb2c0b582716530b as ::core::ffi::c_long as uint64_t,
    0x9d4e9d9cd327019d as ::core::ffi::c_ulong,
    0x6cad6c47c1d82b6c as ::core::ffi::c_long as uint64_t,
    0x31c43195f562a431 as ::core::ffi::c_long as uint64_t,
    0x74cd7487b9e8f374 as ::core::ffi::c_long as uint64_t,
    0xf6fff6e309f115f6 as ::core::ffi::c_ulong,
    0x4605460a438c4c46 as ::core::ffi::c_long as uint64_t,
    0xac8aac092645a5ac as ::core::ffi::c_ulong,
    0x891e893c970fb589 as ::core::ffi::c_ulong,
    0x145014a04428b414 as ::core::ffi::c_long as uint64_t,
    0xe1a3e15b42dfbae1 as ::core::ffi::c_ulong,
    0x165816b04e2ca616 as ::core::ffi::c_long as uint64_t,
    0x3ae83acdd274f73a as ::core::ffi::c_long as uint64_t,
    0x69b9696fd0d20669 as ::core::ffi::c_long as uint64_t,
    0x92409482d124109 as ::core::ffi::c_long as uint64_t,
    0x70dd70a7ade0d770 as ::core::ffi::c_long as uint64_t,
    0xb6e2b6d954716fb6 as ::core::ffi::c_ulong,
    0xd067d0ceb7bd1ed0 as ::core::ffi::c_ulong,
    0xed93ed3b7ec7d6ed as ::core::ffi::c_ulong,
    0xcc17cc2edb85e2cc as ::core::ffi::c_ulong,
    0x4215422a57846842 as ::core::ffi::c_long as uint64_t,
    0x985a98b4c22d2c98 as ::core::ffi::c_ulong,
    0xa4aaa4490e55eda4 as ::core::ffi::c_ulong,
    0x28a0285d88507528 as ::core::ffi::c_long as uint64_t,
    0x5c6d5cda31b8865c as ::core::ffi::c_long as uint64_t,
    0xf8c7f8933fed6bf8 as ::core::ffi::c_ulong,
    0x86228644a411c286 as ::core::ffi::c_ulong,
];
unsafe extern "C" fn run_static_initializers() {
    php_hash_whirlpool_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"whirlpool\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_WHIRLPOOL_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_WHIRLPOOLInit
                    as unsafe extern "C" fn(*mut PHP_WHIRLPOOL_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_WHIRLPOOL_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_WHIRLPOOLUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_WHIRLPOOL_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_WHIRLPOOL_CTX) -> (),
                >,
                php_hash_final_func_t,
            >(Some(
                PHP_WHIRLPOOLFinal
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_uchar,
                        *mut PHP_WHIRLPOOL_CTX,
                    ) -> (),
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
                php_whirlpool_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_WHIRLPOOL_SPEC.as_ptr(),
            digest_size: 64 as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_WHIRLPOOL_CTX>() as size_t,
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
