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
    fn php_hash_unserialize(
        context: *mut php_hashcontext_object,
        magic: zend_long,
        zv: *const zval,
    ) -> hash_spec_result;
    fn PHP_SHA1InitArgs(_: *mut PHP_SHA1_CTX, _: *mut HashTable);
    fn PHP_SHA1Update(_: *mut PHP_SHA1_CTX, _: *const ::core::ffi::c_uchar, _: size_t);
    fn PHP_SHA1Final(_: *mut ::core::ffi::c_uchar, _: *mut PHP_SHA1_CTX);
    fn SHA256_Transform_sse2(
        state: *mut uint32_t,
        block: *const uint8_t,
        W: *mut uint32_t,
        S: *mut uint32_t,
    );
    fn SHA256_Transform_shani(state: *mut uint32_t, block: *const uint8_t);
    fn zend_cpu_supports(feature: zend_cpu_feature) -> ::core::ffi::c_int;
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
pub struct PHP_SHA1_CTX {
    pub state: [uint32_t; 5],
    pub count: [uint32_t; 2],
    pub buffer: [::core::ffi::c_uchar; 64],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_SHA224_CTX {
    pub state: [uint32_t; 8],
    pub count: [uint32_t; 2],
    pub buffer: [::core::ffi::c_uchar; 64],
}
pub type zend_cpu_feature = _zend_cpu_feature;
pub type _zend_cpu_feature = ::core::ffi::c_uint;
pub const ZEND_CPU_FEATURE_TM: _zend_cpu_feature = 2684354560;
pub const ZEND_CPU_FEATURE_HT: _zend_cpu_feature = 2415919104;
pub const ZEND_CPU_FEATURE_SS: _zend_cpu_feature = 2281701376;
pub const ZEND_CPU_FEATURE_SSE2: _zend_cpu_feature = 2214592512;
pub const ZEND_CPU_FEATURE_SSE: _zend_cpu_feature = 2181038080;
pub const ZEND_CPU_FEATURE_FXSR: _zend_cpu_feature = 2164260864;
pub const ZEND_CPU_FEATURE_MMX: _zend_cpu_feature = 2155872256;
pub const ZEND_CPU_FEATURE_ACPI: _zend_cpu_feature = 2151677952;
pub const ZEND_CPU_FEATURE_DS: _zend_cpu_feature = 2149580800;
pub const ZEND_CPU_FEATURE_CLFLUSH: _zend_cpu_feature = 2148007936;
pub const ZEND_CPU_FEATURE_PN: _zend_cpu_feature = 2147745792;
pub const ZEND_CPU_FEATURE_PSE36: _zend_cpu_feature = 2147614720;
pub const ZEND_CPU_FEATURE_PAT: _zend_cpu_feature = 2147549184;
pub const ZEND_CPU_FEATURE_CMOV: _zend_cpu_feature = 2147516416;
pub const ZEND_CPU_FEATURE_MCA: _zend_cpu_feature = 2147500032;
pub const ZEND_CPU_FEATURE_PGE: _zend_cpu_feature = 2147491840;
pub const ZEND_CPU_FEATURE_MTRR: _zend_cpu_feature = 2147487744;
pub const ZEND_CPU_FEATURE_SEP: _zend_cpu_feature = 2147485696;
pub const ZEND_CPU_FEATURE_APIC: _zend_cpu_feature = 2147484160;
pub const ZEND_CPU_FEATURE_CX8: _zend_cpu_feature = 2147483904;
pub const ZEND_CPU_FEATURE_MCE: _zend_cpu_feature = 2147483776;
pub const ZEND_CPU_FEATURE_PAE: _zend_cpu_feature = 2147483712;
pub const ZEND_CPU_FEATURE_MSR: _zend_cpu_feature = 2147483680;
pub const ZEND_CPU_FEATURE_TSC: _zend_cpu_feature = 2147483664;
pub const ZEND_CPU_FEATURE_PSE: _zend_cpu_feature = 2147483656;
pub const ZEND_CPU_FEATURE_DE: _zend_cpu_feature = 2147483652;
pub const ZEND_CPU_FEATURE_VME: _zend_cpu_feature = 2147483650;
pub const ZEND_CPU_FEATURE_FPU: _zend_cpu_feature = 2147483649;
pub const ZEND_CPU_FEATURE_SHA: _zend_cpu_feature = 1610612736;
pub const ZEND_CPU_FEATURE_AVX512CD: _zend_cpu_feature = 1342177280;
pub const ZEND_CPU_FEATURE_AVX512DQ: _zend_cpu_feature = 1073872896;
pub const ZEND_CPU_FEATURE_AVX512F: _zend_cpu_feature = 1073807360;
pub const ZEND_CPU_FEATURE_AVX2: _zend_cpu_feature = 1073741856;
pub const ZEND_CPU_FEATURE_F16C: _zend_cpu_feature = 536870912;
pub const ZEND_CPU_FEATURE_AVX: _zend_cpu_feature = 268435456;
pub const ZEND_CPU_FEATURE_OSXSAVE: _zend_cpu_feature = 134217728;
pub const ZEND_CPU_FEATURE_XSAVE: _zend_cpu_feature = 67108864;
pub const ZEND_CPU_FEATURE_AES: _zend_cpu_feature = 33554432;
pub const ZEND_CPU_FEATURE_TSC_DEADLINE: _zend_cpu_feature = 16777216;
pub const ZEND_CPU_FEATURE_POPCNT: _zend_cpu_feature = 8388608;
pub const ZEND_CPU_FEATURE_MOVBE: _zend_cpu_feature = 4194304;
pub const ZEND_CPU_FEATURE_X2APIC: _zend_cpu_feature = 2097152;
pub const ZEND_CPU_FEATURE_SSE42: _zend_cpu_feature = 1048576;
pub const ZEND_CPU_FEATURE_SSE41: _zend_cpu_feature = 524288;
pub const ZEND_CPU_FEATURE_DCA: _zend_cpu_feature = 262144;
pub const ZEND_CPU_FEATURE_PCID: _zend_cpu_feature = 131072;
pub const ZEND_CPU_FEATURE_PDCM: _zend_cpu_feature = 32768;
pub const ZEND_CPU_FEATURE_XTPR: _zend_cpu_feature = 16384;
pub const ZEND_CPU_FEATURE_CX16: _zend_cpu_feature = 8192;
pub const ZEND_CPU_FEATURE_FMA: _zend_cpu_feature = 4096;
pub const ZEND_CPU_FEATURE_SDBG: _zend_cpu_feature = 2048;
pub const ZEND_CPU_FEATURE_CID: _zend_cpu_feature = 1024;
pub const ZEND_CPU_FEATURE_SSSE3: _zend_cpu_feature = 512;
pub const ZEND_CPU_FEATURE_TM2: _zend_cpu_feature = 256;
pub const ZEND_CPU_FEATURE_EST: _zend_cpu_feature = 128;
pub const ZEND_CPU_FEATURE_SMX: _zend_cpu_feature = 64;
pub const ZEND_CPU_FEATURE_VMX: _zend_cpu_feature = 32;
pub const ZEND_CPU_FEATURE_DSCPL: _zend_cpu_feature = 16;
pub const ZEND_CPU_FEATURE_MONITOR: _zend_cpu_feature = 8;
pub const ZEND_CPU_FEATURE_DTES64: _zend_cpu_feature = 4;
pub const ZEND_CPU_FEATURE_PCLMULQDQ: _zend_cpu_feature = 2;
pub const ZEND_CPU_FEATURE_SSE3: _zend_cpu_feature = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_SHA256_CTX {
    pub state: [uint32_t; 8],
    pub count: [uint32_t; 2],
    pub buffer: [::core::ffi::c_uchar; 64],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_SHA384_CTX {
    pub state: [uint64_t; 8],
    pub count: [uint64_t; 2],
    pub buffer: [::core::ffi::c_uchar; 128],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_SHA512_CTX {
    pub state: [uint64_t; 8],
    pub count: [uint64_t; 2],
    pub buffer: [::core::ffi::c_uchar; 128],
}
static mut PADDING: [::core::ffi::c_uchar; 128] = [
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
unsafe extern "C" fn SHAEncode32(
    mut output: *mut ::core::ffi::c_uchar,
    mut input: *mut uint32_t,
    mut len: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while j < len {
        *output.offset(j as isize) = (*input.offset(i as isize) >> 24 as ::core::ffi::c_int
            & 0xff as uint32_t) as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(2 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(3 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) & 0xff as uint32_t) as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
        j = j.wrapping_add(4 as ::core::ffi::c_uint);
    }
}
unsafe extern "C" fn SHADecode32(
    mut output: *mut uint32_t,
    mut input: *const ::core::ffi::c_uchar,
    mut len: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while j < len {
        *output.offset(i as isize) =
            *input.offset(j.wrapping_add(3 as ::core::ffi::c_uint) as isize) as uint32_t
                | (*input.offset(j.wrapping_add(2 as ::core::ffi::c_uint) as isize) as uint32_t)
                    << 8 as ::core::ffi::c_int
                | (*input.offset(j.wrapping_add(1 as ::core::ffi::c_uint) as isize) as uint32_t)
                    << 16 as ::core::ffi::c_int
                | (*input.offset(j as isize) as uint32_t) << 24 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
        j = j.wrapping_add(4 as ::core::ffi::c_uint);
    }
}
#[no_mangle]
pub static mut php_hash_sha1_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_sha256_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_sha224_ops: php_hash_ops = _php_hash_ops {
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
static mut SHA256_K: [uint32_t; 64] = [
    0x428a2f98 as ::core::ffi::c_int as uint32_t,
    0x71374491 as ::core::ffi::c_int as uint32_t,
    0xb5c0fbcf as ::core::ffi::c_uint,
    0xe9b5dba5 as ::core::ffi::c_uint,
    0x3956c25b as ::core::ffi::c_int as uint32_t,
    0x59f111f1 as ::core::ffi::c_int as uint32_t,
    0x923f82a4 as ::core::ffi::c_uint,
    0xab1c5ed5 as ::core::ffi::c_uint,
    0xd807aa98 as ::core::ffi::c_uint,
    0x12835b01 as ::core::ffi::c_int as uint32_t,
    0x243185be as ::core::ffi::c_int as uint32_t,
    0x550c7dc3 as ::core::ffi::c_int as uint32_t,
    0x72be5d74 as ::core::ffi::c_int as uint32_t,
    0x80deb1fe as ::core::ffi::c_uint,
    0x9bdc06a7 as ::core::ffi::c_uint,
    0xc19bf174 as ::core::ffi::c_uint,
    0xe49b69c1 as ::core::ffi::c_uint,
    0xefbe4786 as ::core::ffi::c_uint,
    0xfc19dc6 as ::core::ffi::c_int as uint32_t,
    0x240ca1cc as ::core::ffi::c_int as uint32_t,
    0x2de92c6f as ::core::ffi::c_int as uint32_t,
    0x4a7484aa as ::core::ffi::c_int as uint32_t,
    0x5cb0a9dc as ::core::ffi::c_int as uint32_t,
    0x76f988da as ::core::ffi::c_int as uint32_t,
    0x983e5152 as ::core::ffi::c_uint,
    0xa831c66d as ::core::ffi::c_uint,
    0xb00327c8 as ::core::ffi::c_uint,
    0xbf597fc7 as ::core::ffi::c_uint,
    0xc6e00bf3 as ::core::ffi::c_uint,
    0xd5a79147 as ::core::ffi::c_uint,
    0x6ca6351 as ::core::ffi::c_int as uint32_t,
    0x14292967 as ::core::ffi::c_int as uint32_t,
    0x27b70a85 as ::core::ffi::c_int as uint32_t,
    0x2e1b2138 as ::core::ffi::c_int as uint32_t,
    0x4d2c6dfc as ::core::ffi::c_int as uint32_t,
    0x53380d13 as ::core::ffi::c_int as uint32_t,
    0x650a7354 as ::core::ffi::c_int as uint32_t,
    0x766a0abb as ::core::ffi::c_int as uint32_t,
    0x81c2c92e as ::core::ffi::c_uint,
    0x92722c85 as ::core::ffi::c_uint,
    0xa2bfe8a1 as ::core::ffi::c_uint,
    0xa81a664b as ::core::ffi::c_uint,
    0xc24b8b70 as ::core::ffi::c_uint,
    0xc76c51a3 as ::core::ffi::c_uint,
    0xd192e819 as ::core::ffi::c_uint,
    0xd6990624 as ::core::ffi::c_uint,
    0xf40e3585 as ::core::ffi::c_uint,
    0x106aa070 as ::core::ffi::c_int as uint32_t,
    0x19a4c116 as ::core::ffi::c_int as uint32_t,
    0x1e376c08 as ::core::ffi::c_int as uint32_t,
    0x2748774c as ::core::ffi::c_int as uint32_t,
    0x34b0bcb5 as ::core::ffi::c_int as uint32_t,
    0x391c0cb3 as ::core::ffi::c_int as uint32_t,
    0x4ed8aa4a as ::core::ffi::c_int as uint32_t,
    0x5b9cca4f as ::core::ffi::c_int as uint32_t,
    0x682e6ff3 as ::core::ffi::c_int as uint32_t,
    0x748f82ee as ::core::ffi::c_int as uint32_t,
    0x78a5636f as ::core::ffi::c_int as uint32_t,
    0x84c87814 as ::core::ffi::c_uint,
    0x8cc70208 as ::core::ffi::c_uint,
    0x90befffa as ::core::ffi::c_uint,
    0xa4506ceb as ::core::ffi::c_uint,
    0xbef9a3f7 as ::core::ffi::c_uint,
    0xc67178f2 as ::core::ffi::c_uint,
];
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA256InitArgs(
    mut context: *mut PHP_SHA256_CTX,
    mut args: *mut HashTable,
) {
    (*context).count[1 as ::core::ffi::c_int as usize] = 0 as uint32_t;
    (*context).count[0 as ::core::ffi::c_int as usize] =
        (*context).count[1 as ::core::ffi::c_int as usize];
    (*context).state[0 as ::core::ffi::c_int as usize] = 0x6a09e667 as uint32_t;
    (*context).state[1 as ::core::ffi::c_int as usize] =
        0xbb67ae85 as ::core::ffi::c_uint as uint32_t;
    (*context).state[2 as ::core::ffi::c_int as usize] = 0x3c6ef372 as uint32_t;
    (*context).state[3 as ::core::ffi::c_int as usize] =
        0xa54ff53a as ::core::ffi::c_uint as uint32_t;
    (*context).state[4 as ::core::ffi::c_int as usize] = 0x510e527f as uint32_t;
    (*context).state[5 as ::core::ffi::c_int as usize] =
        0x9b05688c as ::core::ffi::c_uint as uint32_t;
    (*context).state[6 as ::core::ffi::c_int as usize] = 0x1f83d9ab as uint32_t;
    (*context).state[7 as ::core::ffi::c_int as usize] = 0x5be0cd19 as uint32_t;
}
unsafe extern "C" fn SHA256Transform(
    mut state: *mut uint32_t,
    mut block: *const ::core::ffi::c_uchar,
) {
    if zend_cpu_supports(ZEND_CPU_FEATURE_SSSE3) != 0
        && zend_cpu_supports(ZEND_CPU_FEATURE_SHA) != 0
    {
        SHA256_Transform_shani(state as *mut uint32_t, block as *const uint8_t);
        return;
    }
    let mut tmp32: [uint32_t; 72] = [0; 72];
    SHA256_Transform_sse2(
        state as *mut uint32_t,
        block as *const uint8_t,
        (&raw mut tmp32 as *mut uint32_t).offset(0 as ::core::ffi::c_int as isize) as *mut uint32_t,
        (&raw mut tmp32 as *mut uint32_t).offset(64 as ::core::ffi::c_int as isize)
            as *mut uint32_t,
    );
    explicit_bzero(
        &raw mut tmp32 as *mut uint32_t as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 72]>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA224InitArgs(
    mut context: *mut PHP_SHA224_CTX,
    mut args: *mut HashTable,
) {
    (*context).count[1 as ::core::ffi::c_int as usize] = 0 as uint32_t;
    (*context).count[0 as ::core::ffi::c_int as usize] =
        (*context).count[1 as ::core::ffi::c_int as usize];
    (*context).state[0 as ::core::ffi::c_int as usize] =
        0xc1059ed8 as ::core::ffi::c_uint as uint32_t;
    (*context).state[1 as ::core::ffi::c_int as usize] = 0x367cd507 as uint32_t;
    (*context).state[2 as ::core::ffi::c_int as usize] = 0x3070dd17 as uint32_t;
    (*context).state[3 as ::core::ffi::c_int as usize] =
        0xf70e5939 as ::core::ffi::c_uint as uint32_t;
    (*context).state[4 as ::core::ffi::c_int as usize] =
        0xffc00b31 as ::core::ffi::c_uint as uint32_t;
    (*context).state[5 as ::core::ffi::c_int as usize] = 0x68581511 as uint32_t;
    (*context).state[6 as ::core::ffi::c_int as usize] = 0x64f98fa7 as uint32_t;
    (*context).state[7 as ::core::ffi::c_int as usize] =
        0xbefa4fa4 as ::core::ffi::c_uint as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA224Update(
    mut context: *mut PHP_SHA224_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut inputLen: size_t,
) {
    let mut index: ::core::ffi::c_uint = 0;
    let mut partLen: ::core::ffi::c_uint = 0;
    let mut i: size_t = 0;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x3f as uint32_t) as ::core::ffi::c_uint;
    (*context).count[0 as ::core::ffi::c_int as usize] = (*context).count
        [0 as ::core::ffi::c_int as usize]
        .wrapping_add((inputLen as uint32_t) << 3 as ::core::ffi::c_int);
    if (*context).count[0 as ::core::ffi::c_int as usize]
        < (inputLen as uint32_t) << 3 as ::core::ffi::c_int
    {
        (*context).count[1 as ::core::ffi::c_int as usize] =
            (*context).count[1 as ::core::ffi::c_int as usize].wrapping_add(1);
    }
    (*context).count[1 as ::core::ffi::c_int as usize] = (*context).count
        [1 as ::core::ffi::c_int as usize]
        .wrapping_add((inputLen >> 29 as ::core::ffi::c_int) as uint32_t);
    partLen = (64 as ::core::ffi::c_uint).wrapping_sub(index);
    if inputLen >= partLen as size_t {
        memcpy(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            input as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            partLen as size_t,
        );
        SHA256Transform(
            &raw mut (*context).state as *mut uint32_t,
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_uchar,
        );
        i = partLen as size_t;
        while i.wrapping_add(63 as size_t) < inputLen {
            SHA256Transform(
                &raw mut (*context).state as *mut uint32_t,
                input.offset(i as isize) as *const ::core::ffi::c_uchar,
            );
            i = i.wrapping_add(64 as size_t);
        }
        index = 0 as ::core::ffi::c_uint;
    } else {
        i = 0 as size_t;
    }
    memcpy(
        (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
            as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        input.offset(i as isize) as *const ::core::ffi::c_uchar as *mut ::core::ffi::c_uchar
            as *const ::core::ffi::c_void,
        inputLen.wrapping_sub(i),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA224Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_SHA224_CTX,
) {
    let mut bits: [::core::ffi::c_uchar; 8] = [0; 8];
    let mut index: ::core::ffi::c_uint = 0;
    let mut padLen: ::core::ffi::c_uint = 0;
    bits[7 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[6 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[5 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[4 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[3 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[2 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[1 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[0 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x3f as uint32_t) as ::core::ffi::c_uint;
    padLen = if index < 56 as ::core::ffi::c_uint {
        (56 as ::core::ffi::c_uint).wrapping_sub(index)
    } else {
        (120 as ::core::ffi::c_uint).wrapping_sub(index)
    };
    PHP_SHA224Update(
        context,
        &raw const PADDING as *const ::core::ffi::c_uchar,
        padLen as size_t,
    );
    PHP_SHA224Update(
        context,
        &raw mut bits as *mut ::core::ffi::c_uchar,
        8 as size_t,
    );
    SHAEncode32(
        digest as *mut ::core::ffi::c_uchar,
        &raw mut (*context).state as *mut uint32_t,
        28 as ::core::ffi::c_uint,
    );
    explicit_bzero(
        context as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_SHA224_CTX>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA256Update(
    mut context: *mut PHP_SHA256_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut inputLen: size_t,
) {
    let mut index: ::core::ffi::c_uint = 0;
    let mut partLen: ::core::ffi::c_uint = 0;
    let mut i: size_t = 0;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x3f as uint32_t) as ::core::ffi::c_uint;
    (*context).count[0 as ::core::ffi::c_int as usize] = (*context).count
        [0 as ::core::ffi::c_int as usize]
        .wrapping_add((inputLen as uint32_t) << 3 as ::core::ffi::c_int);
    if (*context).count[0 as ::core::ffi::c_int as usize]
        < (inputLen as uint32_t) << 3 as ::core::ffi::c_int
    {
        (*context).count[1 as ::core::ffi::c_int as usize] =
            (*context).count[1 as ::core::ffi::c_int as usize].wrapping_add(1);
    }
    (*context).count[1 as ::core::ffi::c_int as usize] = (*context).count
        [1 as ::core::ffi::c_int as usize]
        .wrapping_add((inputLen >> 29 as ::core::ffi::c_int) as uint32_t);
    partLen = (64 as ::core::ffi::c_uint).wrapping_sub(index);
    if inputLen >= partLen as size_t {
        memcpy(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            input as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            partLen as size_t,
        );
        SHA256Transform(
            &raw mut (*context).state as *mut uint32_t,
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_uchar,
        );
        i = partLen as size_t;
        while i.wrapping_add(63 as size_t) < inputLen {
            SHA256Transform(
                &raw mut (*context).state as *mut uint32_t,
                input.offset(i as isize) as *const ::core::ffi::c_uchar,
            );
            i = i.wrapping_add(64 as size_t);
        }
        index = 0 as ::core::ffi::c_uint;
    } else {
        i = 0 as size_t;
    }
    memcpy(
        (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
            as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        input.offset(i as isize) as *const ::core::ffi::c_uchar as *mut ::core::ffi::c_uchar
            as *const ::core::ffi::c_void,
        inputLen.wrapping_sub(i),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA256Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_SHA256_CTX,
) {
    let mut bits: [::core::ffi::c_uchar; 8] = [0; 8];
    let mut index: ::core::ffi::c_uint = 0;
    let mut padLen: ::core::ffi::c_uint = 0;
    bits[7 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[6 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[5 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[4 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[3 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[2 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[1 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    bits[0 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint32_t) as ::core::ffi::c_uchar;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x3f as uint32_t) as ::core::ffi::c_uint;
    padLen = if index < 56 as ::core::ffi::c_uint {
        (56 as ::core::ffi::c_uint).wrapping_sub(index)
    } else {
        (120 as ::core::ffi::c_uint).wrapping_sub(index)
    };
    PHP_SHA256Update(
        context,
        &raw const PADDING as *const ::core::ffi::c_uchar,
        padLen as size_t,
    );
    PHP_SHA256Update(
        context,
        &raw mut bits as *mut ::core::ffi::c_uchar,
        8 as size_t,
    );
    SHAEncode32(
        digest as *mut ::core::ffi::c_uchar,
        &raw mut (*context).state as *mut uint32_t,
        32 as ::core::ffi::c_uint,
    );
    explicit_bzero(
        context as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_SHA256_CTX>() as size_t,
    );
}
static mut SHA512_K: [uint64_t; 128] = [
    0x428a2f98d728ae22 as ::core::ffi::c_long as uint64_t,
    0x7137449123ef65cd as ::core::ffi::c_long as uint64_t,
    0xb5c0fbcfec4d3b2f as ::core::ffi::c_ulong,
    0xe9b5dba58189dbbc as ::core::ffi::c_ulong,
    0x3956c25bf348b538 as ::core::ffi::c_long as uint64_t,
    0x59f111f1b605d019 as ::core::ffi::c_long as uint64_t,
    0x923f82a4af194f9b as ::core::ffi::c_ulong,
    0xab1c5ed5da6d8118 as ::core::ffi::c_ulong,
    0xd807aa98a3030242 as ::core::ffi::c_ulong,
    0x12835b0145706fbe as ::core::ffi::c_long as uint64_t,
    0x243185be4ee4b28c as ::core::ffi::c_long as uint64_t,
    0x550c7dc3d5ffb4e2 as ::core::ffi::c_long as uint64_t,
    0x72be5d74f27b896f as ::core::ffi::c_long as uint64_t,
    0x80deb1fe3b1696b1 as ::core::ffi::c_ulong,
    0x9bdc06a725c71235 as ::core::ffi::c_ulong,
    0xc19bf174cf692694 as ::core::ffi::c_ulong,
    0xe49b69c19ef14ad2 as ::core::ffi::c_ulong,
    0xefbe4786384f25e3 as ::core::ffi::c_ulong,
    0xfc19dc68b8cd5b5 as ::core::ffi::c_long as uint64_t,
    0x240ca1cc77ac9c65 as ::core::ffi::c_long as uint64_t,
    0x2de92c6f592b0275 as ::core::ffi::c_long as uint64_t,
    0x4a7484aa6ea6e483 as ::core::ffi::c_long as uint64_t,
    0x5cb0a9dcbd41fbd4 as ::core::ffi::c_long as uint64_t,
    0x76f988da831153b5 as ::core::ffi::c_long as uint64_t,
    0x983e5152ee66dfab as ::core::ffi::c_ulong,
    0xa831c66d2db43210 as ::core::ffi::c_ulong,
    0xb00327c898fb213f as ::core::ffi::c_ulong,
    0xbf597fc7beef0ee4 as ::core::ffi::c_ulong,
    0xc6e00bf33da88fc2 as ::core::ffi::c_ulong,
    0xd5a79147930aa725 as ::core::ffi::c_ulong,
    0x6ca6351e003826f as ::core::ffi::c_long as uint64_t,
    0x142929670a0e6e70 as ::core::ffi::c_long as uint64_t,
    0x27b70a8546d22ffc as ::core::ffi::c_long as uint64_t,
    0x2e1b21385c26c926 as ::core::ffi::c_long as uint64_t,
    0x4d2c6dfc5ac42aed as ::core::ffi::c_long as uint64_t,
    0x53380d139d95b3df as ::core::ffi::c_long as uint64_t,
    0x650a73548baf63de as ::core::ffi::c_long as uint64_t,
    0x766a0abb3c77b2a8 as ::core::ffi::c_long as uint64_t,
    0x81c2c92e47edaee6 as ::core::ffi::c_ulong,
    0x92722c851482353b as ::core::ffi::c_ulong,
    0xa2bfe8a14cf10364 as ::core::ffi::c_ulong,
    0xa81a664bbc423001 as ::core::ffi::c_ulong,
    0xc24b8b70d0f89791 as ::core::ffi::c_ulong,
    0xc76c51a30654be30 as ::core::ffi::c_ulong,
    0xd192e819d6ef5218 as ::core::ffi::c_ulong,
    0xd69906245565a910 as ::core::ffi::c_ulong,
    0xf40e35855771202a as ::core::ffi::c_ulong,
    0x106aa07032bbd1b8 as ::core::ffi::c_long as uint64_t,
    0x19a4c116b8d2d0c8 as ::core::ffi::c_long as uint64_t,
    0x1e376c085141ab53 as ::core::ffi::c_long as uint64_t,
    0x2748774cdf8eeb99 as ::core::ffi::c_long as uint64_t,
    0x34b0bcb5e19b48a8 as ::core::ffi::c_long as uint64_t,
    0x391c0cb3c5c95a63 as ::core::ffi::c_long as uint64_t,
    0x4ed8aa4ae3418acb as ::core::ffi::c_long as uint64_t,
    0x5b9cca4f7763e373 as ::core::ffi::c_long as uint64_t,
    0x682e6ff3d6b2b8a3 as ::core::ffi::c_long as uint64_t,
    0x748f82ee5defb2fc as ::core::ffi::c_long as uint64_t,
    0x78a5636f43172f60 as ::core::ffi::c_long as uint64_t,
    0x84c87814a1f0ab72 as ::core::ffi::c_ulong,
    0x8cc702081a6439ec as ::core::ffi::c_ulong,
    0x90befffa23631e28 as ::core::ffi::c_ulong,
    0xa4506cebde82bde9 as ::core::ffi::c_ulong,
    0xbef9a3f7b2c67915 as ::core::ffi::c_ulong,
    0xc67178f2e372532b as ::core::ffi::c_ulong,
    0xca273eceea26619c as ::core::ffi::c_ulong,
    0xd186b8c721c0c207 as ::core::ffi::c_ulong,
    0xeada7dd6cde0eb1e as ::core::ffi::c_ulong,
    0xf57d4f7fee6ed178 as ::core::ffi::c_ulong,
    0x6f067aa72176fba as ::core::ffi::c_long as uint64_t,
    0xa637dc5a2c898a6 as ::core::ffi::c_long as uint64_t,
    0x113f9804bef90dae as ::core::ffi::c_long as uint64_t,
    0x1b710b35131c471b as ::core::ffi::c_long as uint64_t,
    0x28db77f523047d84 as ::core::ffi::c_long as uint64_t,
    0x32caab7b40c72493 as ::core::ffi::c_long as uint64_t,
    0x3c9ebe0a15c9bebc as ::core::ffi::c_long as uint64_t,
    0x431d67c49c100d4c as ::core::ffi::c_long as uint64_t,
    0x4cc5d4becb3e42b6 as ::core::ffi::c_long as uint64_t,
    0x597f299cfc657e2a as ::core::ffi::c_long as uint64_t,
    0x5fcb6fab3ad6faec as ::core::ffi::c_long as uint64_t,
    0x6c44198c4a475817 as ::core::ffi::c_long as uint64_t,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];
unsafe extern "C" fn SHAEncode64(
    mut output: *mut ::core::ffi::c_uchar,
    mut input: *mut uint64_t,
    mut len: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while j < len {
        *output.offset(j as isize) = (*input.offset(i as isize) >> 56 as ::core::ffi::c_int
            & 0xff as uint64_t) as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 48 as ::core::ffi::c_int & 0xff as uint64_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(2 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 40 as ::core::ffi::c_int & 0xff as uint64_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(3 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 32 as ::core::ffi::c_int & 0xff as uint64_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(4 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 24 as ::core::ffi::c_int & 0xff as uint64_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(5 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 16 as ::core::ffi::c_int & 0xff as uint64_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(6 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 8 as ::core::ffi::c_int & 0xff as uint64_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(7 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) & 0xff as uint64_t) as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
        j = j.wrapping_add(8 as ::core::ffi::c_uint);
    }
}
unsafe extern "C" fn SHADecode64(
    mut output: *mut uint64_t,
    mut input: *const ::core::ffi::c_uchar,
    mut len: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while j < len {
        *output.offset(i as isize) =
            *input.offset(j.wrapping_add(7 as ::core::ffi::c_uint) as isize) as uint64_t
                | (*input.offset(j.wrapping_add(6 as ::core::ffi::c_uint) as isize) as uint64_t)
                    << 8 as ::core::ffi::c_int
                | (*input.offset(j.wrapping_add(5 as ::core::ffi::c_uint) as isize) as uint64_t)
                    << 16 as ::core::ffi::c_int
                | (*input.offset(j.wrapping_add(4 as ::core::ffi::c_uint) as isize) as uint64_t)
                    << 24 as ::core::ffi::c_int
                | (*input.offset(j.wrapping_add(3 as ::core::ffi::c_uint) as isize) as uint64_t)
                    << 32 as ::core::ffi::c_int
                | (*input.offset(j.wrapping_add(2 as ::core::ffi::c_uint) as isize) as uint64_t)
                    << 40 as ::core::ffi::c_int
                | (*input.offset(j.wrapping_add(1 as ::core::ffi::c_uint) as isize) as uint64_t)
                    << 48 as ::core::ffi::c_int
                | (*input.offset(j as isize) as uint64_t) << 56 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
        j = j.wrapping_add(8 as ::core::ffi::c_uint);
    }
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA384InitArgs(
    mut context: *mut PHP_SHA384_CTX,
    mut args: *mut HashTable,
) {
    (*context).count[1 as ::core::ffi::c_int as usize] = 0 as uint64_t;
    (*context).count[0 as ::core::ffi::c_int as usize] =
        (*context).count[1 as ::core::ffi::c_int as usize];
    (*context).state[0 as ::core::ffi::c_int as usize] =
        0xcbbb9d5dc1059ed8 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[1 as ::core::ffi::c_int as usize] = 0x629a292a367cd507 as uint64_t;
    (*context).state[2 as ::core::ffi::c_int as usize] =
        0x9159015a3070dd17 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[3 as ::core::ffi::c_int as usize] = 0x152fecd8f70e5939 as uint64_t;
    (*context).state[4 as ::core::ffi::c_int as usize] = 0x67332667ffc00b31 as uint64_t;
    (*context).state[5 as ::core::ffi::c_int as usize] =
        0x8eb44a8768581511 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[6 as ::core::ffi::c_int as usize] =
        0xdb0c2e0d64f98fa7 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[7 as ::core::ffi::c_int as usize] = 0x47b5481dbefa4fa4 as uint64_t;
}
unsafe extern "C" fn SHA512Transform(
    mut state: *mut uint64_t,
    mut block: *const ::core::ffi::c_uchar,
) {
    let mut a: uint64_t = *state.offset(0 as ::core::ffi::c_int as isize);
    let mut b: uint64_t = *state.offset(1 as ::core::ffi::c_int as isize);
    let mut c: uint64_t = *state.offset(2 as ::core::ffi::c_int as isize);
    let mut d: uint64_t = *state.offset(3 as ::core::ffi::c_int as isize);
    let mut e: uint64_t = *state.offset(4 as ::core::ffi::c_int as isize);
    let mut f: uint64_t = *state.offset(5 as ::core::ffi::c_int as isize);
    let mut g: uint64_t = *state.offset(6 as ::core::ffi::c_int as isize);
    let mut h: uint64_t = *state.offset(7 as ::core::ffi::c_int as isize);
    let mut x: [uint64_t; 16] = [0; 16];
    let mut T1: uint64_t = 0;
    let mut T2: uint64_t = 0;
    let mut W: [uint64_t; 80] = [0; 80];
    let mut i: ::core::ffi::c_int = 0;
    SHADecode64(
        &raw mut x as *mut uint64_t,
        block as *const ::core::ffi::c_uchar,
        128 as ::core::ffi::c_uint,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 16 as ::core::ffi::c_int {
        W[i as usize] = x[i as usize];
        i += 1;
    }
    i = 16 as ::core::ffi::c_int;
    while i < 80 as ::core::ffi::c_int {
        W[i as usize] = ((W[(i - 2 as ::core::ffi::c_int) as usize] >> 19 as ::core::ffi::c_int
            | W[(i - 2 as ::core::ffi::c_int) as usize]
                << 64 as ::core::ffi::c_int - 19 as ::core::ffi::c_int)
            ^ (W[(i - 2 as ::core::ffi::c_int) as usize] >> 61 as ::core::ffi::c_int
                | W[(i - 2 as ::core::ffi::c_int) as usize]
                    << 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int)
            ^ W[(i - 2 as ::core::ffi::c_int) as usize] >> 6 as ::core::ffi::c_int)
            .wrapping_add(W[(i - 7 as ::core::ffi::c_int) as usize])
            .wrapping_add(
                (W[(i - 15 as ::core::ffi::c_int) as usize] >> 1 as ::core::ffi::c_int
                    | W[(i - 15 as ::core::ffi::c_int) as usize]
                        << 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    ^ (W[(i - 15 as ::core::ffi::c_int) as usize] >> 8 as ::core::ffi::c_int
                        | W[(i - 15 as ::core::ffi::c_int) as usize]
                            << 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                    ^ W[(i - 15 as ::core::ffi::c_int) as usize] >> 7 as ::core::ffi::c_int,
            )
            .wrapping_add(W[(i - 16 as ::core::ffi::c_int) as usize]);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 80 as ::core::ffi::c_int {
        T1 = h
            .wrapping_add(
                (e >> 14 as ::core::ffi::c_int
                    | e << 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                    ^ (e >> 18 as ::core::ffi::c_int
                        | e << 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int)
                    ^ (e >> 41 as ::core::ffi::c_int
                        | e << 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int),
            )
            .wrapping_add(e & f ^ !e & g)
            .wrapping_add(SHA512_K[i as usize])
            .wrapping_add(W[i as usize]);
        T2 = ((a >> 28 as ::core::ffi::c_int
            | a << 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int)
            ^ (a >> 34 as ::core::ffi::c_int
                | a << 64 as ::core::ffi::c_int - 34 as ::core::ffi::c_int)
            ^ (a >> 39 as ::core::ffi::c_int
                | a << 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int))
            .wrapping_add(a & b ^ a & c ^ b & c);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(T1);
        d = c;
        c = b;
        b = a;
        a = T1.wrapping_add(T2);
        i += 1;
    }
    let ref mut fresh8 = *state.offset(0 as ::core::ffi::c_int as isize);
    *fresh8 = (*fresh8).wrapping_add(a);
    let ref mut fresh9 = *state.offset(1 as ::core::ffi::c_int as isize);
    *fresh9 = (*fresh9).wrapping_add(b);
    let ref mut fresh10 = *state.offset(2 as ::core::ffi::c_int as isize);
    *fresh10 = (*fresh10).wrapping_add(c);
    let ref mut fresh11 = *state.offset(3 as ::core::ffi::c_int as isize);
    *fresh11 = (*fresh11).wrapping_add(d);
    let ref mut fresh12 = *state.offset(4 as ::core::ffi::c_int as isize);
    *fresh12 = (*fresh12).wrapping_add(e);
    let ref mut fresh13 = *state.offset(5 as ::core::ffi::c_int as isize);
    *fresh13 = (*fresh13).wrapping_add(f);
    let ref mut fresh14 = *state.offset(6 as ::core::ffi::c_int as isize);
    *fresh14 = (*fresh14).wrapping_add(g);
    let ref mut fresh15 = *state.offset(7 as ::core::ffi::c_int as isize);
    *fresh15 = (*fresh15).wrapping_add(h);
    explicit_bzero(
        &raw mut x as *mut uint64_t as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint64_t; 16]>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA384Update(
    mut context: *mut PHP_SHA384_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut inputLen: size_t,
) {
    let mut index: ::core::ffi::c_uint = 0;
    let mut partLen: ::core::ffi::c_uint = 0;
    let mut i: size_t = 0 as size_t;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x7f as uint64_t) as ::core::ffi::c_uint;
    (*context).count[0 as ::core::ffi::c_int as usize] = (*context).count
        [0 as ::core::ffi::c_int as usize]
        .wrapping_add((inputLen as uint64_t) << 3 as ::core::ffi::c_int);
    if (*context).count[0 as ::core::ffi::c_int as usize]
        < (inputLen as uint64_t) << 3 as ::core::ffi::c_int
    {
        (*context).count[1 as ::core::ffi::c_int as usize] =
            (*context).count[1 as ::core::ffi::c_int as usize].wrapping_add(1);
    }
    (*context).count[1 as ::core::ffi::c_int as usize] = (*context).count
        [1 as ::core::ffi::c_int as usize]
        .wrapping_add(inputLen as uint64_t >> 61 as ::core::ffi::c_int);
    partLen = (128 as ::core::ffi::c_uint).wrapping_sub(index);
    if inputLen >= partLen as size_t {
        memcpy(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            input as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            partLen as size_t,
        );
        SHA512Transform(
            &raw mut (*context).state as *mut uint64_t,
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_uchar,
        );
        i = partLen as size_t;
        while i.wrapping_add(127 as size_t) < inputLen {
            SHA512Transform(
                &raw mut (*context).state as *mut uint64_t,
                input.offset(i as isize) as *const ::core::ffi::c_uchar,
            );
            i = i.wrapping_add(128 as size_t);
        }
        index = 0 as ::core::ffi::c_uint;
    }
    memcpy(
        (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
            as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        input.offset(i as isize) as *const ::core::ffi::c_uchar as *mut ::core::ffi::c_uchar
            as *const ::core::ffi::c_void,
        inputLen.wrapping_sub(i),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA384Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_SHA384_CTX,
) {
    let mut bits: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut index: ::core::ffi::c_uint = 0;
    let mut padLen: ::core::ffi::c_uint = 0;
    bits[15 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[14 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[13 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[12 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[11 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 32 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[10 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 40 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[9 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 48 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[8 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 56 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[7 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[6 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[5 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[4 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[3 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 32 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[2 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 40 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[1 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 48 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[0 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 56 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x7f as uint64_t) as ::core::ffi::c_uint;
    padLen = if index < 112 as ::core::ffi::c_uint {
        (112 as ::core::ffi::c_uint).wrapping_sub(index)
    } else {
        (240 as ::core::ffi::c_uint).wrapping_sub(index)
    };
    PHP_SHA384Update(
        context,
        &raw const PADDING as *const ::core::ffi::c_uchar,
        padLen as size_t,
    );
    PHP_SHA384Update(
        context,
        &raw mut bits as *mut ::core::ffi::c_uchar,
        16 as size_t,
    );
    SHAEncode64(
        digest as *mut ::core::ffi::c_uchar,
        &raw mut (*context).state as *mut uint64_t,
        48 as ::core::ffi::c_uint,
    );
    explicit_bzero(
        context as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_SHA384_CTX>() as size_t,
    );
}
#[no_mangle]
pub static mut php_hash_sha384_ops: php_hash_ops = _php_hash_ops {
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
pub unsafe extern "C" fn PHP_SHA512InitArgs(
    mut context: *mut PHP_SHA512_CTX,
    mut args: *mut HashTable,
) {
    (*context).count[1 as ::core::ffi::c_int as usize] = 0 as uint64_t;
    (*context).count[0 as ::core::ffi::c_int as usize] =
        (*context).count[1 as ::core::ffi::c_int as usize];
    (*context).state[0 as ::core::ffi::c_int as usize] = 0x6a09e667f3bcc908 as uint64_t;
    (*context).state[1 as ::core::ffi::c_int as usize] =
        0xbb67ae8584caa73b as ::core::ffi::c_ulong as uint64_t;
    (*context).state[2 as ::core::ffi::c_int as usize] = 0x3c6ef372fe94f82b as uint64_t;
    (*context).state[3 as ::core::ffi::c_int as usize] =
        0xa54ff53a5f1d36f1 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[4 as ::core::ffi::c_int as usize] = 0x510e527fade682d1 as uint64_t;
    (*context).state[5 as ::core::ffi::c_int as usize] =
        0x9b05688c2b3e6c1f as ::core::ffi::c_ulong as uint64_t;
    (*context).state[6 as ::core::ffi::c_int as usize] = 0x1f83d9abfb41bd6b as uint64_t;
    (*context).state[7 as ::core::ffi::c_int as usize] = 0x5be0cd19137e2179 as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA512_256InitArgs(
    mut context: *mut PHP_SHA512_CTX,
    mut args: *mut HashTable,
) {
    (*context).count[1 as ::core::ffi::c_int as usize] = 0 as uint64_t;
    (*context).count[0 as ::core::ffi::c_int as usize] =
        (*context).count[1 as ::core::ffi::c_int as usize];
    (*context).state[0 as ::core::ffi::c_int as usize] = 0x22312194fc2bf72c as uint64_t;
    (*context).state[1 as ::core::ffi::c_int as usize] =
        0x9f555fa3c84c64c2 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[2 as ::core::ffi::c_int as usize] = 0x2393b86b6f53b151 as uint64_t;
    (*context).state[3 as ::core::ffi::c_int as usize] =
        0x963877195940eabd as ::core::ffi::c_ulong as uint64_t;
    (*context).state[4 as ::core::ffi::c_int as usize] =
        0x96283ee2a88effe3 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[5 as ::core::ffi::c_int as usize] =
        0xbe5e1e2553863992 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[6 as ::core::ffi::c_int as usize] = 0x2b0199fc2c85b8aa as uint64_t;
    (*context).state[7 as ::core::ffi::c_int as usize] = 0xeb72ddc81c52ca2 as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA512_224InitArgs(
    mut context: *mut PHP_SHA512_CTX,
    mut args: *mut HashTable,
) {
    (*context).count[1 as ::core::ffi::c_int as usize] = 0 as uint64_t;
    (*context).count[0 as ::core::ffi::c_int as usize] =
        (*context).count[1 as ::core::ffi::c_int as usize];
    (*context).state[0 as ::core::ffi::c_int as usize] =
        0x8c3d37c819544da2 as ::core::ffi::c_ulong as uint64_t;
    (*context).state[1 as ::core::ffi::c_int as usize] = 0x73e1996689dcd4d6 as uint64_t;
    (*context).state[2 as ::core::ffi::c_int as usize] = 0x1dfab7ae32ff9c82 as uint64_t;
    (*context).state[3 as ::core::ffi::c_int as usize] = 0x679dd514582f9fcf as uint64_t;
    (*context).state[4 as ::core::ffi::c_int as usize] = 0xf6d2b697bd44da8 as uint64_t;
    (*context).state[5 as ::core::ffi::c_int as usize] = 0x77e36f7304c48942 as uint64_t;
    (*context).state[6 as ::core::ffi::c_int as usize] = 0x3f9d85a86a1d36c8 as uint64_t;
    (*context).state[7 as ::core::ffi::c_int as usize] = 0x1112e6ad91d692a1 as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA512Update(
    mut context: *mut PHP_SHA512_CTX,
    mut input: *const ::core::ffi::c_uchar,
    mut inputLen: size_t,
) {
    let mut index: ::core::ffi::c_uint = 0;
    let mut partLen: ::core::ffi::c_uint = 0;
    let mut i: size_t = 0;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x7f as uint64_t) as ::core::ffi::c_uint;
    (*context).count[0 as ::core::ffi::c_int as usize] = (*context).count
        [0 as ::core::ffi::c_int as usize]
        .wrapping_add((inputLen as uint64_t) << 3 as ::core::ffi::c_int);
    if (*context).count[0 as ::core::ffi::c_int as usize]
        < (inputLen as uint64_t) << 3 as ::core::ffi::c_int
    {
        (*context).count[1 as ::core::ffi::c_int as usize] =
            (*context).count[1 as ::core::ffi::c_int as usize].wrapping_add(1);
    }
    (*context).count[1 as ::core::ffi::c_int as usize] = (*context).count
        [1 as ::core::ffi::c_int as usize]
        .wrapping_add(inputLen as uint64_t >> 61 as ::core::ffi::c_int);
    partLen = (128 as ::core::ffi::c_uint).wrapping_sub(index);
    if inputLen >= partLen as size_t {
        memcpy(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
                as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            input as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            partLen as size_t,
        );
        SHA512Transform(
            &raw mut (*context).state as *mut uint64_t,
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_uchar,
        );
        i = partLen as size_t;
        while i.wrapping_add(127 as size_t) < inputLen {
            SHA512Transform(
                &raw mut (*context).state as *mut uint64_t,
                input.offset(i as isize) as *const ::core::ffi::c_uchar,
            );
            i = i.wrapping_add(128 as size_t);
        }
        index = 0 as ::core::ffi::c_uint;
    } else {
        i = 0 as size_t;
    }
    memcpy(
        (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar).offset(index as isize)
            as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        input.offset(i as isize) as *const ::core::ffi::c_uchar as *mut ::core::ffi::c_uchar
            as *const ::core::ffi::c_void,
        inputLen.wrapping_sub(i),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA512Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_SHA512_CTX,
) {
    let mut bits: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut index: ::core::ffi::c_uint = 0;
    let mut padLen: ::core::ffi::c_uint = 0;
    bits[15 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[14 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[13 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[12 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[11 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 32 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[10 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 40 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[9 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 48 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[8 as ::core::ffi::c_int as usize] = ((*context).count[0 as ::core::ffi::c_int as usize]
        >> 56 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[7 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[6 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 8 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[5 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 16 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[4 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 24 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[3 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 32 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[2 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 40 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[1 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 48 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    bits[0 as ::core::ffi::c_int as usize] = ((*context).count[1 as ::core::ffi::c_int as usize]
        >> 56 as ::core::ffi::c_int
        & 0xff as uint64_t) as ::core::ffi::c_uchar;
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x7f as uint64_t) as ::core::ffi::c_uint;
    padLen = if index < 112 as ::core::ffi::c_uint {
        (112 as ::core::ffi::c_uint).wrapping_sub(index)
    } else {
        (240 as ::core::ffi::c_uint).wrapping_sub(index)
    };
    PHP_SHA512Update(
        context,
        &raw const PADDING as *const ::core::ffi::c_uchar,
        padLen as size_t,
    );
    PHP_SHA512Update(
        context,
        &raw mut bits as *mut ::core::ffi::c_uchar,
        16 as size_t,
    );
    SHAEncode64(
        digest as *mut ::core::ffi::c_uchar,
        &raw mut (*context).state as *mut uint64_t,
        64 as ::core::ffi::c_uint,
    );
    explicit_bzero(
        context as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_SHA512_CTX>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA512_256Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_SHA512_CTX,
) {
    let mut full_digest: [::core::ffi::c_uchar; 64] = [0; 64];
    PHP_SHA512Final(&raw mut full_digest as *mut ::core::ffi::c_uchar, context);
    memcpy(
        digest as *mut ::core::ffi::c_void,
        &raw mut full_digest as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        32 as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_SHA512_224Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_SHA512_CTX,
) {
    let mut full_digest: [::core::ffi::c_uchar; 64] = [0; 64];
    PHP_SHA512Final(&raw mut full_digest as *mut ::core::ffi::c_uchar, context);
    memcpy(
        digest as *mut ::core::ffi::c_void,
        &raw mut full_digest as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        28 as size_t,
    );
}
#[no_mangle]
pub static mut php_hash_sha512_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_sha512_256_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_sha512_224_ops: php_hash_ops = _php_hash_ops {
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
pub const PHP_SHA1_SPEC: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"l5l2b64.\0") };
pub const PHP_SHA224_SPEC: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"l8l2b64.\0") };
pub const PHP_SHA256_SPEC: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"l8l2b64.\0") };
pub const PHP_SHA384_SPEC: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"q8q2b128.\0") };
pub const PHP_SHA512_SPEC: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"q8q2b128.\0") };
unsafe extern "C" fn run_static_initializers() {
    php_hash_sha1_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"sha1\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_SHA1_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_SHA1InitArgs as unsafe extern "C" fn(*mut PHP_SHA1_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_SHA1_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_SHA1Update
                    as unsafe extern "C" fn(
                        *mut PHP_SHA1_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA1_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_SHA1Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA1_CTX) -> (),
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
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_SHA1_SPEC.as_ptr(),
            digest_size: 20 as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_SHA1_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_sha224_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"sha224\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_SHA224_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_SHA224InitArgs
                    as unsafe extern "C" fn(*mut PHP_SHA224_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_SHA224_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_SHA224Update
                    as unsafe extern "C" fn(
                        *mut PHP_SHA224_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA224_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_SHA224Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA224_CTX) -> (),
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
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_SHA224_SPEC.as_ptr(),
            digest_size: 28 as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_SHA224_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_sha256_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"sha256\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_SHA256_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_SHA256InitArgs
                    as unsafe extern "C" fn(*mut PHP_SHA256_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_SHA256_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_SHA256Update
                    as unsafe extern "C" fn(
                        *mut PHP_SHA256_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA256_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_SHA256Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA256_CTX) -> (),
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
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_SHA256_SPEC.as_ptr(),
            digest_size: 32 as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_SHA256_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_sha384_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"sha384\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_SHA384_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_SHA384InitArgs
                    as unsafe extern "C" fn(*mut PHP_SHA384_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_SHA384_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_SHA384Update
                    as unsafe extern "C" fn(
                        *mut PHP_SHA384_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA384_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_SHA384Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA384_CTX) -> (),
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
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_SHA384_SPEC.as_ptr(),
            digest_size: 48 as size_t,
            block_size: 128 as size_t,
            context_size: ::core::mem::size_of::<PHP_SHA384_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_sha512_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"sha512\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_SHA512_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_SHA512InitArgs
                    as unsafe extern "C" fn(*mut PHP_SHA512_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_SHA512_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_SHA512Update
                    as unsafe extern "C" fn(
                        *mut PHP_SHA512_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA512_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_SHA512Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA512_CTX) -> (),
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
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_SHA512_SPEC.as_ptr(),
            digest_size: 64 as size_t,
            block_size: 128 as size_t,
            context_size: ::core::mem::size_of::<PHP_SHA512_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_sha512_256_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"sha512/256\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_SHA512_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_SHA512_256InitArgs
                    as unsafe extern "C" fn(*mut PHP_SHA512_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_SHA512_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_SHA512Update
                    as unsafe extern "C" fn(
                        *mut PHP_SHA512_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA512_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_SHA512_256Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA512_CTX) -> (),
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
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_SHA512_SPEC.as_ptr(),
            digest_size: 32 as size_t,
            block_size: 128 as size_t,
            context_size: ::core::mem::size_of::<PHP_SHA512_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_sha512_224_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"sha512/224\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_SHA512_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_SHA512_224InitArgs
                    as unsafe extern "C" fn(*mut PHP_SHA512_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_SHA512_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_SHA512Update
                    as unsafe extern "C" fn(
                        *mut PHP_SHA512_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA512_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_SHA512_224Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_SHA512_CTX) -> (),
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
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_SHA512_SPEC.as_ptr(),
            digest_size: 28 as size_t,
            block_size: 128 as size_t,
            context_size: ::core::mem::size_of::<PHP_SHA512_CTX>() as size_t,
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
