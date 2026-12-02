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
    fn php_hash_unserialize(
        context: *mut php_hashcontext_object,
        magic: zend_long,
        zv: *const zval,
    ) -> hash_spec_result;
    fn php_hash_unserialize_spec(
        hash: *mut php_hashcontext_object,
        zv: *const zval,
        spec: *const ::core::ffi::c_char,
    ) -> hash_spec_result;
    fn PHP_MD5InitArgs(context: *mut PHP_MD5_CTX, args: *mut HashTable);
    fn PHP_MD5Update(ctx: *mut PHP_MD5_CTX, data: *const ::core::ffi::c_void, size: size_t);
    fn PHP_MD5Final(result: *mut ::core::ffi::c_uchar, ctx: *mut PHP_MD5_CTX);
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
pub struct PHP_MD2_CTX {
    pub state: [::core::ffi::c_uchar; 48],
    pub checksum: [::core::ffi::c_uchar; 16],
    pub buffer: [::core::ffi::c_uchar; 16],
    pub in_buffer: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_MD4_CTX {
    pub state: [uint32_t; 4],
    pub count: [uint32_t; 2],
    pub buffer: [::core::ffi::c_uchar; 64],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_MD5_CTX {
    pub lo: uint32_t,
    pub hi: uint32_t,
    pub a: uint32_t,
    pub b: uint32_t,
    pub c: uint32_t,
    pub d: uint32_t,
    pub buffer: [::core::ffi::c_uchar; 64],
    pub block: [uint32_t; 16],
}
pub const PHP_HASH_SERIALIZE_MAGIC_SPEC: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[no_mangle]
pub static mut php_hash_md5_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_md4_ops: php_hash_ops = _php_hash_ops {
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
pub static mut php_hash_md2_ops: php_hash_ops = _php_hash_ops {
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
static mut PADDING: [::core::ffi::c_uchar; 64] = [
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
];
unsafe extern "C" fn Encode(
    mut output: *mut ::core::ffi::c_uchar,
    mut input: *mut uint32_t,
    mut len: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while j < len {
        *output.offset(j as isize) =
            (*input.offset(i as isize) & 0xff as uint32_t) as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(2 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        *output.offset(j.wrapping_add(3 as ::core::ffi::c_uint) as isize) =
            (*input.offset(i as isize) >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
                as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
        j = j.wrapping_add(4 as ::core::ffi::c_uint);
    }
}
unsafe extern "C" fn Decode(
    mut output: *mut uint32_t,
    mut input: *const ::core::ffi::c_uchar,
    mut len: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while j < len {
        *output.offset(i as isize) = *input.offset(j as isize) as uint32_t
            | (*input.offset(j.wrapping_add(1 as ::core::ffi::c_uint) as isize) as uint32_t)
                << 8 as ::core::ffi::c_int
            | (*input.offset(j.wrapping_add(2 as ::core::ffi::c_uint) as isize) as uint32_t)
                << 16 as ::core::ffi::c_int
            | (*input.offset(j.wrapping_add(3 as ::core::ffi::c_uint) as isize) as uint32_t)
                << 24 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
        j = j.wrapping_add(4 as ::core::ffi::c_uint);
    }
}
unsafe extern "C" fn MD4Transform(
    mut state: *mut uint32_t,
    mut block: *const ::core::ffi::c_uchar,
) {
    let mut a: uint32_t = *state.offset(0 as ::core::ffi::c_int as isize);
    let mut b: uint32_t = *state.offset(1 as ::core::ffi::c_int as isize);
    let mut c: uint32_t = *state.offset(2 as ::core::ffi::c_int as isize);
    let mut d: uint32_t = *state.offset(3 as ::core::ffi::c_int as isize);
    let mut x: [uint32_t; 16] = [0; 16];
    Decode(
        &raw mut x as *mut uint32_t,
        block as *const ::core::ffi::c_uchar,
        64 as ::core::ffi::c_uint,
    );
    a = a
        .wrapping_add(d ^ b & (c ^ d))
        .wrapping_add(x[0 as ::core::ffi::c_int as usize])
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(d ^ b & (c ^ d))
            .wrapping_add(x[0 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(c ^ a & (b ^ c))
        .wrapping_add(x[1 as ::core::ffi::c_int as usize])
        << 7 as ::core::ffi::c_int
        | d.wrapping_add(c ^ a & (b ^ c))
            .wrapping_add(x[1 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int;
    c = c
        .wrapping_add(b ^ d & (a ^ b))
        .wrapping_add(x[2 as ::core::ffi::c_int as usize])
        << 11 as ::core::ffi::c_int
        | c.wrapping_add(b ^ d & (a ^ b))
            .wrapping_add(x[2 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    b = b
        .wrapping_add(a ^ c & (d ^ a))
        .wrapping_add(x[3 as ::core::ffi::c_int as usize])
        << 19 as ::core::ffi::c_int
        | b.wrapping_add(a ^ c & (d ^ a))
            .wrapping_add(x[3 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 19 as ::core::ffi::c_int;
    a = a
        .wrapping_add(d ^ b & (c ^ d))
        .wrapping_add(x[4 as ::core::ffi::c_int as usize])
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(d ^ b & (c ^ d))
            .wrapping_add(x[4 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(c ^ a & (b ^ c))
        .wrapping_add(x[5 as ::core::ffi::c_int as usize])
        << 7 as ::core::ffi::c_int
        | d.wrapping_add(c ^ a & (b ^ c))
            .wrapping_add(x[5 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int;
    c = c
        .wrapping_add(b ^ d & (a ^ b))
        .wrapping_add(x[6 as ::core::ffi::c_int as usize])
        << 11 as ::core::ffi::c_int
        | c.wrapping_add(b ^ d & (a ^ b))
            .wrapping_add(x[6 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    b = b
        .wrapping_add(a ^ c & (d ^ a))
        .wrapping_add(x[7 as ::core::ffi::c_int as usize])
        << 19 as ::core::ffi::c_int
        | b.wrapping_add(a ^ c & (d ^ a))
            .wrapping_add(x[7 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 19 as ::core::ffi::c_int;
    a = a
        .wrapping_add(d ^ b & (c ^ d))
        .wrapping_add(x[8 as ::core::ffi::c_int as usize])
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(d ^ b & (c ^ d))
            .wrapping_add(x[8 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(c ^ a & (b ^ c))
        .wrapping_add(x[9 as ::core::ffi::c_int as usize])
        << 7 as ::core::ffi::c_int
        | d.wrapping_add(c ^ a & (b ^ c))
            .wrapping_add(x[9 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int;
    c = c
        .wrapping_add(b ^ d & (a ^ b))
        .wrapping_add(x[10 as ::core::ffi::c_int as usize])
        << 11 as ::core::ffi::c_int
        | c.wrapping_add(b ^ d & (a ^ b))
            .wrapping_add(x[10 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    b = b
        .wrapping_add(a ^ c & (d ^ a))
        .wrapping_add(x[11 as ::core::ffi::c_int as usize])
        << 19 as ::core::ffi::c_int
        | b.wrapping_add(a ^ c & (d ^ a))
            .wrapping_add(x[11 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 19 as ::core::ffi::c_int;
    a = a
        .wrapping_add(d ^ b & (c ^ d))
        .wrapping_add(x[12 as ::core::ffi::c_int as usize])
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(d ^ b & (c ^ d))
            .wrapping_add(x[12 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(c ^ a & (b ^ c))
        .wrapping_add(x[13 as ::core::ffi::c_int as usize])
        << 7 as ::core::ffi::c_int
        | d.wrapping_add(c ^ a & (b ^ c))
            .wrapping_add(x[13 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int;
    c = c
        .wrapping_add(b ^ d & (a ^ b))
        .wrapping_add(x[14 as ::core::ffi::c_int as usize])
        << 11 as ::core::ffi::c_int
        | c.wrapping_add(b ^ d & (a ^ b))
            .wrapping_add(x[14 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    b = b
        .wrapping_add(a ^ c & (d ^ a))
        .wrapping_add(x[15 as ::core::ffi::c_int as usize])
        << 19 as ::core::ffi::c_int
        | b.wrapping_add(a ^ c & (d ^ a))
            .wrapping_add(x[15 as ::core::ffi::c_int as usize])
            >> 32 as ::core::ffi::c_int - 19 as ::core::ffi::c_int;
    a = a
        .wrapping_add(b & (c | d) | c & d)
        .wrapping_add(x[0 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(b & (c | d) | c & d)
            .wrapping_add(x[0 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(a & (b | c) | b & c)
        .wrapping_add(x[4 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 5 as ::core::ffi::c_int
        | d.wrapping_add(a & (b | c) | b & c)
            .wrapping_add(x[4 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int;
    c = c
        .wrapping_add(d & (a | b) | a & b)
        .wrapping_add(x[8 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 9 as ::core::ffi::c_int
        | c.wrapping_add(d & (a | b) | a & b)
            .wrapping_add(x[8 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    b = b
        .wrapping_add(c & (d | a) | d & a)
        .wrapping_add(x[12 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 13 as ::core::ffi::c_int
        | b.wrapping_add(c & (d | a) | d & a)
            .wrapping_add(x[12 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
    a = a
        .wrapping_add(b & (c | d) | c & d)
        .wrapping_add(x[1 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(b & (c | d) | c & d)
            .wrapping_add(x[1 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(a & (b | c) | b & c)
        .wrapping_add(x[5 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 5 as ::core::ffi::c_int
        | d.wrapping_add(a & (b | c) | b & c)
            .wrapping_add(x[5 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int;
    c = c
        .wrapping_add(d & (a | b) | a & b)
        .wrapping_add(x[9 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 9 as ::core::ffi::c_int
        | c.wrapping_add(d & (a | b) | a & b)
            .wrapping_add(x[9 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    b = b
        .wrapping_add(c & (d | a) | d & a)
        .wrapping_add(x[13 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 13 as ::core::ffi::c_int
        | b.wrapping_add(c & (d | a) | d & a)
            .wrapping_add(x[13 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
    a = a
        .wrapping_add(b & (c | d) | c & d)
        .wrapping_add(x[2 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(b & (c | d) | c & d)
            .wrapping_add(x[2 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(a & (b | c) | b & c)
        .wrapping_add(x[6 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 5 as ::core::ffi::c_int
        | d.wrapping_add(a & (b | c) | b & c)
            .wrapping_add(x[6 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int;
    c = c
        .wrapping_add(d & (a | b) | a & b)
        .wrapping_add(x[10 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 9 as ::core::ffi::c_int
        | c.wrapping_add(d & (a | b) | a & b)
            .wrapping_add(x[10 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    b = b
        .wrapping_add(c & (d | a) | d & a)
        .wrapping_add(x[14 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 13 as ::core::ffi::c_int
        | b.wrapping_add(c & (d | a) | d & a)
            .wrapping_add(x[14 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
    a = a
        .wrapping_add(b & (c | d) | c & d)
        .wrapping_add(x[3 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(b & (c | d) | c & d)
            .wrapping_add(x[3 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(a & (b | c) | b & c)
        .wrapping_add(x[7 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 5 as ::core::ffi::c_int
        | d.wrapping_add(a & (b | c) | b & c)
            .wrapping_add(x[7 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int;
    c = c
        .wrapping_add(d & (a | b) | a & b)
        .wrapping_add(x[11 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 9 as ::core::ffi::c_int
        | c.wrapping_add(d & (a | b) | a & b)
            .wrapping_add(x[11 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    b = b
        .wrapping_add(c & (d | a) | d & a)
        .wrapping_add(x[15 as ::core::ffi::c_int as usize])
        .wrapping_add(0x5a827999 as uint32_t)
        << 13 as ::core::ffi::c_int
        | b.wrapping_add(c & (d | a) | d & a)
            .wrapping_add(x[15 as ::core::ffi::c_int as usize])
            .wrapping_add(0x5a827999 as uint32_t)
            >> 32 as ::core::ffi::c_int - 13 as ::core::ffi::c_int;
    a = a
        .wrapping_add(b ^ c ^ d)
        .wrapping_add(x[0 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(b ^ c ^ d)
            .wrapping_add(x[0 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(a ^ b ^ c)
        .wrapping_add(x[8 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 9 as ::core::ffi::c_int
        | d.wrapping_add(a ^ b ^ c)
            .wrapping_add(x[8 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    c = c
        .wrapping_add(d ^ a ^ b)
        .wrapping_add(x[4 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 11 as ::core::ffi::c_int
        | c.wrapping_add(d ^ a ^ b)
            .wrapping_add(x[4 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    b = b
        .wrapping_add(c ^ d ^ a)
        .wrapping_add(x[12 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 15 as ::core::ffi::c_int
        | b.wrapping_add(c ^ d ^ a)
            .wrapping_add(x[12 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    a = a
        .wrapping_add(b ^ c ^ d)
        .wrapping_add(x[2 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(b ^ c ^ d)
            .wrapping_add(x[2 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(a ^ b ^ c)
        .wrapping_add(x[10 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 9 as ::core::ffi::c_int
        | d.wrapping_add(a ^ b ^ c)
            .wrapping_add(x[10 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    c = c
        .wrapping_add(d ^ a ^ b)
        .wrapping_add(x[6 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 11 as ::core::ffi::c_int
        | c.wrapping_add(d ^ a ^ b)
            .wrapping_add(x[6 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    b = b
        .wrapping_add(c ^ d ^ a)
        .wrapping_add(x[14 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 15 as ::core::ffi::c_int
        | b.wrapping_add(c ^ d ^ a)
            .wrapping_add(x[14 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    a = a
        .wrapping_add(b ^ c ^ d)
        .wrapping_add(x[1 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(b ^ c ^ d)
            .wrapping_add(x[1 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(a ^ b ^ c)
        .wrapping_add(x[9 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 9 as ::core::ffi::c_int
        | d.wrapping_add(a ^ b ^ c)
            .wrapping_add(x[9 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    c = c
        .wrapping_add(d ^ a ^ b)
        .wrapping_add(x[5 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 11 as ::core::ffi::c_int
        | c.wrapping_add(d ^ a ^ b)
            .wrapping_add(x[5 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    b = b
        .wrapping_add(c ^ d ^ a)
        .wrapping_add(x[13 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 15 as ::core::ffi::c_int
        | b.wrapping_add(c ^ d ^ a)
            .wrapping_add(x[13 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    a = a
        .wrapping_add(b ^ c ^ d)
        .wrapping_add(x[3 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 3 as ::core::ffi::c_int
        | a.wrapping_add(b ^ c ^ d)
            .wrapping_add(x[3 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    d = d
        .wrapping_add(a ^ b ^ c)
        .wrapping_add(x[11 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 9 as ::core::ffi::c_int
        | d.wrapping_add(a ^ b ^ c)
            .wrapping_add(x[11 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    c = c
        .wrapping_add(d ^ a ^ b)
        .wrapping_add(x[7 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 11 as ::core::ffi::c_int
        | c.wrapping_add(d ^ a ^ b)
            .wrapping_add(x[7 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    b = b
        .wrapping_add(c ^ d ^ a)
        .wrapping_add(x[15 as ::core::ffi::c_int as usize])
        .wrapping_add(0x6ed9eba1 as uint32_t)
        << 15 as ::core::ffi::c_int
        | b.wrapping_add(c ^ d ^ a)
            .wrapping_add(x[15 as ::core::ffi::c_int as usize])
            .wrapping_add(0x6ed9eba1 as uint32_t)
            >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    let ref mut fresh0 = *state.offset(0 as ::core::ffi::c_int as isize);
    *fresh0 = (*fresh0).wrapping_add(a);
    let ref mut fresh1 = *state.offset(1 as ::core::ffi::c_int as isize);
    *fresh1 = (*fresh1).wrapping_add(b);
    let ref mut fresh2 = *state.offset(2 as ::core::ffi::c_int as isize);
    *fresh2 = (*fresh2).wrapping_add(c);
    let ref mut fresh3 = *state.offset(3 as ::core::ffi::c_int as isize);
    *fresh3 = (*fresh3).wrapping_add(d);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MD4InitArgs(mut context: *mut PHP_MD4_CTX, mut args: *mut HashTable) {
    (*context).count[1 as ::core::ffi::c_int as usize] = 0 as uint32_t;
    (*context).count[0 as ::core::ffi::c_int as usize] =
        (*context).count[1 as ::core::ffi::c_int as usize];
    (*context).state[0 as ::core::ffi::c_int as usize] = 0x67452301 as uint32_t;
    (*context).state[1 as ::core::ffi::c_int as usize] =
        0xefcdab89 as ::core::ffi::c_uint as uint32_t;
    (*context).state[2 as ::core::ffi::c_int as usize] =
        0x98badcfe as ::core::ffi::c_uint as uint32_t;
    (*context).state[3 as ::core::ffi::c_int as usize] = 0x10325476 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MD4Update(
    mut context: *mut PHP_MD4_CTX,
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
        MD4Transform(
            &raw mut (*context).state as *mut uint32_t,
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_uchar,
        );
        i = partLen as size_t;
        while i.wrapping_add(63 as size_t) < inputLen {
            MD4Transform(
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
pub unsafe extern "C" fn PHP_MD4Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_MD4_CTX,
) {
    let mut bits: [::core::ffi::c_uchar; 8] = [0; 8];
    let mut index: ::core::ffi::c_uint = 0;
    let mut padLen: ::core::ffi::c_uint = 0;
    Encode(
        &raw mut bits as *mut ::core::ffi::c_uchar,
        &raw mut (*context).count as *mut uint32_t,
        8 as ::core::ffi::c_uint,
    );
    index = ((*context).count[0 as ::core::ffi::c_int as usize] >> 3 as ::core::ffi::c_int
        & 0x3f as uint32_t) as ::core::ffi::c_uint;
    padLen = if index < 56 as ::core::ffi::c_uint {
        (56 as ::core::ffi::c_uint).wrapping_sub(index)
    } else {
        (120 as ::core::ffi::c_uint).wrapping_sub(index)
    };
    PHP_MD4Update(
        context,
        &raw const PADDING as *const ::core::ffi::c_uchar,
        padLen as size_t,
    );
    PHP_MD4Update(
        context,
        &raw mut bits as *mut ::core::ffi::c_uchar,
        8 as size_t,
    );
    Encode(
        digest as *mut ::core::ffi::c_uchar,
        &raw mut (*context).state as *mut uint32_t,
        16 as ::core::ffi::c_uint,
    );
    explicit_bzero(
        context as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PHP_MD4_CTX>() as size_t,
    );
}
static mut MD2_S: [::core::ffi::c_uchar; 256] = [
    41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    201 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    162 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    216 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    124 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    161 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    236 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    240 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    167 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    243 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    192 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    199 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    115 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    140 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    152 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    147 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    217 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    188 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    130 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    202 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    155 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    253 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    212 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    103 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    111 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    138 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    229 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    196 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    214 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    218 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    158 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    222 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    160 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    251 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    245 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    142 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    187 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    238 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    122 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    169 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    104 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    121 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    145 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    178 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    148 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    194 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    137 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    154 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    144 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    204 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    231 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    191 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    151 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    255 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    179 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    165 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    181 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    209 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    215 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    146 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    172 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    170 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    198 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    184 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    210 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    150 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    164 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    125 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    182 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    118 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    252 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    107 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    226 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    156 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    116 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    241 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    157 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    112 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    100 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    113 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    135 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    134 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    207 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    101 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    230 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    168 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    173 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    174 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    176 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    185 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    246 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    105 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    126 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    163 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    221 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    175 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    195 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    249 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    206 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    186 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    197 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    234 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    110 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    133 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    132 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    211 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    223 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    205 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    244 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    129 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    106 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    220 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    200 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    108 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    193 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    171 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    250 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    225 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    123 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    189 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    177 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    120 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    136 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    149 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    139 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    227 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    232 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    233 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    203 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    213 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    242 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    239 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    183 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    102 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    208 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    228 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    166 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    119 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    114 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    248 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    235 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    117 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    180 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    143 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    237 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    219 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    153 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    141 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    159 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    131 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
#[no_mangle]
pub unsafe extern "C" fn PHP_MD2InitArgs(mut context: *mut PHP_MD2_CTX, mut args: *mut HashTable) {
    memset(
        context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<PHP_MD2_CTX>() as size_t,
    );
}
unsafe extern "C" fn MD2_Transform(
    mut context: *mut PHP_MD2_CTX,
    mut block: *const ::core::ffi::c_uchar,
) {
    let mut i: ::core::ffi::c_uchar = 0;
    let mut j: ::core::ffi::c_uchar = 0;
    let mut t: ::core::ffi::c_uchar = 0 as ::core::ffi::c_uchar;
    i = 0 as ::core::ffi::c_uchar;
    while (i as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        (*context).state[(16 as ::core::ffi::c_int + i as ::core::ffi::c_int) as usize] =
            *block.offset(i as isize);
        (*context).state[(32 as ::core::ffi::c_int + i as ::core::ffi::c_int) as usize] =
            ((*context).state[(16 as ::core::ffi::c_int + i as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int
                ^ (*context).state[i as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uchar;
    while (i as ::core::ffi::c_int) < 18 as ::core::ffi::c_int {
        j = 0 as ::core::ffi::c_uchar;
        while (j as ::core::ffi::c_int) < 48 as ::core::ffi::c_int {
            (*context).state[j as usize] = ((*context).state[j as usize] as ::core::ffi::c_int
                ^ MD2_S[t as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_uchar;
            t = (*context).state[j as usize];
            j = j.wrapping_add(1);
        }
        t = (t as ::core::ffi::c_int + i as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
    }
    t = (*context).checksum[15 as ::core::ffi::c_int as usize];
    i = 0 as ::core::ffi::c_uchar;
    while (i as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
        (*context).checksum[i as usize] = ((*context).checksum[i as usize] as ::core::ffi::c_int
            ^ MD2_S[(*block.offset(i as isize) as ::core::ffi::c_int ^ t as ::core::ffi::c_int)
                as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
        t = (*context).checksum[i as usize];
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MD2Update(
    mut context: *mut PHP_MD2_CTX,
    mut buf: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    let mut p: *const ::core::ffi::c_uchar = buf;
    let mut e: *const ::core::ffi::c_uchar = buf.offset(len as isize);
    if (*context).in_buffer != 0 {
        if ((*context).in_buffer as size_t).wrapping_add(len) < 16 as size_t {
            memcpy(
                (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
                    .offset((*context).in_buffer as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                p as *const ::core::ffi::c_void,
                len,
            );
            (*context).in_buffer = ((*context).in_buffer as ::core::ffi::c_int
                + len as ::core::ffi::c_char as ::core::ffi::c_int)
                as ::core::ffi::c_uchar;
            return;
        }
        memcpy(
            (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
                .offset((*context).in_buffer as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            (16 as ::core::ffi::c_int - (*context).in_buffer as ::core::ffi::c_int) as size_t,
        );
        MD2_Transform(
            context,
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar,
        );
        p = p.offset(
            (16 as ::core::ffi::c_int - (*context).in_buffer as ::core::ffi::c_int) as isize,
        );
        (*context).in_buffer = 0 as ::core::ffi::c_uchar;
    }
    while p.offset(16 as ::core::ffi::c_int as isize) <= e {
        MD2_Transform(context, p);
        p = p.offset(16 as ::core::ffi::c_int as isize);
    }
    if p < e {
        memcpy(
            &raw mut (*context).buffer as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            e.offset_from(p) as ::core::ffi::c_long as size_t,
        );
        (*context).in_buffer =
            e.offset_from(p) as ::core::ffi::c_long as ::core::ffi::c_char as ::core::ffi::c_uchar;
    }
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MD2Final(
    mut output: *mut ::core::ffi::c_uchar,
    mut context: *mut PHP_MD2_CTX,
) {
    memset(
        (&raw mut (*context).buffer as *mut ::core::ffi::c_uchar)
            .offset((*context).in_buffer as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_void,
        16 as ::core::ffi::c_int - (*context).in_buffer as ::core::ffi::c_int,
        (16 as ::core::ffi::c_int - (*context).in_buffer as ::core::ffi::c_int) as size_t,
    );
    MD2_Transform(
        context,
        &raw mut (*context).buffer as *mut ::core::ffi::c_uchar,
    );
    MD2_Transform(
        context,
        &raw mut (*context).checksum as *mut ::core::ffi::c_uchar,
    );
    memcpy(
        output as *mut ::core::ffi::c_void,
        &raw mut (*context).state as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        16 as size_t,
    );
}
unsafe extern "C" fn php_md2_unserialize(
    mut hash: *mut php_hashcontext_object,
    mut magic: zend_long,
    mut zv: *const zval,
) -> hash_spec_result {
    let mut ctx: *mut PHP_MD2_CTX = (*hash).context as *mut PHP_MD2_CTX;
    let mut r: hash_spec_result = HASH_SPEC_FAILURE;
    if magic == PHP_HASH_SERIALIZE_MAGIC_SPEC as zend_long
        && {
            r = php_hash_unserialize_spec(hash, zv, PHP_MD2_SPEC.as_ptr());
            r as ::core::ffi::c_int == HASH_SPEC_SUCCESS as ::core::ffi::c_int
        }
        && ((*ctx).in_buffer as usize)
            < ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as usize
    {
        return HASH_SPEC_SUCCESS;
    }
    return (if r as ::core::ffi::c_int != HASH_SPEC_SUCCESS as ::core::ffi::c_int {
        r as ::core::ffi::c_int
    } else {
        CONTEXT_VALIDATION_FAILURE as ::core::ffi::c_int
    }) as hash_spec_result;
}
pub const PHP_MD5_SPEC: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"llllllb64l16.\0") };
pub const PHP_MD4_SPEC: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"l4l2b64.\0") };
pub const PHP_MD2_SPEC: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"b48b16b16b.\0") };
unsafe extern "C" fn run_static_initializers() {
    php_hash_md2_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"md2\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_MD2_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_MD2InitArgs as unsafe extern "C" fn(*mut PHP_MD2_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_MD2_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_MD2Update
                    as unsafe extern "C" fn(
                        *mut PHP_MD2_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MD2_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_MD2Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MD2_CTX) -> (),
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
                php_md2_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_MD2_SPEC.as_ptr(),
            digest_size: 16 as size_t,
            block_size: 16 as size_t,
            context_size: ::core::mem::size_of::<PHP_MD2_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_md4_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"md4\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_MD4_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_MD4InitArgs as unsafe extern "C" fn(*mut PHP_MD4_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_MD4_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_MD4Update
                    as unsafe extern "C" fn(
                        *mut PHP_MD4_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MD4_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_MD4Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MD4_CTX) -> (),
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
            serialize_spec: PHP_MD4_SPEC.as_ptr(),
            digest_size: 16 as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_MD4_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(1 as ::core::ffi::c_uint);
        init
    };
    php_hash_md5_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"md5\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_MD5_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_MD5InitArgs as unsafe extern "C" fn(*mut PHP_MD5_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_MD5_CTX,
                        *const ::core::ffi::c_void,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_MD5Update
                    as unsafe extern "C" fn(
                        *mut PHP_MD5_CTX,
                        *const ::core::ffi::c_void,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MD5_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_MD5Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MD5_CTX) -> (),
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
            serialize_spec: PHP_MD5_SPEC.as_ptr(),
            digest_size: 16 as size_t,
            block_size: 64 as size_t,
            context_size: ::core::mem::size_of::<PHP_MD5_CTX>() as size_t,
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
