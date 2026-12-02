use ::core::arch::asm;

// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_function_entry {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_ini_entry {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_ini_parser_param {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    static mut compiler_globals: _zend_compiler_globals;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int32_t = __int32_t;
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
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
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
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist {
    pub head: *mut zend_llist_element,
    pub tail: *mut zend_llist_element,
    pub count: size_t,
    pub size: size_t,
    pub dtor: llist_dtor_func_t,
    pub persistent: ::core::ffi::c_uchar,
    pub traverse_ptr: *mut zend_llist_element,
}
pub type zend_llist = _zend_llist;
pub type zend_new_interned_string_func_t =
    Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
pub type zend_string_init_existing_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_compiler_globals {
    pub loop_var_stack: zend_stack,
    pub active_class_entry: *mut zend_class_entry,
    pub compiled_filename: *mut zend_string,
    pub zend_lineno: ::core::ffi::c_int,
    pub active_op_array: *mut zend_op_array,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub auto_globals: *mut HashTable,
    pub parse_error: uint8_t,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: zend_llist,
    pub ini_parser_param: *mut _zend_ini_parser_param,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut zend_string,
    pub extra_fn_flags: uint32_t,
    pub compiler_options: uint32_t,
    pub context: zend_oparray_context,
    pub file_context: zend_file_context,
    pub arena: *mut zend_arena,
    pub interned_strings: HashTable,
    pub script_encoding_list: *mut *const zend_encoding,
    pub script_encoding_list_size: size_t,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut zend_ast,
    pub ast_arena: *mut zend_arena,
    pub delayed_oplines_stack: zend_stack,
    pub memoized_exprs: *mut HashTable,
    pub memoize_mode: zend_memoize_mode,
    pub map_ptr_real_base: *mut ::core::ffi::c_void,
    pub map_ptr_base: *mut ::core::ffi::c_void,
    pub map_ptr_size: size_t,
    pub map_ptr_last: size_t,
    pub delayed_variance_obligations: *mut HashTable,
    pub delayed_autoloads: *mut HashTable,
    pub unlinked_uses: *mut HashTable,
    pub current_linking_class: *mut zend_class_entry,
    pub rtd_key_counter: uint32_t,
    pub internal_run_time_cache: *mut ::core::ffi::c_void,
    pub internal_run_time_cache_size: uint32_t,
    pub short_circuiting_opnums: zend_stack,
}
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_encoding = _zend_encoding;
pub type zend_file_context = _zend_file_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_context {
    pub declarables: zend_declarables,
    pub current_namespace: *mut zend_string,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut HashTable,
    pub imports_function: *mut HashTable,
    pub imports_const: *mut HashTable,
    pub seen_symbols: HashTable,
}
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_oparray_context = _zend_oparray_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oparray_context {
    pub prev: *mut _zend_oparray_context,
    pub op_array: *mut zend_op_array,
    pub opcodes_size: uint32_t,
    pub vars_size: ::core::ffi::c_int,
    pub literals_size: ::core::ffi::c_int,
    pub fast_call_var: uint32_t,
    pub try_catch_offset: uint32_t,
    pub current_brk_cont: ::core::ffi::c_int,
    pub last_brk_cont: ::core::ffi::c_int,
    pub brk_cont_array: *mut zend_brk_cont_element,
    pub labels: *mut HashTable,
    pub active_property_info_name: *mut zend_string,
    pub active_property_hook_kind: zend_property_hook_kind,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub const HT_INVALID_IDX: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_STR_PERMANENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const IS_STR_VALID_UTF8: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
pub unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
pub unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZSTR_COPYABLE_CONCAT_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if (*s).h != 0 {
        (*s).h
    } else {
        zend_string_hash_func(s as *mut zend_string)
    };
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_delref(mut s: *mut zend_string) -> uint32_t {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        return zend_gc_delref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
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
pub unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && zend_string_equal_val(s1 as *const zend_string, s2 as *const zend_string)
            as ::core::ffi::c_int
            != 0;
}
#[inline(always)]
pub unsafe extern "C" fn zend_inline_hash_func(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_ulong {
    let mut hash: zend_ulong = 5381 as zend_ulong;
    while len >= 8 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(7 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(8 as size_t);
        str = str.offset(8 as ::core::ffi::c_int as isize);
    }
    if len >= 4 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(4 as size_t);
        str = str.offset(4 as ::core::ffi::c_int as isize);
    }
    if len >= 2 as size_t {
        if len > 2 as size_t {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(
                    (*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(2 as ::core::ffi::c_int as isize) as zend_ulong);
        } else {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    (*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(1 as ::core::ffi::c_int as isize) as zend_ulong);
        }
    } else if len != 0 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(*str as zend_ulong);
    }
    return hash | 0x8000000000000000 as zend_ulong;
}
#[no_mangle]
pub static mut zend_new_interned_string: zend_new_interned_string_func_t = None;
#[no_mangle]
pub static mut zend_string_init_interned: zend_string_init_interned_func_t = None;
#[no_mangle]
pub static mut zend_string_init_existing_interned: zend_string_init_existing_interned_func_t = None;
static mut interned_strings_permanent: HashTable = _zend_array {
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
static mut interned_string_request_handler: zend_new_interned_string_func_t = unsafe {
    Some(
        zend_new_interned_string_request
            as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    )
};
static mut interned_string_init_request_handler: zend_string_init_interned_func_t = unsafe {
    Some(
        zend_string_init_interned_request
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    )
};
static mut interned_string_init_existing_request_handler:
    zend_string_init_existing_interned_func_t = unsafe {
    Some(
        zend_string_init_existing_interned_request
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    )
};
#[no_mangle]
pub static mut zend_empty_string: *mut zend_string =
    ::core::ptr::null::<zend_string>() as *mut zend_string;
#[no_mangle]
pub static mut zend_one_char_string: [*mut zend_string; 256] =
    [::core::ptr::null::<zend_string>() as *mut zend_string; 256];
#[no_mangle]
pub static mut zend_known_strings: *mut *mut zend_string =
    ::core::ptr::null::<*mut zend_string>() as *mut *mut zend_string;
#[no_mangle]
pub unsafe extern "C" fn zend_string_hash_func(mut str: *mut zend_string) -> zend_ulong {
    (*str).h = zend_hash_func(&raw mut (*str).val as *mut ::core::ffi::c_char, (*str).len);
    return (*str).h;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_func(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_ulong {
    return zend_inline_hash_func(str, len);
}
pub unsafe extern "C" fn _str_dtor(mut zv: *mut zval) {
    let mut str: *mut zend_string = (*zv).value.str_0 as *mut zend_string;
    if zval_gc_flags((*str).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        free(str as *mut ::core::ffi::c_void);
    } else {
        _efree(str as *mut ::core::ffi::c_void);
    };
}
static mut known_strings: [*const ::core::ffi::c_char; 89] = [
    b"file\0" as *const u8 as *const ::core::ffi::c_char,
    b"line\0" as *const u8 as *const ::core::ffi::c_char,
    b"function\0" as *const u8 as *const ::core::ffi::c_char,
    b"class\0" as *const u8 as *const ::core::ffi::c_char,
    b"object\0" as *const u8 as *const ::core::ffi::c_char,
    b"type\0" as *const u8 as *const ::core::ffi::c_char,
    b"->\0" as *const u8 as *const ::core::ffi::c_char,
    b"::\0" as *const u8 as *const ::core::ffi::c_char,
    b"args\0" as *const u8 as *const ::core::ffi::c_char,
    b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
    b"Unknown\0" as *const u8 as *const ::core::ffi::c_char,
    b"exit\0" as *const u8 as *const ::core::ffi::c_char,
    b"clone\0" as *const u8 as *const ::core::ffi::c_char,
    b"eval\0" as *const u8 as *const ::core::ffi::c_char,
    b"include\0" as *const u8 as *const ::core::ffi::c_char,
    b"require\0" as *const u8 as *const ::core::ffi::c_char,
    b"include_once\0" as *const u8 as *const ::core::ffi::c_char,
    b"require_once\0" as *const u8 as *const ::core::ffi::c_char,
    b"scalar\0" as *const u8 as *const ::core::ffi::c_char,
    b"error_reporting\0" as *const u8 as *const ::core::ffi::c_char,
    b"static\0" as *const u8 as *const ::core::ffi::c_char,
    b"this\0" as *const u8 as *const ::core::ffi::c_char,
    b"value\0" as *const u8 as *const ::core::ffi::c_char,
    b"key\0" as *const u8 as *const ::core::ffi::c_char,
    b"__invoke\0" as *const u8 as *const ::core::ffi::c_char,
    b"previous\0" as *const u8 as *const ::core::ffi::c_char,
    b"code\0" as *const u8 as *const ::core::ffi::c_char,
    b"message\0" as *const u8 as *const ::core::ffi::c_char,
    b"severity\0" as *const u8 as *const ::core::ffi::c_char,
    b"string\0" as *const u8 as *const ::core::ffi::c_char,
    b"trace\0" as *const u8 as *const ::core::ffi::c_char,
    b"scheme\0" as *const u8 as *const ::core::ffi::c_char,
    b"host\0" as *const u8 as *const ::core::ffi::c_char,
    b"port\0" as *const u8 as *const ::core::ffi::c_char,
    b"user\0" as *const u8 as *const ::core::ffi::c_char,
    b"username\0" as *const u8 as *const ::core::ffi::c_char,
    b"pass\0" as *const u8 as *const ::core::ffi::c_char,
    b"password\0" as *const u8 as *const ::core::ffi::c_char,
    b"path\0" as *const u8 as *const ::core::ffi::c_char,
    b"query\0" as *const u8 as *const ::core::ffi::c_char,
    b"fragment\0" as *const u8 as *const ::core::ffi::c_char,
    b"NULL\0" as *const u8 as *const ::core::ffi::c_char,
    b"boolean\0" as *const u8 as *const ::core::ffi::c_char,
    b"integer\0" as *const u8 as *const ::core::ffi::c_char,
    b"double\0" as *const u8 as *const ::core::ffi::c_char,
    b"array\0" as *const u8 as *const ::core::ffi::c_char,
    b"resource\0" as *const u8 as *const ::core::ffi::c_char,
    b"resource (closed)\0" as *const u8 as *const ::core::ffi::c_char,
    b"name\0" as *const u8 as *const ::core::ffi::c_char,
    b"argv\0" as *const u8 as *const ::core::ffi::c_char,
    b"argc\0" as *const u8 as *const ::core::ffi::c_char,
    b"Array\0" as *const u8 as *const ::core::ffi::c_char,
    b"bool\0" as *const u8 as *const ::core::ffi::c_char,
    b"int\0" as *const u8 as *const ::core::ffi::c_char,
    b"float\0" as *const u8 as *const ::core::ffi::c_char,
    b"callable\0" as *const u8 as *const ::core::ffi::c_char,
    b"iterable\0" as *const u8 as *const ::core::ffi::c_char,
    b"void\0" as *const u8 as *const ::core::ffi::c_char,
    b"never\0" as *const u8 as *const ::core::ffi::c_char,
    b"false\0" as *const u8 as *const ::core::ffi::c_char,
    b"true\0" as *const u8 as *const ::core::ffi::c_char,
    b"null\0" as *const u8 as *const ::core::ffi::c_char,
    b"mixed\0" as *const u8 as *const ::core::ffi::c_char,
    b"Traversable\0" as *const u8 as *const ::core::ffi::c_char,
    b"self\0" as *const u8 as *const ::core::ffi::c_char,
    b"parent\0" as *const u8 as *const ::core::ffi::c_char,
    b"__sleep\0" as *const u8 as *const ::core::ffi::c_char,
    b"__wakeup\0" as *const u8 as *const ::core::ffi::c_char,
    b"cases\0" as *const u8 as *const ::core::ffi::c_char,
    b"from\0" as *const u8 as *const ::core::ffi::c_char,
    b"tryFrom\0" as *const u8 as *const ::core::ffi::c_char,
    b"tryfrom\0" as *const u8 as *const ::core::ffi::c_char,
    b"_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
    b"_ENV\0" as *const u8 as *const ::core::ffi::c_char,
    b"_REQUEST\0" as *const u8 as *const ::core::ffi::c_char,
    b"count\0" as *const u8 as *const ::core::ffi::c_char,
    b"SensitiveParameter\0" as *const u8 as *const ::core::ffi::c_char,
    b"[constant expression]\0" as *const u8 as *const ::core::ffi::c_char,
    b"Deprecated\0" as *const u8 as *const ::core::ffi::c_char,
    b"since\0" as *const u8 as *const ::core::ffi::c_char,
    b"get\0" as *const u8 as *const ::core::ffi::c_char,
    b"set\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.0\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.1\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.2\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.3\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.4\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.5\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[inline(always)]
pub unsafe extern "C" fn zend_init_interned_strings_ht(
    mut interned_strings: *mut HashTable,
    mut permanent: bool,
) {
    _zend_hash_init(
        interned_strings,
        1024 as uint32_t,
        Some(_str_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        permanent,
    );
    if permanent {
        zend_hash_real_init_mixed(interned_strings);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_init() {
    let mut s: [::core::ffi::c_char; 2] = [0; 2];
    interned_string_request_handler = Some(
        zend_new_interned_string_request
            as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    ) as zend_new_interned_string_func_t;
    interned_string_init_request_handler = Some(
        zend_string_init_interned_request
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    ) as zend_string_init_interned_func_t;
    interned_string_init_existing_request_handler = Some(
        zend_string_init_existing_interned_request
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    )
        as zend_string_init_existing_interned_func_t;
    zend_empty_string = ::core::ptr::null_mut::<zend_string>();
    zend_known_strings = ::core::ptr::null_mut::<*mut zend_string>();
    zend_init_interned_strings_ht(
        &raw mut interned_strings_permanent,
        1 as ::core::ffi::c_int != 0,
    );
    zend_new_interned_string = Some(
        zend_new_interned_string_permanent
            as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    ) as zend_new_interned_string_func_t;
    zend_string_init_interned = Some(
        zend_string_init_interned_permanent
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    ) as zend_string_init_interned_func_t;
    zend_string_init_existing_interned = Some(
        zend_string_init_existing_interned_permanent
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    ) as zend_string_init_existing_interned_func_t;
    zend_empty_string = zend_string_init_interned_permanent(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        0 as size_t,
        true_0 != 0,
    );
    (*zend_empty_string).gc.u.type_info |=
        (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
    s[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_char;
    let mut i: size_t = 0 as size_t;
    while i < 256 as size_t {
        s[0 as ::core::ffi::c_int as usize] = i as ::core::ffi::c_char;
        zend_one_char_string[i as usize] = zend_string_init_interned_permanent(
            &raw mut s as *mut ::core::ffi::c_char,
            1 as size_t,
            true_0 != 0,
        );
        if i < 0x80 as size_t {
            (*zend_one_char_string[i as usize]).gc.u.type_info |=
                (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                    as uint32_t;
        }
        i = i.wrapping_add(1);
    }
    zend_known_strings = (if 1 as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (::core::mem::size_of::<*mut zend_string>() as size_t).wrapping_mul(
                (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t),
            ),
        )
    } else if 0 != 0 {
        if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<*mut zend_string>() as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>()
                            as size_t)
                            .wrapping_div(
                                ::core::mem::size_of::<*const ::core::ffi::c_char>()
                                    as size_t,
                            )
                            .wrapping_sub(1 as size_t),
                    ),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<*mut zend_string>() as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>()
                            as size_t)
                            .wrapping_div(
                                ::core::mem::size_of::<*const ::core::ffi::c_char>()
                                    as size_t,
                            )
                            .wrapping_sub(1 as size_t),
                    ),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<*mut zend_string>() as size_t).wrapping_mul(
                (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t),
            ),
        )
    }) as *mut *mut zend_string;
    let mut i_0: size_t = 0 as size_t;
    while i_0
        < (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
            .wrapping_sub(1 as usize)
    {
        let ref mut fresh0 = *zend_known_strings.offset(i_0 as isize);
        *fresh0 = zend_string_init_interned_permanent(
            known_strings[i_0 as usize],
            strlen(known_strings[i_0 as usize]),
            true_0 != 0,
        );
        (**zend_known_strings.offset(i_0 as isize)).gc.u.type_info |=
            (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
        i_0 = i_0.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_dtor() {
    zend_hash_destroy(&raw mut interned_strings_permanent);
    free(zend_known_strings as *mut ::core::ffi::c_void);
    zend_known_strings = ::core::ptr::null_mut::<*mut zend_string>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_string_finit_existing_interned(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut permanent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut was_fallible: bool = compiler_globals.interned_strings_fallible;
    compiler_globals.interned_strings_fallible = fallible;
    let mut ret: *mut zend_string = zend_string_init_existing_interned
        .expect("non-null function pointer")(str, len, permanent)
        as *mut zend_string;
    compiler_globals.interned_strings_fallible = was_fallible;
    return ret as *mut zend_string;
}
#[inline(always)]
pub unsafe extern "C" fn zend_interned_string_ht_lookup_ex(
    mut h: zend_ulong,
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut interned_strings: *mut HashTable,
) -> *mut zend_string {
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    nIndex = (h | (*interned_strings).nTableMask as zend_ulong) as uint32_t;
    idx = *(*interned_strings)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = (*interned_strings)
            .c2rust_unnamed
            .arData
            .offset(idx as isize);
        if (*p).h == h && zend_string_equals_cstr((*p).key, str, size) as ::core::ffi::c_int != 0 {
            return (*p).key as *mut zend_string;
        }
        idx = (*p).val.u2.next;
    }
    return ::core::ptr::null_mut::<zend_string>();
}
#[inline(always)]
pub unsafe extern "C" fn zend_interned_string_ht_lookup(
    mut str: *mut zend_string,
    mut interned_strings: *mut HashTable,
) -> *mut zend_string {
    let mut h: zend_ulong = (*str).h;
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    nIndex = (h | (*interned_strings).nTableMask as zend_ulong) as uint32_t;
    idx = *(*interned_strings)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = (*interned_strings)
            .c2rust_unnamed
            .arData
            .offset(idx as isize);
        if (*p).h == h && zend_string_equal_content((*p).key, str) as ::core::ffi::c_int != 0 {
            return (*p).key as *mut zend_string;
        }
        idx = (*p).val.u2.next;
    }
    return ::core::ptr::null_mut::<zend_string>();
}
#[inline(always)]
pub unsafe extern "C" fn zend_add_interned_string(
    mut str: *mut zend_string,
    mut interned_strings: *mut HashTable,
    mut flags: uint32_t,
) -> *mut zend_string {
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    zend_gc_set_refcount(&raw mut (*str).gc, 1 as uint32_t);
    (*str).gc.u.type_info |= (((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
        | flags)
        << GC_FLAGS_SHIFT;
    let mut __z: *mut zval = &raw mut val;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    zend_hash_add_new(interned_strings, str as *mut zend_string, &raw mut val);
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_string_find_permanent(
    mut str: *mut zend_string,
) -> *mut zend_string {
    zend_string_hash_val(str as *mut zend_string);
    return zend_interned_string_ht_lookup(str, &raw mut interned_strings_permanent)
        as *mut zend_string;
}
pub unsafe extern "C" fn zend_init_string_for_interning(
    mut str: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    let mut flags: uint32_t =
        zval_gc_flags((*str).gc.u.type_info) & ZSTR_COPYABLE_CONCAT_PROPERTIES as uint32_t;
    let mut h: zend_ulong = (*str).h;
    zend_string_delref(str as *mut zend_string);
    str = zend_string_init(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        persistent,
    ) as *mut zend_string;
    (*str).gc.u.type_info |= flags << GC_FLAGS_SHIFT;
    (*str).h = h;
    return str;
}
pub unsafe extern "C" fn zend_new_interned_string_permanent(
    mut str: *mut zend_string,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_gc_flags((*str).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
        return str;
    }
    zend_string_hash_val(str as *mut zend_string);
    ret = zend_interned_string_ht_lookup(str, &raw mut interned_strings_permanent);
    if !ret.is_null() {
        zend_string_release(str as *mut zend_string);
        return ret;
    }
    if zend_gc_refcount(&raw mut (*str).gc) > 1 as uint32_t {
        str = zend_init_string_for_interning(str, true_0 != 0);
    }
    return zend_add_interned_string(
        str,
        &raw mut interned_strings_permanent,
        IS_STR_PERMANENT as uint32_t,
    );
}
pub unsafe extern "C" fn zend_new_interned_string_request(
    mut str: *mut zend_string,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_gc_flags((*str).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
        return str;
    }
    zend_string_hash_val(str as *mut zend_string);
    ret = zend_interned_string_ht_lookup(str, &raw mut interned_strings_permanent);
    if !ret.is_null() {
        zend_string_release(str as *mut zend_string);
        return ret;
    }
    ret = zend_interned_string_ht_lookup(str, &raw mut compiler_globals.interned_strings);
    if !ret.is_null() {
        zend_string_release(str as *mut zend_string);
        return ret;
    }
    if zend_gc_refcount(&raw mut (*str).gc) > 1 as uint32_t {
        str = zend_init_string_for_interning(str, false_0 != 0);
    }
    ret = zend_add_interned_string(
        str,
        &raw mut compiler_globals.interned_strings,
        0 as uint32_t,
    );
    return ret;
}
pub unsafe extern "C" fn zend_string_init_interned_permanent(
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut permanent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut h: zend_ulong = zend_inline_hash_func(str, size);
    ret = zend_interned_string_ht_lookup_ex(h, str, size, &raw mut interned_strings_permanent);
    if !ret.is_null() {
        return ret;
    }
    ret = zend_string_init(str, size, permanent) as *mut zend_string;
    (*ret).h = h;
    return zend_add_interned_string(
        ret,
        &raw mut interned_strings_permanent,
        IS_STR_PERMANENT as uint32_t,
    );
}
pub unsafe extern "C" fn zend_string_init_existing_interned_permanent(
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut permanent: bool,
) -> *mut zend_string {
    let mut h: zend_ulong = zend_inline_hash_func(str, size);
    let mut ret: *mut zend_string =
        zend_interned_string_ht_lookup_ex(h, str, size, &raw mut interned_strings_permanent);
    if !ret.is_null() {
        return ret;
    }
    ret = zend_string_finit(
        str,
        size,
        permanent,
        compiler_globals.interned_strings_fallible,
    ) as *mut zend_string;
    if ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*ret).h = h;
    return ret;
}
pub unsafe extern "C" fn zend_string_init_interned_request(
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut permanent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut h: zend_ulong = zend_inline_hash_func(str, size);
    ret = zend_interned_string_ht_lookup_ex(h, str, size, &raw mut interned_strings_permanent);
    if !ret.is_null() {
        return ret;
    }
    ret =
        zend_interned_string_ht_lookup_ex(h, str, size, &raw mut compiler_globals.interned_strings);
    if !ret.is_null() {
        return ret;
    }
    ret = zend_string_init(str, size, permanent) as *mut zend_string;
    (*ret).h = h;
    return zend_add_interned_string(
        ret,
        &raw mut compiler_globals.interned_strings,
        0 as uint32_t,
    );
}
pub unsafe extern "C" fn zend_string_init_existing_interned_request(
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut permanent: bool,
) -> *mut zend_string {
    let mut h: zend_ulong = zend_inline_hash_func(str, size);
    let mut ret: *mut zend_string =
        zend_interned_string_ht_lookup_ex(h, str, size, &raw mut interned_strings_permanent);
    if !ret.is_null() {
        return ret;
    }
    ret =
        zend_interned_string_ht_lookup_ex(h, str, size, &raw mut compiler_globals.interned_strings);
    if !ret.is_null() {
        return ret;
    }
    ret = zend_string_finit(
        str,
        size,
        permanent,
        compiler_globals.interned_strings_fallible,
    ) as *mut zend_string;
    if ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*ret).h = h;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_activate() {
    zend_init_interned_strings_ht(
        &raw mut compiler_globals.interned_strings,
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_deactivate() {
    zend_hash_destroy(&raw mut compiler_globals.interned_strings);
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_set_request_storage_handlers(
    mut handler: zend_new_interned_string_func_t,
    mut init_handler: zend_string_init_interned_func_t,
    mut init_existing_handler: zend_string_init_existing_interned_func_t,
) {
    interned_string_request_handler = handler;
    interned_string_init_request_handler = init_handler;
    interned_string_init_existing_request_handler = init_existing_handler;
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_switch_storage(mut request: bool) {
    if request {
        zend_new_interned_string = interned_string_request_handler;
        zend_string_init_interned = interned_string_init_request_handler;
        zend_string_init_existing_interned = interned_string_init_existing_request_handler;
    } else {
        zend_new_interned_string = Some(
            zend_new_interned_string_permanent
                as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
        ) as zend_new_interned_string_func_t;
        zend_string_init_interned = Some(
            zend_string_init_interned_permanent
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    bool,
                ) -> *mut zend_string,
        ) as zend_string_init_interned_func_t;
        zend_string_init_existing_interned = Some(
            zend_string_init_existing_interned_permanent
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    bool,
                ) -> *mut zend_string,
        ) as zend_string_init_existing_interned_func_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn _vgr00000ZU_NONE_zend_string_equal_val(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return memcmp(
        &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        &raw const (*s2).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s1).len,
    ) == 0;
}
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn zend_string_equal_val(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    // Fixup: the C original uses a hand-written x86_64 asm loop here, which
    // c2rust translated into an asm! block with invalid operand references.
    // The generic C branch (zend_string.c) is exactly this memcmp, and the
    // asm loop is semantically identical to it.
    return memcmp(
        &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        &raw const (*s2).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s1).len,
    ) == 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_string_concat2(
    mut str1: *const ::core::ffi::c_char,
    mut str1_len: size_t,
    mut str2: *const ::core::ffi::c_char,
    mut str2_len: size_t,
) -> *mut zend_string {
    let mut len: size_t = str1_len.wrapping_add(str2_len);
    let mut res: *mut zend_string =
        zend_string_alloc(len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    memcpy(
        &raw mut (*res).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str1 as *const ::core::ffi::c_void,
        str1_len,
    );
    memcpy(
        (&raw mut (*res).val as *mut ::core::ffi::c_char).offset(str1_len as isize)
            as *mut ::core::ffi::c_void,
        str2 as *const ::core::ffi::c_void,
        str2_len,
    );
    *(&raw mut (*res).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return res as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn zend_string_concat3(
    mut str1: *const ::core::ffi::c_char,
    mut str1_len: size_t,
    mut str2: *const ::core::ffi::c_char,
    mut str2_len: size_t,
    mut str3: *const ::core::ffi::c_char,
    mut str3_len: size_t,
) -> *mut zend_string {
    let mut len: size_t = str1_len.wrapping_add(str2_len).wrapping_add(str3_len);
    let mut res: *mut zend_string =
        zend_string_alloc(len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    memcpy(
        &raw mut (*res).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str1 as *const ::core::ffi::c_void,
        str1_len,
    );
    memcpy(
        (&raw mut (*res).val as *mut ::core::ffi::c_char).offset(str1_len as isize)
            as *mut ::core::ffi::c_void,
        str2 as *const ::core::ffi::c_void,
        str2_len,
    );
    memcpy(
        (&raw mut (*res).val as *mut ::core::ffi::c_char)
            .offset(str1_len as isize)
            .offset(str2_len as isize) as *mut ::core::ffi::c_void,
        str3 as *const ::core::ffi::c_void,
        str3_len,
    );
    *(&raw mut (*res).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return res as *mut zend_string;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);

// ---------------------------------------------------------------------------
// Fixups (hand-written): static inline functions from Zend/zend_string.h that
// c2rust did not emit because nothing in zend_string.c calls them.
// Faithful to the C originals.
// ---------------------------------------------------------------------------

#[inline(always)]
pub unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    // C (zend_string.h): if (!ZSTR_IS_INTERNED(s)) { GC_ADDREF(s); } return s;
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        (*s).gc.refcount = (*s).gc.refcount.wrapping_add(1);
    }
    s
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_dup(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    // C (zend_string.h): if (ZSTR_IS_INTERNED(s)) return s;
    // else return zend_string_init(ZSTR_VAL(s), ZSTR_LEN(s), persistent);
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
        return s;
    }
    zend_string_init(
        &raw const (*s).val as *const ::core::ffi::c_char,
        (*s).len,
        persistent,
    )
}
