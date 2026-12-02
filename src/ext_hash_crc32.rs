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
    fn php_hash_serialize(
        context: *const php_hashcontext_object,
        magic: *mut zend_long,
        zv: *mut zval,
    ) -> hash_spec_result;
    fn php_hash_unserialize(
        context: *mut php_hashcontext_object,
        magic: zend_long,
        zv: *const zval,
    ) -> hash_spec_result;
    fn crc32_x86_simd_update(
        type_0: X86_CRC32_TYPE,
        crc: *mut uint32_t,
        p: *const ::core::ffi::c_uchar,
        nr: size_t,
    ) -> size_t;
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
pub struct PHP_CRC32_CTX {
    pub state: uint32_t,
}
pub type X86_CRC32_TYPE = ::core::ffi::c_uint;
pub const X86_CRC32_MAX: X86_CRC32_TYPE = 3;
pub const X86_CRC32C: X86_CRC32_TYPE = 2;
pub const X86_CRC32B: X86_CRC32_TYPE = 1;
pub const X86_CRC32: X86_CRC32_TYPE = 0;
#[no_mangle]
pub unsafe extern "C" fn PHP_CRC32Init(mut context: *mut PHP_CRC32_CTX, mut args: *mut HashTable) {
    (*context).state = !(0 as ::core::ffi::c_int) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_CRC32Update(
    mut context: *mut PHP_CRC32_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    let mut i: size_t = 0 as size_t;
    i = i.wrapping_add(crc32_x86_simd_update(
        X86_CRC32,
        &raw mut (*context).state,
        input,
        len,
    ));
    while i < len {
        (*context).state = (*context).state << 8 as ::core::ffi::c_int
            ^ crc32_table[((*context).state >> 24 as ::core::ffi::c_int
                ^ (*input.offset(i as isize) as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    as uint32_t) as usize];
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn PHP_CRC32BUpdate(
    mut context: *mut PHP_CRC32_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    let mut i: size_t = 0 as size_t;
    i = i.wrapping_add(crc32_x86_simd_update(
        X86_CRC32B,
        &raw mut (*context).state,
        input,
        len,
    ));
    while i < len {
        (*context).state = (*context).state >> 8 as ::core::ffi::c_int
            ^ crc32b_table[(((*context).state ^ *input.offset(i as isize) as uint32_t)
                & 0xff as uint32_t) as usize];
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn PHP_CRC32CUpdate(
    mut context: *mut PHP_CRC32_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    let mut i: size_t = 0 as size_t;
    i = i.wrapping_add(crc32_x86_simd_update(
        X86_CRC32C,
        &raw mut (*context).state,
        input,
        len,
    ));
    while i < len {
        (*context).state = (*context).state >> 8 as ::core::ffi::c_int
            ^ crc32c_table[(((*context).state ^ *input.offset(i as isize) as uint32_t)
                & 0xff as uint32_t) as usize];
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn PHP_CRC32LEFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_CRC32_CTX,
) {
    (*context).state = !(*context).state;
    *digest.offset(3 as ::core::ffi::c_int as isize) =
        ((*context).state >> 24 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(2 as ::core::ffi::c_int as isize) =
        ((*context).state >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(1 as ::core::ffi::c_int as isize) =
        ((*context).state >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(0 as ::core::ffi::c_int as isize) =
        ((*context).state & 0xff as uint32_t) as ::core::ffi::c_uchar;
    (*context).state = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_CRC32BEFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_CRC32_CTX,
) {
    (*context).state = !(*context).state;
    *digest.offset(0 as ::core::ffi::c_int as isize) =
        ((*context).state >> 24 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(1 as ::core::ffi::c_int as isize) =
        ((*context).state >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(2 as ::core::ffi::c_int as isize) =
        ((*context).state >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(3 as ::core::ffi::c_int as isize) =
        ((*context).state & 0xff as uint32_t) as ::core::ffi::c_uchar;
    (*context).state = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_CRC32Copy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_CRC32_CTX,
    mut copy_context: *mut PHP_CRC32_CTX,
) -> zend_result {
    (*copy_context).state = (*orig_context).state;
    return SUCCESS;
}
#[no_mangle]
pub static mut php_hash_crc32_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_crc32b_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_crc32c_ops: php_hash_ops = _php_hash_ops {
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
pub const PHP_CRC32_SPEC: [::core::ffi::c_char; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"l.\0") };
static mut crc32_table: [uint32_t; 256] = [
    0 as ::core::ffi::c_int as uint32_t,
    0x4c11db7 as ::core::ffi::c_int as uint32_t,
    0x9823b6e as ::core::ffi::c_int as uint32_t,
    0xd4326d9 as ::core::ffi::c_int as uint32_t,
    0x130476dc as ::core::ffi::c_int as uint32_t,
    0x17c56b6b as ::core::ffi::c_int as uint32_t,
    0x1a864db2 as ::core::ffi::c_int as uint32_t,
    0x1e475005 as ::core::ffi::c_int as uint32_t,
    0x2608edb8 as ::core::ffi::c_int as uint32_t,
    0x22c9f00f as ::core::ffi::c_int as uint32_t,
    0x2f8ad6d6 as ::core::ffi::c_int as uint32_t,
    0x2b4bcb61 as ::core::ffi::c_int as uint32_t,
    0x350c9b64 as ::core::ffi::c_int as uint32_t,
    0x31cd86d3 as ::core::ffi::c_int as uint32_t,
    0x3c8ea00a as ::core::ffi::c_int as uint32_t,
    0x384fbdbd as ::core::ffi::c_int as uint32_t,
    0x4c11db70 as ::core::ffi::c_int as uint32_t,
    0x48d0c6c7 as ::core::ffi::c_int as uint32_t,
    0x4593e01e as ::core::ffi::c_int as uint32_t,
    0x4152fda9 as ::core::ffi::c_int as uint32_t,
    0x5f15adac as ::core::ffi::c_int as uint32_t,
    0x5bd4b01b as ::core::ffi::c_int as uint32_t,
    0x569796c2 as ::core::ffi::c_int as uint32_t,
    0x52568b75 as ::core::ffi::c_int as uint32_t,
    0x6a1936c8 as ::core::ffi::c_int as uint32_t,
    0x6ed82b7f as ::core::ffi::c_int as uint32_t,
    0x639b0da6 as ::core::ffi::c_int as uint32_t,
    0x675a1011 as ::core::ffi::c_int as uint32_t,
    0x791d4014 as ::core::ffi::c_int as uint32_t,
    0x7ddc5da3 as ::core::ffi::c_int as uint32_t,
    0x709f7b7a as ::core::ffi::c_int as uint32_t,
    0x745e66cd as ::core::ffi::c_int as uint32_t,
    0x9823b6e0 as ::core::ffi::c_uint,
    0x9ce2ab57 as ::core::ffi::c_uint,
    0x91a18d8e as ::core::ffi::c_uint,
    0x95609039 as ::core::ffi::c_uint,
    0x8b27c03c as ::core::ffi::c_uint,
    0x8fe6dd8b as ::core::ffi::c_uint,
    0x82a5fb52 as ::core::ffi::c_uint,
    0x8664e6e5 as ::core::ffi::c_uint,
    0xbe2b5b58 as ::core::ffi::c_uint,
    0xbaea46ef as ::core::ffi::c_uint,
    0xb7a96036 as ::core::ffi::c_uint,
    0xb3687d81 as ::core::ffi::c_uint,
    0xad2f2d84 as ::core::ffi::c_uint,
    0xa9ee3033 as ::core::ffi::c_uint,
    0xa4ad16ea as ::core::ffi::c_uint,
    0xa06c0b5d as ::core::ffi::c_uint,
    0xd4326d90 as ::core::ffi::c_uint,
    0xd0f37027 as ::core::ffi::c_uint,
    0xddb056fe as ::core::ffi::c_uint,
    0xd9714b49 as ::core::ffi::c_uint,
    0xc7361b4c as ::core::ffi::c_uint,
    0xc3f706fb as ::core::ffi::c_uint,
    0xceb42022 as ::core::ffi::c_uint,
    0xca753d95 as ::core::ffi::c_uint,
    0xf23a8028 as ::core::ffi::c_uint,
    0xf6fb9d9f as ::core::ffi::c_uint,
    0xfbb8bb46 as ::core::ffi::c_uint,
    0xff79a6f1 as ::core::ffi::c_uint,
    0xe13ef6f4 as ::core::ffi::c_uint,
    0xe5ffeb43 as ::core::ffi::c_uint,
    0xe8bccd9a as ::core::ffi::c_uint,
    0xec7dd02d as ::core::ffi::c_uint,
    0x34867077 as ::core::ffi::c_int as uint32_t,
    0x30476dc0 as ::core::ffi::c_int as uint32_t,
    0x3d044b19 as ::core::ffi::c_int as uint32_t,
    0x39c556ae as ::core::ffi::c_int as uint32_t,
    0x278206ab as ::core::ffi::c_int as uint32_t,
    0x23431b1c as ::core::ffi::c_int as uint32_t,
    0x2e003dc5 as ::core::ffi::c_int as uint32_t,
    0x2ac12072 as ::core::ffi::c_int as uint32_t,
    0x128e9dcf as ::core::ffi::c_int as uint32_t,
    0x164f8078 as ::core::ffi::c_int as uint32_t,
    0x1b0ca6a1 as ::core::ffi::c_int as uint32_t,
    0x1fcdbb16 as ::core::ffi::c_int as uint32_t,
    0x18aeb13 as ::core::ffi::c_int as uint32_t,
    0x54bf6a4 as ::core::ffi::c_int as uint32_t,
    0x808d07d as ::core::ffi::c_int as uint32_t,
    0xcc9cdca as ::core::ffi::c_int as uint32_t,
    0x7897ab07 as ::core::ffi::c_int as uint32_t,
    0x7c56b6b0 as ::core::ffi::c_int as uint32_t,
    0x71159069 as ::core::ffi::c_int as uint32_t,
    0x75d48dde as ::core::ffi::c_int as uint32_t,
    0x6b93dddb as ::core::ffi::c_int as uint32_t,
    0x6f52c06c as ::core::ffi::c_int as uint32_t,
    0x6211e6b5 as ::core::ffi::c_int as uint32_t,
    0x66d0fb02 as ::core::ffi::c_int as uint32_t,
    0x5e9f46bf as ::core::ffi::c_int as uint32_t,
    0x5a5e5b08 as ::core::ffi::c_int as uint32_t,
    0x571d7dd1 as ::core::ffi::c_int as uint32_t,
    0x53dc6066 as ::core::ffi::c_int as uint32_t,
    0x4d9b3063 as ::core::ffi::c_int as uint32_t,
    0x495a2dd4 as ::core::ffi::c_int as uint32_t,
    0x44190b0d as ::core::ffi::c_int as uint32_t,
    0x40d816ba as ::core::ffi::c_int as uint32_t,
    0xaca5c697 as ::core::ffi::c_uint,
    0xa864db20 as ::core::ffi::c_uint,
    0xa527fdf9 as ::core::ffi::c_uint,
    0xa1e6e04e as ::core::ffi::c_uint,
    0xbfa1b04b as ::core::ffi::c_uint,
    0xbb60adfc as ::core::ffi::c_uint,
    0xb6238b25 as ::core::ffi::c_uint,
    0xb2e29692 as ::core::ffi::c_uint,
    0x8aad2b2f as ::core::ffi::c_uint,
    0x8e6c3698 as ::core::ffi::c_uint,
    0x832f1041 as ::core::ffi::c_uint,
    0x87ee0df6 as ::core::ffi::c_uint,
    0x99a95df3 as ::core::ffi::c_uint,
    0x9d684044 as ::core::ffi::c_uint,
    0x902b669d as ::core::ffi::c_uint,
    0x94ea7b2a as ::core::ffi::c_uint,
    0xe0b41de7 as ::core::ffi::c_uint,
    0xe4750050 as ::core::ffi::c_uint,
    0xe9362689 as ::core::ffi::c_uint,
    0xedf73b3e as ::core::ffi::c_uint,
    0xf3b06b3b as ::core::ffi::c_uint,
    0xf771768c as ::core::ffi::c_uint,
    0xfa325055 as ::core::ffi::c_uint,
    0xfef34de2 as ::core::ffi::c_uint,
    0xc6bcf05f as ::core::ffi::c_uint,
    0xc27dede8 as ::core::ffi::c_uint,
    0xcf3ecb31 as ::core::ffi::c_uint,
    0xcbffd686 as ::core::ffi::c_uint,
    0xd5b88683 as ::core::ffi::c_uint,
    0xd1799b34 as ::core::ffi::c_uint,
    0xdc3abded as ::core::ffi::c_uint,
    0xd8fba05a as ::core::ffi::c_uint,
    0x690ce0ee as ::core::ffi::c_int as uint32_t,
    0x6dcdfd59 as ::core::ffi::c_int as uint32_t,
    0x608edb80 as ::core::ffi::c_int as uint32_t,
    0x644fc637 as ::core::ffi::c_int as uint32_t,
    0x7a089632 as ::core::ffi::c_int as uint32_t,
    0x7ec98b85 as ::core::ffi::c_int as uint32_t,
    0x738aad5c as ::core::ffi::c_int as uint32_t,
    0x774bb0eb as ::core::ffi::c_int as uint32_t,
    0x4f040d56 as ::core::ffi::c_int as uint32_t,
    0x4bc510e1 as ::core::ffi::c_int as uint32_t,
    0x46863638 as ::core::ffi::c_int as uint32_t,
    0x42472b8f as ::core::ffi::c_int as uint32_t,
    0x5c007b8a as ::core::ffi::c_int as uint32_t,
    0x58c1663d as ::core::ffi::c_int as uint32_t,
    0x558240e4 as ::core::ffi::c_int as uint32_t,
    0x51435d53 as ::core::ffi::c_int as uint32_t,
    0x251d3b9e as ::core::ffi::c_int as uint32_t,
    0x21dc2629 as ::core::ffi::c_int as uint32_t,
    0x2c9f00f0 as ::core::ffi::c_int as uint32_t,
    0x285e1d47 as ::core::ffi::c_int as uint32_t,
    0x36194d42 as ::core::ffi::c_int as uint32_t,
    0x32d850f5 as ::core::ffi::c_int as uint32_t,
    0x3f9b762c as ::core::ffi::c_int as uint32_t,
    0x3b5a6b9b as ::core::ffi::c_int as uint32_t,
    0x315d626 as ::core::ffi::c_int as uint32_t,
    0x7d4cb91 as ::core::ffi::c_int as uint32_t,
    0xa97ed48 as ::core::ffi::c_int as uint32_t,
    0xe56f0ff as ::core::ffi::c_int as uint32_t,
    0x1011a0fa as ::core::ffi::c_int as uint32_t,
    0x14d0bd4d as ::core::ffi::c_int as uint32_t,
    0x19939b94 as ::core::ffi::c_int as uint32_t,
    0x1d528623 as ::core::ffi::c_int as uint32_t,
    0xf12f560e as ::core::ffi::c_uint,
    0xf5ee4bb9 as ::core::ffi::c_uint,
    0xf8ad6d60 as ::core::ffi::c_uint,
    0xfc6c70d7 as ::core::ffi::c_uint,
    0xe22b20d2 as ::core::ffi::c_uint,
    0xe6ea3d65 as ::core::ffi::c_uint,
    0xeba91bbc as ::core::ffi::c_uint,
    0xef68060b as ::core::ffi::c_uint,
    0xd727bbb6 as ::core::ffi::c_uint,
    0xd3e6a601 as ::core::ffi::c_uint,
    0xdea580d8 as ::core::ffi::c_uint,
    0xda649d6f as ::core::ffi::c_uint,
    0xc423cd6a as ::core::ffi::c_uint,
    0xc0e2d0dd as ::core::ffi::c_uint,
    0xcda1f604 as ::core::ffi::c_uint,
    0xc960ebb3 as ::core::ffi::c_uint,
    0xbd3e8d7e as ::core::ffi::c_uint,
    0xb9ff90c9 as ::core::ffi::c_uint,
    0xb4bcb610 as ::core::ffi::c_uint,
    0xb07daba7 as ::core::ffi::c_uint,
    0xae3afba2 as ::core::ffi::c_uint,
    0xaafbe615 as ::core::ffi::c_uint,
    0xa7b8c0cc as ::core::ffi::c_uint,
    0xa379dd7b as ::core::ffi::c_uint,
    0x9b3660c6 as ::core::ffi::c_uint,
    0x9ff77d71 as ::core::ffi::c_uint,
    0x92b45ba8 as ::core::ffi::c_uint,
    0x9675461f as ::core::ffi::c_uint,
    0x8832161a as ::core::ffi::c_uint,
    0x8cf30bad as ::core::ffi::c_uint,
    0x81b02d74 as ::core::ffi::c_uint,
    0x857130c3 as ::core::ffi::c_uint,
    0x5d8a9099 as ::core::ffi::c_int as uint32_t,
    0x594b8d2e as ::core::ffi::c_int as uint32_t,
    0x5408abf7 as ::core::ffi::c_int as uint32_t,
    0x50c9b640 as ::core::ffi::c_int as uint32_t,
    0x4e8ee645 as ::core::ffi::c_int as uint32_t,
    0x4a4ffbf2 as ::core::ffi::c_int as uint32_t,
    0x470cdd2b as ::core::ffi::c_int as uint32_t,
    0x43cdc09c as ::core::ffi::c_int as uint32_t,
    0x7b827d21 as ::core::ffi::c_int as uint32_t,
    0x7f436096 as ::core::ffi::c_int as uint32_t,
    0x7200464f as ::core::ffi::c_int as uint32_t,
    0x76c15bf8 as ::core::ffi::c_int as uint32_t,
    0x68860bfd as ::core::ffi::c_int as uint32_t,
    0x6c47164a as ::core::ffi::c_int as uint32_t,
    0x61043093 as ::core::ffi::c_int as uint32_t,
    0x65c52d24 as ::core::ffi::c_int as uint32_t,
    0x119b4be9 as ::core::ffi::c_int as uint32_t,
    0x155a565e as ::core::ffi::c_int as uint32_t,
    0x18197087 as ::core::ffi::c_int as uint32_t,
    0x1cd86d30 as ::core::ffi::c_int as uint32_t,
    0x29f3d35 as ::core::ffi::c_int as uint32_t,
    0x65e2082 as ::core::ffi::c_int as uint32_t,
    0xb1d065b as ::core::ffi::c_int as uint32_t,
    0xfdc1bec as ::core::ffi::c_int as uint32_t,
    0x3793a651 as ::core::ffi::c_int as uint32_t,
    0x3352bbe6 as ::core::ffi::c_int as uint32_t,
    0x3e119d3f as ::core::ffi::c_int as uint32_t,
    0x3ad08088 as ::core::ffi::c_int as uint32_t,
    0x2497d08d as ::core::ffi::c_int as uint32_t,
    0x2056cd3a as ::core::ffi::c_int as uint32_t,
    0x2d15ebe3 as ::core::ffi::c_int as uint32_t,
    0x29d4f654 as ::core::ffi::c_int as uint32_t,
    0xc5a92679 as ::core::ffi::c_uint,
    0xc1683bce as ::core::ffi::c_uint,
    0xcc2b1d17 as ::core::ffi::c_uint,
    0xc8ea00a0 as ::core::ffi::c_uint,
    0xd6ad50a5 as ::core::ffi::c_uint,
    0xd26c4d12 as ::core::ffi::c_uint,
    0xdf2f6bcb as ::core::ffi::c_uint,
    0xdbee767c as ::core::ffi::c_uint,
    0xe3a1cbc1 as ::core::ffi::c_uint,
    0xe760d676 as ::core::ffi::c_uint,
    0xea23f0af as ::core::ffi::c_uint,
    0xeee2ed18 as ::core::ffi::c_uint,
    0xf0a5bd1d as ::core::ffi::c_uint,
    0xf464a0aa as ::core::ffi::c_uint,
    0xf9278673 as ::core::ffi::c_uint,
    0xfde69bc4 as ::core::ffi::c_uint,
    0x89b8fd09 as ::core::ffi::c_uint,
    0x8d79e0be as ::core::ffi::c_uint,
    0x803ac667 as ::core::ffi::c_uint,
    0x84fbdbd0 as ::core::ffi::c_uint,
    0x9abc8bd5 as ::core::ffi::c_uint,
    0x9e7d9662 as ::core::ffi::c_uint,
    0x933eb0bb as ::core::ffi::c_uint,
    0x97ffad0c as ::core::ffi::c_uint,
    0xafb010b1 as ::core::ffi::c_uint,
    0xab710d06 as ::core::ffi::c_uint,
    0xa6322bdf as ::core::ffi::c_uint,
    0xa2f33668 as ::core::ffi::c_uint,
    0xbcb4666d as ::core::ffi::c_uint,
    0xb8757bda as ::core::ffi::c_uint,
    0xb5365d03 as ::core::ffi::c_uint,
    0xb1f740b4 as ::core::ffi::c_uint,
];
static mut crc32b_table: [uint32_t; 256] = [
    0 as ::core::ffi::c_int as uint32_t,
    0x77073096 as ::core::ffi::c_int as uint32_t,
    0xee0e612c as ::core::ffi::c_uint,
    0x990951ba as ::core::ffi::c_uint,
    0x76dc419 as ::core::ffi::c_int as uint32_t,
    0x706af48f as ::core::ffi::c_int as uint32_t,
    0xe963a535 as ::core::ffi::c_uint,
    0x9e6495a3 as ::core::ffi::c_uint,
    0xedb8832 as ::core::ffi::c_int as uint32_t,
    0x79dcb8a4 as ::core::ffi::c_int as uint32_t,
    0xe0d5e91e as ::core::ffi::c_uint,
    0x97d2d988 as ::core::ffi::c_uint,
    0x9b64c2b as ::core::ffi::c_int as uint32_t,
    0x7eb17cbd as ::core::ffi::c_int as uint32_t,
    0xe7b82d07 as ::core::ffi::c_uint,
    0x90bf1d91 as ::core::ffi::c_uint,
    0x1db71064 as ::core::ffi::c_int as uint32_t,
    0x6ab020f2 as ::core::ffi::c_int as uint32_t,
    0xf3b97148 as ::core::ffi::c_uint,
    0x84be41de as ::core::ffi::c_uint,
    0x1adad47d as ::core::ffi::c_int as uint32_t,
    0x6ddde4eb as ::core::ffi::c_int as uint32_t,
    0xf4d4b551 as ::core::ffi::c_uint,
    0x83d385c7 as ::core::ffi::c_uint,
    0x136c9856 as ::core::ffi::c_int as uint32_t,
    0x646ba8c0 as ::core::ffi::c_int as uint32_t,
    0xfd62f97a as ::core::ffi::c_uint,
    0x8a65c9ec as ::core::ffi::c_uint,
    0x14015c4f as ::core::ffi::c_int as uint32_t,
    0x63066cd9 as ::core::ffi::c_int as uint32_t,
    0xfa0f3d63 as ::core::ffi::c_uint,
    0x8d080df5 as ::core::ffi::c_uint,
    0x3b6e20c8 as ::core::ffi::c_int as uint32_t,
    0x4c69105e as ::core::ffi::c_int as uint32_t,
    0xd56041e4 as ::core::ffi::c_uint,
    0xa2677172 as ::core::ffi::c_uint,
    0x3c03e4d1 as ::core::ffi::c_int as uint32_t,
    0x4b04d447 as ::core::ffi::c_int as uint32_t,
    0xd20d85fd as ::core::ffi::c_uint,
    0xa50ab56b as ::core::ffi::c_uint,
    0x35b5a8fa as ::core::ffi::c_int as uint32_t,
    0x42b2986c as ::core::ffi::c_int as uint32_t,
    0xdbbbc9d6 as ::core::ffi::c_uint,
    0xacbcf940 as ::core::ffi::c_uint,
    0x32d86ce3 as ::core::ffi::c_int as uint32_t,
    0x45df5c75 as ::core::ffi::c_int as uint32_t,
    0xdcd60dcf as ::core::ffi::c_uint,
    0xabd13d59 as ::core::ffi::c_uint,
    0x26d930ac as ::core::ffi::c_int as uint32_t,
    0x51de003a as ::core::ffi::c_int as uint32_t,
    0xc8d75180 as ::core::ffi::c_uint,
    0xbfd06116 as ::core::ffi::c_uint,
    0x21b4f4b5 as ::core::ffi::c_int as uint32_t,
    0x56b3c423 as ::core::ffi::c_int as uint32_t,
    0xcfba9599 as ::core::ffi::c_uint,
    0xb8bda50f as ::core::ffi::c_uint,
    0x2802b89e as ::core::ffi::c_int as uint32_t,
    0x5f058808 as ::core::ffi::c_int as uint32_t,
    0xc60cd9b2 as ::core::ffi::c_uint,
    0xb10be924 as ::core::ffi::c_uint,
    0x2f6f7c87 as ::core::ffi::c_int as uint32_t,
    0x58684c11 as ::core::ffi::c_int as uint32_t,
    0xc1611dab as ::core::ffi::c_uint,
    0xb6662d3d as ::core::ffi::c_uint,
    0x76dc4190 as ::core::ffi::c_int as uint32_t,
    0x1db7106 as ::core::ffi::c_int as uint32_t,
    0x98d220bc as ::core::ffi::c_uint,
    0xefd5102a as ::core::ffi::c_uint,
    0x71b18589 as ::core::ffi::c_int as uint32_t,
    0x6b6b51f as ::core::ffi::c_int as uint32_t,
    0x9fbfe4a5 as ::core::ffi::c_uint,
    0xe8b8d433 as ::core::ffi::c_uint,
    0x7807c9a2 as ::core::ffi::c_int as uint32_t,
    0xf00f934 as ::core::ffi::c_int as uint32_t,
    0x9609a88e as ::core::ffi::c_uint,
    0xe10e9818 as ::core::ffi::c_uint,
    0x7f6a0dbb as ::core::ffi::c_int as uint32_t,
    0x86d3d2d as ::core::ffi::c_int as uint32_t,
    0x91646c97 as ::core::ffi::c_uint,
    0xe6635c01 as ::core::ffi::c_uint,
    0x6b6b51f4 as ::core::ffi::c_int as uint32_t,
    0x1c6c6162 as ::core::ffi::c_int as uint32_t,
    0x856530d8 as ::core::ffi::c_uint,
    0xf262004e as ::core::ffi::c_uint,
    0x6c0695ed as ::core::ffi::c_int as uint32_t,
    0x1b01a57b as ::core::ffi::c_int as uint32_t,
    0x8208f4c1 as ::core::ffi::c_uint,
    0xf50fc457 as ::core::ffi::c_uint,
    0x65b0d9c6 as ::core::ffi::c_int as uint32_t,
    0x12b7e950 as ::core::ffi::c_int as uint32_t,
    0x8bbeb8ea as ::core::ffi::c_uint,
    0xfcb9887c as ::core::ffi::c_uint,
    0x62dd1ddf as ::core::ffi::c_int as uint32_t,
    0x15da2d49 as ::core::ffi::c_int as uint32_t,
    0x8cd37cf3 as ::core::ffi::c_uint,
    0xfbd44c65 as ::core::ffi::c_uint,
    0x4db26158 as ::core::ffi::c_int as uint32_t,
    0x3ab551ce as ::core::ffi::c_int as uint32_t,
    0xa3bc0074 as ::core::ffi::c_uint,
    0xd4bb30e2 as ::core::ffi::c_uint,
    0x4adfa541 as ::core::ffi::c_int as uint32_t,
    0x3dd895d7 as ::core::ffi::c_int as uint32_t,
    0xa4d1c46d as ::core::ffi::c_uint,
    0xd3d6f4fb as ::core::ffi::c_uint,
    0x4369e96a as ::core::ffi::c_int as uint32_t,
    0x346ed9fc as ::core::ffi::c_int as uint32_t,
    0xad678846 as ::core::ffi::c_uint,
    0xda60b8d0 as ::core::ffi::c_uint,
    0x44042d73 as ::core::ffi::c_int as uint32_t,
    0x33031de5 as ::core::ffi::c_int as uint32_t,
    0xaa0a4c5f as ::core::ffi::c_uint,
    0xdd0d7cc9 as ::core::ffi::c_uint,
    0x5005713c as ::core::ffi::c_int as uint32_t,
    0x270241aa as ::core::ffi::c_int as uint32_t,
    0xbe0b1010 as ::core::ffi::c_uint,
    0xc90c2086 as ::core::ffi::c_uint,
    0x5768b525 as ::core::ffi::c_int as uint32_t,
    0x206f85b3 as ::core::ffi::c_int as uint32_t,
    0xb966d409 as ::core::ffi::c_uint,
    0xce61e49f as ::core::ffi::c_uint,
    0x5edef90e as ::core::ffi::c_int as uint32_t,
    0x29d9c998 as ::core::ffi::c_int as uint32_t,
    0xb0d09822 as ::core::ffi::c_uint,
    0xc7d7a8b4 as ::core::ffi::c_uint,
    0x59b33d17 as ::core::ffi::c_int as uint32_t,
    0x2eb40d81 as ::core::ffi::c_int as uint32_t,
    0xb7bd5c3b as ::core::ffi::c_uint,
    0xc0ba6cad as ::core::ffi::c_uint,
    0xedb88320 as ::core::ffi::c_uint,
    0x9abfb3b6 as ::core::ffi::c_uint,
    0x3b6e20c as ::core::ffi::c_int as uint32_t,
    0x74b1d29a as ::core::ffi::c_int as uint32_t,
    0xead54739 as ::core::ffi::c_uint,
    0x9dd277af as ::core::ffi::c_uint,
    0x4db2615 as ::core::ffi::c_int as uint32_t,
    0x73dc1683 as ::core::ffi::c_int as uint32_t,
    0xe3630b12 as ::core::ffi::c_uint,
    0x94643b84 as ::core::ffi::c_uint,
    0xd6d6a3e as ::core::ffi::c_int as uint32_t,
    0x7a6a5aa8 as ::core::ffi::c_int as uint32_t,
    0xe40ecf0b as ::core::ffi::c_uint,
    0x9309ff9d as ::core::ffi::c_uint,
    0xa00ae27 as ::core::ffi::c_int as uint32_t,
    0x7d079eb1 as ::core::ffi::c_int as uint32_t,
    0xf00f9344 as ::core::ffi::c_uint,
    0x8708a3d2 as ::core::ffi::c_uint,
    0x1e01f268 as ::core::ffi::c_int as uint32_t,
    0x6906c2fe as ::core::ffi::c_int as uint32_t,
    0xf762575d as ::core::ffi::c_uint,
    0x806567cb as ::core::ffi::c_uint,
    0x196c3671 as ::core::ffi::c_int as uint32_t,
    0x6e6b06e7 as ::core::ffi::c_int as uint32_t,
    0xfed41b76 as ::core::ffi::c_uint,
    0x89d32be0 as ::core::ffi::c_uint,
    0x10da7a5a as ::core::ffi::c_int as uint32_t,
    0x67dd4acc as ::core::ffi::c_int as uint32_t,
    0xf9b9df6f as ::core::ffi::c_uint,
    0x8ebeeff9 as ::core::ffi::c_uint,
    0x17b7be43 as ::core::ffi::c_int as uint32_t,
    0x60b08ed5 as ::core::ffi::c_int as uint32_t,
    0xd6d6a3e8 as ::core::ffi::c_uint,
    0xa1d1937e as ::core::ffi::c_uint,
    0x38d8c2c4 as ::core::ffi::c_int as uint32_t,
    0x4fdff252 as ::core::ffi::c_int as uint32_t,
    0xd1bb67f1 as ::core::ffi::c_uint,
    0xa6bc5767 as ::core::ffi::c_uint,
    0x3fb506dd as ::core::ffi::c_int as uint32_t,
    0x48b2364b as ::core::ffi::c_int as uint32_t,
    0xd80d2bda as ::core::ffi::c_uint,
    0xaf0a1b4c as ::core::ffi::c_uint,
    0x36034af6 as ::core::ffi::c_int as uint32_t,
    0x41047a60 as ::core::ffi::c_int as uint32_t,
    0xdf60efc3 as ::core::ffi::c_uint,
    0xa867df55 as ::core::ffi::c_uint,
    0x316e8eef as ::core::ffi::c_int as uint32_t,
    0x4669be79 as ::core::ffi::c_int as uint32_t,
    0xcb61b38c as ::core::ffi::c_uint,
    0xbc66831a as ::core::ffi::c_uint,
    0x256fd2a0 as ::core::ffi::c_int as uint32_t,
    0x5268e236 as ::core::ffi::c_int as uint32_t,
    0xcc0c7795 as ::core::ffi::c_uint,
    0xbb0b4703 as ::core::ffi::c_uint,
    0x220216b9 as ::core::ffi::c_int as uint32_t,
    0x5505262f as ::core::ffi::c_int as uint32_t,
    0xc5ba3bbe as ::core::ffi::c_uint,
    0xb2bd0b28 as ::core::ffi::c_uint,
    0x2bb45a92 as ::core::ffi::c_int as uint32_t,
    0x5cb36a04 as ::core::ffi::c_int as uint32_t,
    0xc2d7ffa7 as ::core::ffi::c_uint,
    0xb5d0cf31 as ::core::ffi::c_uint,
    0x2cd99e8b as ::core::ffi::c_int as uint32_t,
    0x5bdeae1d as ::core::ffi::c_int as uint32_t,
    0x9b64c2b0 as ::core::ffi::c_uint,
    0xec63f226 as ::core::ffi::c_uint,
    0x756aa39c as ::core::ffi::c_int as uint32_t,
    0x26d930a as ::core::ffi::c_int as uint32_t,
    0x9c0906a9 as ::core::ffi::c_uint,
    0xeb0e363f as ::core::ffi::c_uint,
    0x72076785 as ::core::ffi::c_int as uint32_t,
    0x5005713 as ::core::ffi::c_int as uint32_t,
    0x95bf4a82 as ::core::ffi::c_uint,
    0xe2b87a14 as ::core::ffi::c_uint,
    0x7bb12bae as ::core::ffi::c_int as uint32_t,
    0xcb61b38 as ::core::ffi::c_int as uint32_t,
    0x92d28e9b as ::core::ffi::c_uint,
    0xe5d5be0d as ::core::ffi::c_uint,
    0x7cdcefb7 as ::core::ffi::c_int as uint32_t,
    0xbdbdf21 as ::core::ffi::c_int as uint32_t,
    0x86d3d2d4 as ::core::ffi::c_uint,
    0xf1d4e242 as ::core::ffi::c_uint,
    0x68ddb3f8 as ::core::ffi::c_int as uint32_t,
    0x1fda836e as ::core::ffi::c_int as uint32_t,
    0x81be16cd as ::core::ffi::c_uint,
    0xf6b9265b as ::core::ffi::c_uint,
    0x6fb077e1 as ::core::ffi::c_int as uint32_t,
    0x18b74777 as ::core::ffi::c_int as uint32_t,
    0x88085ae6 as ::core::ffi::c_uint,
    0xff0f6a70 as ::core::ffi::c_uint,
    0x66063bca as ::core::ffi::c_int as uint32_t,
    0x11010b5c as ::core::ffi::c_int as uint32_t,
    0x8f659eff as ::core::ffi::c_uint,
    0xf862ae69 as ::core::ffi::c_uint,
    0x616bffd3 as ::core::ffi::c_int as uint32_t,
    0x166ccf45 as ::core::ffi::c_int as uint32_t,
    0xa00ae278 as ::core::ffi::c_uint,
    0xd70dd2ee as ::core::ffi::c_uint,
    0x4e048354 as ::core::ffi::c_int as uint32_t,
    0x3903b3c2 as ::core::ffi::c_int as uint32_t,
    0xa7672661 as ::core::ffi::c_uint,
    0xd06016f7 as ::core::ffi::c_uint,
    0x4969474d as ::core::ffi::c_int as uint32_t,
    0x3e6e77db as ::core::ffi::c_int as uint32_t,
    0xaed16a4a as ::core::ffi::c_uint,
    0xd9d65adc as ::core::ffi::c_uint,
    0x40df0b66 as ::core::ffi::c_int as uint32_t,
    0x37d83bf0 as ::core::ffi::c_int as uint32_t,
    0xa9bcae53 as ::core::ffi::c_uint,
    0xdebb9ec5 as ::core::ffi::c_uint,
    0x47b2cf7f as ::core::ffi::c_int as uint32_t,
    0x30b5ffe9 as ::core::ffi::c_int as uint32_t,
    0xbdbdf21c as ::core::ffi::c_uint,
    0xcabac28a as ::core::ffi::c_uint,
    0x53b39330 as ::core::ffi::c_int as uint32_t,
    0x24b4a3a6 as ::core::ffi::c_int as uint32_t,
    0xbad03605 as ::core::ffi::c_uint,
    0xcdd70693 as ::core::ffi::c_uint,
    0x54de5729 as ::core::ffi::c_int as uint32_t,
    0x23d967bf as ::core::ffi::c_int as uint32_t,
    0xb3667a2e as ::core::ffi::c_uint,
    0xc4614ab8 as ::core::ffi::c_uint,
    0x5d681b02 as ::core::ffi::c_int as uint32_t,
    0x2a6f2b94 as ::core::ffi::c_int as uint32_t,
    0xb40bbe37 as ::core::ffi::c_uint,
    0xc30c8ea1 as ::core::ffi::c_uint,
    0x5a05df1b as ::core::ffi::c_int as uint32_t,
    0x2d02ef8d as ::core::ffi::c_int as uint32_t,
];
static mut crc32c_table: [uint32_t; 256] = [
    0 as ::core::ffi::c_int as uint32_t,
    0xf26b8303 as ::core::ffi::c_uint,
    0xe13b70f7 as ::core::ffi::c_uint,
    0x1350f3f4 as ::core::ffi::c_int as uint32_t,
    0xc79a971f as ::core::ffi::c_uint,
    0x35f1141c as ::core::ffi::c_int as uint32_t,
    0x26a1e7e8 as ::core::ffi::c_int as uint32_t,
    0xd4ca64eb as ::core::ffi::c_uint,
    0x8ad958cf as ::core::ffi::c_uint,
    0x78b2dbcc as ::core::ffi::c_int as uint32_t,
    0x6be22838 as ::core::ffi::c_int as uint32_t,
    0x9989ab3b as ::core::ffi::c_uint,
    0x4d43cfd0 as ::core::ffi::c_int as uint32_t,
    0xbf284cd3 as ::core::ffi::c_uint,
    0xac78bf27 as ::core::ffi::c_uint,
    0x5e133c24 as ::core::ffi::c_int as uint32_t,
    0x105ec76f as ::core::ffi::c_int as uint32_t,
    0xe235446c as ::core::ffi::c_uint,
    0xf165b798 as ::core::ffi::c_uint,
    0x30e349b as ::core::ffi::c_int as uint32_t,
    0xd7c45070 as ::core::ffi::c_uint,
    0x25afd373 as ::core::ffi::c_int as uint32_t,
    0x36ff2087 as ::core::ffi::c_int as uint32_t,
    0xc494a384 as ::core::ffi::c_uint,
    0x9a879fa0 as ::core::ffi::c_uint,
    0x68ec1ca3 as ::core::ffi::c_int as uint32_t,
    0x7bbcef57 as ::core::ffi::c_int as uint32_t,
    0x89d76c54 as ::core::ffi::c_uint,
    0x5d1d08bf as ::core::ffi::c_int as uint32_t,
    0xaf768bbc as ::core::ffi::c_uint,
    0xbc267848 as ::core::ffi::c_uint,
    0x4e4dfb4b as ::core::ffi::c_int as uint32_t,
    0x20bd8ede as ::core::ffi::c_int as uint32_t,
    0xd2d60ddd as ::core::ffi::c_uint,
    0xc186fe29 as ::core::ffi::c_uint,
    0x33ed7d2a as ::core::ffi::c_int as uint32_t,
    0xe72719c1 as ::core::ffi::c_uint,
    0x154c9ac2 as ::core::ffi::c_int as uint32_t,
    0x61c6936 as ::core::ffi::c_int as uint32_t,
    0xf477ea35 as ::core::ffi::c_uint,
    0xaa64d611 as ::core::ffi::c_uint,
    0x580f5512 as ::core::ffi::c_int as uint32_t,
    0x4b5fa6e6 as ::core::ffi::c_int as uint32_t,
    0xb93425e5 as ::core::ffi::c_uint,
    0x6dfe410e as ::core::ffi::c_int as uint32_t,
    0x9f95c20d as ::core::ffi::c_uint,
    0x8cc531f9 as ::core::ffi::c_uint,
    0x7eaeb2fa as ::core::ffi::c_int as uint32_t,
    0x30e349b1 as ::core::ffi::c_int as uint32_t,
    0xc288cab2 as ::core::ffi::c_uint,
    0xd1d83946 as ::core::ffi::c_uint,
    0x23b3ba45 as ::core::ffi::c_int as uint32_t,
    0xf779deae as ::core::ffi::c_uint,
    0x5125dad as ::core::ffi::c_int as uint32_t,
    0x1642ae59 as ::core::ffi::c_int as uint32_t,
    0xe4292d5a as ::core::ffi::c_uint,
    0xba3a117e as ::core::ffi::c_uint,
    0x4851927d as ::core::ffi::c_int as uint32_t,
    0x5b016189 as ::core::ffi::c_int as uint32_t,
    0xa96ae28a as ::core::ffi::c_uint,
    0x7da08661 as ::core::ffi::c_int as uint32_t,
    0x8fcb0562 as ::core::ffi::c_uint,
    0x9c9bf696 as ::core::ffi::c_uint,
    0x6ef07595 as ::core::ffi::c_int as uint32_t,
    0x417b1dbc as ::core::ffi::c_int as uint32_t,
    0xb3109ebf as ::core::ffi::c_uint,
    0xa0406d4b as ::core::ffi::c_uint,
    0x522bee48 as ::core::ffi::c_int as uint32_t,
    0x86e18aa3 as ::core::ffi::c_uint,
    0x748a09a0 as ::core::ffi::c_int as uint32_t,
    0x67dafa54 as ::core::ffi::c_int as uint32_t,
    0x95b17957 as ::core::ffi::c_uint,
    0xcba24573 as ::core::ffi::c_uint,
    0x39c9c670 as ::core::ffi::c_int as uint32_t,
    0x2a993584 as ::core::ffi::c_int as uint32_t,
    0xd8f2b687 as ::core::ffi::c_uint,
    0xc38d26c as ::core::ffi::c_int as uint32_t,
    0xfe53516f as ::core::ffi::c_uint,
    0xed03a29b as ::core::ffi::c_uint,
    0x1f682198 as ::core::ffi::c_int as uint32_t,
    0x5125dad3 as ::core::ffi::c_int as uint32_t,
    0xa34e59d0 as ::core::ffi::c_uint,
    0xb01eaa24 as ::core::ffi::c_uint,
    0x42752927 as ::core::ffi::c_int as uint32_t,
    0x96bf4dcc as ::core::ffi::c_uint,
    0x64d4cecf as ::core::ffi::c_int as uint32_t,
    0x77843d3b as ::core::ffi::c_int as uint32_t,
    0x85efbe38 as ::core::ffi::c_uint,
    0xdbfc821c as ::core::ffi::c_uint,
    0x2997011f as ::core::ffi::c_int as uint32_t,
    0x3ac7f2eb as ::core::ffi::c_int as uint32_t,
    0xc8ac71e8 as ::core::ffi::c_uint,
    0x1c661503 as ::core::ffi::c_int as uint32_t,
    0xee0d9600 as ::core::ffi::c_uint,
    0xfd5d65f4 as ::core::ffi::c_uint,
    0xf36e6f7 as ::core::ffi::c_int as uint32_t,
    0x61c69362 as ::core::ffi::c_int as uint32_t,
    0x93ad1061 as ::core::ffi::c_uint,
    0x80fde395 as ::core::ffi::c_uint,
    0x72966096 as ::core::ffi::c_int as uint32_t,
    0xa65c047d as ::core::ffi::c_uint,
    0x5437877e as ::core::ffi::c_int as uint32_t,
    0x4767748a as ::core::ffi::c_int as uint32_t,
    0xb50cf789 as ::core::ffi::c_uint,
    0xeb1fcbad as ::core::ffi::c_uint,
    0x197448ae as ::core::ffi::c_int as uint32_t,
    0xa24bb5a as ::core::ffi::c_int as uint32_t,
    0xf84f3859 as ::core::ffi::c_uint,
    0x2c855cb2 as ::core::ffi::c_int as uint32_t,
    0xdeeedfb1 as ::core::ffi::c_uint,
    0xcdbe2c45 as ::core::ffi::c_uint,
    0x3fd5af46 as ::core::ffi::c_int as uint32_t,
    0x7198540d as ::core::ffi::c_int as uint32_t,
    0x83f3d70e as ::core::ffi::c_uint,
    0x90a324fa as ::core::ffi::c_uint,
    0x62c8a7f9 as ::core::ffi::c_int as uint32_t,
    0xb602c312 as ::core::ffi::c_uint,
    0x44694011 as ::core::ffi::c_int as uint32_t,
    0x5739b3e5 as ::core::ffi::c_int as uint32_t,
    0xa55230e6 as ::core::ffi::c_uint,
    0xfb410cc2 as ::core::ffi::c_uint,
    0x92a8fc1 as ::core::ffi::c_int as uint32_t,
    0x1a7a7c35 as ::core::ffi::c_int as uint32_t,
    0xe811ff36 as ::core::ffi::c_uint,
    0x3cdb9bdd as ::core::ffi::c_int as uint32_t,
    0xceb018de as ::core::ffi::c_uint,
    0xdde0eb2a as ::core::ffi::c_uint,
    0x2f8b6829 as ::core::ffi::c_int as uint32_t,
    0x82f63b78 as ::core::ffi::c_uint,
    0x709db87b as ::core::ffi::c_int as uint32_t,
    0x63cd4b8f as ::core::ffi::c_int as uint32_t,
    0x91a6c88c as ::core::ffi::c_uint,
    0x456cac67 as ::core::ffi::c_int as uint32_t,
    0xb7072f64 as ::core::ffi::c_uint,
    0xa457dc90 as ::core::ffi::c_uint,
    0x563c5f93 as ::core::ffi::c_int as uint32_t,
    0x82f63b7 as ::core::ffi::c_int as uint32_t,
    0xfa44e0b4 as ::core::ffi::c_uint,
    0xe9141340 as ::core::ffi::c_uint,
    0x1b7f9043 as ::core::ffi::c_int as uint32_t,
    0xcfb5f4a8 as ::core::ffi::c_uint,
    0x3dde77ab as ::core::ffi::c_int as uint32_t,
    0x2e8e845f as ::core::ffi::c_int as uint32_t,
    0xdce5075c as ::core::ffi::c_uint,
    0x92a8fc17 as ::core::ffi::c_uint,
    0x60c37f14 as ::core::ffi::c_int as uint32_t,
    0x73938ce0 as ::core::ffi::c_int as uint32_t,
    0x81f80fe3 as ::core::ffi::c_uint,
    0x55326b08 as ::core::ffi::c_int as uint32_t,
    0xa759e80b as ::core::ffi::c_uint,
    0xb4091bff as ::core::ffi::c_uint,
    0x466298fc as ::core::ffi::c_int as uint32_t,
    0x1871a4d8 as ::core::ffi::c_int as uint32_t,
    0xea1a27db as ::core::ffi::c_uint,
    0xf94ad42f as ::core::ffi::c_uint,
    0xb21572c as ::core::ffi::c_int as uint32_t,
    0xdfeb33c7 as ::core::ffi::c_uint,
    0x2d80b0c4 as ::core::ffi::c_int as uint32_t,
    0x3ed04330 as ::core::ffi::c_int as uint32_t,
    0xccbbc033 as ::core::ffi::c_uint,
    0xa24bb5a6 as ::core::ffi::c_uint,
    0x502036a5 as ::core::ffi::c_int as uint32_t,
    0x4370c551 as ::core::ffi::c_int as uint32_t,
    0xb11b4652 as ::core::ffi::c_uint,
    0x65d122b9 as ::core::ffi::c_int as uint32_t,
    0x97baa1ba as ::core::ffi::c_uint,
    0x84ea524e as ::core::ffi::c_uint,
    0x7681d14d as ::core::ffi::c_int as uint32_t,
    0x2892ed69 as ::core::ffi::c_int as uint32_t,
    0xdaf96e6a as ::core::ffi::c_uint,
    0xc9a99d9e as ::core::ffi::c_uint,
    0x3bc21e9d as ::core::ffi::c_int as uint32_t,
    0xef087a76 as ::core::ffi::c_uint,
    0x1d63f975 as ::core::ffi::c_int as uint32_t,
    0xe330a81 as ::core::ffi::c_int as uint32_t,
    0xfc588982 as ::core::ffi::c_uint,
    0xb21572c9 as ::core::ffi::c_uint,
    0x407ef1ca as ::core::ffi::c_int as uint32_t,
    0x532e023e as ::core::ffi::c_int as uint32_t,
    0xa145813d as ::core::ffi::c_uint,
    0x758fe5d6 as ::core::ffi::c_int as uint32_t,
    0x87e466d5 as ::core::ffi::c_uint,
    0x94b49521 as ::core::ffi::c_uint,
    0x66df1622 as ::core::ffi::c_int as uint32_t,
    0x38cc2a06 as ::core::ffi::c_int as uint32_t,
    0xcaa7a905 as ::core::ffi::c_uint,
    0xd9f75af1 as ::core::ffi::c_uint,
    0x2b9cd9f2 as ::core::ffi::c_int as uint32_t,
    0xff56bd19 as ::core::ffi::c_uint,
    0xd3d3e1a as ::core::ffi::c_int as uint32_t,
    0x1e6dcdee as ::core::ffi::c_int as uint32_t,
    0xec064eed as ::core::ffi::c_uint,
    0xc38d26c4 as ::core::ffi::c_uint,
    0x31e6a5c7 as ::core::ffi::c_int as uint32_t,
    0x22b65633 as ::core::ffi::c_int as uint32_t,
    0xd0ddd530 as ::core::ffi::c_uint,
    0x417b1db as ::core::ffi::c_int as uint32_t,
    0xf67c32d8 as ::core::ffi::c_uint,
    0xe52cc12c as ::core::ffi::c_uint,
    0x1747422f as ::core::ffi::c_int as uint32_t,
    0x49547e0b as ::core::ffi::c_int as uint32_t,
    0xbb3ffd08 as ::core::ffi::c_uint,
    0xa86f0efc as ::core::ffi::c_uint,
    0x5a048dff as ::core::ffi::c_int as uint32_t,
    0x8ecee914 as ::core::ffi::c_uint,
    0x7ca56a17 as ::core::ffi::c_int as uint32_t,
    0x6ff599e3 as ::core::ffi::c_int as uint32_t,
    0x9d9e1ae0 as ::core::ffi::c_uint,
    0xd3d3e1ab as ::core::ffi::c_uint,
    0x21b862a8 as ::core::ffi::c_int as uint32_t,
    0x32e8915c as ::core::ffi::c_int as uint32_t,
    0xc083125f as ::core::ffi::c_uint,
    0x144976b4 as ::core::ffi::c_int as uint32_t,
    0xe622f5b7 as ::core::ffi::c_uint,
    0xf5720643 as ::core::ffi::c_uint,
    0x7198540 as ::core::ffi::c_int as uint32_t,
    0x590ab964 as ::core::ffi::c_int as uint32_t,
    0xab613a67 as ::core::ffi::c_uint,
    0xb831c993 as ::core::ffi::c_uint,
    0x4a5a4a90 as ::core::ffi::c_int as uint32_t,
    0x9e902e7b as ::core::ffi::c_uint,
    0x6cfbad78 as ::core::ffi::c_int as uint32_t,
    0x7fab5e8c as ::core::ffi::c_int as uint32_t,
    0x8dc0dd8f as ::core::ffi::c_uint,
    0xe330a81a as ::core::ffi::c_uint,
    0x115b2b19 as ::core::ffi::c_int as uint32_t,
    0x20bd8ed as ::core::ffi::c_int as uint32_t,
    0xf0605bee as ::core::ffi::c_uint,
    0x24aa3f05 as ::core::ffi::c_int as uint32_t,
    0xd6c1bc06 as ::core::ffi::c_uint,
    0xc5914ff2 as ::core::ffi::c_uint,
    0x37faccf1 as ::core::ffi::c_int as uint32_t,
    0x69e9f0d5 as ::core::ffi::c_int as uint32_t,
    0x9b8273d6 as ::core::ffi::c_uint,
    0x88d28022 as ::core::ffi::c_uint,
    0x7ab90321 as ::core::ffi::c_int as uint32_t,
    0xae7367ca as ::core::ffi::c_uint,
    0x5c18e4c9 as ::core::ffi::c_int as uint32_t,
    0x4f48173d as ::core::ffi::c_int as uint32_t,
    0xbd23943e as ::core::ffi::c_uint,
    0xf36e6f75 as ::core::ffi::c_uint,
    0x105ec76 as ::core::ffi::c_int as uint32_t,
    0x12551f82 as ::core::ffi::c_int as uint32_t,
    0xe03e9c81 as ::core::ffi::c_uint,
    0x34f4f86a as ::core::ffi::c_int as uint32_t,
    0xc69f7b69 as ::core::ffi::c_uint,
    0xd5cf889d as ::core::ffi::c_uint,
    0x27a40b9e as ::core::ffi::c_int as uint32_t,
    0x79b737ba as ::core::ffi::c_int as uint32_t,
    0x8bdcb4b9 as ::core::ffi::c_uint,
    0x988c474d as ::core::ffi::c_uint,
    0x6ae7c44e as ::core::ffi::c_int as uint32_t,
    0xbe2da0a5 as ::core::ffi::c_uint,
    0x4c4623a6 as ::core::ffi::c_int as uint32_t,
    0x5f16d052 as ::core::ffi::c_int as uint32_t,
    0xad7d5351 as ::core::ffi::c_uint,
];
unsafe extern "C" fn run_static_initializers() {
    php_hash_crc32_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"crc32\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_CRC32_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_CRC32Init as unsafe extern "C" fn(*mut PHP_CRC32_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_CRC32_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_CRC32Update
                    as unsafe extern "C" fn(
                        *mut PHP_CRC32_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_CRC32_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_CRC32LEFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_CRC32_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_CRC32_CTX,
                        *mut PHP_CRC32_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_CRC32Copy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_CRC32_CTX,
                        *mut PHP_CRC32_CTX,
                    ) -> zend_result,
            )),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_CRC32_SPEC.as_ptr(),
            digest_size: 4 as size_t,
            block_size: 4 as size_t,
            context_size: ::core::mem::size_of::<PHP_CRC32_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
    php_hash_crc32b_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"crc32b\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_CRC32_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_CRC32Init as unsafe extern "C" fn(*mut PHP_CRC32_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_CRC32_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_CRC32BUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_CRC32_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_CRC32_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_CRC32BEFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_CRC32_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_CRC32_CTX,
                        *mut PHP_CRC32_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_CRC32Copy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_CRC32_CTX,
                        *mut PHP_CRC32_CTX,
                    ) -> zend_result,
            )),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_CRC32_SPEC.as_ptr(),
            digest_size: 4 as size_t,
            block_size: 4 as size_t,
            context_size: ::core::mem::size_of::<PHP_CRC32_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
    php_hash_crc32c_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"crc32c\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_CRC32_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_CRC32Init as unsafe extern "C" fn(*mut PHP_CRC32_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_CRC32_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_CRC32CUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_CRC32_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_CRC32_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_CRC32BEFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_CRC32_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_CRC32_CTX,
                        *mut PHP_CRC32_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_CRC32Copy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_CRC32_CTX,
                        *mut PHP_CRC32_CTX,
                    ) -> zend_result,
            )),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_CRC32_SPEC.as_ptr(),
            digest_size: 4 as size_t,
            block_size: 4 as size_t,
            context_size: ::core::mem::size_of::<PHP_CRC32_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
