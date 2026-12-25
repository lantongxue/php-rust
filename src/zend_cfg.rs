// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_function_entry {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_ini_entry {
    _private: [u8; 0],
}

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

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_vm_stack {
    _private: [u8; 0],
}

extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_optimizer_get_loop_var_def(
        op_array: *const zend_op_array,
        free_opline: *mut zend_op,
    ) -> *mut zend_op;
    fn zend_optimizer_classify_function(name: *mut zend_string, num_args: uint32_t) -> uint32_t;
    static mut executor_globals: zend_executor_globals;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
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
pub type HashPosition = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _HashTableIterator {
    pub ht: *mut HashTable,
    pub pos: HashPosition,
    pub next_copy: uint32_t,
}
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oom_info {
    pub state: zend_oom_state,
    pub lineno: uint32_t,
    pub message: *mut zend_string,
    pub filename: *mut zend_string,
}
pub type zend_oom_info = _zend_oom_info;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_executor_globals {
    pub uninitialized_zval: zval,
    pub error_zval: zval,
    pub symtable_cache: [*mut zend_array; 32],
    pub symtable_cache_limit: *mut *mut zend_array,
    pub symtable_cache_ptr: *mut *mut zend_array,
    pub symbol_table: zend_array,
    pub included_files: HashTable,
    pub bailout: *mut sigjmp_buf,
    pub error_reporting: ::core::ffi::c_int,
    pub fatal_error_backtrace_on: bool,
    pub last_fatal_error_backtrace: zval,
    pub exit_status: ::core::ffi::c_int,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub zend_constants: *mut HashTable,
    pub vm_stack_top: *mut zval,
    pub vm_stack_end: *mut zval,
    pub vm_stack: zend_vm_stack,
    pub vm_stack_page_size: size_t,
    pub current_execute_data: *mut _zend_execute_data,
    pub fake_scope: *const zend_class_entry,
    pub jit_trace_num: uint32_t,
    pub current_observed_frame: *mut zend_execute_data,
    pub ticks_count: ::core::ffi::c_int,
    pub precision: zend_long,
    pub persistent_constants_count: uint32_t,
    pub persistent_functions_count: uint32_t,
    pub persistent_classes_count: uint32_t,
    pub no_extensions: bool,
    pub full_tables_cleanup: bool,
    pub vm_interrupt: zend_atomic_bool,
    pub timed_out: zend_atomic_bool,
    pub in_autoload: *mut HashTable,
    pub hard_timeout: zend_long,
    pub stack_base: *mut ::core::ffi::c_void,
    pub stack_limit: *mut ::core::ffi::c_void,
    pub regular_list: HashTable,
    pub persistent_list: HashTable,
    pub user_error_handler_error_reporting: ::core::ffi::c_int,
    pub exception_ignore_args: bool,
    pub user_error_handler: zval,
    pub user_exception_handler: zval,
    pub user_error_handlers_error_reporting: zend_stack,
    pub user_error_handlers: zend_stack,
    pub user_exception_handlers: zend_stack,
    pub exception_class: *mut zend_class_entry,
    pub error_handling: zend_error_handling_t,
    pub capture_warnings_during_sccp: ::core::ffi::c_int,
    pub timeout_seconds: zend_long,
    pub ini_directives: *mut HashTable,
    pub modified_ini_directives: *mut HashTable,
    pub error_reporting_ini_entry: *mut zend_ini_entry,
    pub objects_store: zend_objects_store,
    pub lazy_objects_store: zend_lazy_objects_store,
    pub exception: *mut zend_object,
    pub prev_exception: *mut zend_object,
    pub opline_before_exception: *const zend_op,
    pub exception_op: [zend_op; 3],
    pub current_module: *mut _zend_module_entry,
    pub active: bool,
    pub flags: uint8_t,
    pub assertions: zend_long,
    pub ht_iterators_count: uint32_t,
    pub ht_iterators_used: uint32_t,
    pub ht_iterators: *mut HashTableIterator,
    pub ht_iterators_slots: [HashTableIterator; 16],
    pub saved_fpu_cw_ptr: *mut ::core::ffi::c_void,
    pub trampoline: zend_function,
    pub call_trampoline_op: zend_op,
    pub weakrefs: HashTable,
    pub exception_string_param_max_len: zend_long,
    pub get_gc_buffer: zend_get_gc_buffer,
    pub main_fiber_context: *mut zend_fiber_context,
    pub current_fiber_context: *mut zend_fiber_context,
    pub active_fiber: *mut zend_fiber,
    pub fiber_stack_size: size_t,
    pub record_errors: bool,
    pub num_errors: uint32_t,
    pub errors: *mut *mut zend_error_info,
    pub filename_override: *mut zend_string,
    pub lineno_override: zend_long,
    pub call_stack: zend_call_stack,
    pub max_allowed_stack_size: zend_long,
    pub reserved_stack_size: zend_ulong,
    pub strtod_state: zend_strtod_state,
    pub reserved: [*mut ::core::ffi::c_void; 6],
    pub delayed_oom: zend_oom_info,
}
pub type zend_strtod_state = _zend_strtod_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_vm_stack = *mut _zend_vm_stack;
pub type zend_executor_globals = _zend_executor_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_basic_block {
    pub successors: *mut ::core::ffi::c_int,
    pub flags: uint32_t,
    pub start: uint32_t,
    pub len: uint32_t,
    pub successors_count: ::core::ffi::c_int,
    pub predecessors_count: ::core::ffi::c_int,
    pub predecessor_offset: ::core::ffi::c_int,
    pub idom: ::core::ffi::c_int,
    pub loop_header: ::core::ffi::c_int,
    pub level: ::core::ffi::c_int,
    pub children: ::core::ffi::c_int,
    pub next_child: ::core::ffi::c_int,
    pub successors_storage: [::core::ffi::c_int; 2],
}
pub type zend_basic_block = _zend_basic_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_cfg {
    pub blocks_count: ::core::ffi::c_int,
    pub edges_count: ::core::ffi::c_int,
    pub blocks: *mut zend_basic_block,
    pub predecessors: *mut ::core::ffi::c_int,
    pub map: *mut uint32_t,
    pub flags: uint32_t,
}
pub type zend_cfg = _zend_cfg;
pub type zend_worklist_stack = _zend_worklist_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_worklist_stack {
    pub buf: *mut ::core::ffi::c_int,
    pub len: ::core::ffi::c_int,
    pub capacity: ::core::ffi::c_int,
}
pub type zend_worklist = _zend_worklist;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_worklist {
    pub visited: zend_bitset,
    pub stack: zend_worklist_stack,
}
pub type zend_bitset = *mut zend_ulong;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_FETCH_GLOBAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_FETCH_LOCAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_FETCH_GLOBAL_LOCK: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_LAST_CATCH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FREE_ON_RETURN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FREE_SWITCH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_THROW_IS_EXPR: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const ZEND_JMP: ::core::ffi::c_int = 42 as ::core::ffi::c_int;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44;
pub const ZEND_JMPZ_EX: ::core::ffi::c_int = 46;
pub const ZEND_JMPNZ_EX: ::core::ffi::c_int = 47;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const ZEND_INIT_FCALL: ::core::ffi::c_int = 61;
pub const ZEND_RETURN: ::core::ffi::c_int = 62;
pub const ZEND_RECV: ::core::ffi::c_int = 63 as ::core::ffi::c_int;
pub const ZEND_RECV_INIT: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const ZEND_INIT_NS_FCALL_BY_NAME: ::core::ffi::c_int = 69 as ::core::ffi::c_int;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_INCLUDE_OR_EVAL: ::core::ffi::c_int = 73 as ::core::ffi::c_int;
pub const ZEND_UNSET_VAR: ::core::ffi::c_int = 74;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78;
pub const ZEND_FETCH_R: ::core::ffi::c_int = 80;
pub const ZEND_FETCH_W: ::core::ffi::c_int = 83;
pub const ZEND_FETCH_RW: ::core::ffi::c_int = 86;
pub const ZEND_FETCH_IS: ::core::ffi::c_int = 89;
pub const ZEND_FETCH_FUNC_ARG: ::core::ffi::c_int = 92;
pub const ZEND_FETCH_UNSET: ::core::ffi::c_int = 95;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101;
pub const ZEND_EXT_FCALL_BEGIN: ::core::ffi::c_int = 102;
pub const ZEND_EXT_FCALL_END: ::core::ffi::c_int = 103;
pub const ZEND_CATCH: ::core::ffi::c_int = 107;
pub const ZEND_THROW: ::core::ffi::c_int = 108;
pub const ZEND_RETURN_BY_REF: ::core::ffi::c_int = 111;
pub const ZEND_ISSET_ISEMPTY_VAR: ::core::ffi::c_int = 114;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126;
pub const ZEND_FE_FREE: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130 as ::core::ffi::c_int;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131 as ::core::ffi::c_int;
pub const ZEND_GENERATOR_CREATE: ::core::ffi::c_int = 139 as ::core::ffi::c_int;
pub const ZEND_ASSERT_CHECK: ::core::ffi::c_int = 151;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_YIELD: ::core::ffi::c_int = 160 as ::core::ffi::c_int;
pub const ZEND_GENERATOR_RETURN: ::core::ffi::c_int = 161;
pub const ZEND_FAST_CALL: ::core::ffi::c_int = 162;
pub const ZEND_FAST_RET: ::core::ffi::c_int = 163;
pub const ZEND_YIELD_FROM: ::core::ffi::c_int = 166 as ::core::ffi::c_int;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_FUNC_GET_ARGS: ::core::ffi::c_int = 172;
pub const ZEND_SWITCH_LONG: ::core::ffi::c_int = 187 as ::core::ffi::c_int;
pub const ZEND_SWITCH_STRING: ::core::ffi::c_int = 188 as ::core::ffi::c_int;
pub const ZEND_MATCH: ::core::ffi::c_int = 195 as ::core::ffi::c_int;
pub const ZEND_MATCH_ERROR: ::core::ffi::c_int = 197;
pub const ZEND_JMP_NULL: ::core::ffi::c_int = 198;
pub const ZEND_VERIFY_NEVER_TYPE: ::core::ffi::c_int = 201;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_JMP_FRAMELESS: ::core::ffi::c_int = 208;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h: res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    // (Same replacement as round 3's fixup-zend_API.py.)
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
unsafe extern "C" fn zend_mark_reachable(
    mut opcodes: *mut zend_op,
    mut cfg: *mut zend_cfg,
    mut b: *mut zend_basic_block,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut blocks: *mut zend_basic_block = (*cfg).blocks;
    let mut work: zend_worklist = _zend_worklist {
        visited: ::core::ptr::null_mut::<zend_ulong>(),
        stack: _zend_worklist_stack {
            buf: ::core::ptr::null_mut::<::core::ffi::c_int>(),
            len: 0,
            capacity: 0,
        },
    };
    let mut list_use_heap: bool = false;
    list_use_heap = (((::core::mem::size_of::<::core::ffi::c_int>() as usize)
        .wrapping_mul((*cfg).blocks_count as usize)
        .wrapping_add(8 as ::core::ffi::c_int as usize)
        .wrapping_sub(1 as usize)
        & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
    .wrapping_add(
        (::core::mem::size_of::<zend_ulong>() as usize)
            .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
    ) > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    work.stack.buf = (if crate::zend_type_core::value_is_nonzero(list_use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 8 as usize
            {
                _emalloc_8()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 16 as usize
            {
                _emalloc_16()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 24 as usize
            {
                _emalloc_24()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 32 as usize
            {
                _emalloc_32()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 40 as usize
            {
                _emalloc_40()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 48 as usize
            {
                _emalloc_48()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 56 as usize
            {
                _emalloc_56()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 64 as usize
            {
                _emalloc_64()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 80 as usize
            {
                _emalloc_80()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 96 as usize
            {
                _emalloc_96()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 112 as usize
            {
                _emalloc_112()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 128 as usize
            {
                _emalloc_128()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 160 as usize
            {
                _emalloc_160()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 192 as usize
            {
                _emalloc_192()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 224 as usize
            {
                _emalloc_224()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 256 as usize
            {
                _emalloc_256()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 320 as usize
            {
                _emalloc_320()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 384 as usize
            {
                _emalloc_384()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 448 as usize
            {
                _emalloc_448()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 512 as usize
            {
                _emalloc_512()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 640 as usize
            {
                _emalloc_640()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 768 as usize
            {
                _emalloc_768()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 896 as usize
            {
                _emalloc_896()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 1024 as usize
            {
                _emalloc_1024()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 1280 as usize
            {
                _emalloc_1280()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 1536 as usize
            {
                _emalloc_1536()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 1792 as usize
            {
                _emalloc_1792()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 2048 as usize
            {
                _emalloc_2048()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 2560 as usize
            {
                _emalloc_2560()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 3072 as usize
            {
                _emalloc_3072()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*cfg).blocks_count as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t))
                    .wrapping_add(
                        (::core::mem::size_of::<zend_ulong>() as size_t).wrapping_mul(
                            zend_bitset_len((*cfg).blocks_count as uint32_t) as size_t,
                        ),
                    ),
                )
            } else {
                _emalloc_huge(
                    ((::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*cfg).blocks_count as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t))
                    .wrapping_add(
                        (::core::mem::size_of::<zend_ulong>() as size_t).wrapping_mul(
                            zend_bitset_len((*cfg).blocks_count as uint32_t) as size_t,
                        ),
                    ),
                )
            }
        } else {
            _emalloc(
                ((::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((*cfg).blocks_count as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t))
                .wrapping_add(
                    (::core::mem::size_of::<zend_ulong>() as size_t)
                        .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as size_t),
                ),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_int;
    work.stack.len = 0 as ::core::ffi::c_int;
    work.stack.capacity = (*cfg).blocks_count;
    work.visited = (work.stack.buf as *mut ::core::ffi::c_char).offset(
        ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cfg).blocks_count as usize)
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as usize)
            & ZEND_MM_ALIGNMENT_MASK) as isize,
    ) as zend_bitset;
    memset(
        work.visited as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<zend_ulong>() as size_t)
            .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as size_t),
    );
    zend_worklist_push(
        &raw mut work,
        b.offset_from((*cfg).blocks) as ::core::ffi::c_long as ::core::ffi::c_int,
    );
    while zend_worklist_len(&raw mut work) != 0 {
        let mut i: ::core::ffi::c_int = 0;
        b = (*cfg)
            .blocks
            .offset(zend_worklist_pop(&raw mut work) as isize);
        (*b).flags = ((*b).flags as ::core::ffi::c_uint | ZEND_BB_REACHABLE) as uint32_t;
        if (*b).successors_count == 0 as ::core::ffi::c_int {
            (*b).flags |= ZEND_BB_EXIT as uint32_t;
        } else {
            i = 0 as ::core::ffi::c_int;
            while i < (*b).successors_count {
                let mut succ: *mut zend_basic_block =
                    blocks.offset(*(*b).successors.offset(i as isize) as isize);
                if crate::zend_type_core::value_is_nonzero((*b).len) {
                    let mut opcode: uint8_t = (*opcodes.offset(
                        (*b).start
                            .wrapping_add((*b).len)
                            .wrapping_sub(1 as uint32_t) as isize,
                    ))
                    .opcode;
                    if opcode as ::core::ffi::c_int == ZEND_MATCH {
                        (*succ).flags |= ZEND_BB_TARGET as uint32_t;
                    } else if opcode as ::core::ffi::c_int == ZEND_SWITCH_LONG
                        || opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
                    {
                        if i == (*b).successors_count - 1 as ::core::ffi::c_int {
                            (*succ).flags |= (ZEND_BB_FOLLOW | ZEND_BB_TARGET) as uint32_t;
                        } else {
                            (*succ).flags |= ZEND_BB_TARGET as uint32_t;
                        }
                    } else if (*b).successors_count == 1 as ::core::ffi::c_int {
                        if opcode as ::core::ffi::c_int == ZEND_JMP {
                            (*succ).flags |= ZEND_BB_TARGET as uint32_t;
                        } else {
                            (*succ).flags |= ZEND_BB_FOLLOW as uint32_t;
                            if crate::zend_type_core::flags_any_set((*cfg).flags, ZEND_CFG_STACKLESS as uint32_t) {
                                if opcode as ::core::ffi::c_int == ZEND_INCLUDE_OR_EVAL
                                    || opcode as ::core::ffi::c_int == ZEND_GENERATOR_CREATE
                                    || opcode as ::core::ffi::c_int == ZEND_YIELD
                                    || opcode as ::core::ffi::c_int == ZEND_YIELD_FROM
                                    || opcode as ::core::ffi::c_int == ZEND_DO_FCALL
                                    || opcode as ::core::ffi::c_int == ZEND_DO_UCALL
                                    || opcode as ::core::ffi::c_int == ZEND_DO_FCALL_BY_NAME
                                {
                                    (*succ).flags |= ZEND_BB_ENTRY as uint32_t;
                                }
                            }
                            if crate::zend_type_core::flags_any_set((*cfg).flags, ZEND_CFG_RECV_ENTRY as uint32_t) {
                                if opcode as ::core::ffi::c_int == ZEND_RECV
                                    || opcode as ::core::ffi::c_int == ZEND_RECV_INIT
                                {
                                    (*succ).flags |= ZEND_BB_RECV_ENTRY as uint32_t;
                                }
                            }
                        }
                    } else if i == 0 as ::core::ffi::c_int {
                        (*succ).flags |= ZEND_BB_TARGET as uint32_t;
                    } else {
                        (*succ).flags |= ZEND_BB_FOLLOW as uint32_t;
                    }
                } else {
                    (*succ).flags |= ZEND_BB_FOLLOW as uint32_t;
                }
                if crate::zend_type_core::flags_are_clear((*succ).flags, ZEND_BB_REACHABLE as uint32_t) {
                    zend_worklist_push(
                        &raw mut work,
                        succ.offset_from((*cfg).blocks) as ::core::ffi::c_long
                            as ::core::ffi::c_int,
                    );
                }
                i += 1;
            }
        }
    }
    if list_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(work.stack.buf as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn zend_mark_reachable_blocks(
    mut op_array: *const zend_op_array,
    mut cfg: *mut zend_cfg,
    mut start: ::core::ffi::c_int,
) {
    let mut blocks: *mut zend_basic_block = (*cfg).blocks;
    (*blocks.offset(start as isize)).flags = ZEND_BB_START as uint32_t;
    zend_mark_reachable((*op_array).opcodes, cfg, blocks.offset(start as isize));
    if crate::zend_type_core::value_is_nonzero((*op_array).last_try_catch) {
        let mut b: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
        let mut j: ::core::ffi::c_int = 0;
        let mut changed: ::core::ffi::c_int = 0;
        let mut block_map: *mut uint32_t = (*cfg).map;
        loop {
            changed = 0 as ::core::ffi::c_int;
            j = 0 as ::core::ffi::c_int;
            while j < (*op_array).last_try_catch {
                b = blocks.offset(
                    *block_map
                        .offset((*(*op_array).try_catch_array.offset(j as isize)).try_op as isize)
                        as isize,
                );
                if crate::zend_type_core::flags_are_clear((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
                    let mut end: *mut zend_basic_block =
                        ::core::ptr::null_mut::<zend_basic_block>();
                    if (*(*op_array).try_catch_array.offset(j as isize)).catch_op != 0 {
                        end = blocks.offset(*block_map.offset(
                            (*(*op_array).try_catch_array.offset(j as isize)).catch_op as isize,
                        ) as isize);
                        while b != end {
                            if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
                                (*(*op_array).try_catch_array.offset(j as isize)).try_op =
                                    (*b).start;
                                break;
                            } else {
                                b = b.offset(1);
                            }
                        }
                    }
                    b =
                        blocks.offset(*block_map.offset(
                            (*(*op_array).try_catch_array.offset(j as isize)).try_op as isize,
                        ) as isize);
                    if crate::zend_type_core::flags_are_clear((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
                        if (*(*op_array).try_catch_array.offset(j as isize)).finally_op != 0 {
                            end = blocks.offset(*block_map.offset(
                                (*(*op_array).try_catch_array.offset(j as isize)).finally_op
                                    as isize,
                            ) as isize);
                            while b != end {
                                if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
                                    (*(*op_array).try_catch_array.offset(j as isize)).try_op =
                                        if (*(*op_array).try_catch_array.offset(j as isize))
                                            .catch_op
                                            != 0
                                        {
                                            (*(*op_array).try_catch_array.offset(j as isize))
                                                .catch_op
                                        } else {
                                            (*b).start
                                        };
                                    changed = 1 as ::core::ffi::c_int;
                                    zend_mark_reachable(
                                        (*op_array).opcodes,
                                        cfg,
                                        blocks.offset(*block_map.offset(
                                            (*(*op_array).try_catch_array.offset(j as isize)).try_op
                                                as isize,
                                        )
                                            as isize),
                                    );
                                    break;
                                } else {
                                    b = b.offset(1);
                                }
                            }
                        }
                    }
                }
                b = blocks.offset(
                    *block_map
                        .offset((*(*op_array).try_catch_array.offset(j as isize)).try_op as isize)
                        as isize,
                );
                if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
                    (*b).flags |= ZEND_BB_TRY as uint32_t;
                    if (*(*op_array).try_catch_array.offset(j as isize)).catch_op != 0 {
                        b = blocks.offset(*block_map.offset(
                            (*(*op_array).try_catch_array.offset(j as isize)).catch_op as isize,
                        ) as isize);
                        (*b).flags |= ZEND_BB_CATCH as uint32_t;
                        if crate::zend_type_core::flags_are_clear((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
                            changed = 1 as ::core::ffi::c_int;
                            zend_mark_reachable((*op_array).opcodes, cfg, b);
                        }
                    }
                    if (*(*op_array).try_catch_array.offset(j as isize)).finally_op != 0 {
                        b = blocks.offset(*block_map.offset(
                            (*(*op_array).try_catch_array.offset(j as isize)).finally_op as isize,
                        ) as isize);
                        (*b).flags |= ZEND_BB_FINALLY as uint32_t;
                        if crate::zend_type_core::flags_are_clear((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
                            changed = 1 as ::core::ffi::c_int;
                            zend_mark_reachable((*op_array).opcodes, cfg, b);
                        }
                    }
                    if (*(*op_array).try_catch_array.offset(j as isize)).finally_end != 0 {
                        b = blocks.offset(*block_map.offset(
                            (*(*op_array).try_catch_array.offset(j as isize)).finally_end as isize,
                        ) as isize);
                        (*b).flags |= ZEND_BB_FINALLY_END as uint32_t;
                        if crate::zend_type_core::flags_are_clear((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
                            changed = 1 as ::core::ffi::c_int;
                            zend_mark_reachable((*op_array).opcodes, cfg, b);
                        }
                    }
                } else {
                    (*(*op_array).try_catch_array.offset(j as isize)).catch_op != 0;
                    (*(*op_array).try_catch_array.offset(j as isize)).finally_op != 0;
                    (*(*op_array).try_catch_array.offset(j as isize)).finally_end != 0;
                }
                j += 1;
            }
            if !(crate::zend_type_core::value_is_nonzero(changed)) {
                break;
            }
        }
    }
    if crate::zend_type_core::flags_any_set((*cfg).flags, ZEND_FUNC_FREE_LOOP_VAR as uint32_t) {
        let mut b_0: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
        let mut j_0: ::core::ffi::c_int = 0;
        let mut block_map_0: *mut uint32_t = (*cfg).map;
        b_0 = blocks;
        while b_0 < blocks.offset((*cfg).blocks_count as isize) {
            if !(crate::zend_type_core::flags_any_set((*b_0).flags, ZEND_BB_REACHABLE as uint32_t)) {
                j_0 = (*b_0).start as ::core::ffi::c_int;
                while (j_0 as uint32_t) < (*b_0).start.wrapping_add((*b_0).len) {
                    let mut opline: *mut zend_op =
                        (*op_array).opcodes.offset(j_0 as isize) as *mut zend_op;
                    if zend_optimizer_is_loop_var_free(opline) {
                        let mut def_opline: *mut zend_op =
                            zend_optimizer_get_loop_var_def(op_array, opline);
                        if crate::zend_type_core::ptr_is_present(def_opline.is_null()) {
                            let mut def_block: uint32_t = *block_map_0
                                .offset(def_opline.offset_from((*op_array).opcodes)
                                    as ::core::ffi::c_long
                                    as isize);
                            if crate::zend_type_core::flags_any_set((*blocks.offset(def_block as isize)).flags, ZEND_BB_REACHABLE as uint32_t)
                            {
                                (*b_0).flags |= ZEND_BB_UNREACHABLE_FREE as uint32_t;
                                break;
                            }
                        }
                    }
                    j_0 += 1;
                }
            }
            b_0 = b_0.offset(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_cfg_remark_reachable_blocks(
    mut op_array: *const zend_op_array,
    mut cfg: *mut zend_cfg,
) {
    let mut blocks: *mut zend_basic_block = (*cfg).blocks;
    let mut i: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < (*cfg).blocks_count {
        if crate::zend_type_core::flags_any_set((*blocks.offset(i as isize)).flags, ZEND_BB_REACHABLE as uint32_t) {
            start = i;
            i += 1;
            break;
        } else {
            i += 1;
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*cfg).blocks_count {
        (*blocks.offset(i as isize)).flags = 0 as uint32_t;
        i += 1;
    }
    zend_mark_reachable_blocks(op_array, cfg, start);
}
unsafe extern "C" fn initialize_block(mut block: *mut zend_basic_block) {
    (*block).flags = 0 as uint32_t;
    (*block).successors = &raw mut (*block).successors_storage as *mut ::core::ffi::c_int;
    (*block).successors_count = 0 as ::core::ffi::c_int;
    (*block).predecessors_count = 0 as ::core::ffi::c_int;
    (*block).predecessor_offset = -(1 as ::core::ffi::c_int);
    (*block).idom = -(1 as ::core::ffi::c_int);
    (*block).loop_header = -(1 as ::core::ffi::c_int);
    (*block).level = -(1 as ::core::ffi::c_int);
    (*block).children = -(1 as ::core::ffi::c_int);
    (*block).next_child = -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zend_build_cfg(
    mut arena: *mut *mut zend_arena,
    mut op_array: *const zend_op_array,
    mut build_flags: uint32_t,
    mut cfg: *mut zend_cfg,
) {
    let mut flags: uint32_t = 0 as uint32_t;
    let mut i: uint32_t = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut block_map: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut fn_0: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut blocks_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut blocks: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut extra_entry_block: bool = 0 as ::core::ffi::c_int != 0;
    (*cfg).flags = build_flags & (ZEND_CFG_STACKLESS | ZEND_CFG_RECV_ENTRY) as uint32_t;
    block_map = zend_arena_calloc(
        arena,
        (*op_array).last as size_t,
        ::core::mem::size_of::<uint32_t>() as size_t,
    ) as *mut uint32_t;
    (*cfg).map = block_map;
    if *block_map.offset(0 as ::core::ffi::c_int as isize) == 0 {
        blocks_count += 1;
    }
    let ref mut fresh6 = *block_map.offset(0 as ::core::ffi::c_int as isize);
    *fresh6 = (*fresh6).wrapping_add(1);
    i = 0 as uint32_t;
    while i < (*op_array).last {
        let mut opline: *mut zend_op = (*op_array).opcodes.offset(i as isize);
        let mut current_block_187: u64;
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_RECV | ZEND_RECV_INIT => {
                if crate::zend_type_core::flags_any_set(build_flags, ZEND_CFG_RECV_ENTRY as uint32_t) {
                    if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                        blocks_count += 1;
                    }
                    let ref mut fresh7 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                    *fresh7 = (*fresh7).wrapping_add(1);
                }
                current_block_187 = 9974864727789713748;
            }
            ZEND_RETURN | ZEND_RETURN_BY_REF | ZEND_GENERATOR_RETURN | ZEND_VERIFY_NEVER_TYPE => {
                if i.wrapping_add(1 as uint32_t) < (*op_array).last {
                    if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                        blocks_count += 1;
                    }
                    let ref mut fresh8 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                    *fresh8 = (*fresh8).wrapping_add(1);
                }
                current_block_187 = 9974864727789713748;
            }
            ZEND_MATCH_ERROR | ZEND_THROW => {
                if (*opline).extended_value != ZEND_THROW_IS_EXPR as uint32_t
                    && i.wrapping_add(1 as uint32_t) < (*op_array).last
                {
                    if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                        blocks_count += 1;
                    }
                    let ref mut fresh9 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                    *fresh9 = (*fresh9).wrapping_add(1);
                }
                current_block_187 = 9974864727789713748;
            }
            ZEND_INCLUDE_OR_EVAL => {
                flags |= ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t;
                current_block_187 = 6464123488571657260;
            }
            ZEND_GENERATOR_CREATE | ZEND_YIELD | ZEND_YIELD_FROM => {
                current_block_187 = 6464123488571657260;
            }
            ZEND_DO_FCALL | ZEND_DO_UCALL | ZEND_DO_FCALL_BY_NAME => {
                flags |= ZEND_FUNC_HAS_CALLS as uint32_t;
                if crate::zend_type_core::flags_any_set(build_flags, ZEND_CFG_STACKLESS as uint32_t) {
                    if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                        blocks_count += 1;
                    }
                    let ref mut fresh11 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                    *fresh11 = (*fresh11).wrapping_add(1);
                }
                current_block_187 = 9974864727789713748;
            }
            ZEND_DO_ICALL => {
                flags |= ZEND_FUNC_HAS_CALLS as uint32_t;
                current_block_187 = 9974864727789713748;
            }
            ZEND_INIT_FCALL | ZEND_INIT_NS_FCALL_BY_NAME => {
                zv = if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                    (opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op2.constant as int32_t as isize)
                        as *mut zval
                } else {
                    (*op_array).literals.offset((*opline).op2.constant as isize)
                };
                if (*opline).opcode as ::core::ffi::c_int == ZEND_INIT_NS_FCALL_BY_NAME {
                    zv = zv.offset(2 as ::core::ffi::c_int as isize);
                }
                fn_0 = zend_hash_find_ptr(
                    executor_globals.function_table,
                    (*zv).value.str_0 as *mut zend_string,
                ) as *mut zend_function;
                if crate::zend_type_core::ptr_is_present(fn_0.is_null()) {
                    if (*fn_0).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
                        flags |= zend_optimizer_classify_function(
                            (*zv).value.str_0 as *mut zend_string,
                            (*opline).extended_value,
                        );
                    }
                }
                current_block_187 = 9974864727789713748;
            }
            ZEND_FAST_CALL => {
                if *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                ) == 0
                {
                    blocks_count += 1;
                }
                let ref mut fresh12 = *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                );
                *fresh12 = (*fresh12).wrapping_add(1);
                if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                    blocks_count += 1;
                }
                let ref mut fresh13 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                *fresh13 = (*fresh13).wrapping_add(1);
                current_block_187 = 9974864727789713748;
            }
            ZEND_FAST_RET => {
                if i.wrapping_add(1 as uint32_t) < (*op_array).last {
                    if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                        blocks_count += 1;
                    }
                    let ref mut fresh14 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                    *fresh14 = (*fresh14).wrapping_add(1);
                }
                current_block_187 = 9974864727789713748;
            }
            ZEND_JMP => {
                if *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                ) == 0
                {
                    blocks_count += 1;
                }
                let ref mut fresh15 = *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                );
                *fresh15 = (*fresh15).wrapping_add(1);
                if i.wrapping_add(1 as uint32_t) < (*op_array).last {
                    if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                        blocks_count += 1;
                    }
                    let ref mut fresh16 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                    *fresh16 = (*fresh16).wrapping_add(1);
                }
                current_block_187 = 9974864727789713748;
            }
            ZEND_JMPZ
            | ZEND_JMPNZ
            | ZEND_JMPZ_EX
            | ZEND_JMPNZ_EX
            | ZEND_JMP_SET
            | ZEND_COALESCE
            | ZEND_ASSERT_CHECK
            | ZEND_JMP_NULL
            | ZEND_BIND_INIT_STATIC_OR_JMP
            | ZEND_JMP_FRAMELESS => {
                if *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                ) == 0
                {
                    blocks_count += 1;
                }
                let ref mut fresh17 = *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                );
                *fresh17 = (*fresh17).wrapping_add(1);
                if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                    blocks_count += 1;
                }
                let ref mut fresh18 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                *fresh18 = (*fresh18).wrapping_add(1);
                current_block_187 = 9974864727789713748;
            }
            ZEND_CATCH => {
                if crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_LAST_CATCH as uint32_t) {
                    if *block_map.offset(
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) == 0
                    {
                        blocks_count += 1;
                    }
                    let ref mut fresh19 = *block_map.offset(
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    );
                    *fresh19 = (*fresh19).wrapping_add(1);
                }
                if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                    blocks_count += 1;
                }
                let ref mut fresh20 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                *fresh20 = (*fresh20).wrapping_add(1);
                current_block_187 = 9974864727789713748;
            }
            ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
                if *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                ) == 0
                {
                    blocks_count += 1;
                }
                let ref mut fresh21 = *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                );
                *fresh21 = (*fresh21).wrapping_add(1);
                if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                    blocks_count += 1;
                }
                let ref mut fresh22 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                *fresh22 = (*fresh22).wrapping_add(1);
                current_block_187 = 9974864727789713748;
            }
            ZEND_FE_RESET_R | ZEND_FE_RESET_RW => {
                if *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                ) == 0
                {
                    blocks_count += 1;
                }
                let ref mut fresh23 = *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                );
                *fresh23 = (*fresh23).wrapping_add(1);
                if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                    blocks_count += 1;
                }
                let ref mut fresh24 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                *fresh24 = (*fresh24).wrapping_add(1);
                current_block_187 = 9974864727789713748;
            }
            ZEND_SWITCH_LONG | ZEND_SWITCH_STRING | ZEND_MATCH => {
                let mut jumptable: *mut HashTable = (*if (*op_array).fn_flags
                    & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                    != 0
                {
                    (opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op2.constant as int32_t as isize)
                        as *mut zval
                } else {
                    (*op_array).literals.offset((*opline).op2.constant as isize)
                })
                .value
                .arr as *mut HashTable;
                let mut zv_0: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut __ht: *const HashTable = jumptable;
                let mut _count: uint32_t = (*__ht).nNumUsed;
                let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
                    ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
                );
                let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
                while crate::zend_type_core::value_is_positive(_count) {
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        zv_0 = _z;
                        if *block_map.offset(
                            ((opline as *mut ::core::ffi::c_char)
                                .offset((*zv_0).value.lval as ::core::ffi::c_int as isize)
                                as *mut zend_op)
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as isize,
                        ) == 0
                        {
                            blocks_count += 1;
                        }
                        let ref mut fresh25 = *block_map.offset(
                            ((opline as *mut ::core::ffi::c_char)
                                .offset((*zv_0).value.lval as ::core::ffi::c_int as isize)
                                as *mut zend_op)
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as isize,
                        );
                        *fresh25 = (*fresh25).wrapping_add(1);
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
                if *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                ) == 0
                {
                    blocks_count += 1;
                }
                let ref mut fresh26 = *block_map.offset(
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                );
                *fresh26 = (*fresh26).wrapping_add(1);
                if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                    blocks_count += 1;
                }
                let ref mut fresh27 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                *fresh27 = (*fresh27).wrapping_add(1);
                current_block_187 = 9974864727789713748;
            }
            ZEND_FETCH_R
            | ZEND_FETCH_W
            | ZEND_FETCH_RW
            | ZEND_FETCH_FUNC_ARG
            | ZEND_FETCH_IS
            | ZEND_FETCH_UNSET
            | ZEND_UNSET_VAR
            | ZEND_ISSET_ISEMPTY_VAR => {
                if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_FETCH_LOCAL as uint32_t) {
                    flags |= ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t;
                } else if (*opline).extended_value
                    & (ZEND_FETCH_GLOBAL | ZEND_FETCH_GLOBAL_LOCK) as uint32_t
                    != 0
                    && crate::zend_type_core::ptr_is_absent((*op_array).function_name.is_null())
                {
                    flags |= ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t;
                }
                current_block_187 = 9974864727789713748;
            }
            ZEND_FUNC_GET_ARGS => {
                flags |= ZEND_FUNC_VARARG as uint32_t;
                current_block_187 = 9974864727789713748;
            }
            ZEND_EXT_STMT => {
                flags |= ZEND_FUNC_HAS_EXTENDED_STMT as uint32_t;
                current_block_187 = 9974864727789713748;
            }
            ZEND_EXT_FCALL_BEGIN | ZEND_EXT_FCALL_END => {
                flags |= ZEND_FUNC_HAS_EXTENDED_FCALL as uint32_t;
                current_block_187 = 9974864727789713748;
            }
            ZEND_FREE | ZEND_FE_FREE => {
                if crate::zend_type_core::value_is_nonzero(zend_optimizer_is_loop_var_free(opline) as ::core::ffi::c_int)
                    && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                        as ::core::ffi::c_int
                        != ZEND_MATCH_ERROR
                        || (*opline.offset(-(1 as ::core::ffi::c_int as isize))).extended_value
                            != ZEND_THROW_IS_EXPR as uint32_t)
                {
                    if *block_map.offset(i as isize) == 0 {
                        blocks_count += 1;
                    }
                    let ref mut fresh28 = *block_map.offset(i as isize);
                    *fresh28 = (*fresh28).wrapping_add(1);
                    flags |= ZEND_FUNC_FREE_LOOP_VAR as uint32_t;
                }
                current_block_187 = 9974864727789713748;
            }
            _ => {
                current_block_187 = 9974864727789713748;
            }
        }
        match current_block_187 {
            6464123488571657260 => {
                if crate::zend_type_core::flags_any_set(build_flags, ZEND_CFG_STACKLESS as uint32_t) {
                    if *block_map.offset(i.wrapping_add(1 as uint32_t) as isize) == 0 {
                        blocks_count += 1;
                    }
                    let ref mut fresh10 = *block_map.offset(i.wrapping_add(1 as uint32_t) as isize);
                    *fresh10 = (*fresh10).wrapping_add(1);
                }
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    if crate::zend_type_core::flags_any_set(build_flags, ZEND_CFG_NO_ENTRY_PREDECESSORS as uint32_t)
        && crate::zend_type_core::value_is_positive((*op_array).last)
        && *block_map.offset(0 as ::core::ffi::c_int as isize) > 1 as uint32_t
    {
        extra_entry_block = 1 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::value_is_nonzero((*op_array).last_try_catch) {
        j = 0 as ::core::ffi::c_int;
        while j < (*op_array).last_try_catch {
            if *block_map.offset((*(*op_array).try_catch_array.offset(j as isize)).try_op as isize)
                == 0
            {
                blocks_count += 1;
            }
            let ref mut fresh29 = *block_map
                .offset((*(*op_array).try_catch_array.offset(j as isize)).try_op as isize);
            *fresh29 = (*fresh29).wrapping_add(1);
            if (*(*op_array).try_catch_array.offset(j as isize)).catch_op != 0 {
                if *block_map
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).catch_op as isize)
                    == 0
                {
                    blocks_count += 1;
                }
                let ref mut fresh30 = *block_map
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).catch_op as isize);
                *fresh30 = (*fresh30).wrapping_add(1);
            }
            if (*(*op_array).try_catch_array.offset(j as isize)).finally_op != 0 {
                if *block_map
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).finally_op as isize)
                    == 0
                {
                    blocks_count += 1;
                }
                let ref mut fresh31 = *block_map
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).finally_op as isize);
                *fresh31 = (*fresh31).wrapping_add(1);
            }
            if (*(*op_array).try_catch_array.offset(j as isize)).finally_end != 0 {
                if *block_map
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).finally_end as isize)
                    == 0
                {
                    blocks_count += 1;
                }
                let ref mut fresh32 = *block_map
                    .offset((*(*op_array).try_catch_array.offset(j as isize)).finally_end as isize);
                *fresh32 = (*fresh32).wrapping_add(1);
            }
            j += 1;
        }
    }
    blocks_count += extra_entry_block as ::core::ffi::c_int;
    (*cfg).blocks_count = blocks_count;
    blocks = zend_arena_calloc(
        arena,
        ::core::mem::size_of::<zend_basic_block>() as size_t,
        blocks_count as size_t,
    ) as *mut zend_basic_block;
    (*cfg).blocks = blocks;
    blocks_count = -(1 as ::core::ffi::c_int);
    if extra_entry_block {
        initialize_block(blocks.offset(0 as ::core::ffi::c_int as isize) as *mut zend_basic_block);
        (*blocks.offset(0 as ::core::ffi::c_int as isize)).start = 0 as uint32_t;
        (*blocks.offset(0 as ::core::ffi::c_int as isize)).len = 0 as uint32_t;
        blocks_count += 1;
    }
    i = 0 as uint32_t;
    while i < (*op_array).last {
        if *block_map.offset(i as isize) != 0 {
            if blocks_count >= 0 as ::core::ffi::c_int {
                (*blocks.offset(blocks_count as isize)).len =
                    i.wrapping_sub((*blocks.offset(blocks_count as isize)).start);
            }
            blocks_count += 1;
            initialize_block(blocks.offset(blocks_count as isize) as *mut zend_basic_block);
            (*blocks.offset(blocks_count as isize)).start = i;
        }
        *block_map.offset(i as isize) = blocks_count as uint32_t;
        i = i.wrapping_add(1);
    }
    (*blocks.offset(blocks_count as isize)).len =
        i.wrapping_sub((*blocks.offset(blocks_count as isize)).start);
    blocks_count += 1;
    j = 0 as ::core::ffi::c_int;
    while j < blocks_count {
        let mut block: *mut zend_basic_block = blocks.offset(j as isize) as *mut zend_basic_block;
        let mut opline_0: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
        if crate::zend_type_core::value_is_zero((*block).len) {
            (*block).successors_count = 1 as ::core::ffi::c_int;
            *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                j + 1 as ::core::ffi::c_int;
        } else {
            opline_0 = (*op_array)
                .opcodes
                .offset((*block).start as isize)
                .offset((*block).len as isize)
                .offset(-(1 as ::core::ffi::c_int as isize));
            match (*opline_0).opcode as ::core::ffi::c_int {
                ZEND_FAST_RET
                | ZEND_RETURN
                | ZEND_RETURN_BY_REF
                | ZEND_GENERATOR_RETURN
                | ZEND_THROW
                | ZEND_MATCH_ERROR
                | ZEND_VERIFY_NEVER_TYPE => {}
                ZEND_JMP => {
                    (*block).successors_count = 1 as ::core::ffi::c_int;
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                        *block_map.offset(
                            ((opline_0 as *mut ::core::ffi::c_char)
                                .offset((*opline_0).op1.jmp_offset as ::core::ffi::c_int as isize)
                                as *mut zend_op)
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as isize,
                        ) as ::core::ffi::c_int;
                }
                ZEND_JMPZ
                | ZEND_JMPNZ
                | ZEND_JMPZ_EX
                | ZEND_JMPNZ_EX
                | ZEND_JMP_SET
                | ZEND_COALESCE
                | ZEND_ASSERT_CHECK
                | ZEND_JMP_NULL
                | ZEND_BIND_INIT_STATIC_OR_JMP
                | ZEND_JMP_FRAMELESS => {
                    (*block).successors_count = 2 as ::core::ffi::c_int;
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                        *block_map.offset(
                            ((opline_0 as *mut ::core::ffi::c_char)
                                .offset((*opline_0).op2.jmp_offset as ::core::ffi::c_int as isize)
                                as *mut zend_op)
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as isize,
                        ) as ::core::ffi::c_int;
                    *(*block).successors.offset(1 as ::core::ffi::c_int as isize) =
                        j + 1 as ::core::ffi::c_int;
                }
                ZEND_CATCH => {
                    if crate::zend_type_core::flags_are_clear((*opline_0).extended_value, ZEND_LAST_CATCH as uint32_t) {
                        (*block).successors_count = 2 as ::core::ffi::c_int;
                        *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                            *block_map.offset(
                                ((opline_0 as *mut ::core::ffi::c_char).offset(
                                    (*opline_0).op2.jmp_offset as ::core::ffi::c_int as isize,
                                ) as *mut zend_op)
                                    .offset_from((*op_array).opcodes)
                                    as ::core::ffi::c_long as isize,
                            ) as ::core::ffi::c_int;
                        *(*block).successors.offset(1 as ::core::ffi::c_int as isize) =
                            j + 1 as ::core::ffi::c_int;
                    } else {
                        (*block).successors_count = 1 as ::core::ffi::c_int;
                        *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                            j + 1 as ::core::ffi::c_int;
                    }
                }
                ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
                    (*block).successors_count = 2 as ::core::ffi::c_int;
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                        *block_map.offset(
                            ((opline_0 as *mut ::core::ffi::c_char)
                                .offset((*opline_0).extended_value as ::core::ffi::c_int as isize)
                                as *mut zend_op)
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as isize,
                        ) as ::core::ffi::c_int;
                    *(*block).successors.offset(1 as ::core::ffi::c_int as isize) =
                        j + 1 as ::core::ffi::c_int;
                }
                ZEND_FE_RESET_R | ZEND_FE_RESET_RW => {
                    (*block).successors_count = 2 as ::core::ffi::c_int;
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                        *block_map.offset(
                            ((opline_0 as *mut ::core::ffi::c_char)
                                .offset((*opline_0).op2.jmp_offset as ::core::ffi::c_int as isize)
                                as *mut zend_op)
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as isize,
                        ) as ::core::ffi::c_int;
                    *(*block).successors.offset(1 as ::core::ffi::c_int as isize) =
                        j + 1 as ::core::ffi::c_int;
                }
                ZEND_FAST_CALL => {
                    (*block).successors_count = 2 as ::core::ffi::c_int;
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                        *block_map.offset(
                            ((opline_0 as *mut ::core::ffi::c_char)
                                .offset((*opline_0).op1.jmp_offset as ::core::ffi::c_int as isize)
                                as *mut zend_op)
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as isize,
                        ) as ::core::ffi::c_int;
                    *(*block).successors.offset(1 as ::core::ffi::c_int as isize) =
                        j + 1 as ::core::ffi::c_int;
                }
                ZEND_SWITCH_LONG | ZEND_SWITCH_STRING | ZEND_MATCH => {
                    let mut jumptable_0: *mut HashTable = (*if (*op_array).fn_flags
                        & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                        != 0
                    {
                        (opline_0 as *mut ::core::ffi::c_char)
                            .offset((*opline_0).op2.constant as int32_t as isize)
                            as *mut zval
                    } else {
                        (*op_array)
                            .literals
                            .offset((*opline_0).op2.constant as isize)
                    })
                    .value
                    .arr
                        as *mut HashTable;
                    let mut zv_1: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut s: uint32_t = 0 as uint32_t;
                    (*block).successors_count =
                        ((if (*opline_0).opcode as ::core::ffi::c_int == ZEND_MATCH {
                            1 as ::core::ffi::c_int
                        } else {
                            2 as ::core::ffi::c_int
                        }) as uint32_t)
                            .wrapping_add(zend_hash_num_elements(jumptable_0))
                            as ::core::ffi::c_int;
                    (*block).successors = zend_arena_calloc(
                        arena,
                        (*block).successors_count as size_t,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    ) as *mut ::core::ffi::c_int;
                    let mut __ht_0: *const HashTable = jumptable_0;
                    let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
                    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
                    while crate::zend_type_core::value_is_positive(_count_0) {
                        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            zv_1 = _z_0;
                            let fresh33 = s;
                            s = s.wrapping_add(1);
                            *(*block).successors.offset(fresh33 as isize) = *block_map.offset(
                                ((opline_0 as *mut ::core::ffi::c_char)
                                    .offset((*zv_1).value.lval as ::core::ffi::c_int as isize)
                                    as *mut zend_op)
                                    .offset_from((*op_array).opcodes)
                                    as ::core::ffi::c_long as isize,
                            )
                                as ::core::ffi::c_int;
                        }
                        _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize)
                            as *mut zval;
                        _count_0 = _count_0.wrapping_sub(1);
                    }
                    let fresh34 = s;
                    s = s.wrapping_add(1);
                    *(*block).successors.offset(fresh34 as isize) = *block_map.offset(
                        ((opline_0 as *mut ::core::ffi::c_char)
                            .offset((*opline_0).extended_value as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    )
                        as ::core::ffi::c_int;
                    if (*opline_0).opcode as ::core::ffi::c_int != ZEND_MATCH {
                        let fresh35 = s;
                        s = s.wrapping_add(1);
                        *(*block).successors.offset(fresh35 as isize) = j + 1 as ::core::ffi::c_int;
                    }
                }
                _ => {
                    (*block).successors_count = 1 as ::core::ffi::c_int;
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                        j + 1 as ::core::ffi::c_int;
                }
            }
        }
        j += 1;
    }
    (*cfg).flags |= flags;
    zend_mark_reachable_blocks(op_array, cfg, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zend_cfg_build_predecessors(
    mut arena: *mut *mut zend_arena,
    mut cfg: *mut zend_cfg,
) {
    let mut j: ::core::ffi::c_int = 0;
    let mut s: ::core::ffi::c_int = 0;
    let mut edges: ::core::ffi::c_int = 0;
    let mut b: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut blocks: *mut zend_basic_block = (*cfg).blocks;
    let mut end: *mut zend_basic_block = blocks.offset((*cfg).blocks_count as isize);
    let mut predecessors: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    edges = 0 as ::core::ffi::c_int;
    b = blocks;
    while b < end {
        (*b).predecessors_count = 0 as ::core::ffi::c_int;
        b = b.offset(1);
    }
    b = blocks;
    while b < end {
        if crate::zend_type_core::flags_are_clear((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
            (*b).successors_count = 0 as ::core::ffi::c_int;
            (*b).predecessors_count = 0 as ::core::ffi::c_int;
        } else {
            s = 0 as ::core::ffi::c_int;
            while s < (*b).successors_count {
                edges += 1;
                let ref mut fresh38 = (*blocks
                    .offset(*(*b).successors.offset(s as isize) as isize))
                .predecessors_count;
                *fresh38 += 1;
                s += 1;
            }
        }
        b = b.offset(1);
    }
    (*cfg).edges_count = edges;
    predecessors = zend_arena_calloc(
        arena,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        edges as size_t,
    ) as *mut ::core::ffi::c_int;
    (*cfg).predecessors = predecessors;
    edges = 0 as ::core::ffi::c_int;
    b = blocks;
    while b < end {
        if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
            (*b).predecessor_offset = edges;
            edges += (*b).predecessors_count;
            (*b).predecessors_count = 0 as ::core::ffi::c_int;
        }
        b = b.offset(1);
    }
    j = 0 as ::core::ffi::c_int;
    while j < (*cfg).blocks_count {
        if crate::zend_type_core::flags_any_set((*blocks.offset(j as isize)).flags, ZEND_BB_REACHABLE as uint32_t) {
            s = 0 as ::core::ffi::c_int;
            while s < (*blocks.offset(j as isize)).successors_count {
                let mut duplicate: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut p: ::core::ffi::c_int = 0;
                p = 0 as ::core::ffi::c_int;
                while p < s {
                    if *(*blocks.offset(j as isize)).successors.offset(p as isize)
                        == *(*blocks.offset(j as isize)).successors.offset(s as isize)
                    {
                        duplicate = 1 as ::core::ffi::c_int;
                        break;
                    } else {
                        p += 1;
                    }
                }
                if crate::zend_type_core::value_is_zero(duplicate) {
                    let mut b_0: *mut zend_basic_block =
                        blocks
                            .offset(*(*blocks.offset(j as isize)).successors.offset(s as isize)
                                as isize);
                    *predecessors
                        .offset(((*b_0).predecessor_offset + (*b_0).predecessors_count) as isize) =
                        j;
                    (*b_0).predecessors_count += 1;
                }
                s += 1;
            }
        }
        j += 1;
    }
}
unsafe extern "C" fn compute_postnum_recursive(
    mut postnum: *mut ::core::ffi::c_int,
    mut cur: *mut ::core::ffi::c_int,
    mut cfg: *const zend_cfg,
    mut block_num: ::core::ffi::c_int,
) {
    let mut s: ::core::ffi::c_int = 0;
    let mut block: *mut zend_basic_block =
        (*cfg).blocks.offset(block_num as isize) as *mut zend_basic_block;
    if *postnum.offset(block_num as isize) != -(1 as ::core::ffi::c_int) {
        return;
    }
    *postnum.offset(block_num as isize) = -(2 as ::core::ffi::c_int);
    s = 0 as ::core::ffi::c_int;
    while s < (*block).successors_count {
        compute_postnum_recursive(postnum, cur, cfg, *(*block).successors.offset(s as isize));
        s += 1;
    }
    let fresh39 = *cur;
    *cur = *cur + 1;
    *postnum.offset(block_num as isize) = fresh39;
}
#[no_mangle]
pub unsafe extern "C" fn zend_cfg_compute_dominators_tree(
    mut op_array: *const zend_op_array,
    mut cfg: *mut zend_cfg,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut blocks: *mut zend_basic_block = (*cfg).blocks;
    let mut blocks_count: ::core::ffi::c_int = (*cfg).blocks_count;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut changed: ::core::ffi::c_int = 0;
    if (*cfg).blocks_count == 1 as ::core::ffi::c_int {
        (*blocks.offset(0 as ::core::ffi::c_int as isize)).level = 0 as ::core::ffi::c_int;
        return;
    }
    let mut use_heap: bool = false;
    use_heap = ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
        .wrapping_mul((*cfg).blocks_count as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    let mut postnum: *mut ::core::ffi::c_int = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*cfg).blocks_count as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*cfg).blocks_count as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((*cfg).blocks_count as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_int;
    memset(
        postnum as *mut ::core::ffi::c_void,
        -(1 as ::core::ffi::c_int),
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((*cfg).blocks_count as size_t),
    );
    j = 0 as ::core::ffi::c_int;
    compute_postnum_recursive(postnum, &raw mut j, cfg, 0 as ::core::ffi::c_int);
    (*blocks.offset(0 as ::core::ffi::c_int as isize)).idom = 0 as ::core::ffi::c_int;
    loop {
        changed = 0 as ::core::ffi::c_int;
        j = 1 as ::core::ffi::c_int;
        while j < blocks_count {
            let mut idom: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
            if !(crate::zend_type_core::flags_are_clear((*blocks.offset(j as isize)).flags, ZEND_BB_REACHABLE as uint32_t))
            {
                k = 0 as ::core::ffi::c_int;
                while k < (*blocks.offset(j as isize)).predecessors_count {
                    let mut pred: ::core::ffi::c_int = *(*cfg)
                        .predecessors
                        .offset(((*blocks.offset(j as isize)).predecessor_offset + k) as isize);
                    if (*blocks.offset(pred as isize)).idom >= 0 as ::core::ffi::c_int {
                        if idom < 0 as ::core::ffi::c_int {
                            idom = pred;
                        } else {
                            while idom != pred {
                                while *postnum.offset(pred as isize)
                                    < *postnum.offset(idom as isize)
                                {
                                    pred = (*blocks.offset(pred as isize)).idom;
                                }
                                while *postnum.offset(idom as isize)
                                    < *postnum.offset(pred as isize)
                                {
                                    idom = (*blocks.offset(idom as isize)).idom;
                                }
                            }
                        }
                    }
                    k += 1;
                }
                if idom >= 0 as ::core::ffi::c_int && (*blocks.offset(j as isize)).idom != idom {
                    (*blocks.offset(j as isize)).idom = idom;
                    changed = 1 as ::core::ffi::c_int;
                }
            }
            j += 1;
        }
        if !(crate::zend_type_core::value_is_nonzero(changed)) {
            break;
        }
    }
    (*blocks.offset(0 as ::core::ffi::c_int as isize)).idom = -(1 as ::core::ffi::c_int);
    j = 1 as ::core::ffi::c_int;
    while j < blocks_count {
        if !(crate::zend_type_core::flags_are_clear((*blocks.offset(j as isize)).flags, ZEND_BB_REACHABLE as uint32_t)) {
            if (*blocks.offset(j as isize)).idom >= 0 as ::core::ffi::c_int {
                if (*blocks.offset((*blocks.offset(j as isize)).idom as isize)).children
                    < 0 as ::core::ffi::c_int
                    || j < (*blocks.offset((*blocks.offset(j as isize)).idom as isize)).children
                {
                    (*blocks.offset(j as isize)).next_child =
                        (*blocks.offset((*blocks.offset(j as isize)).idom as isize)).children;
                    (*blocks.offset((*blocks.offset(j as isize)).idom as isize)).children = j;
                } else {
                    let mut k_0: ::core::ffi::c_int =
                        (*blocks.offset((*blocks.offset(j as isize)).idom as isize)).children;
                    while (*blocks.offset(k_0 as isize)).next_child >= 0 as ::core::ffi::c_int
                        && j > (*blocks.offset(k_0 as isize)).next_child
                    {
                        k_0 = (*blocks.offset(k_0 as isize)).next_child;
                    }
                    (*blocks.offset(j as isize)).next_child =
                        (*blocks.offset(k_0 as isize)).next_child;
                    (*blocks.offset(k_0 as isize)).next_child = j;
                }
            }
        }
        j += 1;
    }
    j = 0 as ::core::ffi::c_int;
    while j < blocks_count {
        let mut idom_0: ::core::ffi::c_int = (*blocks.offset(j as isize)).idom;
        let mut level: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if !(crate::zend_type_core::flags_are_clear((*blocks.offset(j as isize)).flags, ZEND_BB_REACHABLE as uint32_t)) {
            while idom_0 >= 0 as ::core::ffi::c_int {
                level += 1;
                if (*blocks.offset(idom_0 as isize)).level >= 0 as ::core::ffi::c_int {
                    level += (*blocks.offset(idom_0 as isize)).level;
                    break;
                } else {
                    idom_0 = (*blocks.offset(idom_0 as isize)).idom;
                }
            }
            (*blocks.offset(j as isize)).level = level;
        }
        j += 1;
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(postnum as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn dominates(
    mut blocks: *mut zend_basic_block,
    mut a: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
) -> bool {
    while (*blocks.offset(b as isize)).level > (*blocks.offset(a as isize)).level {
        b = (*blocks.offset(b as isize)).idom;
    }
    return a == b;
}
#[no_mangle]
pub unsafe extern "C" fn zend_cfg_identify_loops(
    mut op_array: *const zend_op_array,
    mut cfg: *mut zend_cfg,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut time: ::core::ffi::c_int = 0;
    let mut blocks: *mut zend_basic_block = (*cfg).blocks;
    let mut entry_times: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut exit_times: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut work: zend_worklist = _zend_worklist {
        visited: ::core::ptr::null_mut::<zend_ulong>(),
        stack: _zend_worklist_stack {
            buf: ::core::ptr::null_mut::<::core::ffi::c_int>(),
            len: 0,
            capacity: 0,
        },
    };
    let mut flag: ::core::ffi::c_int = ZEND_FUNC_NO_LOOPS;
    let mut sorted_blocks: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut list_use_heap: bool = false;
    let mut tree_use_heap: bool = false;
    if (*cfg).blocks_count == 1 as ::core::ffi::c_int {
        (*cfg).flags |= flag as uint32_t;
        return;
    }
    list_use_heap = (((::core::mem::size_of::<::core::ffi::c_int>() as usize)
        .wrapping_mul((*cfg).blocks_count as usize)
        .wrapping_add(8 as ::core::ffi::c_int as usize)
        .wrapping_sub(1 as usize)
        & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
    .wrapping_add(
        (::core::mem::size_of::<zend_ulong>() as usize)
            .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
    ) > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    work.stack.buf = (if crate::zend_type_core::value_is_nonzero(list_use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 8 as usize
            {
                _emalloc_8()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 16 as usize
            {
                _emalloc_16()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 24 as usize
            {
                _emalloc_24()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 32 as usize
            {
                _emalloc_32()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 40 as usize
            {
                _emalloc_40()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 48 as usize
            {
                _emalloc_48()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 56 as usize
            {
                _emalloc_56()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 64 as usize
            {
                _emalloc_64()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 80 as usize
            {
                _emalloc_80()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 96 as usize
            {
                _emalloc_96()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 112 as usize
            {
                _emalloc_112()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 128 as usize
            {
                _emalloc_128()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 160 as usize
            {
                _emalloc_160()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 192 as usize
            {
                _emalloc_192()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 224 as usize
            {
                _emalloc_224()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 256 as usize
            {
                _emalloc_256()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 320 as usize
            {
                _emalloc_320()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 384 as usize
            {
                _emalloc_384()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 448 as usize
            {
                _emalloc_448()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 512 as usize
            {
                _emalloc_512()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 640 as usize
            {
                _emalloc_640()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 768 as usize
            {
                _emalloc_768()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 896 as usize
            {
                _emalloc_896()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 1024 as usize
            {
                _emalloc_1024()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 1280 as usize
            {
                _emalloc_1280()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 1536 as usize
            {
                _emalloc_1536()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 1792 as usize
            {
                _emalloc_1792()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 2048 as usize
            {
                _emalloc_2048()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 2560 as usize
            {
                _emalloc_2560()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= 3072 as usize
            {
                _emalloc_3072()
            } else if ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*cfg).blocks_count as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t))
                    .wrapping_add(
                        (::core::mem::size_of::<zend_ulong>() as size_t).wrapping_mul(
                            zend_bitset_len((*cfg).blocks_count as uint32_t) as size_t,
                        ),
                    ),
                )
            } else {
                _emalloc_huge(
                    ((::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*cfg).blocks_count as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t))
                    .wrapping_add(
                        (::core::mem::size_of::<zend_ulong>() as size_t).wrapping_mul(
                            zend_bitset_len((*cfg).blocks_count as uint32_t) as size_t,
                        ),
                    ),
                )
            }
        } else {
            _emalloc(
                ((::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((*cfg).blocks_count as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t))
                .wrapping_add(
                    (::core::mem::size_of::<zend_ulong>() as size_t)
                        .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as size_t),
                ),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as usize),
            ) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_int;
    work.stack.len = 0 as ::core::ffi::c_int;
    work.stack.capacity = (*cfg).blocks_count;
    work.visited = (work.stack.buf as *mut ::core::ffi::c_char).offset(
        ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cfg).blocks_count as usize)
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as usize)
            & ZEND_MM_ALIGNMENT_MASK) as isize,
    ) as zend_bitset;
    memset(
        work.visited as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<zend_ulong>() as size_t)
            .wrapping_mul(zend_bitset_len((*cfg).blocks_count as uint32_t) as size_t),
    );
    tree_use_heap = ((3 as usize)
        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        .wrapping_mul((*cfg).blocks_count as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    entry_times = (if crate::zend_type_core::value_is_nonzero(tree_use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (3 as size_t)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*cfg).blocks_count as size_t),
                )
            } else {
                _emalloc_huge(
                    (3 as size_t)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((*cfg).blocks_count as size_t),
                )
            }
        } else {
            _emalloc(
                (3 as size_t)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((*cfg).blocks_count as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (3 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul((*cfg).blocks_count as usize) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_int;
    exit_times = entry_times.offset((*cfg).blocks_count as isize);
    sorted_blocks = exit_times.offset((*cfg).blocks_count as isize);
    memset(
        entry_times as *mut ::core::ffi::c_void,
        -(1 as ::core::ffi::c_int),
        (2 as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((*cfg).blocks_count as size_t),
    );
    zend_worklist_push(&raw mut work, 0 as ::core::ffi::c_int);
    time = 0 as ::core::ffi::c_int;
    while zend_worklist_len(&raw mut work) != 0 {
        '_next: loop {
            i = zend_worklist_peek(&raw mut work);
            if *entry_times.offset(i as isize) == -(1 as ::core::ffi::c_int) {
                let fresh40 = time;
                time = time + 1;
                *entry_times.offset(i as isize) = fresh40;
            }
            j = (*blocks.offset(i as isize)).children;
            while j >= 0 as ::core::ffi::c_int {
                if zend_worklist_push(&raw mut work, j) {
                    continue '_next;
                }
                j = (*blocks.offset(j as isize)).next_child;
            }
            j = 0 as ::core::ffi::c_int;
            loop {
                if !(j < (*blocks.offset(i as isize)).successors_count) {
                    break '_next;
                }
                let mut succ: ::core::ffi::c_int =
                    *(*blocks.offset(i as isize)).successors.offset(j as isize);
                if !((*blocks.offset(succ as isize)).idom == i) {
                    if zend_worklist_push(&raw mut work, succ) {
                        break;
                    }
                }
                j += 1;
            }
        }
        let fresh41 = time;
        time = time + 1;
        *exit_times.offset(i as isize) = fresh41;
        zend_worklist_pop(&raw mut work);
    }
    *sorted_blocks.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    j = 0 as ::core::ffi::c_int;
    n = 1 as ::core::ffi::c_int;
    while j != n {
        i = j;
        j = n;
        while i < j {
            let mut child: ::core::ffi::c_int = 0;
            child = (*blocks.offset(*sorted_blocks.offset(i as isize) as isize)).children;
            while child >= 0 as ::core::ffi::c_int {
                let fresh42 = n;
                n = n + 1;
                *sorted_blocks.offset(fresh42 as isize) = child;
                child = (*blocks.offset(child as isize)).next_child;
            }
            i += 1;
        }
    }
    while n > 0 as ::core::ffi::c_int {
        n -= 1;
        i = *sorted_blocks.offset(n as isize);
        if !((*blocks.offset(i as isize)).predecessors_count < 2 as ::core::ffi::c_int) {
            j = 0 as ::core::ffi::c_int;
            while j < (*blocks.offset(i as isize)).predecessors_count {
                let mut pred: ::core::ffi::c_int = *(*cfg)
                    .predecessors
                    .offset(((*blocks.offset(i as isize)).predecessor_offset + j) as isize);
                if !((*blocks.offset(i as isize)).idom == pred) {
                    if dominates(blocks, i, pred) {
                        (*blocks.offset(i as isize)).flags |= ZEND_BB_LOOP_HEADER as uint32_t;
                        flag &= !ZEND_FUNC_NO_LOOPS;
                        if zend_worklist_len(&raw mut work) == 0 {
                            zend_bitset_clear(
                                work.visited,
                                zend_bitset_len((*cfg).blocks_count as uint32_t),
                            );
                        }
                        zend_worklist_push(&raw mut work, pred);
                    } else if *entry_times.offset(pred as isize) > *entry_times.offset(i as isize)
                        && *exit_times.offset(pred as isize) < *exit_times.offset(i as isize)
                    {
                        (*blocks.offset(i as isize)).flags |= ZEND_BB_IRREDUCIBLE_LOOP as uint32_t;
                        flag |= ZEND_FUNC_IRREDUCIBLE;
                        flag &= !ZEND_FUNC_NO_LOOPS;
                    }
                }
                j += 1;
            }
            while zend_worklist_len(&raw mut work) != 0 {
                j = zend_worklist_pop(&raw mut work);
                while (*blocks.offset(j as isize)).loop_header >= 0 as ::core::ffi::c_int {
                    j = (*blocks.offset(j as isize)).loop_header;
                }
                if !(j != i) {
                    continue;
                }
                if (*blocks.offset(j as isize)).idom < 0 as ::core::ffi::c_int
                    && j != 0 as ::core::ffi::c_int
                {
                    continue;
                }
                (*blocks.offset(j as isize)).loop_header = i;
                k = 0 as ::core::ffi::c_int;
                while k < (*blocks.offset(j as isize)).predecessors_count {
                    zend_worklist_push(
                        &raw mut work,
                        *(*cfg)
                            .predecessors
                            .offset(((*blocks.offset(j as isize)).predecessor_offset + k) as isize),
                    );
                    k += 1;
                }
            }
        }
    }
    if tree_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(entry_times as *mut ::core::ffi::c_void);
    }
    if list_use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(work.stack.buf as *mut ::core::ffi::c_void);
    }
    (*cfg).flags |= flag as uint32_t;
}
pub const ZEND_FUNC_INDIRECT_VAR_ACCESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FUNC_HAS_CALLS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_FUNC_VARARG: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_FUNC_NO_LOOPS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_FUNC_IRREDUCIBLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_FUNC_FREE_LOOP_VAR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_FUNC_HAS_EXTENDED_FCALL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const ZEND_FUNC_HAS_EXTENDED_STMT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;
#[inline]
unsafe extern "C" fn zend_bitset_len(mut n: uint32_t) -> uint32_t {
    return (n as usize)
        .wrapping_add(
            (::core::mem::size_of::<zend_long>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(1 as usize),
        )
        .wrapping_div((::core::mem::size_of::<zend_long>() as usize).wrapping_mul(8 as usize))
        as uint32_t;
}
#[inline]
unsafe extern "C" fn zend_bitset_in(mut set: zend_bitset, mut n: uint32_t) -> bool {
    return *set.offset(
        (n as usize)
            .wrapping_div((::core::mem::size_of::<zend_ulong>() as usize).wrapping_mul(8 as usize))
            as isize,
    ) >> (n as usize
        & (::core::mem::size_of::<zend_ulong>() as usize)
            .wrapping_mul(8 as usize)
            .wrapping_sub(1 as usize))
        & 1 as zend_ulong
        != 0;
}
#[inline]
unsafe extern "C" fn zend_bitset_incl(mut set: zend_bitset, mut n: uint32_t) {
    let ref mut fresh37 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh37 = (*fresh37 as ::core::ffi::c_ulong
        | (1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong))
        as zend_ulong;
}
#[inline]
unsafe extern "C" fn zend_bitset_clear(mut set: zend_bitset, mut len: uint32_t) {
    memset(
        set as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
}
#[inline]
unsafe extern "C" fn zend_worklist_stack_push(
    mut stack: *mut zend_worklist_stack,
    mut i: ::core::ffi::c_int,
) {
    let fresh36 = (*stack).len;
    (*stack).len = (*stack).len + 1;
    *(*stack).buf.offset(fresh36 as isize) = i;
}
#[inline]
unsafe extern "C" fn zend_worklist_stack_peek(
    mut stack: *const zend_worklist_stack,
) -> ::core::ffi::c_int {
    return *(*stack)
        .buf
        .offset(((*stack).len - 1 as ::core::ffi::c_int) as isize);
}
#[inline]
unsafe extern "C" fn zend_worklist_stack_pop(
    mut stack: *mut zend_worklist_stack,
) -> ::core::ffi::c_int {
    (*stack).len -= 1;
    return *(*stack).buf.offset((*stack).len as isize);
}
#[inline]
unsafe extern "C" fn zend_worklist_len(mut worklist: *const zend_worklist) -> ::core::ffi::c_int {
    return (*worklist).stack.len;
}
#[inline]
unsafe extern "C" fn zend_worklist_push(
    mut worklist: *mut zend_worklist,
    mut i: ::core::ffi::c_int,
) -> bool {
    if zend_bitset_in((*worklist).visited, i as uint32_t) {
        return 0 as ::core::ffi::c_int != 0;
    }
    zend_bitset_incl((*worklist).visited, i as uint32_t);
    zend_worklist_stack_push(&raw mut (*worklist).stack, i);
    return 1 as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn zend_worklist_peek(mut worklist: *const zend_worklist) -> ::core::ffi::c_int {
    return zend_worklist_stack_peek(&raw const (*worklist).stack);
}
#[inline]
unsafe extern "C" fn zend_worklist_pop(mut worklist: *mut zend_worklist) -> ::core::ffi::c_int {
    return zend_worklist_stack_pop(&raw mut (*worklist).stack);
}
#[inline]
unsafe extern "C" fn zend_optimizer_is_loop_var_free(mut opline: *const zend_op) -> bool {
    return (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FREE
        && (*opline).extended_value != ZEND_FREE_ON_RETURN as uint32_t
        || (*opline).opcode as ::core::ffi::c_int == ZEND_FREE
            && (*opline).extended_value == ZEND_FREE_SWITCH as uint32_t;
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const ZEND_BB_START: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_BB_FOLLOW: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_BB_TARGET: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_BB_EXIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_BB_ENTRY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_BB_TRY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_BB_CATCH: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_BB_FINALLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_BB_FINALLY_END: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_BB_UNREACHABLE_FREE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_BB_RECV_ENTRY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_BB_LOOP_HEADER: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
pub const ZEND_BB_IRREDUCIBLE_LOOP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_BB_REACHABLE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_CFG_STACKLESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const ZEND_CFG_NO_ENTRY_PREDECESSORS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_CFG_RECV_ENTRY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
#[inline(always)]
unsafe extern "C" fn zend_arena_alloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut arena: *mut zend_arena = *arena_ptr;
    let mut ptr: *mut ::core::ffi::c_char = (*arena).ptr;
    size = size
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t)
        & ZEND_MM_ALIGNMENT_MASK;
    if (size <= (*arena).end.offset_from(ptr) as ::core::ffi::c_long as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*arena).ptr = ptr.offset(size as isize);
    } else {
        let mut arena_size: size_t =
            if (size.wrapping_add(
                (::core::mem::size_of::<zend_arena>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            ) > (*arena).end.offset_from(arena as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                size.wrapping_add(
                    (::core::mem::size_of::<zend_arena>() as size_t)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as size_t)
                        & ZEND_MM_ALIGNMENT_MASK,
                )
            } else {
                (*arena).end.offset_from(arena as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                    as size_t
            };
        let mut new_arena: *mut zend_arena = (if 0 != 0 {
            if arena_size <= 8 as size_t {
                _emalloc_8()
            } else if arena_size <= 16 as size_t {
                _emalloc_16()
            } else if arena_size <= 24 as size_t {
                _emalloc_24()
            } else if arena_size <= 32 as size_t {
                _emalloc_32()
            } else if arena_size <= 40 as size_t {
                _emalloc_40()
            } else if arena_size <= 48 as size_t {
                _emalloc_48()
            } else if arena_size <= 56 as size_t {
                _emalloc_56()
            } else if arena_size <= 64 as size_t {
                _emalloc_64()
            } else if arena_size <= 80 as size_t {
                _emalloc_80()
            } else if arena_size <= 96 as size_t {
                _emalloc_96()
            } else if arena_size <= 112 as size_t {
                _emalloc_112()
            } else if arena_size <= 128 as size_t {
                _emalloc_128()
            } else if arena_size <= 160 as size_t {
                _emalloc_160()
            } else if arena_size <= 192 as size_t {
                _emalloc_192()
            } else if arena_size <= 224 as size_t {
                _emalloc_224()
            } else if arena_size <= 256 as size_t {
                _emalloc_256()
            } else if arena_size <= 320 as size_t {
                _emalloc_320()
            } else if arena_size <= 384 as size_t {
                _emalloc_384()
            } else if arena_size <= 448 as size_t {
                _emalloc_448()
            } else if arena_size <= 512 as size_t {
                _emalloc_512()
            } else if arena_size <= 640 as size_t {
                _emalloc_640()
            } else if arena_size <= 768 as size_t {
                _emalloc_768()
            } else if arena_size <= 896 as size_t {
                _emalloc_896()
            } else if arena_size <= 1024 as size_t {
                _emalloc_1024()
            } else if arena_size <= 1280 as size_t {
                _emalloc_1280()
            } else if arena_size <= 1536 as size_t {
                _emalloc_1536()
            } else if arena_size <= 1792 as size_t {
                _emalloc_1792()
            } else if arena_size <= 2048 as size_t {
                _emalloc_2048()
            } else if arena_size <= 2560 as size_t {
                _emalloc_2560()
            } else if arena_size <= 3072 as size_t {
                _emalloc_3072()
            } else if arena_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(arena_size)
            } else {
                _emalloc_huge(arena_size)
            }
        } else {
            _emalloc(arena_size)
        }) as *mut zend_arena;
        ptr = (new_arena as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<zend_arena>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize)
                & ZEND_MM_ALIGNMENT_MASK) as isize,
        );
        (*new_arena).ptr = (new_arena as *mut ::core::ffi::c_char)
            .offset(
                ((::core::mem::size_of::<zend_arena>() as usize)
                    .wrapping_add(ZEND_MM_ALIGNMENT)
                    .wrapping_sub(1 as usize)
                    & ZEND_MM_ALIGNMENT_MASK) as isize,
            )
            .offset(size as isize);
        (*new_arena).end = (new_arena as *mut ::core::ffi::c_char).offset(arena_size as isize);
        (*new_arena).prev = arena;
        *arena_ptr = new_arena;
    }
    return ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_calloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut count: size_t,
    mut unit_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut overflow: bool = false;
    let mut size: size_t = 0;
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    size = zend_safe_address(unit_size, count, 0 as size_t, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in zend_arena_calloc() (%zu * %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            unit_size,
            count,
        );
    }
    ret = zend_arena_alloc(arena_ptr, size);
    memset(ret, 0 as ::core::ffi::c_int, size);
    return ret;
}
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
