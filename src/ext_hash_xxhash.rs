use ::core::arch::asm;
#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128i, _mm_add_epi64, _mm_load_si128, _mm_loadu_si128, _mm_mul_epu32, _mm_set1_epi32,
    _mm_set_epi32, _mm_set_epi64x, _mm_setzero_si128, _mm_shuffle_epi32, _mm_slli_epi64,
    _mm_srli_epi64, _mm_storeu_si128, _mm_xor_si128,
};
#[cfg(target_arch = "x86_64")]
pub type __m128i_u = __m128i;
pub use ::core::arch::x86_64::{
    __m128i, _mm_add_epi64, _mm_load_si128, _mm_loadu_si128, _mm_mul_epu32, _mm_set1_epi32,
    _mm_set_epi32, _mm_set_epi64x, _mm_setzero_si128, _mm_shuffle_epi32, _mm_slli_epi64,
    _mm_srli_epi64, _mm_storeu_si128, _mm_xor_si128,
};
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
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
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
}
pub type __uint128_t = u128;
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
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct __loadu_si128 {
    pub __v: __m128i_u,
}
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
pub struct PHP_XXH32_CTX {
    pub s: XXH_NAMESPACEXXH32_state_t,
}
pub type XXH_NAMESPACEXXH32_state_t = XXH_NAMESPACEXXH32_state_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XXH_NAMESPACEXXH32_state_s {
    pub total_len_32: XXH32_hash_t,
    pub large_len: XXH32_hash_t,
    pub v: [XXH32_hash_t; 4],
    pub mem32: [XXH32_hash_t; 4],
    pub memsize: XXH32_hash_t,
    pub reserved: XXH32_hash_t,
}
pub type XXH32_hash_t = uint32_t;
pub type xxh_u32 = XXH32_hash_t;
pub type XXH_alignment = ::core::ffi::c_uint;
pub const XXH_unaligned: XXH_alignment = 1;
pub const XXH_aligned: XXH_alignment = 0;
pub type xxh_u8 = uint8_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XXH_NAMESPACEXXH32_canonical_t {
    pub digest: [::core::ffi::c_uchar; 4],
}
pub type XXH_NAMESPACEXXH_errorcode = ::core::ffi::c_uint;
pub const XXH_NAMESPACEXXH_ERROR: XXH_NAMESPACEXXH_errorcode = 1;
pub const XXH_NAMESPACEXXH_OK: XXH_NAMESPACEXXH_errorcode = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_XXH64_CTX {
    pub s: XXH_NAMESPACEXXH64_state_t,
}
pub type XXH_NAMESPACEXXH64_state_t = XXH_NAMESPACEXXH64_state_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XXH_NAMESPACEXXH64_state_s {
    pub total_len: XXH64_hash_t,
    pub v: [XXH64_hash_t; 4],
    pub mem64: [XXH64_hash_t; 4],
    pub memsize: XXH32_hash_t,
    pub reserved32: XXH32_hash_t,
    pub reserved64: XXH64_hash_t,
}
pub type XXH64_hash_t = uint64_t;
pub type xxh_u64 = XXH64_hash_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XXH_NAMESPACEXXH64_canonical_t {
    pub digest: [::core::ffi::c_uchar; 8],
}
pub type PHP_XXH3_CTX = PHP_XXH3_64_CTX;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_XXH3_64_CTX {
    pub s: XXH_NAMESPACEXXH3_state_t,
    pub secret: [::core::ffi::c_uchar; 256],
}
pub type XXH_NAMESPACEXXH3_state_t = XXH_NAMESPACEXXH3_state_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XXH_NAMESPACEXXH3_state_s {
    pub acc: [XXH64_hash_t; 8],
    pub customSecret: [::core::ffi::c_uchar; 192],
    pub buffer: [::core::ffi::c_uchar; 256],
    pub bufferedSize: XXH32_hash_t,
    pub useSeed: XXH32_hash_t,
    pub nbStripesSoFar: size_t,
    pub totalLen: XXH64_hash_t,
    pub nbStripesPerBlock: size_t,
    pub secretLimit: size_t,
    pub seed: XXH64_hash_t,
    pub reserved64: XXH64_hash_t,
    pub extSecret: *const ::core::ffi::c_uchar,
}
pub type XXH3_f_scrambleAcc =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> ()>;
pub type XXH3_f_accumulate_512 = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XXH_NAMESPACEXXH128_hash_t {
    pub low64: XXH64_hash_t,
    pub high64: XXH64_hash_t,
}
pub type XXH3_hashLong64_f = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        size_t,
        XXH64_hash_t,
        *const xxh_u8,
        size_t,
    ) -> XXH64_hash_t,
>;
pub type xxh_i64 = int64_t;
pub type XXH3_f_initCustomSecret =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, xxh_u64) -> ()>;
pub type xxh3_reset_with_secret_func_t = Option<
    unsafe extern "C" fn(
        *mut XXH_NAMESPACEXXH3_state_t,
        *const ::core::ffi::c_void,
        size_t,
    ) -> XXH_NAMESPACEXXH_errorcode,
>;
pub type xxh3_reset_with_seed_func_t = Option<
    unsafe extern "C" fn(
        *mut XXH_NAMESPACEXXH3_state_t,
        XXH64_hash_t,
    ) -> XXH_NAMESPACEXXH_errorcode,
>;
pub type PHP_XXH3_128_CTX = PHP_XXH3_CTX;
pub type XXH3_hashLong128_f = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        size_t,
        XXH64_hash_t,
        *const ::core::ffi::c_void,
        size_t,
    ) -> XXH_NAMESPACEXXH128_hash_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XXH_NAMESPACEXXH128_canonical_t {
    pub digest: [::core::ffi::c_uchar; 16],
}
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_deref(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
    if !zv.is_null() {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ret: *mut zend_string =
            zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string;
        return ret;
    } else {
        return zval_try_get_string_func(op);
    };
}
pub const PHP_HASH_SERIALIZE_MAGIC_SPEC: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[no_mangle]
pub static mut php_hash_xxh32_ops: php_hash_ops = _php_hash_ops {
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
pub unsafe extern "C" fn PHP_XXH32Init(mut ctx: *mut PHP_XXH32_CTX, mut args: *mut HashTable) {
    memset(
        &raw mut (*ctx).s as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<XXH_NAMESPACEXXH32_state_t>() as size_t,
    );
    if !args.is_null() {
        let mut seed: *mut zval = zend_hash_str_find_deref(
            args,
            b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !seed.is_null() {
            if IS_LONG == zval_get_type(seed) as ::core::ffi::c_int {
                XXH_INLINE_XXH32_reset(&raw mut (*ctx).s, (*seed).value.lval as XXH32_hash_t);
                return;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Passing a seed of a type other than int is deprecated because it is the same as setting the seed to 0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    XXH_INLINE_XXH32_reset(&raw mut (*ctx).s, 0 as XXH32_hash_t);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH32Update(
    mut ctx: *mut PHP_XXH32_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    XXH_INLINE_XXH32_update(&raw mut (*ctx).s, in_0 as *const ::core::ffi::c_void, len);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH32Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_XXH32_CTX,
) {
    XXH_INLINE_XXH32_canonicalFromHash(
        digest as *mut XXH_NAMESPACEXXH32_canonical_t,
        XXH_INLINE_XXH32_digest(&raw mut (*ctx).s),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH32Copy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_XXH32_CTX,
    mut copy_context: *mut PHP_XXH32_CTX,
) -> zend_result {
    (*copy_context).s = (*orig_context).s;
    return SUCCESS;
}
unsafe extern "C" fn php_hash_xxh32_unserialize(
    mut hash: *mut php_hashcontext_object,
    mut magic: zend_long,
    mut zv: *const zval,
) -> hash_spec_result {
    let mut ctx: *mut PHP_XXH32_CTX = (*hash).context as *mut PHP_XXH32_CTX;
    let mut r: hash_spec_result = HASH_SPEC_FAILURE;
    if magic == PHP_HASH_SERIALIZE_MAGIC_SPEC as zend_long
        && {
            r = php_hash_unserialize_spec(hash, zv, PHP_XXH32_SPEC.as_ptr());
            r as ::core::ffi::c_int == HASH_SPEC_SUCCESS as ::core::ffi::c_int
        }
        && (*ctx).s.memsize < 16 as XXH32_hash_t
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
pub static mut php_hash_xxh64_ops: php_hash_ops = _php_hash_ops {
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
pub unsafe extern "C" fn PHP_XXH64Init(mut ctx: *mut PHP_XXH64_CTX, mut args: *mut HashTable) {
    memset(
        &raw mut (*ctx).s as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<XXH_NAMESPACEXXH64_state_t>() as size_t,
    );
    if !args.is_null() {
        let mut seed: *mut zval = zend_hash_str_find_deref(
            args,
            b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !seed.is_null() {
            if IS_LONG == zval_get_type(seed) as ::core::ffi::c_int {
                XXH_INLINE_XXH64_reset(&raw mut (*ctx).s, (*seed).value.lval as XXH64_hash_t);
                return;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Passing a seed of a type other than int is deprecated because it is the same as setting the seed to 0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    XXH_INLINE_XXH64_reset(&raw mut (*ctx).s, 0 as XXH64_hash_t);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH64Update(
    mut ctx: *mut PHP_XXH64_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    XXH_INLINE_XXH64_update(&raw mut (*ctx).s, in_0 as *const ::core::ffi::c_void, len);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH64Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_XXH64_CTX,
) {
    XXH_INLINE_XXH64_canonicalFromHash(
        digest as *mut XXH_NAMESPACEXXH64_canonical_t,
        XXH_INLINE_XXH64_digest(&raw mut (*ctx).s),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH64Copy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_XXH64_CTX,
    mut copy_context: *mut PHP_XXH64_CTX,
) -> zend_result {
    (*copy_context).s = (*orig_context).s;
    return SUCCESS;
}
#[no_mangle]
pub static mut php_hash_xxh3_64_ops: php_hash_ops = _php_hash_ops {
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
unsafe extern "C" fn _PHP_XXH3_Init(
    mut ctx: *mut PHP_XXH3_64_CTX,
    mut args: *mut HashTable,
    mut func_init_seed: xxh3_reset_with_seed_func_t,
    mut func_init_secret: xxh3_reset_with_secret_func_t,
    mut algo_name: *const ::core::ffi::c_char,
) {
    memset(
        &raw mut (*ctx).s as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<XXH_NAMESPACEXXH3_state_t>() as size_t,
    );
    if !args.is_null() {
        let mut _seed: *mut zval = zend_hash_str_find_deref(
            args,
            b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        let mut _secret: *mut zval = zend_hash_str_find_deref(
            args,
            b"secret\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !_seed.is_null() && !_secret.is_null() {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"%s: Only one of seed or secret is to be passed for initialization\0" as *const u8
                    as *const ::core::ffi::c_char,
                algo_name,
            );
            return;
        }
        if !_seed.is_null() && IS_LONG != zval_get_type(_seed) as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"Passing a seed of a type other than int is deprecated because it is ignored\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if !_seed.is_null() && IS_LONG == zval_get_type(_seed) as ::core::ffi::c_int {
            func_init_seed.expect("non-null function pointer")(
                &raw mut (*ctx).s,
                (*_seed).value.lval as XXH64_hash_t,
            );
            return;
        } else if !_secret.is_null() {
            if IS_STRING != zval_get_type(_secret) as ::core::ffi::c_int {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Passing a secret of a type other than string is deprecated because it implicitly converts to a string, potentially hiding bugs\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            let mut secret_string: *mut zend_string = zval_try_get_string(_secret as *mut zval);
            if secret_string.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return;
            }
            let mut len: size_t = (*secret_string).len;
            if len < PHP_XXH3_SECRET_SIZE_MIN as size_t {
                zend_string_release(secret_string as *mut zend_string);
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"%s: Secret length must be >= %u bytes, %zu bytes passed\0" as *const u8
                        as *const ::core::ffi::c_char,
                    algo_name,
                    XXH3_SECRET_SIZE_MIN,
                    len,
                );
                return;
            }
            if len > ::core::mem::size_of::<[::core::ffi::c_uchar; 256]>() as usize {
                len = ::core::mem::size_of::<[::core::ffi::c_uchar; 256]>() as usize as size_t;
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s: Secret content exceeding %zu bytes discarded\0" as *const u8
                        as *const ::core::ffi::c_char,
                    algo_name,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 256]>(),
                );
            }
            memcpy(
                &raw const (*ctx).secret as *const ::core::ffi::c_uchar as *mut ::core::ffi::c_uchar
                    as *mut ::core::ffi::c_void,
                &raw mut (*secret_string).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                len,
            );
            zend_string_release(secret_string as *mut zend_string);
            func_init_secret.expect("non-null function pointer")(
                &raw mut (*ctx).s,
                &raw const (*ctx).secret as *const ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                len,
            );
            return;
        }
    }
    func_init_seed.expect("non-null function pointer")(&raw mut (*ctx).s, 0 as XXH64_hash_t);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH3_64_Init(mut ctx: *mut PHP_XXH3_64_CTX, mut args: *mut HashTable) {
    _PHP_XXH3_Init(
        ctx,
        args,
        Some(
            XXH_INLINE_XXH3_64bits_reset_withSeed
                as unsafe extern "C" fn(
                    *mut XXH_NAMESPACEXXH3_state_t,
                    XXH64_hash_t,
                ) -> XXH_NAMESPACEXXH_errorcode,
        ),
        Some(
            XXH_INLINE_XXH3_64bits_reset_withSecret
                as unsafe extern "C" fn(
                    *mut XXH_NAMESPACEXXH3_state_t,
                    *const ::core::ffi::c_void,
                    size_t,
                ) -> XXH_NAMESPACEXXH_errorcode,
        ),
        b"xxh3\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH3_64_Update(
    mut ctx: *mut PHP_XXH3_64_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    XXH_INLINE_XXH3_64bits_update(&raw mut (*ctx).s, in_0 as *const ::core::ffi::c_void, len);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH3_64_Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_XXH3_64_CTX,
) {
    XXH_INLINE_XXH64_canonicalFromHash(
        digest as *mut XXH_NAMESPACEXXH64_canonical_t,
        XXH_INLINE_XXH3_64bits_digest(&raw mut (*ctx).s),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH3_64_Copy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_XXH3_64_CTX,
    mut copy_context: *mut PHP_XXH3_64_CTX,
) -> zend_result {
    (*copy_context).s = (*orig_context).s;
    return SUCCESS;
}
unsafe extern "C" fn php_hash_xxh64_unserialize(
    mut hash: *mut php_hashcontext_object,
    mut magic: zend_long,
    mut zv: *const zval,
) -> hash_spec_result {
    let mut ctx: *mut PHP_XXH64_CTX = (*hash).context as *mut PHP_XXH64_CTX;
    let mut r: hash_spec_result = HASH_SPEC_FAILURE;
    if magic == PHP_HASH_SERIALIZE_MAGIC_SPEC as zend_long
        && {
            r = php_hash_unserialize_spec(hash, zv, PHP_XXH64_SPEC.as_ptr());
            r as ::core::ffi::c_int == HASH_SPEC_SUCCESS as ::core::ffi::c_int
        }
        && (*ctx).s.memsize < 32 as XXH32_hash_t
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
pub static mut php_hash_xxh3_128_ops: php_hash_ops = _php_hash_ops {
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
pub unsafe extern "C" fn PHP_XXH3_128_Init(
    mut ctx: *mut PHP_XXH3_128_CTX,
    mut args: *mut HashTable,
) {
    _PHP_XXH3_Init(
        ctx as *mut PHP_XXH3_64_CTX,
        args,
        Some(
            XXH_INLINE_XXH3_128bits_reset_withSeed
                as unsafe extern "C" fn(
                    *mut XXH_NAMESPACEXXH3_state_t,
                    XXH64_hash_t,
                ) -> XXH_NAMESPACEXXH_errorcode,
        ),
        Some(
            XXH_INLINE_XXH3_128bits_reset_withSecret
                as unsafe extern "C" fn(
                    *mut XXH_NAMESPACEXXH3_state_t,
                    *const ::core::ffi::c_void,
                    size_t,
                ) -> XXH_NAMESPACEXXH_errorcode,
        ),
        b"xxh128\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH3_128_Update(
    mut ctx: *mut PHP_XXH3_128_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    XXH_INLINE_XXH3_128bits_update(&raw mut (*ctx).s, in_0 as *const ::core::ffi::c_void, len);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH3_128_Final(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_XXH3_128_CTX,
) {
    XXH_INLINE_XXH128_canonicalFromHash(
        digest as *mut XXH_NAMESPACEXXH128_canonical_t,
        XXH_INLINE_XXH3_128bits_digest(&raw mut (*ctx).s),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_XXH3_128_Copy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_XXH3_128_CTX,
    mut copy_context: *mut PHP_XXH3_128_CTX,
) -> zend_result {
    (*copy_context).s = (*orig_context).s;
    return SUCCESS;
}
pub const XXH3_SECRET_SIZE_MIN: ::core::ffi::c_int = 136 as ::core::ffi::c_int;
pub const XXH3_INTERNALBUFFER_SIZE: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const XXH32_ENDJMP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn XXH_memcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return memcpy(dest, src, size);
}
unsafe extern "C" fn XXH_read32(mut memPtr: *const ::core::ffi::c_void) -> xxh_u32 {
    let mut val: xxh_u32 = 0;
    XXH_memcpy(
        &raw mut val as *mut ::core::ffi::c_void,
        memPtr,
        ::core::mem::size_of::<xxh_u32>() as size_t,
    );
    return val;
}
pub const XXH_CPU_LITTLE_ENDIAN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn XXH_swap32(mut x: xxh_u32) -> xxh_u32 {
    return x << 24 as ::core::ffi::c_int & 0xff000000 as xxh_u32
        | x << 8 as ::core::ffi::c_int & 0xff0000 as xxh_u32
        | x >> 8 as ::core::ffi::c_int & 0xff00 as xxh_u32
        | x >> 24 as ::core::ffi::c_int & 0xff as xxh_u32;
}
#[inline(always)]
unsafe extern "C" fn XXH_readLE32(mut ptr: *const ::core::ffi::c_void) -> xxh_u32 {
    return if XXH_CPU_LITTLE_ENDIAN != 0 {
        XXH_read32(ptr)
    } else {
        XXH_swap32(XXH_read32(ptr))
    };
}
#[inline(always)]
unsafe extern "C" fn XXH_readLE32_align(
    mut ptr: *const ::core::ffi::c_void,
    mut align: XXH_alignment,
) -> xxh_u32 {
    if align as ::core::ffi::c_uint == XXH_unaligned as ::core::ffi::c_int as ::core::ffi::c_uint {
        return XXH_readLE32(ptr);
    } else {
        return if XXH_CPU_LITTLE_ENDIAN != 0 {
            *(ptr as *const xxh_u32)
        } else {
            XXH_swap32(*(ptr as *const xxh_u32))
        };
    };
}
pub const XXH_PRIME32_1: ::core::ffi::c_uint = 0x9e3779b1 as ::core::ffi::c_uint;
pub const XXH_PRIME32_2: ::core::ffi::c_uint = 0x85ebca77 as ::core::ffi::c_uint;
pub const XXH_PRIME32_3: ::core::ffi::c_uint = 0xc2b2ae3d as ::core::ffi::c_uint;
pub const XXH_PRIME32_4: ::core::ffi::c_uint = 0x27d4eb2f as ::core::ffi::c_uint;
pub const XXH_PRIME32_5: ::core::ffi::c_uint = 0x165667b1 as ::core::ffi::c_uint;
unsafe extern "C" fn XXH32_round(mut acc: xxh_u32, mut input: xxh_u32) -> xxh_u32 {
    acc = (acc as ::core::ffi::c_uint)
        .wrapping_add(input.wrapping_mul(XXH_PRIME32_2 as xxh_u32) as ::core::ffi::c_uint)
        as xxh_u32 as xxh_u32;
    acc = acc.rotate_left(13 as ::core::ffi::c_int as ::core::ffi::c_uint as u32) as xxh_u32;
    acc = (acc as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_1) as xxh_u32 as xxh_u32;
    return acc;
}
unsafe extern "C" fn XXH32_avalanche(mut h32: xxh_u32) -> xxh_u32 {
    h32 ^= h32 >> 15 as ::core::ffi::c_int;
    h32 = (h32 as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_2) as xxh_u32 as xxh_u32;
    h32 ^= h32 >> 13 as ::core::ffi::c_int;
    h32 = (h32 as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_3) as xxh_u32 as xxh_u32;
    h32 ^= h32 >> 16 as ::core::ffi::c_int;
    return h32;
}
unsafe extern "C" fn XXH32_finalize(
    mut h32: xxh_u32,
    mut ptr: *const xxh_u8,
    mut len: size_t,
    mut align: XXH_alignment,
) -> xxh_u32 {
    ptr.is_null();
    if XXH32_ENDJMP == 0 {
        len &= 15 as size_t;
        while len >= 4 as size_t {
            h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                    .wrapping_mul(XXH_PRIME32_3 as xxh_u32) as ::core::ffi::c_uint,
            ) as xxh_u32 as xxh_u32;
            ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
            h32 = h32
                .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
            len = len.wrapping_sub(4 as size_t);
        }
        while len > 0 as size_t {
            let fresh0 = ptr;
            ptr = ptr.offset(1);
            h32 = (h32 as ::core::ffi::c_uint)
                .wrapping_add((*fresh0 as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_5))
                as xxh_u32 as xxh_u32;
            h32 = h32
                .rotate_left(11 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                .wrapping_mul(XXH_PRIME32_1) as xxh_u32;
            len = len.wrapping_sub(1);
        }
        return XXH32_avalanche(h32);
    } else {
        's_489: {
            let mut current_block_119: u64;
            match len & 15 as size_t {
                12 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    current_block_119 = 14355622583138118336;
                }
                8 => {
                    current_block_119 = 14355622583138118336;
                }
                4 => {
                    current_block_119 = 2394496642161575923;
                }
                13 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    current_block_119 = 17043258074187807797;
                }
                9 => {
                    current_block_119 = 17043258074187807797;
                }
                5 => {
                    current_block_119 = 15362522664015477775;
                }
                14 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    current_block_119 = 8754420872506782167;
                }
                10 => {
                    current_block_119 = 8754420872506782167;
                }
                6 => {
                    current_block_119 = 3862839378956184978;
                }
                15 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    current_block_119 = 1415122094738459677;
                }
                11 => {
                    current_block_119 = 1415122094738459677;
                }
                7 => {
                    current_block_119 = 16638333141372997377;
                }
                3 => {
                    current_block_119 = 14038446992471001392;
                }
                2 => {
                    current_block_119 = 3555078408974793067;
                }
                1 => {
                    current_block_119 = 7950276713947756718;
                }
                0 => {
                    current_block_119 = 2047590215216158695;
                }
                _ => {
                    break 's_489;
                }
            }
            match current_block_119 {
                14355622583138118336 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    current_block_119 = 2394496642161575923;
                }
                17043258074187807797 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    current_block_119 = 15362522664015477775;
                }
                8754420872506782167 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    current_block_119 = 3862839378956184978;
                }
                1415122094738459677 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    current_block_119 = 16638333141372997377;
                }
                _ => {}
            }
            match current_block_119 {
                3862839378956184978 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    let fresh2 = ptr;
                    ptr = ptr.offset(1);
                    h32 = (h32 as ::core::ffi::c_uint)
                        .wrapping_add((*fresh2 as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_5))
                        as xxh_u32 as xxh_u32;
                    h32 = h32
                        .rotate_left(11 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_1) as xxh_u32;
                    let fresh3 = ptr;
                    ptr = ptr.offset(1);
                    h32 = (h32 as ::core::ffi::c_uint)
                        .wrapping_add((*fresh3 as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_5))
                        as xxh_u32 as xxh_u32;
                    h32 = h32
                        .rotate_left(11 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_1) as xxh_u32;
                    return XXH32_avalanche(h32);
                }
                15362522664015477775 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    let fresh1 = ptr;
                    ptr = ptr.offset(1);
                    h32 = (h32 as ::core::ffi::c_uint)
                        .wrapping_add((*fresh1 as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_5))
                        as xxh_u32 as xxh_u32;
                    h32 = h32
                        .rotate_left(11 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_1) as xxh_u32;
                    return XXH32_avalanche(h32);
                }
                2394496642161575923 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    return XXH32_avalanche(h32);
                }
                16638333141372997377 => {
                    h32 = (h32 as ::core::ffi::c_uint).wrapping_add(
                        XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align)
                            .wrapping_mul(XXH_PRIME32_3 as xxh_u32)
                            as ::core::ffi::c_uint,
                    ) as xxh_u32 as xxh_u32;
                    ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
                    h32 = h32
                        .rotate_left(17 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_4) as xxh_u32;
                    current_block_119 = 14038446992471001392;
                }
                _ => {}
            }
            match current_block_119 {
                14038446992471001392 => {
                    let fresh4 = ptr;
                    ptr = ptr.offset(1);
                    h32 = (h32 as ::core::ffi::c_uint)
                        .wrapping_add((*fresh4 as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_5))
                        as xxh_u32 as xxh_u32;
                    h32 = h32
                        .rotate_left(11 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_1) as xxh_u32;
                    current_block_119 = 3555078408974793067;
                }
                _ => {}
            }
            match current_block_119 {
                3555078408974793067 => {
                    let fresh5 = ptr;
                    ptr = ptr.offset(1);
                    h32 = (h32 as ::core::ffi::c_uint)
                        .wrapping_add((*fresh5 as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_5))
                        as xxh_u32 as xxh_u32;
                    h32 = h32
                        .rotate_left(11 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_1) as xxh_u32;
                    current_block_119 = 7950276713947756718;
                }
                _ => {}
            }
            match current_block_119 {
                7950276713947756718 => {
                    let fresh6 = ptr;
                    ptr = ptr.offset(1);
                    h32 = (h32 as ::core::ffi::c_uint)
                        .wrapping_add((*fresh6 as ::core::ffi::c_uint).wrapping_mul(XXH_PRIME32_5))
                        as xxh_u32 as xxh_u32;
                    h32 = h32
                        .rotate_left(11 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
                        .wrapping_mul(XXH_PRIME32_1) as xxh_u32;
                }
                _ => {}
            }
            return XXH32_avalanche(h32);
        }
        return h32;
    };
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH32_reset(
    mut statePtr: *mut XXH_NAMESPACEXXH32_state_t,
    mut seed: XXH32_hash_t,
) -> XXH_NAMESPACEXXH_errorcode {
    let mut state: XXH_NAMESPACEXXH32_state_t = XXH_NAMESPACEXXH32_state_s {
        total_len_32: 0,
        large_len: 0,
        v: [0; 4],
        mem32: [0; 4],
        memsize: 0,
        reserved: 0,
    };
    memset(
        &raw mut state as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<XXH_NAMESPACEXXH32_state_t>() as size_t,
    );
    state.v[0 as ::core::ffi::c_int as usize] = seed
        .wrapping_add(XXH_PRIME32_1 as XXH32_hash_t)
        .wrapping_add(XXH_PRIME32_2 as XXH32_hash_t);
    state.v[1 as ::core::ffi::c_int as usize] = seed.wrapping_add(XXH_PRIME32_2 as XXH32_hash_t);
    state.v[2 as ::core::ffi::c_int as usize] = seed.wrapping_add(0 as XXH32_hash_t);
    state.v[3 as ::core::ffi::c_int as usize] = seed.wrapping_sub(XXH_PRIME32_1 as XXH32_hash_t);
    XXH_memcpy(
        statePtr as *mut ::core::ffi::c_void,
        &raw mut state as *const ::core::ffi::c_void,
        (::core::mem::size_of::<XXH_NAMESPACEXXH32_state_t>() as size_t)
            .wrapping_sub(::core::mem::size_of::<XXH32_hash_t>() as size_t),
    );
    return XXH_NAMESPACEXXH_OK;
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH32_update(
    mut state: *mut XXH_NAMESPACEXXH32_state_t,
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
) -> XXH_NAMESPACEXXH_errorcode {
    if input.is_null() {
        return XXH_NAMESPACEXXH_OK;
    }
    let mut p: *const xxh_u8 = input as *const xxh_u8;
    let bEnd: *const xxh_u8 = p.offset(len as isize);
    (*state).total_len_32 = (*state).total_len_32.wrapping_add(len as XXH32_hash_t);
    (*state).large_len |= ((len >= 16 as size_t) as ::core::ffi::c_int
        | ((*state).total_len_32 >= 16 as XXH32_hash_t) as ::core::ffi::c_int)
        as XXH32_hash_t;
    if ((*state).memsize as size_t).wrapping_add(len) < 16 as size_t {
        XXH_memcpy(
            (&raw mut (*state).mem32 as *mut XXH32_hash_t as *mut xxh_u8)
                .offset((*state).memsize as isize) as *mut ::core::ffi::c_void,
            input,
            len,
        );
        (*state).memsize = (*state).memsize.wrapping_add(len as XXH32_hash_t);
        return XXH_NAMESPACEXXH_OK;
    }
    if (*state).memsize != 0 {
        XXH_memcpy(
            (&raw mut (*state).mem32 as *mut XXH32_hash_t as *mut xxh_u8)
                .offset((*state).memsize as isize) as *mut ::core::ffi::c_void,
            input,
            (16 as XXH32_hash_t).wrapping_sub((*state).memsize) as size_t,
        );
        let mut p32: *const xxh_u32 = &raw mut (*state).mem32 as *mut XXH32_hash_t;
        (*state).v[0 as ::core::ffi::c_int as usize] = XXH32_round(
            (*state).v[0 as ::core::ffi::c_int as usize],
            XXH_readLE32(p32 as *const ::core::ffi::c_void),
        ) as XXH32_hash_t;
        p32 = p32.offset(1);
        (*state).v[1 as ::core::ffi::c_int as usize] = XXH32_round(
            (*state).v[1 as ::core::ffi::c_int as usize],
            XXH_readLE32(p32 as *const ::core::ffi::c_void),
        ) as XXH32_hash_t;
        p32 = p32.offset(1);
        (*state).v[2 as ::core::ffi::c_int as usize] = XXH32_round(
            (*state).v[2 as ::core::ffi::c_int as usize],
            XXH_readLE32(p32 as *const ::core::ffi::c_void),
        ) as XXH32_hash_t;
        p32 = p32.offset(1);
        (*state).v[3 as ::core::ffi::c_int as usize] = XXH32_round(
            (*state).v[3 as ::core::ffi::c_int as usize],
            XXH_readLE32(p32 as *const ::core::ffi::c_void),
        ) as XXH32_hash_t;
        p = p.offset((16 as XXH32_hash_t).wrapping_sub((*state).memsize) as isize);
        (*state).memsize = 0 as XXH32_hash_t;
    }
    if p <= bEnd.offset(-(16 as ::core::ffi::c_int as isize)) {
        let limit: *const xxh_u8 = bEnd.offset(-(16 as ::core::ffi::c_int as isize));
        loop {
            (*state).v[0 as ::core::ffi::c_int as usize] = XXH32_round(
                (*state).v[0 as ::core::ffi::c_int as usize],
                XXH_readLE32(p as *const ::core::ffi::c_void),
            ) as XXH32_hash_t;
            p = p.offset(4 as ::core::ffi::c_int as isize);
            (*state).v[1 as ::core::ffi::c_int as usize] = XXH32_round(
                (*state).v[1 as ::core::ffi::c_int as usize],
                XXH_readLE32(p as *const ::core::ffi::c_void),
            ) as XXH32_hash_t;
            p = p.offset(4 as ::core::ffi::c_int as isize);
            (*state).v[2 as ::core::ffi::c_int as usize] = XXH32_round(
                (*state).v[2 as ::core::ffi::c_int as usize],
                XXH_readLE32(p as *const ::core::ffi::c_void),
            ) as XXH32_hash_t;
            p = p.offset(4 as ::core::ffi::c_int as isize);
            (*state).v[3 as ::core::ffi::c_int as usize] = XXH32_round(
                (*state).v[3 as ::core::ffi::c_int as usize],
                XXH_readLE32(p as *const ::core::ffi::c_void),
            ) as XXH32_hash_t;
            p = p.offset(4 as ::core::ffi::c_int as isize);
            if !(p <= limit) {
                break;
            }
        }
    }
    if p < bEnd {
        XXH_memcpy(
            &raw mut (*state).mem32 as *mut XXH32_hash_t as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            bEnd.offset_from(p) as ::core::ffi::c_long as size_t,
        );
        (*state).memsize =
            bEnd.offset_from(p) as ::core::ffi::c_long as ::core::ffi::c_uint as XXH32_hash_t;
    }
    return XXH_NAMESPACEXXH_OK;
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH32_digest(
    mut state: *const XXH_NAMESPACEXXH32_state_t,
) -> XXH32_hash_t {
    let mut h32: xxh_u32 = 0;
    if (*state).large_len != 0 {
        h32 = (*state).v[0 as ::core::ffi::c_int as usize]
            .rotate_left(1 as ::core::ffi::c_int as ::core::ffi::c_uint as u32)
            .wrapping_add(
                (*state).v[1 as ::core::ffi::c_int as usize]
                    .rotate_left(7 as ::core::ffi::c_int as ::core::ffi::c_uint as u32),
            )
            .wrapping_add(
                (*state).v[2 as ::core::ffi::c_int as usize]
                    .rotate_left(12 as ::core::ffi::c_int as ::core::ffi::c_uint as u32),
            )
            .wrapping_add(
                (*state).v[3 as ::core::ffi::c_int as usize]
                    .rotate_left(18 as ::core::ffi::c_int as ::core::ffi::c_uint as u32),
            ) as xxh_u32;
    } else {
        h32 = (*state).v[2 as ::core::ffi::c_int as usize]
            .wrapping_add(XXH_PRIME32_5 as XXH32_hash_t) as xxh_u32;
    }
    h32 = (h32 as XXH32_hash_t).wrapping_add((*state).total_len_32) as xxh_u32 as xxh_u32;
    return XXH32_finalize(
        h32,
        &raw const (*state).mem32 as *const XXH32_hash_t as *const xxh_u8,
        (*state).memsize as size_t,
        XXH_aligned,
    ) as XXH32_hash_t;
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH32_canonicalFromHash(
    mut dst: *mut XXH_NAMESPACEXXH32_canonical_t,
    mut hash: XXH32_hash_t,
) {
    hash = XXH_swap32(hash as xxh_u32) as XXH32_hash_t;
    XXH_memcpy(
        dst as *mut ::core::ffi::c_void,
        &raw mut hash as *const ::core::ffi::c_void,
        ::core::mem::size_of::<XXH_NAMESPACEXXH32_canonical_t>() as size_t,
    );
}
unsafe extern "C" fn XXH_read64(mut memPtr: *const ::core::ffi::c_void) -> xxh_u64 {
    let mut val: xxh_u64 = 0;
    XXH_memcpy(
        &raw mut val as *mut ::core::ffi::c_void,
        memPtr,
        ::core::mem::size_of::<xxh_u64>() as size_t,
    );
    return val;
}
unsafe extern "C" fn XXH_swap64(mut x: xxh_u64) -> xxh_u64 {
    return ((x << 56 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong
        & 0xff00000000000000 as ::core::ffi::c_ulonglong
        | (x << 40 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong
            & 0xff000000000000 as ::core::ffi::c_ulonglong
        | (x << 24 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong
            & 0xff0000000000 as ::core::ffi::c_ulonglong
        | (x << 8 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong
            & 0xff00000000 as ::core::ffi::c_ulonglong
        | (x >> 8 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong
            & 0xff000000 as ::core::ffi::c_ulonglong
        | (x >> 24 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong
            & 0xff0000 as ::core::ffi::c_ulonglong
        | (x >> 40 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong
            & 0xff00 as ::core::ffi::c_ulonglong
        | (x >> 56 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong
            & 0xff as ::core::ffi::c_ulonglong) as xxh_u64;
}
#[inline(always)]
unsafe extern "C" fn XXH_readLE64(mut ptr: *const ::core::ffi::c_void) -> xxh_u64 {
    return if XXH_CPU_LITTLE_ENDIAN != 0 {
        XXH_read64(ptr)
    } else {
        XXH_swap64(XXH_read64(ptr))
    };
}
#[inline(always)]
unsafe extern "C" fn XXH_readLE64_align(
    mut ptr: *const ::core::ffi::c_void,
    mut align: XXH_alignment,
) -> xxh_u64 {
    if align as ::core::ffi::c_uint == XXH_unaligned as ::core::ffi::c_int as ::core::ffi::c_uint {
        return XXH_readLE64(ptr);
    } else {
        return if XXH_CPU_LITTLE_ENDIAN != 0 {
            *(ptr as *const xxh_u64)
        } else {
            XXH_swap64(*(ptr as *const xxh_u64))
        };
    };
}
pub const XXH_PRIME64_1: ::core::ffi::c_ulonglong = 0x9e3779b185ebca87 as ::core::ffi::c_ulonglong;
pub const XXH_PRIME64_2: ::core::ffi::c_ulonglong = 0xc2b2ae3d27d4eb4f as ::core::ffi::c_ulonglong;
pub const XXH_PRIME64_3: ::core::ffi::c_ulonglong = 0x165667b19e3779f9 as ::core::ffi::c_ulonglong;
pub const XXH_PRIME64_4: ::core::ffi::c_ulonglong = 0x85ebca77c2b2ae63 as ::core::ffi::c_ulonglong;
pub const XXH_PRIME64_5: ::core::ffi::c_ulonglong = 0x27d4eb2f165667c5 as ::core::ffi::c_ulonglong;
unsafe extern "C" fn XXH64_round(mut acc: xxh_u64, mut input: xxh_u64) -> xxh_u64 {
    acc = (acc as ::core::ffi::c_ulonglong)
        .wrapping_add((input as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_2))
        as xxh_u64 as xxh_u64;
    acc = acc.rotate_left(31 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32) as xxh_u64;
    acc = (acc as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_1) as xxh_u64 as xxh_u64;
    return acc;
}
unsafe extern "C" fn XXH64_mergeRound(mut acc: xxh_u64, mut val: xxh_u64) -> xxh_u64 {
    val = XXH64_round(0 as xxh_u64, val);
    acc ^= val;
    acc = (acc as ::core::ffi::c_ulonglong)
        .wrapping_mul(XXH_PRIME64_1)
        .wrapping_add(XXH_PRIME64_4) as xxh_u64;
    return acc;
}
unsafe extern "C" fn XXH64_avalanche(mut h64: xxh_u64) -> xxh_u64 {
    h64 ^= h64 >> 33 as ::core::ffi::c_int;
    h64 = (h64 as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_2) as xxh_u64 as xxh_u64;
    h64 ^= h64 >> 29 as ::core::ffi::c_int;
    h64 = (h64 as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_3) as xxh_u64 as xxh_u64;
    h64 ^= h64 >> 32 as ::core::ffi::c_int;
    return h64;
}
unsafe extern "C" fn XXH64_finalize(
    mut h64: xxh_u64,
    mut ptr: *const xxh_u8,
    mut len: size_t,
    mut align: XXH_alignment,
) -> xxh_u64 {
    ptr.is_null();
    len &= 31 as size_t;
    while len >= 8 as size_t {
        let k1: xxh_u64 = XXH64_round(
            0 as xxh_u64,
            XXH_readLE64_align(ptr as *const ::core::ffi::c_void, align),
        ) as xxh_u64;
        ptr = ptr.offset(8 as ::core::ffi::c_int as isize);
        h64 ^= k1;
        h64 = (h64.rotate_left(27 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32)
            as ::core::ffi::c_ulonglong)
            .wrapping_mul(XXH_PRIME64_1)
            .wrapping_add(XXH_PRIME64_4) as xxh_u64;
        len = len.wrapping_sub(8 as size_t);
    }
    if len >= 4 as size_t {
        h64 = (h64 as ::core::ffi::c_ulonglong
            ^ (XXH_readLE32_align(ptr as *const ::core::ffi::c_void, align) as xxh_u64
                as ::core::ffi::c_ulonglong)
                .wrapping_mul(XXH_PRIME64_1)) as xxh_u64;
        ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
        h64 = (h64.rotate_left(23 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32)
            as ::core::ffi::c_ulonglong)
            .wrapping_mul(XXH_PRIME64_2)
            .wrapping_add(XXH_PRIME64_3) as xxh_u64;
        len = len.wrapping_sub(4 as size_t);
    }
    while len > 0 as size_t {
        let fresh7 = ptr;
        ptr = ptr.offset(1);
        h64 = (h64 as ::core::ffi::c_ulonglong
            ^ (*fresh7 as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_5))
            as xxh_u64;
        h64 = (h64.rotate_left(11 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32)
            as ::core::ffi::c_ulonglong)
            .wrapping_mul(XXH_PRIME64_1) as xxh_u64;
        len = len.wrapping_sub(1);
    }
    return XXH64_avalanche(h64);
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH64_reset(
    mut statePtr: *mut XXH_NAMESPACEXXH64_state_t,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH_errorcode {
    let mut state: XXH_NAMESPACEXXH64_state_t = XXH_NAMESPACEXXH64_state_s {
        total_len: 0,
        v: [0; 4],
        mem64: [0; 4],
        memsize: 0,
        reserved32: 0,
        reserved64: 0,
    };
    memset(
        &raw mut state as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<XXH_NAMESPACEXXH64_state_t>() as size_t,
    );
    state.v[0 as ::core::ffi::c_int as usize] = (seed as ::core::ffi::c_ulonglong)
        .wrapping_add(XXH_PRIME64_1)
        .wrapping_add(XXH_PRIME64_2)
        as XXH64_hash_t;
    state.v[1 as ::core::ffi::c_int as usize] =
        (seed as ::core::ffi::c_ulonglong).wrapping_add(XXH_PRIME64_2) as XXH64_hash_t;
    state.v[2 as ::core::ffi::c_int as usize] = seed.wrapping_add(0 as XXH64_hash_t);
    state.v[3 as ::core::ffi::c_int as usize] =
        (seed as ::core::ffi::c_ulonglong).wrapping_sub(XXH_PRIME64_1) as XXH64_hash_t;
    XXH_memcpy(
        statePtr as *mut ::core::ffi::c_void,
        &raw mut state as *const ::core::ffi::c_void,
        (::core::mem::size_of::<XXH_NAMESPACEXXH64_state_t>() as size_t)
            .wrapping_sub(::core::mem::size_of::<XXH64_hash_t>() as size_t),
    );
    return XXH_NAMESPACEXXH_OK;
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH64_update(
    mut state: *mut XXH_NAMESPACEXXH64_state_t,
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
) -> XXH_NAMESPACEXXH_errorcode {
    if input.is_null() {
        return XXH_NAMESPACEXXH_OK;
    }
    let mut p: *const xxh_u8 = input as *const xxh_u8;
    let bEnd: *const xxh_u8 = p.offset(len as isize);
    (*state).total_len = ((*state).total_len as ::core::ffi::c_ulong)
        .wrapping_add(len as ::core::ffi::c_ulong) as XXH64_hash_t
        as XXH64_hash_t;
    if ((*state).memsize as size_t).wrapping_add(len) < 32 as size_t {
        XXH_memcpy(
            (&raw mut (*state).mem64 as *mut XXH64_hash_t as *mut xxh_u8)
                .offset((*state).memsize as isize) as *mut ::core::ffi::c_void,
            input,
            len,
        );
        (*state).memsize = (*state)
            .memsize
            .wrapping_add(len as xxh_u32 as XXH32_hash_t);
        return XXH_NAMESPACEXXH_OK;
    }
    if (*state).memsize != 0 {
        XXH_memcpy(
            (&raw mut (*state).mem64 as *mut XXH64_hash_t as *mut xxh_u8)
                .offset((*state).memsize as isize) as *mut ::core::ffi::c_void,
            input,
            (32 as XXH32_hash_t).wrapping_sub((*state).memsize) as size_t,
        );
        (*state).v[0 as ::core::ffi::c_int as usize] = XXH64_round(
            (*state).v[0 as ::core::ffi::c_int as usize],
            XXH_readLE64(
                (&raw mut (*state).mem64 as *mut XXH64_hash_t)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
            ),
        ) as XXH64_hash_t;
        (*state).v[1 as ::core::ffi::c_int as usize] = XXH64_round(
            (*state).v[1 as ::core::ffi::c_int as usize],
            XXH_readLE64(
                (&raw mut (*state).mem64 as *mut XXH64_hash_t)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
            ),
        ) as XXH64_hash_t;
        (*state).v[2 as ::core::ffi::c_int as usize] = XXH64_round(
            (*state).v[2 as ::core::ffi::c_int as usize],
            XXH_readLE64(
                (&raw mut (*state).mem64 as *mut XXH64_hash_t)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
            ),
        ) as XXH64_hash_t;
        (*state).v[3 as ::core::ffi::c_int as usize] = XXH64_round(
            (*state).v[3 as ::core::ffi::c_int as usize],
            XXH_readLE64(
                (&raw mut (*state).mem64 as *mut XXH64_hash_t)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
            ),
        ) as XXH64_hash_t;
        p = p.offset((32 as XXH32_hash_t).wrapping_sub((*state).memsize) as isize);
        (*state).memsize = 0 as XXH32_hash_t;
    }
    if p.offset(32 as ::core::ffi::c_int as isize) <= bEnd {
        let limit: *const xxh_u8 = bEnd.offset(-(32 as ::core::ffi::c_int as isize));
        loop {
            (*state).v[0 as ::core::ffi::c_int as usize] = XXH64_round(
                (*state).v[0 as ::core::ffi::c_int as usize],
                XXH_readLE64(p as *const ::core::ffi::c_void),
            ) as XXH64_hash_t;
            p = p.offset(8 as ::core::ffi::c_int as isize);
            (*state).v[1 as ::core::ffi::c_int as usize] = XXH64_round(
                (*state).v[1 as ::core::ffi::c_int as usize],
                XXH_readLE64(p as *const ::core::ffi::c_void),
            ) as XXH64_hash_t;
            p = p.offset(8 as ::core::ffi::c_int as isize);
            (*state).v[2 as ::core::ffi::c_int as usize] = XXH64_round(
                (*state).v[2 as ::core::ffi::c_int as usize],
                XXH_readLE64(p as *const ::core::ffi::c_void),
            ) as XXH64_hash_t;
            p = p.offset(8 as ::core::ffi::c_int as isize);
            (*state).v[3 as ::core::ffi::c_int as usize] = XXH64_round(
                (*state).v[3 as ::core::ffi::c_int as usize],
                XXH_readLE64(p as *const ::core::ffi::c_void),
            ) as XXH64_hash_t;
            p = p.offset(8 as ::core::ffi::c_int as isize);
            if !(p <= limit) {
                break;
            }
        }
    }
    if p < bEnd {
        XXH_memcpy(
            &raw mut (*state).mem64 as *mut XXH64_hash_t as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            bEnd.offset_from(p) as ::core::ffi::c_long as size_t,
        );
        (*state).memsize =
            bEnd.offset_from(p) as ::core::ffi::c_long as ::core::ffi::c_uint as XXH32_hash_t;
    }
    return XXH_NAMESPACEXXH_OK;
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH64_digest(
    mut state: *const XXH_NAMESPACEXXH64_state_t,
) -> XXH64_hash_t {
    let mut h64: xxh_u64 = 0;
    if (*state).total_len >= 32 as XXH64_hash_t {
        h64 = (*state).v[0 as ::core::ffi::c_int as usize]
            .rotate_left(1 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32)
            .wrapping_add(
                (*state).v[1 as ::core::ffi::c_int as usize]
                    .rotate_left(7 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32),
            )
            .wrapping_add(
                (*state).v[2 as ::core::ffi::c_int as usize]
                    .rotate_left(12 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32),
            )
            .wrapping_add(
                (*state).v[3 as ::core::ffi::c_int as usize]
                    .rotate_left(18 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32),
            ) as xxh_u64;
        h64 = XXH64_mergeRound(h64, (*state).v[0 as ::core::ffi::c_int as usize]);
        h64 = XXH64_mergeRound(h64, (*state).v[1 as ::core::ffi::c_int as usize]);
        h64 = XXH64_mergeRound(h64, (*state).v[2 as ::core::ffi::c_int as usize]);
        h64 = XXH64_mergeRound(h64, (*state).v[3 as ::core::ffi::c_int as usize]);
    } else {
        h64 = ((*state).v[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_ulonglong)
            .wrapping_add(XXH_PRIME64_5) as xxh_u64;
    }
    h64 = h64.wrapping_add((*state).total_len);
    return XXH64_finalize(
        h64,
        &raw const (*state).mem64 as *const XXH64_hash_t as *const xxh_u8,
        (*state).total_len as size_t,
        XXH_aligned,
    ) as XXH64_hash_t;
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH64_canonicalFromHash(
    mut dst: *mut XXH_NAMESPACEXXH64_canonical_t,
    mut hash: XXH64_hash_t,
) {
    hash = XXH_swap64(hash as xxh_u64) as XXH64_hash_t;
    XXH_memcpy(
        dst as *mut ::core::ffi::c_void,
        &raw mut hash as *const ::core::ffi::c_void,
        ::core::mem::size_of::<XXH_NAMESPACEXXH64_canonical_t>() as size_t,
    );
}
pub const XXH_SECRET_DEFAULT_SIZE: ::core::ffi::c_int = 192 as ::core::ffi::c_int;
static mut XXH3_kSecret: [xxh_u8; 192] = [
    0xb8 as ::core::ffi::c_int as xxh_u8,
    0xfe as ::core::ffi::c_int as xxh_u8,
    0x6c as ::core::ffi::c_int as xxh_u8,
    0x39 as ::core::ffi::c_int as xxh_u8,
    0x23 as ::core::ffi::c_int as xxh_u8,
    0xa4 as ::core::ffi::c_int as xxh_u8,
    0x4b as ::core::ffi::c_int as xxh_u8,
    0xbe as ::core::ffi::c_int as xxh_u8,
    0x7c as ::core::ffi::c_int as xxh_u8,
    0x1 as ::core::ffi::c_int as xxh_u8,
    0x81 as ::core::ffi::c_int as xxh_u8,
    0x2c as ::core::ffi::c_int as xxh_u8,
    0xf7 as ::core::ffi::c_int as xxh_u8,
    0x21 as ::core::ffi::c_int as xxh_u8,
    0xad as ::core::ffi::c_int as xxh_u8,
    0x1c as ::core::ffi::c_int as xxh_u8,
    0xde as ::core::ffi::c_int as xxh_u8,
    0xd4 as ::core::ffi::c_int as xxh_u8,
    0x6d as ::core::ffi::c_int as xxh_u8,
    0xe9 as ::core::ffi::c_int as xxh_u8,
    0x83 as ::core::ffi::c_int as xxh_u8,
    0x90 as ::core::ffi::c_int as xxh_u8,
    0x97 as ::core::ffi::c_int as xxh_u8,
    0xdb as ::core::ffi::c_int as xxh_u8,
    0x72 as ::core::ffi::c_int as xxh_u8,
    0x40 as ::core::ffi::c_int as xxh_u8,
    0xa4 as ::core::ffi::c_int as xxh_u8,
    0xa4 as ::core::ffi::c_int as xxh_u8,
    0xb7 as ::core::ffi::c_int as xxh_u8,
    0xb3 as ::core::ffi::c_int as xxh_u8,
    0x67 as ::core::ffi::c_int as xxh_u8,
    0x1f as ::core::ffi::c_int as xxh_u8,
    0xcb as ::core::ffi::c_int as xxh_u8,
    0x79 as ::core::ffi::c_int as xxh_u8,
    0xe6 as ::core::ffi::c_int as xxh_u8,
    0x4e as ::core::ffi::c_int as xxh_u8,
    0xcc as ::core::ffi::c_int as xxh_u8,
    0xc0 as ::core::ffi::c_int as xxh_u8,
    0xe5 as ::core::ffi::c_int as xxh_u8,
    0x78 as ::core::ffi::c_int as xxh_u8,
    0x82 as ::core::ffi::c_int as xxh_u8,
    0x5a as ::core::ffi::c_int as xxh_u8,
    0xd0 as ::core::ffi::c_int as xxh_u8,
    0x7d as ::core::ffi::c_int as xxh_u8,
    0xcc as ::core::ffi::c_int as xxh_u8,
    0xff as ::core::ffi::c_int as xxh_u8,
    0x72 as ::core::ffi::c_int as xxh_u8,
    0x21 as ::core::ffi::c_int as xxh_u8,
    0xb8 as ::core::ffi::c_int as xxh_u8,
    0x8 as ::core::ffi::c_int as xxh_u8,
    0x46 as ::core::ffi::c_int as xxh_u8,
    0x74 as ::core::ffi::c_int as xxh_u8,
    0xf7 as ::core::ffi::c_int as xxh_u8,
    0x43 as ::core::ffi::c_int as xxh_u8,
    0x24 as ::core::ffi::c_int as xxh_u8,
    0x8e as ::core::ffi::c_int as xxh_u8,
    0xe0 as ::core::ffi::c_int as xxh_u8,
    0x35 as ::core::ffi::c_int as xxh_u8,
    0x90 as ::core::ffi::c_int as xxh_u8,
    0xe6 as ::core::ffi::c_int as xxh_u8,
    0x81 as ::core::ffi::c_int as xxh_u8,
    0x3a as ::core::ffi::c_int as xxh_u8,
    0x26 as ::core::ffi::c_int as xxh_u8,
    0x4c as ::core::ffi::c_int as xxh_u8,
    0x3c as ::core::ffi::c_int as xxh_u8,
    0x28 as ::core::ffi::c_int as xxh_u8,
    0x52 as ::core::ffi::c_int as xxh_u8,
    0xbb as ::core::ffi::c_int as xxh_u8,
    0x91 as ::core::ffi::c_int as xxh_u8,
    0xc3 as ::core::ffi::c_int as xxh_u8,
    0 as ::core::ffi::c_int as xxh_u8,
    0xcb as ::core::ffi::c_int as xxh_u8,
    0x88 as ::core::ffi::c_int as xxh_u8,
    0xd0 as ::core::ffi::c_int as xxh_u8,
    0x65 as ::core::ffi::c_int as xxh_u8,
    0x8b as ::core::ffi::c_int as xxh_u8,
    0x1b as ::core::ffi::c_int as xxh_u8,
    0x53 as ::core::ffi::c_int as xxh_u8,
    0x2e as ::core::ffi::c_int as xxh_u8,
    0xa3 as ::core::ffi::c_int as xxh_u8,
    0x71 as ::core::ffi::c_int as xxh_u8,
    0x64 as ::core::ffi::c_int as xxh_u8,
    0x48 as ::core::ffi::c_int as xxh_u8,
    0x97 as ::core::ffi::c_int as xxh_u8,
    0xa2 as ::core::ffi::c_int as xxh_u8,
    0xd as ::core::ffi::c_int as xxh_u8,
    0xf9 as ::core::ffi::c_int as xxh_u8,
    0x4e as ::core::ffi::c_int as xxh_u8,
    0x38 as ::core::ffi::c_int as xxh_u8,
    0x19 as ::core::ffi::c_int as xxh_u8,
    0xef as ::core::ffi::c_int as xxh_u8,
    0x46 as ::core::ffi::c_int as xxh_u8,
    0xa9 as ::core::ffi::c_int as xxh_u8,
    0xde as ::core::ffi::c_int as xxh_u8,
    0xac as ::core::ffi::c_int as xxh_u8,
    0xd8 as ::core::ffi::c_int as xxh_u8,
    0xa8 as ::core::ffi::c_int as xxh_u8,
    0xfa as ::core::ffi::c_int as xxh_u8,
    0x76 as ::core::ffi::c_int as xxh_u8,
    0x3f as ::core::ffi::c_int as xxh_u8,
    0xe3 as ::core::ffi::c_int as xxh_u8,
    0x9c as ::core::ffi::c_int as xxh_u8,
    0x34 as ::core::ffi::c_int as xxh_u8,
    0x3f as ::core::ffi::c_int as xxh_u8,
    0xf9 as ::core::ffi::c_int as xxh_u8,
    0xdc as ::core::ffi::c_int as xxh_u8,
    0xbb as ::core::ffi::c_int as xxh_u8,
    0xc7 as ::core::ffi::c_int as xxh_u8,
    0xc7 as ::core::ffi::c_int as xxh_u8,
    0xb as ::core::ffi::c_int as xxh_u8,
    0x4f as ::core::ffi::c_int as xxh_u8,
    0x1d as ::core::ffi::c_int as xxh_u8,
    0x8a as ::core::ffi::c_int as xxh_u8,
    0x51 as ::core::ffi::c_int as xxh_u8,
    0xe0 as ::core::ffi::c_int as xxh_u8,
    0x4b as ::core::ffi::c_int as xxh_u8,
    0xcd as ::core::ffi::c_int as xxh_u8,
    0xb4 as ::core::ffi::c_int as xxh_u8,
    0x59 as ::core::ffi::c_int as xxh_u8,
    0x31 as ::core::ffi::c_int as xxh_u8,
    0xc8 as ::core::ffi::c_int as xxh_u8,
    0x9f as ::core::ffi::c_int as xxh_u8,
    0x7e as ::core::ffi::c_int as xxh_u8,
    0xc9 as ::core::ffi::c_int as xxh_u8,
    0xd9 as ::core::ffi::c_int as xxh_u8,
    0x78 as ::core::ffi::c_int as xxh_u8,
    0x73 as ::core::ffi::c_int as xxh_u8,
    0x64 as ::core::ffi::c_int as xxh_u8,
    0xea as ::core::ffi::c_int as xxh_u8,
    0xc5 as ::core::ffi::c_int as xxh_u8,
    0xac as ::core::ffi::c_int as xxh_u8,
    0x83 as ::core::ffi::c_int as xxh_u8,
    0x34 as ::core::ffi::c_int as xxh_u8,
    0xd3 as ::core::ffi::c_int as xxh_u8,
    0xeb as ::core::ffi::c_int as xxh_u8,
    0xc3 as ::core::ffi::c_int as xxh_u8,
    0xc5 as ::core::ffi::c_int as xxh_u8,
    0x81 as ::core::ffi::c_int as xxh_u8,
    0xa0 as ::core::ffi::c_int as xxh_u8,
    0xff as ::core::ffi::c_int as xxh_u8,
    0xfa as ::core::ffi::c_int as xxh_u8,
    0x13 as ::core::ffi::c_int as xxh_u8,
    0x63 as ::core::ffi::c_int as xxh_u8,
    0xeb as ::core::ffi::c_int as xxh_u8,
    0x17 as ::core::ffi::c_int as xxh_u8,
    0xd as ::core::ffi::c_int as xxh_u8,
    0xdd as ::core::ffi::c_int as xxh_u8,
    0x51 as ::core::ffi::c_int as xxh_u8,
    0xb7 as ::core::ffi::c_int as xxh_u8,
    0xf0 as ::core::ffi::c_int as xxh_u8,
    0xda as ::core::ffi::c_int as xxh_u8,
    0x49 as ::core::ffi::c_int as xxh_u8,
    0xd3 as ::core::ffi::c_int as xxh_u8,
    0x16 as ::core::ffi::c_int as xxh_u8,
    0x55 as ::core::ffi::c_int as xxh_u8,
    0x26 as ::core::ffi::c_int as xxh_u8,
    0x29 as ::core::ffi::c_int as xxh_u8,
    0xd4 as ::core::ffi::c_int as xxh_u8,
    0x68 as ::core::ffi::c_int as xxh_u8,
    0x9e as ::core::ffi::c_int as xxh_u8,
    0x2b as ::core::ffi::c_int as xxh_u8,
    0x16 as ::core::ffi::c_int as xxh_u8,
    0xbe as ::core::ffi::c_int as xxh_u8,
    0x58 as ::core::ffi::c_int as xxh_u8,
    0x7d as ::core::ffi::c_int as xxh_u8,
    0x47 as ::core::ffi::c_int as xxh_u8,
    0xa1 as ::core::ffi::c_int as xxh_u8,
    0xfc as ::core::ffi::c_int as xxh_u8,
    0x8f as ::core::ffi::c_int as xxh_u8,
    0xf8 as ::core::ffi::c_int as xxh_u8,
    0xb8 as ::core::ffi::c_int as xxh_u8,
    0xd1 as ::core::ffi::c_int as xxh_u8,
    0x7a as ::core::ffi::c_int as xxh_u8,
    0xd0 as ::core::ffi::c_int as xxh_u8,
    0x31 as ::core::ffi::c_int as xxh_u8,
    0xce as ::core::ffi::c_int as xxh_u8,
    0x45 as ::core::ffi::c_int as xxh_u8,
    0xcb as ::core::ffi::c_int as xxh_u8,
    0x3a as ::core::ffi::c_int as xxh_u8,
    0x8f as ::core::ffi::c_int as xxh_u8,
    0x95 as ::core::ffi::c_int as xxh_u8,
    0x16 as ::core::ffi::c_int as xxh_u8,
    0x4 as ::core::ffi::c_int as xxh_u8,
    0x28 as ::core::ffi::c_int as xxh_u8,
    0xaf as ::core::ffi::c_int as xxh_u8,
    0xd7 as ::core::ffi::c_int as xxh_u8,
    0xfb as ::core::ffi::c_int as xxh_u8,
    0xca as ::core::ffi::c_int as xxh_u8,
    0xbb as ::core::ffi::c_int as xxh_u8,
    0x4b as ::core::ffi::c_int as xxh_u8,
    0x40 as ::core::ffi::c_int as xxh_u8,
    0x7e as ::core::ffi::c_int as xxh_u8,
];
unsafe extern "C" fn XXH_mult64to128(
    mut lhs: xxh_u64,
    mut rhs: xxh_u64,
) -> XXH_NAMESPACEXXH128_hash_t {
    let product: __uint128_t = (lhs as __uint128_t).wrapping_mul(rhs as __uint128_t);
    let mut r128: XXH_NAMESPACEXXH128_hash_t = XXH_NAMESPACEXXH128_hash_t {
        low64: 0,
        high64: 0,
    };
    r128.low64 = product as xxh_u64 as XXH64_hash_t;
    r128.high64 = (product >> 64 as ::core::ffi::c_int) as xxh_u64 as XXH64_hash_t;
    return r128;
}
unsafe extern "C" fn XXH3_mul128_fold64(mut lhs: xxh_u64, mut rhs: xxh_u64) -> xxh_u64 {
    let mut product: XXH_NAMESPACEXXH128_hash_t = XXH_mult64to128(lhs, rhs);
    return product.low64 as xxh_u64 ^ product.high64 as xxh_u64;
}
#[inline(always)]
unsafe extern "C" fn XXH_xorshift64(mut v64: xxh_u64, mut shift: ::core::ffi::c_int) -> xxh_u64 {
    return v64 ^ v64 >> shift;
}
unsafe extern "C" fn XXH3_avalanche(mut h64: xxh_u64) -> XXH64_hash_t {
    h64 = XXH_xorshift64(h64, 37 as ::core::ffi::c_int);
    h64 = (h64 as ::core::ffi::c_ulonglong)
        .wrapping_mul(0x165667919e3779f9 as ::core::ffi::c_ulonglong) as xxh_u64
        as xxh_u64;
    h64 = XXH_xorshift64(h64, 32 as ::core::ffi::c_int);
    return h64 as XXH64_hash_t;
}
unsafe extern "C" fn XXH3_rrmxmx(mut h64: xxh_u64, mut len: xxh_u64) -> XXH64_hash_t {
    h64 = (h64 as ::core::ffi::c_ulong
        ^ (h64.rotate_left(49 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32)
            ^ h64.rotate_left(24 as ::core::ffi::c_int as ::core::ffi::c_ulong as u32)))
        as xxh_u64;
    h64 = (h64 as ::core::ffi::c_ulonglong)
        .wrapping_mul(0x9fb21c651e98df25 as ::core::ffi::c_ulonglong) as xxh_u64
        as xxh_u64;
    h64 ^= (h64 >> 35 as ::core::ffi::c_int).wrapping_add(len);
    h64 = (h64 as ::core::ffi::c_ulonglong)
        .wrapping_mul(0x9fb21c651e98df25 as ::core::ffi::c_ulonglong) as xxh_u64
        as xxh_u64;
    return XXH_xorshift64(h64, 28 as ::core::ffi::c_int) as XXH64_hash_t;
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_1to3_64b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut seed: XXH64_hash_t,
) -> XXH64_hash_t {
    let c1: xxh_u8 = *input.offset(0 as ::core::ffi::c_int as isize);
    let c2: xxh_u8 = *input.offset((len >> 1 as ::core::ffi::c_int) as isize);
    let c3: xxh_u8 = *input.offset(len.wrapping_sub(1 as size_t) as isize);
    let combined: xxh_u32 = (c1 as xxh_u32) << 16 as ::core::ffi::c_int
        | (c2 as xxh_u32) << 24 as ::core::ffi::c_int
        | (c3 as xxh_u32) << 0 as ::core::ffi::c_int
        | (len as xxh_u32) << 8 as ::core::ffi::c_int;
    let bitflip: xxh_u64 = ((XXH_readLE32(secret as *const ::core::ffi::c_void)
        ^ XXH_readLE32(
            secret.offset(4 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        )) as xxh_u64)
        .wrapping_add(seed as xxh_u64);
    let keyed: xxh_u64 = combined as xxh_u64 ^ bitflip;
    return XXH64_avalanche(keyed) as XXH64_hash_t;
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_4to8_64b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut seed: XXH64_hash_t,
) -> XXH64_hash_t {
    seed ^= ((XXH_swap32(seed as xxh_u32) as xxh_u64) << 32 as ::core::ffi::c_int) as XXH64_hash_t;
    let input1: xxh_u32 = XXH_readLE32(input as *const ::core::ffi::c_void) as xxh_u32;
    let input2: xxh_u32 = XXH_readLE32(
        input
            .offset(len as isize)
            .offset(-(4 as ::core::ffi::c_int as isize)) as *const ::core::ffi::c_void,
    ) as xxh_u32;
    let bitflip: xxh_u64 = (XXH_readLE64(
        secret.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    ) as xxh_u64
        ^ XXH_readLE64(
            secret.offset(16 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        ) as xxh_u64)
        .wrapping_sub(seed as xxh_u64);
    let input64: xxh_u64 =
        (input2 as xxh_u64).wrapping_add((input1 as xxh_u64) << 32 as ::core::ffi::c_int);
    let keyed: xxh_u64 = input64 ^ bitflip;
    return XXH3_rrmxmx(keyed, len as xxh_u64);
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_9to16_64b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut seed: XXH64_hash_t,
) -> XXH64_hash_t {
    let bitflip1: xxh_u64 = (XXH_readLE64(
        secret.offset(24 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    ) as xxh_u64
        ^ XXH_readLE64(
            secret.offset(32 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        ) as xxh_u64)
        .wrapping_add(seed as xxh_u64);
    let bitflip2: xxh_u64 = (XXH_readLE64(
        secret.offset(40 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    ) as xxh_u64
        ^ XXH_readLE64(
            secret.offset(48 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        ) as xxh_u64)
        .wrapping_sub(seed as xxh_u64);
    let input_lo: xxh_u64 = XXH_readLE64(input as *const ::core::ffi::c_void) as xxh_u64 ^ bitflip1;
    let input_hi: xxh_u64 = XXH_readLE64(
        input
            .offset(len as isize)
            .offset(-(8 as ::core::ffi::c_int as isize)) as *const ::core::ffi::c_void,
    ) as xxh_u64
        ^ bitflip2;
    let acc: xxh_u64 = (len as xxh_u64)
        .wrapping_add(XXH_swap64(input_lo) as xxh_u64)
        .wrapping_add(input_hi)
        .wrapping_add(XXH3_mul128_fold64(input_lo, input_hi) as xxh_u64);
    return XXH3_avalanche(acc);
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_0to16_64b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut seed: XXH64_hash_t,
) -> XXH64_hash_t {
    if (len > 8 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return XXH3_len_9to16_64b(input, len, secret, seed);
    }
    if (len >= 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return XXH3_len_4to8_64b(input, len, secret, seed);
    }
    if len != 0 {
        return XXH3_len_1to3_64b(input, len, secret, seed);
    }
    return XXH64_avalanche(
        seed as xxh_u64
            ^ (XXH_readLE64(
                secret.offset(56 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
            ) ^ XXH_readLE64(
                secret.offset(64 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
            )),
    ) as XXH64_hash_t;
}
#[inline(always)]
unsafe extern "C" fn XXH3_mix16B(
    mut input: *const xxh_u8,
    mut secret: *const xxh_u8,
    mut seed64: xxh_u64,
) -> xxh_u64 {
    let input_lo: xxh_u64 = XXH_readLE64(input as *const ::core::ffi::c_void) as xxh_u64;
    let input_hi: xxh_u64 =
        XXH_readLE64(input.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void)
            as xxh_u64;
    return XXH3_mul128_fold64(
        input_lo ^ XXH_readLE64(secret as *const ::core::ffi::c_void).wrapping_add(seed64),
        input_hi
            ^ XXH_readLE64(
                secret.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
            )
            .wrapping_sub(seed64),
    );
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_17to128_64b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut secretSize: size_t,
    mut seed: XXH64_hash_t,
) -> XXH64_hash_t {
    let mut acc: xxh_u64 = (len as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_1) as xxh_u64;
    if len > 32 as size_t {
        if len > 64 as size_t {
            if len > 96 as size_t {
                acc = acc.wrapping_add(XXH3_mix16B(
                    input.offset(48 as ::core::ffi::c_int as isize),
                    secret.offset(96 as ::core::ffi::c_int as isize),
                    seed as xxh_u64,
                ));
                acc = acc.wrapping_add(XXH3_mix16B(
                    input
                        .offset(len as isize)
                        .offset(-(64 as ::core::ffi::c_int as isize)),
                    secret.offset(112 as ::core::ffi::c_int as isize),
                    seed as xxh_u64,
                ));
            }
            acc = acc.wrapping_add(XXH3_mix16B(
                input.offset(32 as ::core::ffi::c_int as isize),
                secret.offset(64 as ::core::ffi::c_int as isize),
                seed as xxh_u64,
            ));
            acc = acc.wrapping_add(XXH3_mix16B(
                input
                    .offset(len as isize)
                    .offset(-(48 as ::core::ffi::c_int as isize)),
                secret.offset(80 as ::core::ffi::c_int as isize),
                seed as xxh_u64,
            ));
        }
        acc = acc.wrapping_add(XXH3_mix16B(
            input.offset(16 as ::core::ffi::c_int as isize),
            secret.offset(32 as ::core::ffi::c_int as isize),
            seed as xxh_u64,
        ));
        acc = acc.wrapping_add(XXH3_mix16B(
            input
                .offset(len as isize)
                .offset(-(32 as ::core::ffi::c_int as isize)),
            secret.offset(48 as ::core::ffi::c_int as isize),
            seed as xxh_u64,
        ));
    }
    acc = acc.wrapping_add(XXH3_mix16B(
        input.offset(0 as ::core::ffi::c_int as isize),
        secret.offset(0 as ::core::ffi::c_int as isize),
        seed as xxh_u64,
    ));
    acc = acc.wrapping_add(XXH3_mix16B(
        input
            .offset(len as isize)
            .offset(-(16 as ::core::ffi::c_int as isize)),
        secret.offset(16 as ::core::ffi::c_int as isize),
        seed as xxh_u64,
    ));
    return XXH3_avalanche(acc);
}
pub const XXH3_MIDSIZE_MAX: ::core::ffi::c_int = 240 as ::core::ffi::c_int;
#[inline(never)]
unsafe extern "C" fn XXH3_len_129to240_64b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut secretSize: size_t,
    mut seed: XXH64_hash_t,
) -> XXH64_hash_t {
    let mut acc: xxh_u64 = (len as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_1) as xxh_u64;
    let nbRounds: ::core::ffi::c_int = len as ::core::ffi::c_int / 16 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 8 as ::core::ffi::c_int {
        acc = acc.wrapping_add(XXH3_mix16B(
            input.offset((16 as ::core::ffi::c_int * i) as isize),
            secret.offset((16 as ::core::ffi::c_int * i) as isize),
            seed as xxh_u64,
        ));
        i += 1;
    }
    acc = XXH3_avalanche(acc) as xxh_u64;
    i = 8 as ::core::ffi::c_int;
    while i < nbRounds {
        acc = acc.wrapping_add(XXH3_mix16B(
            input.offset((16 as ::core::ffi::c_int * i) as isize),
            secret
                .offset((16 as ::core::ffi::c_int * (i - 8 as ::core::ffi::c_int)) as isize)
                .offset(XXH3_MIDSIZE_STARTOFFSET as isize),
            seed as xxh_u64,
        ));
        i += 1;
    }
    acc = acc.wrapping_add(XXH3_mix16B(
        input
            .offset(len as isize)
            .offset(-(16 as ::core::ffi::c_int as isize)),
        secret
            .offset(XXH3_SECRET_SIZE_MIN as isize)
            .offset(-(XXH3_MIDSIZE_LASTOFFSET as isize)),
        seed as xxh_u64,
    ));
    return XXH3_avalanche(acc);
}
pub const XXH3_MIDSIZE_STARTOFFSET: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XXH3_MIDSIZE_LASTOFFSET: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const XXH_STRIPE_LEN: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const XXH_SECRET_CONSUME_RATE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn XXH_writeLE64(mut dst: *mut ::core::ffi::c_void, mut v64: xxh_u64) {
    if XXH_CPU_LITTLE_ENDIAN == 0 {
        v64 = XXH_swap64(v64);
    }
    XXH_memcpy(
        dst,
        &raw mut v64 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<xxh_u64>() as size_t,
    );
}
#[inline(always)]
unsafe extern "C" fn XXH3_accumulate_512_sse2(
    mut acc: *mut ::core::ffi::c_void,
    mut input: *const ::core::ffi::c_void,
    mut secret: *const ::core::ffi::c_void,
) {
    let xacc: *mut __m128i = acc as *mut __m128i;
    let xinput: *const __m128i = input as *const __m128i;
    let xsecret: *const __m128i = secret as *const __m128i;
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (XXH_STRIPE_LEN as usize).wrapping_div(::core::mem::size_of::<__m128i>() as usize) {
        let data_vec: __m128i = _mm_loadu_si128(xinput.offset(i as isize)) as __m128i;
        let key_vec: __m128i = _mm_loadu_si128(xsecret.offset(i as isize)) as __m128i;
        let data_key: __m128i = _mm_xor_si128(data_vec, key_vec) as __m128i;
        let data_key_lo: __m128i = _mm_shuffle_epi32(
            data_key,
            (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (0 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | 1 as ::core::ffi::c_int,
        );
        let product: __m128i = _mm_mul_epu32(data_key, data_key_lo) as __m128i;
        let data_swap: __m128i = _mm_shuffle_epi32(
            data_vec,
            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (3 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | 2 as ::core::ffi::c_int,
        );
        let sum: __m128i = _mm_add_epi64(*xacc.offset(i as isize), data_swap) as __m128i;
        *xacc.offset(i as isize) = _mm_add_epi64(product, sum);
        i = i.wrapping_add(1);
    }
}
#[inline(always)]
unsafe extern "C" fn XXH3_scrambleAcc_sse2(
    mut acc: *mut ::core::ffi::c_void,
    mut secret: *const ::core::ffi::c_void,
) {
    let xacc: *mut __m128i = acc as *mut __m128i;
    let xsecret: *const __m128i = secret as *const __m128i;
    let prime32: __m128i = _mm_set1_epi32(XXH_PRIME32_1 as ::core::ffi::c_int) as __m128i;
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (XXH_STRIPE_LEN as usize).wrapping_div(::core::mem::size_of::<__m128i>() as usize) {
        let acc_vec: __m128i = *xacc.offset(i as isize);
        let shifted: __m128i = _mm_srli_epi64(acc_vec, 47 as ::core::ffi::c_int) as __m128i;
        let data_vec: __m128i = _mm_xor_si128(acc_vec, shifted) as __m128i;
        let key_vec: __m128i = _mm_loadu_si128(xsecret.offset(i as isize)) as __m128i;
        let data_key: __m128i = _mm_xor_si128(data_vec, key_vec) as __m128i;
        let data_key_hi: __m128i = _mm_shuffle_epi32(
            data_key,
            (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                | (3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (0 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | 1 as ::core::ffi::c_int,
        );
        let prod_lo: __m128i = _mm_mul_epu32(data_key, prime32) as __m128i;
        let prod_hi: __m128i = _mm_mul_epu32(data_key_hi, prime32) as __m128i;
        *xacc.offset(i as isize) =
            _mm_add_epi64(prod_lo, _mm_slli_epi64(prod_hi, 32 as ::core::ffi::c_int));
        i = i.wrapping_add(1);
    }
}
#[inline(always)]
unsafe extern "C" fn XXH3_initCustomSecret_sse2(
    mut customSecret: *mut ::core::ffi::c_void,
    mut seed64: xxh_u64,
) {
    Some(XXH_writeLE64 as unsafe extern "C" fn(*mut ::core::ffi::c_void, xxh_u64) -> ());
    let nbRounds: ::core::ffi::c_int = (XXH_SECRET_DEFAULT_SIZE as usize)
        .wrapping_div(::core::mem::size_of::<__m128i>() as usize)
        as ::core::ffi::c_int;
    let seed: __m128i = _mm_set_epi64x(
        (0 as xxh_u64).wrapping_sub(seed64) as xxh_i64 as ::core::ffi::c_longlong,
        seed64 as xxh_i64 as ::core::ffi::c_longlong,
    ) as __m128i;
    let mut i: ::core::ffi::c_int = 0;
    let src16: *const ::core::ffi::c_void =
        &raw const XXH3_kSecret as *const xxh_u8 as *const ::core::ffi::c_void;
    let mut dst16: *mut __m128i = customSecret as *mut __m128i;
    dst16 = ::core::hint::black_box(dst16);
    i = 0 as ::core::ffi::c_int;
    while i < nbRounds {
        // Round 21: unaligned accesses. C relies on XXH_ALIGN(64) on
        // XXH3_kSecret and on XXH3_state_t's customSecret, but c2rust
        // dropped those attributes: the Rust static sits at 0x...18
        // (8 mod 16) and the state struct is only 8-aligned, so the
        // aligned _mm_load_si128 / MOVAPS store segfaulted on every
        // seeded xxh3/xxh128 init (xxhash_seed). loadu/storeu are
        // behavior-identical here.
        _mm_storeu_si128(
            dst16.offset(i as isize),
            _mm_add_epi64(
                _mm_loadu_si128((src16 as *const __m128i).offset(i as isize)),
                seed,
            ),
        );
        i += 1;
    }
}
#[inline(always)]
unsafe extern "C" fn XXH3_accumulate(
    mut acc: *mut xxh_u64,
    mut input: *const xxh_u8,
    mut secret: *const xxh_u8,
    mut nbStripes: size_t,
    mut f_acc512: XXH3_f_accumulate_512,
) {
    let mut n: size_t = 0;
    n = 0 as size_t;
    while n < nbStripes {
        let in_0: *const xxh_u8 = input.offset(n.wrapping_mul(XXH_STRIPE_LEN as size_t) as isize);
        f_acc512.expect("non-null function pointer")(
            acc as *mut ::core::ffi::c_void,
            in_0 as *const ::core::ffi::c_void,
            secret.offset(n.wrapping_mul(XXH_SECRET_CONSUME_RATE as size_t) as isize)
                as *const ::core::ffi::c_void,
        );
        n = n.wrapping_add(1);
    }
}
#[inline(always)]
unsafe extern "C" fn XXH3_hashLong_internal_loop(
    mut acc: *mut xxh_u64,
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut secretSize: size_t,
    mut f_acc512: XXH3_f_accumulate_512,
    mut f_scramble: XXH3_f_scrambleAcc,
) {
    let nbStripesPerBlock: size_t = secretSize
        .wrapping_sub(XXH_STRIPE_LEN as size_t)
        .wrapping_div(XXH_SECRET_CONSUME_RATE as size_t);
    let block_len: size_t = (XXH_STRIPE_LEN as size_t).wrapping_mul(nbStripesPerBlock);
    let nb_blocks: size_t = len.wrapping_sub(1 as size_t).wrapping_div(block_len);
    let mut n: size_t = 0;
    n = 0 as size_t;
    while n < nb_blocks {
        XXH3_accumulate(
            acc,
            input.offset(n.wrapping_mul(block_len) as isize),
            secret,
            nbStripesPerBlock,
            f_acc512,
        );
        f_scramble.expect("non-null function pointer")(
            acc as *mut ::core::ffi::c_void,
            secret
                .offset(secretSize as isize)
                .offset(-(XXH_STRIPE_LEN as isize)) as *const ::core::ffi::c_void,
        );
        n = n.wrapping_add(1);
    }
    let nbStripes: size_t = len
        .wrapping_sub(1 as size_t)
        .wrapping_sub(block_len.wrapping_mul(nb_blocks))
        .wrapping_div(XXH_STRIPE_LEN as size_t);
    XXH3_accumulate(
        acc,
        input.offset(nb_blocks.wrapping_mul(block_len) as isize),
        secret,
        nbStripes,
        f_acc512,
    );
    let p: *const xxh_u8 = input
        .offset(len as isize)
        .offset(-(XXH_STRIPE_LEN as isize));
    f_acc512.expect("non-null function pointer")(
        acc as *mut ::core::ffi::c_void,
        p as *const ::core::ffi::c_void,
        secret
            .offset(secretSize as isize)
            .offset(-(XXH_STRIPE_LEN as isize))
            .offset(-(XXH_SECRET_LASTACC_START as isize)) as *const ::core::ffi::c_void,
    );
}
pub const XXH_SECRET_LASTACC_START: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn XXH3_mix2Accs(mut acc: *const xxh_u64, mut secret: *const xxh_u8) -> xxh_u64 {
    return XXH3_mul128_fold64(
        *acc.offset(0 as ::core::ffi::c_int as isize)
            ^ XXH_readLE64(secret as *const ::core::ffi::c_void),
        *acc.offset(1 as ::core::ffi::c_int as isize)
            ^ XXH_readLE64(
                secret.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
            ),
    );
}
unsafe extern "C" fn XXH3_mergeAccs(
    mut acc: *const xxh_u64,
    mut secret: *const xxh_u8,
    mut start: xxh_u64,
) -> XXH64_hash_t {
    let mut result64: xxh_u64 = start;
    let mut i: size_t = 0 as size_t;
    i = 0 as size_t;
    while i < 4 as size_t {
        result64 = result64.wrapping_add(XXH3_mix2Accs(
            acc.offset((2 as size_t).wrapping_mul(i) as isize),
            secret.offset((16 as size_t).wrapping_mul(i) as isize),
        ));
        i = i.wrapping_add(1);
    }
    return XXH3_avalanche(result64);
}
#[inline(always)]
unsafe extern "C" fn XXH3_hashLong_64b_internal(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretSize: size_t,
    mut f_acc512: XXH3_f_accumulate_512,
    mut f_scramble: XXH3_f_scrambleAcc,
) -> XXH64_hash_t {
    let mut acc: [xxh_u64; 8] = [
        XXH_PRIME32_3 as xxh_u64,
        XXH_PRIME64_1 as xxh_u64,
        XXH_PRIME64_2 as xxh_u64,
        XXH_PRIME64_3 as xxh_u64,
        XXH_PRIME64_4 as xxh_u64,
        XXH_PRIME32_2 as xxh_u64,
        XXH_PRIME64_5 as xxh_u64,
        XXH_PRIME32_1 as xxh_u64,
    ];
    XXH3_hashLong_internal_loop(
        &raw mut acc as *mut xxh_u64,
        input as *const xxh_u8,
        len,
        secret as *const xxh_u8,
        secretSize,
        f_acc512,
        f_scramble,
    );
    return XXH3_mergeAccs(
        &raw mut acc as *mut xxh_u64,
        (secret as *const xxh_u8).offset(XXH_SECRET_MERGEACCS_START as isize),
        (len as xxh_u64 as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_1) as xxh_u64,
    );
}
pub const XXH_SECRET_MERGEACCS_START: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn XXH3_hashLong_64b_withSecret(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed64: XXH64_hash_t,
    mut secret: *const xxh_u8,
    mut secretLen: size_t,
) -> XXH64_hash_t {
    return XXH3_hashLong_64b_internal(
        input,
        len,
        secret as *const ::core::ffi::c_void,
        secretLen,
        Some(
            XXH3_accumulate_512_sse2
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> (),
        ),
        Some(
            XXH3_scrambleAcc_sse2
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
        ),
    );
}
#[inline(always)]
unsafe extern "C" fn XXH3_hashLong_64b_withSeed_internal(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed: XXH64_hash_t,
    mut f_acc512: XXH3_f_accumulate_512,
    mut f_scramble: XXH3_f_scrambleAcc,
    mut f_initSec: XXH3_f_initCustomSecret,
) -> XXH64_hash_t {
    if seed == 0 as XXH64_hash_t {
        return XXH3_hashLong_64b_internal(
            input,
            len,
            &raw const XXH3_kSecret as *const xxh_u8 as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[xxh_u8; 192]>() as size_t,
            f_acc512,
            f_scramble,
        );
    }
    let mut secret: [xxh_u8; 192] = [0; 192];
    f_initSec.expect("non-null function pointer")(
        &raw mut secret as *mut xxh_u8 as *mut ::core::ffi::c_void,
        seed as xxh_u64,
    );
    return XXH3_hashLong_64b_internal(
        input,
        len,
        &raw mut secret as *mut xxh_u8 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[xxh_u8; 192]>() as size_t,
        f_acc512,
        f_scramble,
    );
}
#[inline(never)]
unsafe extern "C" fn XXH3_hashLong_64b_withSeed(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed: XXH64_hash_t,
    mut secret: *const xxh_u8,
    mut secretLen: size_t,
) -> XXH64_hash_t {
    return XXH3_hashLong_64b_withSeed_internal(
        input,
        len,
        seed,
        Some(
            XXH3_accumulate_512_sse2
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> (),
        ),
        Some(
            XXH3_scrambleAcc_sse2
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
        ),
        Some(
            XXH3_initCustomSecret_sse2
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, xxh_u64) -> (),
        ),
    );
}
#[inline(always)]
unsafe extern "C" fn XXH3_64bits_internal(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed64: XXH64_hash_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretLen: size_t,
    mut f_hashLong: XXH3_hashLong64_f,
) -> XXH64_hash_t {
    if len <= 16 as size_t {
        return XXH3_len_0to16_64b(input as *const xxh_u8, len, secret as *const xxh_u8, seed64);
    }
    if len <= 128 as size_t {
        return XXH3_len_17to128_64b(
            input as *const xxh_u8,
            len,
            secret as *const xxh_u8,
            secretLen,
            seed64,
        );
    }
    if len <= XXH3_MIDSIZE_MAX as size_t {
        return XXH3_len_129to240_64b(
            input as *const xxh_u8,
            len,
            secret as *const xxh_u8,
            secretLen,
            seed64,
        );
    }
    return f_hashLong.expect("non-null function pointer")(
        input,
        len,
        seed64,
        secret as *const xxh_u8,
        secretLen,
    );
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_64bits_withSecret(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretSize: size_t,
) -> XXH64_hash_t {
    return XXH3_64bits_internal(
        input,
        len,
        0 as XXH64_hash_t,
        secret,
        secretSize,
        Some(
            XXH3_hashLong_64b_withSecret
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    size_t,
                    XXH64_hash_t,
                    *const xxh_u8,
                    size_t,
                ) -> XXH64_hash_t,
        ),
    );
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_64bits_withSeed(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed: XXH64_hash_t,
) -> XXH64_hash_t {
    return XXH3_64bits_internal(
        input,
        len,
        seed,
        &raw const XXH3_kSecret as *const xxh_u8 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[xxh_u8; 192]>() as size_t,
        Some(
            XXH3_hashLong_64b_withSeed
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    size_t,
                    XXH64_hash_t,
                    *const xxh_u8,
                    size_t,
                ) -> XXH64_hash_t,
        ),
    );
}
unsafe extern "C" fn XXH3_reset_internal(
    mut statePtr: *mut XXH_NAMESPACEXXH3_state_t,
    mut seed: XXH64_hash_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretSize: size_t,
) {
    let initStart: size_t = 512 as size_t;
    let initLength: size_t = (536 as size_t).wrapping_sub(initStart);
    memset(
        (statePtr as *mut ::core::ffi::c_char).offset(initStart as isize)
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        initLength,
    );
    (*statePtr).acc[0 as ::core::ffi::c_int as usize] = XXH_PRIME32_3 as XXH64_hash_t;
    (*statePtr).acc[1 as ::core::ffi::c_int as usize] = XXH_PRIME64_1 as XXH64_hash_t;
    (*statePtr).acc[2 as ::core::ffi::c_int as usize] = XXH_PRIME64_2 as XXH64_hash_t;
    (*statePtr).acc[3 as ::core::ffi::c_int as usize] = XXH_PRIME64_3 as XXH64_hash_t;
    (*statePtr).acc[4 as ::core::ffi::c_int as usize] = XXH_PRIME64_4 as XXH64_hash_t;
    (*statePtr).acc[5 as ::core::ffi::c_int as usize] = XXH_PRIME32_2 as XXH64_hash_t;
    (*statePtr).acc[6 as ::core::ffi::c_int as usize] = XXH_PRIME64_5 as XXH64_hash_t;
    (*statePtr).acc[7 as ::core::ffi::c_int as usize] = XXH_PRIME32_1 as XXH64_hash_t;
    (*statePtr).seed = seed;
    (*statePtr).useSeed = (seed != 0 as XXH64_hash_t) as ::core::ffi::c_int as XXH32_hash_t;
    (*statePtr).extSecret = secret as *const ::core::ffi::c_uchar;
    (*statePtr).secretLimit = secretSize.wrapping_sub(XXH_STRIPE_LEN as size_t);
    (*statePtr).nbStripesPerBlock = (*statePtr)
        .secretLimit
        .wrapping_div(XXH_SECRET_CONSUME_RATE as size_t);
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_64bits_reset(
    mut statePtr: *mut XXH_NAMESPACEXXH3_state_t,
) -> XXH_NAMESPACEXXH_errorcode {
    if statePtr.is_null() {
        return XXH_NAMESPACEXXH_ERROR;
    }
    XXH3_reset_internal(
        statePtr,
        0 as XXH64_hash_t,
        &raw const XXH3_kSecret as *const xxh_u8 as *const ::core::ffi::c_void,
        XXH_SECRET_DEFAULT_SIZE as size_t,
    );
    return XXH_NAMESPACEXXH_OK;
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_64bits_reset_withSecret(
    mut statePtr: *mut XXH_NAMESPACEXXH3_state_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretSize: size_t,
) -> XXH_NAMESPACEXXH_errorcode {
    if statePtr.is_null() {
        return XXH_NAMESPACEXXH_ERROR;
    }
    XXH3_reset_internal(statePtr, 0 as XXH64_hash_t, secret, secretSize);
    if secret.is_null() {
        return XXH_NAMESPACEXXH_ERROR;
    }
    if secretSize < XXH3_SECRET_SIZE_MIN as size_t {
        return XXH_NAMESPACEXXH_ERROR;
    }
    return XXH_NAMESPACEXXH_OK;
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_64bits_reset_withSeed(
    mut statePtr: *mut XXH_NAMESPACEXXH3_state_t,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH_errorcode {
    if statePtr.is_null() {
        return XXH_NAMESPACEXXH_ERROR;
    }
    if seed == 0 as XXH64_hash_t {
        return XXH_INLINE_XXH3_64bits_reset(statePtr);
    }
    if seed != (*statePtr).seed || !(*statePtr).extSecret.is_null() {
        XXH3_initCustomSecret_sse2(
            &raw mut (*statePtr).customSecret as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            seed as xxh_u64,
        );
    }
    XXH3_reset_internal(
        statePtr,
        seed,
        ::core::ptr::null::<::core::ffi::c_void>(),
        XXH_SECRET_DEFAULT_SIZE as size_t,
    );
    return XXH_NAMESPACEXXH_OK;
}
#[inline(always)]
unsafe extern "C" fn XXH3_consumeStripes(
    mut acc: *mut xxh_u64,
    mut nbStripesSoFarPtr: *mut size_t,
    mut nbStripesPerBlock: size_t,
    mut input: *const xxh_u8,
    mut nbStripes: size_t,
    mut secret: *const xxh_u8,
    mut secretLimit: size_t,
    mut f_acc512: XXH3_f_accumulate_512,
    mut f_scramble: XXH3_f_scrambleAcc,
) {
    if nbStripesPerBlock.wrapping_sub(*nbStripesSoFarPtr) <= nbStripes {
        let nbStripesToEndofBlock: size_t = nbStripesPerBlock.wrapping_sub(*nbStripesSoFarPtr);
        let nbStripesAfterBlock: size_t = nbStripes.wrapping_sub(nbStripesToEndofBlock);
        XXH3_accumulate(
            acc,
            input,
            secret.offset(
                (*nbStripesSoFarPtr.offset(0 as ::core::ffi::c_int as isize))
                    .wrapping_mul(XXH_SECRET_CONSUME_RATE as size_t) as isize,
            ),
            nbStripesToEndofBlock,
            f_acc512,
        );
        f_scramble.expect("non-null function pointer")(
            acc as *mut ::core::ffi::c_void,
            secret.offset(secretLimit as isize) as *const ::core::ffi::c_void,
        );
        XXH3_accumulate(
            acc,
            input.offset(nbStripesToEndofBlock.wrapping_mul(XXH_STRIPE_LEN as size_t) as isize),
            secret,
            nbStripesAfterBlock,
            f_acc512,
        );
        *nbStripesSoFarPtr = nbStripesAfterBlock;
    } else {
        XXH3_accumulate(
            acc,
            input,
            secret.offset(
                (*nbStripesSoFarPtr.offset(0 as ::core::ffi::c_int as isize))
                    .wrapping_mul(XXH_SECRET_CONSUME_RATE as size_t) as isize,
            ),
            nbStripes,
            f_acc512,
        );
        *nbStripesSoFarPtr = (*nbStripesSoFarPtr).wrapping_add(nbStripes);
    };
}
#[inline(always)]
unsafe extern "C" fn XXH3_update(
    state: *mut XXH_NAMESPACEXXH3_state_t,
    mut input: *const xxh_u8,
    mut len: size_t,
    mut f_acc512: XXH3_f_accumulate_512,
    mut f_scramble: XXH3_f_scrambleAcc,
) -> XXH_NAMESPACEXXH_errorcode {
    if input.is_null() {
        return XXH_NAMESPACEXXH_OK;
    }
    let bEnd: *const xxh_u8 = input.offset(len as isize);
    let secret: *const ::core::ffi::c_uchar = if (*state).extSecret.is_null() {
        &raw mut (*state).customSecret as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_uchar
    } else {
        (*state).extSecret
    };
    let acc: *mut xxh_u64 = &raw mut (*state).acc as *mut xxh_u64;
    (*state).totalLen = ((*state).totalLen as ::core::ffi::c_ulong)
        .wrapping_add(len as ::core::ffi::c_ulong) as XXH64_hash_t
        as XXH64_hash_t;
    if ((*state).bufferedSize as size_t).wrapping_add(len) <= XXH3_INTERNALBUFFER_SIZE as size_t {
        XXH_memcpy(
            (&raw mut (*state).buffer as *mut ::core::ffi::c_uchar)
                .offset((*state).bufferedSize as isize) as *mut ::core::ffi::c_void,
            input as *const ::core::ffi::c_void,
            len,
        );
        (*state).bufferedSize = (*state).bufferedSize.wrapping_add(len as XXH32_hash_t);
        return XXH_NAMESPACEXXH_OK;
    }
    if (*state).bufferedSize != 0 {
        let loadSize: size_t = (XXH3_INTERNALBUFFER_SIZE as XXH32_hash_t)
            .wrapping_sub((*state).bufferedSize) as size_t;
        XXH_memcpy(
            (&raw mut (*state).buffer as *mut ::core::ffi::c_uchar)
                .offset((*state).bufferedSize as isize) as *mut ::core::ffi::c_void,
            input as *const ::core::ffi::c_void,
            loadSize,
        );
        input = input.offset(loadSize as isize);
        XXH3_consumeStripes(
            acc,
            &raw mut (*state).nbStripesSoFar,
            (*state).nbStripesPerBlock,
            &raw mut (*state).buffer as *mut ::core::ffi::c_uchar,
            XXH3_INTERNALBUFFER_STRIPES as size_t,
            secret as *const xxh_u8,
            (*state).secretLimit,
            f_acc512,
            f_scramble,
        );
        (*state).bufferedSize = 0 as XXH32_hash_t;
    }
    if bEnd.offset_from(input) as ::core::ffi::c_long as size_t
        > (*state)
            .nbStripesPerBlock
            .wrapping_mul(XXH_STRIPE_LEN as size_t)
    {
        let mut nbStripes: size_t = (bEnd
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(input) as ::core::ffi::c_long
            as size_t)
            .wrapping_div(XXH_STRIPE_LEN as size_t);
        let nbStripesToEnd: size_t = (*state)
            .nbStripesPerBlock
            .wrapping_sub((*state).nbStripesSoFar);
        XXH3_accumulate(
            acc,
            input,
            secret.offset(
                (*state)
                    .nbStripesSoFar
                    .wrapping_mul(XXH_SECRET_CONSUME_RATE as size_t) as isize,
            ),
            nbStripesToEnd,
            f_acc512,
        );
        f_scramble.expect("non-null function pointer")(
            acc as *mut ::core::ffi::c_void,
            secret.offset((*state).secretLimit as isize) as *const ::core::ffi::c_void,
        );
        (*state).nbStripesSoFar = 0 as size_t;
        input = input.offset(nbStripesToEnd.wrapping_mul(XXH_STRIPE_LEN as size_t) as isize);
        nbStripes = nbStripes.wrapping_sub(nbStripesToEnd);
        while nbStripes >= (*state).nbStripesPerBlock {
            XXH3_accumulate(
                acc,
                input,
                secret as *const xxh_u8,
                (*state).nbStripesPerBlock,
                f_acc512,
            );
            f_scramble.expect("non-null function pointer")(
                acc as *mut ::core::ffi::c_void,
                secret.offset((*state).secretLimit as isize) as *const ::core::ffi::c_void,
            );
            input = input.offset(
                (*state)
                    .nbStripesPerBlock
                    .wrapping_mul(XXH_STRIPE_LEN as size_t) as isize,
            );
            nbStripes = nbStripes.wrapping_sub((*state).nbStripesPerBlock);
        }
        XXH3_accumulate(acc, input, secret as *const xxh_u8, nbStripes, f_acc512);
        input = input.offset(nbStripes.wrapping_mul(XXH_STRIPE_LEN as size_t) as isize);
        (*state).nbStripesSoFar = nbStripes;
        XXH_memcpy(
            (&raw mut (*state).buffer as *mut ::core::ffi::c_uchar)
                .offset(::core::mem::size_of::<[::core::ffi::c_uchar; 256]>() as usize as isize)
                .offset(-(XXH_STRIPE_LEN as isize)) as *mut ::core::ffi::c_void,
            input.offset(-(XXH_STRIPE_LEN as isize)) as *const ::core::ffi::c_void,
            XXH_STRIPE_LEN as size_t,
        );
    } else if bEnd.offset_from(input) as ::core::ffi::c_long
        > XXH3_INTERNALBUFFER_SIZE as ::core::ffi::c_long
    {
        let limit: *const xxh_u8 = bEnd.offset(-(XXH3_INTERNALBUFFER_SIZE as isize));
        loop {
            XXH3_consumeStripes(
                acc,
                &raw mut (*state).nbStripesSoFar,
                (*state).nbStripesPerBlock,
                input,
                XXH3_INTERNALBUFFER_STRIPES as size_t,
                secret as *const xxh_u8,
                (*state).secretLimit,
                f_acc512,
                f_scramble,
            );
            input = input.offset(XXH3_INTERNALBUFFER_SIZE as isize);
            if !(input < limit) {
                break;
            }
        }
        XXH_memcpy(
            (&raw mut (*state).buffer as *mut ::core::ffi::c_uchar)
                .offset(::core::mem::size_of::<[::core::ffi::c_uchar; 256]>() as usize as isize)
                .offset(-(XXH_STRIPE_LEN as isize)) as *mut ::core::ffi::c_void,
            input.offset(-(XXH_STRIPE_LEN as isize)) as *const ::core::ffi::c_void,
            XXH_STRIPE_LEN as size_t,
        );
    }
    XXH_memcpy(
        &raw mut (*state).buffer as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        input as *const ::core::ffi::c_void,
        bEnd.offset_from(input) as ::core::ffi::c_long as size_t,
    );
    (*state).bufferedSize = bEnd.offset_from(input) as ::core::ffi::c_long as XXH32_hash_t;
    return XXH_NAMESPACEXXH_OK;
}
pub const XXH3_INTERNALBUFFER_STRIPES: ::core::ffi::c_int =
    XXH3_INTERNALBUFFER_SIZE / XXH_STRIPE_LEN;
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_64bits_update(
    mut state: *mut XXH_NAMESPACEXXH3_state_t,
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
) -> XXH_NAMESPACEXXH_errorcode {
    return XXH3_update(
        state,
        input as *const xxh_u8,
        len,
        Some(
            XXH3_accumulate_512_sse2
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> (),
        ),
        Some(
            XXH3_scrambleAcc_sse2
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
        ),
    );
}
#[inline(always)]
unsafe extern "C" fn XXH3_digest_long(
    mut acc: *mut XXH64_hash_t,
    mut state: *const XXH_NAMESPACEXXH3_state_t,
    mut secret: *const ::core::ffi::c_uchar,
) {
    XXH_memcpy(
        acc as *mut ::core::ffi::c_void,
        &raw const (*state).acc as *const XXH64_hash_t as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[XXH64_hash_t; 8]>() as size_t,
    );
    if (*state).bufferedSize >= XXH_STRIPE_LEN as XXH32_hash_t {
        let nbStripes: size_t = (*state)
            .bufferedSize
            .wrapping_sub(1 as XXH32_hash_t)
            .wrapping_div(XXH_STRIPE_LEN as XXH32_hash_t) as size_t;
        let mut nbStripesSoFar: size_t = (*state).nbStripesSoFar;
        XXH3_consumeStripes(
            acc as *mut xxh_u64,
            &raw mut nbStripesSoFar,
            (*state).nbStripesPerBlock,
            &raw const (*state).buffer as *const xxh_u8,
            nbStripes,
            secret as *const xxh_u8,
            (*state).secretLimit,
            Some(
                XXH3_accumulate_512_sse2
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> (),
            ),
            Some(
                XXH3_scrambleAcc_sse2
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> (),
            ),
        );
        XXH3_accumulate_512_sse2(
            acc as *mut ::core::ffi::c_void,
            (&raw const (*state).buffer as *const ::core::ffi::c_uchar)
                .offset((*state).bufferedSize as isize)
                .offset(-(XXH_STRIPE_LEN as isize)) as *const ::core::ffi::c_void,
            secret
                .offset((*state).secretLimit as isize)
                .offset(-(XXH_SECRET_LASTACC_START as isize))
                as *const ::core::ffi::c_void,
        );
    } else {
        let mut lastStripe: [xxh_u8; 64] = [0; 64];
        let catchupSize: size_t =
            (XXH_STRIPE_LEN as XXH32_hash_t).wrapping_sub((*state).bufferedSize) as size_t;
        XXH_memcpy(
            &raw mut lastStripe as *mut xxh_u8 as *mut ::core::ffi::c_void,
            (&raw const (*state).buffer as *const ::core::ffi::c_uchar)
                .offset(::core::mem::size_of::<[::core::ffi::c_uchar; 256]>() as usize as isize)
                .offset(-(catchupSize as isize)) as *const ::core::ffi::c_void,
            catchupSize,
        );
        XXH_memcpy(
            (&raw mut lastStripe as *mut xxh_u8).offset(catchupSize as isize)
                as *mut ::core::ffi::c_void,
            &raw const (*state).buffer as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            (*state).bufferedSize as size_t,
        );
        XXH3_accumulate_512_sse2(
            acc as *mut ::core::ffi::c_void,
            &raw mut lastStripe as *mut xxh_u8 as *const ::core::ffi::c_void,
            secret
                .offset((*state).secretLimit as isize)
                .offset(-(XXH_SECRET_LASTACC_START as isize))
                as *const ::core::ffi::c_void,
        );
    };
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_64bits_digest(
    mut state: *const XXH_NAMESPACEXXH3_state_t,
) -> XXH64_hash_t {
    let secret: *const ::core::ffi::c_uchar = if (*state).extSecret.is_null() {
        &raw const (*state).customSecret as *const ::core::ffi::c_uchar
    } else {
        (*state).extSecret
    };
    if (*state).totalLen > XXH3_MIDSIZE_MAX as XXH64_hash_t {
        let mut acc: [XXH64_hash_t; 8] = [0; 8];
        XXH3_digest_long(&raw mut acc as *mut XXH64_hash_t, state, secret);
        return XXH3_mergeAccs(
            &raw mut acc as *mut XXH64_hash_t,
            secret.offset(XXH_SECRET_MERGEACCS_START as isize),
            ((*state).totalLen as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_1) as xxh_u64,
        );
    }
    if (*state).useSeed != 0 {
        return XXH_INLINE_XXH3_64bits_withSeed(
            &raw const (*state).buffer as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            (*state).totalLen as size_t,
            (*state).seed,
        );
    }
    return XXH_INLINE_XXH3_64bits_withSecret(
        &raw const (*state).buffer as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        (*state).totalLen as size_t,
        secret as *const ::core::ffi::c_void,
        (*state).secretLimit.wrapping_add(XXH_STRIPE_LEN as size_t),
    );
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_1to3_128b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    let c1: xxh_u8 = *input.offset(0 as ::core::ffi::c_int as isize);
    let c2: xxh_u8 = *input.offset((len >> 1 as ::core::ffi::c_int) as isize);
    let c3: xxh_u8 = *input.offset(len.wrapping_sub(1 as size_t) as isize);
    let combinedl: xxh_u32 = (c1 as xxh_u32) << 16 as ::core::ffi::c_int
        | (c2 as xxh_u32) << 24 as ::core::ffi::c_int
        | (c3 as xxh_u32) << 0 as ::core::ffi::c_int
        | (len as xxh_u32) << 8 as ::core::ffi::c_int;
    let combinedh: xxh_u32 =
        XXH_swap32(combinedl).rotate_left(13 as ::core::ffi::c_int as ::core::ffi::c_uint as u32);
    let bitflipl: xxh_u64 = ((XXH_readLE32(secret as *const ::core::ffi::c_void)
        ^ XXH_readLE32(
            secret.offset(4 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        )) as xxh_u64)
        .wrapping_add(seed as xxh_u64);
    let bitfliph: xxh_u64 = ((XXH_readLE32(
        secret.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    ) ^ XXH_readLE32(
        secret.offset(12 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    )) as xxh_u64)
        .wrapping_sub(seed as xxh_u64);
    let keyed_lo: xxh_u64 = combinedl as xxh_u64 ^ bitflipl;
    let keyed_hi: xxh_u64 = combinedh as xxh_u64 ^ bitfliph;
    let mut h128: XXH_NAMESPACEXXH128_hash_t = XXH_NAMESPACEXXH128_hash_t {
        low64: 0,
        high64: 0,
    };
    h128.low64 = XXH64_avalanche(keyed_lo) as XXH64_hash_t;
    h128.high64 = XXH64_avalanche(keyed_hi) as XXH64_hash_t;
    return h128;
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_4to8_128b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    seed ^= ((XXH_swap32(seed as xxh_u32) as xxh_u64) << 32 as ::core::ffi::c_int) as XXH64_hash_t;
    let input_lo: xxh_u32 = XXH_readLE32(input as *const ::core::ffi::c_void) as xxh_u32;
    let input_hi: xxh_u32 = XXH_readLE32(
        input
            .offset(len as isize)
            .offset(-(4 as ::core::ffi::c_int as isize)) as *const ::core::ffi::c_void,
    ) as xxh_u32;
    let input_64: xxh_u64 =
        (input_lo as xxh_u64).wrapping_add((input_hi as xxh_u64) << 32 as ::core::ffi::c_int);
    let bitflip: xxh_u64 = (XXH_readLE64(
        secret.offset(16 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    ) as xxh_u64
        ^ XXH_readLE64(
            secret.offset(24 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        ) as xxh_u64)
        .wrapping_add(seed as xxh_u64);
    let keyed: xxh_u64 = input_64 ^ bitflip;
    let mut m128: XXH_NAMESPACEXXH128_hash_t = XXH_mult64to128(
        keyed,
        XXH_PRIME64_1.wrapping_add((len << 2 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong)
            as xxh_u64,
    );
    m128.high64 = m128
        .high64
        .wrapping_add(m128.low64 << 1 as ::core::ffi::c_int);
    m128.low64 ^= m128.high64 >> 3 as ::core::ffi::c_int;
    m128.low64 = XXH_xorshift64(m128.low64 as xxh_u64, 35 as ::core::ffi::c_int) as XXH64_hash_t;
    m128.low64 = (m128.low64 as ::core::ffi::c_ulonglong)
        .wrapping_mul(0x9fb21c651e98df25 as ::core::ffi::c_ulonglong)
        as XXH64_hash_t as XXH64_hash_t;
    m128.low64 = XXH_xorshift64(m128.low64 as xxh_u64, 28 as ::core::ffi::c_int) as XXH64_hash_t;
    m128.high64 = XXH3_avalanche(m128.high64 as xxh_u64);
    return m128;
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_9to16_128b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    let bitflipl: xxh_u64 = (XXH_readLE64(
        secret.offset(32 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    ) as xxh_u64
        ^ XXH_readLE64(
            secret.offset(40 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        ) as xxh_u64)
        .wrapping_sub(seed as xxh_u64);
    let bitfliph: xxh_u64 = (XXH_readLE64(
        secret.offset(48 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    ) as xxh_u64
        ^ XXH_readLE64(
            secret.offset(56 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        ) as xxh_u64)
        .wrapping_add(seed as xxh_u64);
    let input_lo: xxh_u64 = XXH_readLE64(input as *const ::core::ffi::c_void) as xxh_u64;
    let mut input_hi: xxh_u64 = XXH_readLE64(
        input
            .offset(len as isize)
            .offset(-(8 as ::core::ffi::c_int as isize)) as *const ::core::ffi::c_void,
    );
    let mut m128: XXH_NAMESPACEXXH128_hash_t =
        XXH_mult64to128(input_lo ^ input_hi ^ bitflipl, XXH_PRIME64_1 as xxh_u64);
    m128.low64 = m128.low64.wrapping_add(
        ((len.wrapping_sub(1 as size_t) as xxh_u64) << 54 as ::core::ffi::c_int) as XXH64_hash_t,
    );
    input_hi ^= bitfliph;
    if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
        < ::core::mem::size_of::<xxh_u64>() as usize
    {
        m128.high64 = (m128.high64 as ::core::ffi::c_ulonglong).wrapping_add(
            (input_hi as ::core::ffi::c_ulonglong & 0xffffffff00000000 as ::core::ffi::c_ulonglong)
                .wrapping_add(
                    (input_hi as xxh_u32 as xxh_u64)
                        .wrapping_mul(0x85ebca77 as ::core::ffi::c_uint as xxh_u32 as xxh_u64)
                        as ::core::ffi::c_ulonglong,
                ),
        ) as XXH64_hash_t as XXH64_hash_t;
    } else {
        m128.high64 = m128.high64.wrapping_add(input_hi.wrapping_add(
            (input_hi as xxh_u32 as xxh_u64).wrapping_mul(
                (0x85ebca77 as ::core::ffi::c_uint).wrapping_sub(1 as ::core::ffi::c_uint)
                    as xxh_u32 as xxh_u64,
            ),
        ) as XXH64_hash_t);
    }
    m128.low64 ^= XXH_swap64(m128.high64 as xxh_u64) as XXH64_hash_t;
    let mut h128: XXH_NAMESPACEXXH128_hash_t =
        XXH_mult64to128(m128.low64 as xxh_u64, XXH_PRIME64_2 as xxh_u64);
    h128.high64 = (h128.high64 as ::core::ffi::c_ulonglong)
        .wrapping_add((m128.high64 as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_2))
        as XXH64_hash_t as XXH64_hash_t;
    h128.low64 = XXH3_avalanche(h128.low64 as xxh_u64);
    h128.high64 = XXH3_avalanche(h128.high64 as xxh_u64);
    return h128;
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_0to16_128b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    if len > 8 as size_t {
        return XXH3_len_9to16_128b(input, len, secret, seed);
    }
    if len >= 4 as size_t {
        return XXH3_len_4to8_128b(input, len, secret, seed);
    }
    if len != 0 {
        return XXH3_len_1to3_128b(input, len, secret, seed);
    }
    let mut h128: XXH_NAMESPACEXXH128_hash_t = XXH_NAMESPACEXXH128_hash_t {
        low64: 0,
        high64: 0,
    };
    let bitflipl: xxh_u64 = XXH_readLE64(
        secret.offset(64 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    ) as xxh_u64
        ^ XXH_readLE64(
            secret.offset(72 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        ) as xxh_u64;
    let bitfliph: xxh_u64 = XXH_readLE64(
        secret.offset(80 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
    ) as xxh_u64
        ^ XXH_readLE64(
            secret.offset(88 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void
        ) as xxh_u64;
    h128.low64 = XXH64_avalanche(seed as xxh_u64 ^ bitflipl) as XXH64_hash_t;
    h128.high64 = XXH64_avalanche(seed as xxh_u64 ^ bitfliph) as XXH64_hash_t;
    return h128;
}
#[inline(always)]
unsafe extern "C" fn XXH128_mix32B(
    mut acc: XXH_NAMESPACEXXH128_hash_t,
    mut input_1: *const xxh_u8,
    mut input_2: *const xxh_u8,
    mut secret: *const xxh_u8,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    acc.low64 = acc.low64.wrapping_add(XXH3_mix16B(
        input_1,
        secret.offset(0 as ::core::ffi::c_int as isize),
        seed as xxh_u64,
    ) as XXH64_hash_t);
    acc.low64 ^= XXH_readLE64(input_2 as *const ::core::ffi::c_void).wrapping_add(XXH_readLE64(
        input_2.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
    )) as XXH64_hash_t;
    acc.high64 = acc.high64.wrapping_add(XXH3_mix16B(
        input_2,
        secret.offset(16 as ::core::ffi::c_int as isize),
        seed as xxh_u64,
    ) as XXH64_hash_t);
    acc.high64 ^= XXH_readLE64(input_1 as *const ::core::ffi::c_void).wrapping_add(XXH_readLE64(
        input_1.offset(8 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
    )) as XXH64_hash_t;
    return acc;
}
#[inline(always)]
unsafe extern "C" fn XXH3_len_17to128_128b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut secretSize: size_t,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    let mut acc: XXH_NAMESPACEXXH128_hash_t = XXH_NAMESPACEXXH128_hash_t {
        low64: 0,
        high64: 0,
    };
    acc.low64 = (len as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_1) as XXH64_hash_t;
    acc.high64 = 0 as XXH64_hash_t;
    if len > 32 as size_t {
        if len > 64 as size_t {
            if len > 96 as size_t {
                acc = XXH128_mix32B(
                    acc,
                    input.offset(48 as ::core::ffi::c_int as isize),
                    input
                        .offset(len as isize)
                        .offset(-(64 as ::core::ffi::c_int as isize)),
                    secret.offset(96 as ::core::ffi::c_int as isize),
                    seed,
                );
            }
            acc = XXH128_mix32B(
                acc,
                input.offset(32 as ::core::ffi::c_int as isize),
                input
                    .offset(len as isize)
                    .offset(-(48 as ::core::ffi::c_int as isize)),
                secret.offset(64 as ::core::ffi::c_int as isize),
                seed,
            );
        }
        acc = XXH128_mix32B(
            acc,
            input.offset(16 as ::core::ffi::c_int as isize),
            input
                .offset(len as isize)
                .offset(-(32 as ::core::ffi::c_int as isize)),
            secret.offset(32 as ::core::ffi::c_int as isize),
            seed,
        );
    }
    acc = XXH128_mix32B(
        acc,
        input,
        input
            .offset(len as isize)
            .offset(-(16 as ::core::ffi::c_int as isize)),
        secret,
        seed,
    );
    let mut h128: XXH_NAMESPACEXXH128_hash_t = XXH_NAMESPACEXXH128_hash_t {
        low64: 0,
        high64: 0,
    };
    h128.low64 = acc.low64.wrapping_add(acc.high64);
    h128.high64 = (acc.low64 as ::core::ffi::c_ulonglong)
        .wrapping_mul(XXH_PRIME64_1)
        .wrapping_add((acc.high64 as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_4))
        .wrapping_add(
            (len.wrapping_sub(seed as size_t) as ::core::ffi::c_ulonglong)
                .wrapping_mul(XXH_PRIME64_2),
        ) as XXH64_hash_t;
    h128.low64 = XXH3_avalanche(h128.low64 as xxh_u64);
    h128.high64 = (0 as ::core::ffi::c_int as XXH64_hash_t)
        .wrapping_sub(XXH3_avalanche(h128.high64 as xxh_u64));
    return h128;
}
#[inline(never)]
unsafe extern "C" fn XXH3_len_129to240_128b(
    mut input: *const xxh_u8,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut secretSize: size_t,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    let mut acc: XXH_NAMESPACEXXH128_hash_t = XXH_NAMESPACEXXH128_hash_t {
        low64: 0,
        high64: 0,
    };
    let nbRounds: ::core::ffi::c_int = len as ::core::ffi::c_int / 32 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    acc.low64 = (len as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_1) as XXH64_hash_t;
    acc.high64 = 0 as XXH64_hash_t;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        acc = XXH128_mix32B(
            acc,
            input.offset((32 as ::core::ffi::c_int * i) as isize),
            input
                .offset((32 as ::core::ffi::c_int * i) as isize)
                .offset(16 as ::core::ffi::c_int as isize),
            secret.offset((32 as ::core::ffi::c_int * i) as isize),
            seed,
        );
        i += 1;
    }
    acc.low64 = XXH3_avalanche(acc.low64 as xxh_u64);
    acc.high64 = XXH3_avalanche(acc.high64 as xxh_u64);
    i = 4 as ::core::ffi::c_int;
    while i < nbRounds {
        acc = XXH128_mix32B(
            acc,
            input.offset((32 as ::core::ffi::c_int * i) as isize),
            input
                .offset((32 as ::core::ffi::c_int * i) as isize)
                .offset(16 as ::core::ffi::c_int as isize),
            secret
                .offset(XXH3_MIDSIZE_STARTOFFSET as isize)
                .offset((32 as ::core::ffi::c_int * (i - 4 as ::core::ffi::c_int)) as isize),
            seed,
        );
        i += 1;
    }
    acc = XXH128_mix32B(
        acc,
        input
            .offset(len as isize)
            .offset(-(16 as ::core::ffi::c_int as isize)),
        input
            .offset(len as isize)
            .offset(-(32 as ::core::ffi::c_int as isize)),
        secret
            .offset(XXH3_SECRET_SIZE_MIN as isize)
            .offset(-(XXH3_MIDSIZE_LASTOFFSET as isize))
            .offset(-(16 as ::core::ffi::c_int as isize)),
        (0 as ::core::ffi::c_ulonglong).wrapping_sub(seed as ::core::ffi::c_ulonglong)
            as XXH64_hash_t,
    );
    let mut h128: XXH_NAMESPACEXXH128_hash_t = XXH_NAMESPACEXXH128_hash_t {
        low64: 0,
        high64: 0,
    };
    h128.low64 = acc.low64.wrapping_add(acc.high64);
    h128.high64 = (acc.low64 as ::core::ffi::c_ulonglong)
        .wrapping_mul(XXH_PRIME64_1)
        .wrapping_add((acc.high64 as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_4))
        .wrapping_add(
            (len.wrapping_sub(seed as size_t) as ::core::ffi::c_ulonglong)
                .wrapping_mul(XXH_PRIME64_2),
        ) as XXH64_hash_t;
    h128.low64 = XXH3_avalanche(h128.low64 as xxh_u64);
    h128.high64 = (0 as ::core::ffi::c_int as XXH64_hash_t)
        .wrapping_sub(XXH3_avalanche(h128.high64 as xxh_u64));
    return h128;
}
#[inline(always)]
unsafe extern "C" fn XXH3_hashLong_128b_internal(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut secret: *const xxh_u8,
    mut secretSize: size_t,
    mut f_acc512: XXH3_f_accumulate_512,
    mut f_scramble: XXH3_f_scrambleAcc,
) -> XXH_NAMESPACEXXH128_hash_t {
    let mut acc: [xxh_u64; 8] = [
        XXH_PRIME32_3 as xxh_u64,
        XXH_PRIME64_1 as xxh_u64,
        XXH_PRIME64_2 as xxh_u64,
        XXH_PRIME64_3 as xxh_u64,
        XXH_PRIME64_4 as xxh_u64,
        XXH_PRIME32_2 as xxh_u64,
        XXH_PRIME64_5 as xxh_u64,
        XXH_PRIME32_1 as xxh_u64,
    ];
    XXH3_hashLong_internal_loop(
        &raw mut acc as *mut xxh_u64,
        input as *const xxh_u8,
        len,
        secret,
        secretSize,
        f_acc512,
        f_scramble,
    );
    let mut h128: XXH_NAMESPACEXXH128_hash_t = XXH_NAMESPACEXXH128_hash_t {
        low64: 0,
        high64: 0,
    };
    h128.low64 = XXH3_mergeAccs(
        &raw mut acc as *mut xxh_u64,
        secret.offset(XXH_SECRET_MERGEACCS_START as isize),
        (len as xxh_u64 as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_1) as xxh_u64,
    );
    h128.high64 = XXH3_mergeAccs(
        &raw mut acc as *mut xxh_u64,
        secret
            .offset(secretSize as isize)
            .offset(-(::core::mem::size_of::<[xxh_u64; 8]>() as usize as isize))
            .offset(-(XXH_SECRET_MERGEACCS_START as isize)),
        !(len as xxh_u64 as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_2) as xxh_u64,
    );
    return h128;
}
#[inline(always)]
unsafe extern "C" fn XXH3_hashLong_128b_withSecret(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed64: XXH64_hash_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretLen: size_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    return XXH3_hashLong_128b_internal(
        input,
        len,
        secret as *const xxh_u8,
        secretLen,
        Some(
            XXH3_accumulate_512_sse2
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> (),
        ),
        Some(
            XXH3_scrambleAcc_sse2
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
        ),
    );
}
#[inline(always)]
unsafe extern "C" fn XXH3_hashLong_128b_withSeed_internal(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed64: XXH64_hash_t,
    mut f_acc512: XXH3_f_accumulate_512,
    mut f_scramble: XXH3_f_scrambleAcc,
    mut f_initSec: XXH3_f_initCustomSecret,
) -> XXH_NAMESPACEXXH128_hash_t {
    if seed64 == 0 as XXH64_hash_t {
        return XXH3_hashLong_128b_internal(
            input,
            len,
            &raw const XXH3_kSecret as *const xxh_u8,
            ::core::mem::size_of::<[xxh_u8; 192]>() as size_t,
            f_acc512,
            f_scramble,
        );
    }
    let mut secret: [xxh_u8; 192] = [0; 192];
    f_initSec.expect("non-null function pointer")(
        &raw mut secret as *mut xxh_u8 as *mut ::core::ffi::c_void,
        seed64 as xxh_u64,
    );
    return XXH3_hashLong_128b_internal(
        input,
        len,
        &raw mut secret as *mut xxh_u8 as *const xxh_u8,
        ::core::mem::size_of::<[xxh_u8; 192]>() as size_t,
        f_acc512,
        f_scramble,
    );
}
#[inline(never)]
unsafe extern "C" fn XXH3_hashLong_128b_withSeed(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed64: XXH64_hash_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretLen: size_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    return XXH3_hashLong_128b_withSeed_internal(
        input,
        len,
        seed64,
        Some(
            XXH3_accumulate_512_sse2
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> (),
        ),
        Some(
            XXH3_scrambleAcc_sse2
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
        ),
        Some(
            XXH3_initCustomSecret_sse2
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, xxh_u64) -> (),
        ),
    );
}
#[inline(always)]
unsafe extern "C" fn XXH3_128bits_internal(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed64: XXH64_hash_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretLen: size_t,
    mut f_hl128: XXH3_hashLong128_f,
) -> XXH_NAMESPACEXXH128_hash_t {
    if len <= 16 as size_t {
        return XXH3_len_0to16_128b(input as *const xxh_u8, len, secret as *const xxh_u8, seed64);
    }
    if len <= 128 as size_t {
        return XXH3_len_17to128_128b(
            input as *const xxh_u8,
            len,
            secret as *const xxh_u8,
            secretLen,
            seed64,
        );
    }
    if len <= XXH3_MIDSIZE_MAX as size_t {
        return XXH3_len_129to240_128b(
            input as *const xxh_u8,
            len,
            secret as *const xxh_u8,
            secretLen,
            seed64,
        );
    }
    return f_hl128.expect("non-null function pointer")(input, len, seed64, secret, secretLen);
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_128bits_withSecret(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretSize: size_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    return XXH3_128bits_internal(
        input,
        len,
        0 as XXH64_hash_t,
        secret as *const xxh_u8 as *const ::core::ffi::c_void,
        secretSize,
        Some(
            XXH3_hashLong_128b_withSecret
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    size_t,
                    XXH64_hash_t,
                    *const ::core::ffi::c_void,
                    size_t,
                ) -> XXH_NAMESPACEXXH128_hash_t,
        ),
    );
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_128bits_withSeed(
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    return XXH3_128bits_internal(
        input,
        len,
        seed,
        &raw const XXH3_kSecret as *const xxh_u8 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[xxh_u8; 192]>() as size_t,
        Some(
            XXH3_hashLong_128b_withSeed
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    size_t,
                    XXH64_hash_t,
                    *const ::core::ffi::c_void,
                    size_t,
                ) -> XXH_NAMESPACEXXH128_hash_t,
        ),
    );
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_128bits_reset_withSecret(
    mut statePtr: *mut XXH_NAMESPACEXXH3_state_t,
    mut secret: *const ::core::ffi::c_void,
    mut secretSize: size_t,
) -> XXH_NAMESPACEXXH_errorcode {
    return XXH_INLINE_XXH3_64bits_reset_withSecret(statePtr, secret, secretSize);
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_128bits_reset_withSeed(
    mut statePtr: *mut XXH_NAMESPACEXXH3_state_t,
    mut seed: XXH64_hash_t,
) -> XXH_NAMESPACEXXH_errorcode {
    return XXH_INLINE_XXH3_64bits_reset_withSeed(statePtr, seed);
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_128bits_update(
    mut state: *mut XXH_NAMESPACEXXH3_state_t,
    mut input: *const ::core::ffi::c_void,
    mut len: size_t,
) -> XXH_NAMESPACEXXH_errorcode {
    return XXH3_update(
        state,
        input as *const xxh_u8,
        len,
        Some(
            XXH3_accumulate_512_sse2
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> (),
        ),
        Some(
            XXH3_scrambleAcc_sse2
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
        ),
    );
}
#[inline]
unsafe extern "C" fn XXH_INLINE_XXH3_128bits_digest(
    mut state: *const XXH_NAMESPACEXXH3_state_t,
) -> XXH_NAMESPACEXXH128_hash_t {
    let secret: *const ::core::ffi::c_uchar = if (*state).extSecret.is_null() {
        &raw const (*state).customSecret as *const ::core::ffi::c_uchar
    } else {
        (*state).extSecret
    };
    if (*state).totalLen > XXH3_MIDSIZE_MAX as XXH64_hash_t {
        let mut acc: [XXH64_hash_t; 8] = [0; 8];
        XXH3_digest_long(&raw mut acc as *mut XXH64_hash_t, state, secret);
        let mut h128: XXH_NAMESPACEXXH128_hash_t = XXH_NAMESPACEXXH128_hash_t {
            low64: 0,
            high64: 0,
        };
        h128.low64 = XXH3_mergeAccs(
            &raw mut acc as *mut XXH64_hash_t,
            secret.offset(XXH_SECRET_MERGEACCS_START as isize),
            ((*state).totalLen as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_1) as xxh_u64,
        );
        h128.high64 = XXH3_mergeAccs(
            &raw mut acc as *mut XXH64_hash_t,
            secret
                .offset((*state).secretLimit as isize)
                .offset(XXH_STRIPE_LEN as isize)
                .offset(-(::core::mem::size_of::<[XXH64_hash_t; 8]>() as usize as isize))
                .offset(-(XXH_SECRET_MERGEACCS_START as isize)),
            !((*state).totalLen as ::core::ffi::c_ulonglong).wrapping_mul(XXH_PRIME64_2) as xxh_u64,
        );
        return h128;
    }
    if (*state).seed != 0 {
        return XXH_INLINE_XXH3_128bits_withSeed(
            &raw const (*state).buffer as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            (*state).totalLen as size_t,
            (*state).seed,
        );
    }
    return XXH_INLINE_XXH3_128bits_withSecret(
        &raw const (*state).buffer as *const ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        (*state).totalLen as size_t,
        secret as *const ::core::ffi::c_void,
        (*state).secretLimit.wrapping_add(XXH_STRIPE_LEN as size_t),
    );
}
#[inline(always)]
unsafe extern "C" fn XXH_INLINE_XXH128_canonicalFromHash(
    mut dst: *mut XXH_NAMESPACEXXH128_canonical_t,
    mut hash: XXH_NAMESPACEXXH128_hash_t,
) {
    hash.high64 = XXH_swap64(hash.high64 as xxh_u64) as XXH64_hash_t;
    hash.low64 = XXH_swap64(hash.low64 as xxh_u64) as XXH64_hash_t;
    XXH_memcpy(
        dst as *mut ::core::ffi::c_void,
        &raw mut hash.high64 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<XXH64_hash_t>() as size_t,
    );
    XXH_memcpy(
        (dst as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<XXH64_hash_t>() as usize as isize)
            as *mut ::core::ffi::c_void,
        &raw mut hash.low64 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<XXH64_hash_t>() as size_t,
    );
}
pub const PHP_XXH32_SPEC: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"llllllllllll\0") };
pub const PHP_XXH64_SPEC: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"qqqqqqqqqllq\0") };
pub const PHP_XXH3_SECRET_SIZE_MIN: ::core::ffi::c_int = XXH3_SECRET_SIZE_MIN;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
unsafe extern "C" fn run_static_initializers() {
    php_hash_xxh32_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"xxh32\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_XXH32_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_XXH32Init as unsafe extern "C" fn(*mut PHP_XXH32_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_XXH32_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_XXH32Update
                    as unsafe extern "C" fn(
                        *mut PHP_XXH32_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_XXH32_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_XXH32Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_XXH32_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_XXH32_CTX,
                        *mut PHP_XXH32_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_XXH32Copy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_XXH32_CTX,
                        *mut PHP_XXH32_CTX,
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
                php_hash_xxh32_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_XXH32_SPEC.as_ptr(),
            digest_size: 4 as size_t,
            block_size: 4 as size_t,
            context_size: ::core::mem::size_of::<PHP_XXH32_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
    php_hash_xxh64_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"xxh64\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_XXH64_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_XXH64Init as unsafe extern "C" fn(*mut PHP_XXH64_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_XXH64_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_XXH64Update
                    as unsafe extern "C" fn(
                        *mut PHP_XXH64_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_XXH64_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_XXH64Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_XXH64_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_XXH64_CTX,
                        *mut PHP_XXH64_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_XXH64Copy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_XXH64_CTX,
                        *mut PHP_XXH64_CTX,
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
                php_hash_xxh64_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_XXH64_SPEC.as_ptr(),
            digest_size: 8 as size_t,
            block_size: 8 as size_t,
            context_size: ::core::mem::size_of::<PHP_XXH64_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
    php_hash_xxh3_64_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"xxh3\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_XXH3_64_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_XXH3_64_Init
                    as unsafe extern "C" fn(*mut PHP_XXH3_64_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_XXH3_64_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_XXH3_64_Update
                    as unsafe extern "C" fn(
                        *mut PHP_XXH3_64_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_XXH3_64_CTX) -> ()>,
                php_hash_final_func_t,
            >(Some(
                PHP_XXH3_64_Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_XXH3_64_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_XXH3_64_CTX,
                        *mut PHP_XXH3_64_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_XXH3_64_Copy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_XXH3_64_CTX,
                        *mut PHP_XXH3_64_CTX,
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
            serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
            digest_size: 8 as size_t,
            block_size: 8 as size_t,
            context_size: ::core::mem::size_of::<PHP_XXH3_64_CTX>() as size_t,
            context_align: 64 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
    php_hash_xxh3_128_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"xxh128\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_XXH3_128_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_XXH3_128_Init
                    as unsafe extern "C" fn(*mut PHP_XXH3_128_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_XXH3_128_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_XXH3_128_Update
                    as unsafe extern "C" fn(
                        *mut PHP_XXH3_128_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_XXH3_128_CTX) -> (),
                >,
                php_hash_final_func_t,
            >(Some(
                PHP_XXH3_128_Final
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_XXH3_128_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_XXH3_128_CTX,
                        *mut PHP_XXH3_128_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_XXH3_128_Copy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_XXH3_128_CTX,
                        *mut PHP_XXH3_128_CTX,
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
            serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
            digest_size: 16 as size_t,
            block_size: 8 as size_t,
            context_size: ::core::mem::size_of::<PHP_XXH3_128_CTX>() as size_t,
            context_align: 64 as size_t,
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
