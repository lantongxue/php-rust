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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    static mut executor_globals: zend_executor_globals;
}
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type size_t = usize;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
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
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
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
    pub module_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub module_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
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
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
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
    pub get_static_method: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_string,
        ) -> *mut zend_function,
    >,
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
    pub get_current_data: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
    >,
    pub get_current_key: Option<
        unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
    >,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> (),
    >,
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
    pub create_object: Option<
        unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    >,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
        ) -> ::core::ffi::c_int,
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
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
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
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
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
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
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
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_bigint {
    pub next: *mut _zend_strtod_bigint,
    pub k: ::core::ffi::c_int,
    pub maxwds: ::core::ffi::c_int,
    pub sign: ::core::ffi::c_int,
    pub wds: ::core::ffi::c_int,
    pub x: [uint32_t; 1],
}
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
pub type zend_executor_globals = _zend_executor_globals;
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
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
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
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub union U {
    pub d: ::core::ffi::c_double,
    pub L: [uint32_t; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BCinfo {
    pub dp0: ::core::ffi::c_int,
    pub dp1: ::core::ffi::c_int,
    pub dplen: ::core::ffi::c_int,
    pub dsign: ::core::ffi::c_int,
    pub e0: ::core::ffi::c_int,
    pub inexact: ::core::ffi::c_int,
    pub nd: ::core::ffi::c_int,
    pub nd0: ::core::ffi::c_int,
    pub rounding: ::core::ffi::c_int,
    pub scale: ::core::ffi::c_int,
    pub uflchk: ::core::ffi::c_int,
}
pub const STRTOD_DIGLIM: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const strtod_diglim: ::core::ffi::c_int = STRTOD_DIGLIM;
pub const Exp_shift: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const Exp_shift1: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const Exp_msk1: ::core::ffi::c_int = 0x100000 as ::core::ffi::c_int;
pub const Exp_mask: ::core::ffi::c_int = 0x7ff00000 as ::core::ffi::c_int;
pub const P: ::core::ffi::c_int = 53 as ::core::ffi::c_int;
pub const Bias: ::core::ffi::c_int = 1023 as ::core::ffi::c_int;
pub const Emin: ::core::ffi::c_int = -(1022 as ::core::ffi::c_int);
pub const Exp_1: ::core::ffi::c_int = 0x3ff00000 as ::core::ffi::c_int;
pub const Exp_11: ::core::ffi::c_int = 0x3ff00000 as ::core::ffi::c_int;
pub const Ebits: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const Frac_mask: ::core::ffi::c_int = 0xfffff as ::core::ffi::c_int;
pub const Frac_mask1: ::core::ffi::c_int = 0xfffff as ::core::ffi::c_int;
pub const Ten_pmax: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const Bletch: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const Bndry_mask: ::core::ffi::c_int = 0xfffff as ::core::ffi::c_int;
pub const Bndry_mask1: ::core::ffi::c_int = 0xfffff as ::core::ffi::c_int;
pub const LSB: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const Sign_bit: ::core::ffi::c_uint = 0x80000000 as ::core::ffi::c_uint;
pub const Log2P: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const Tiny1: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const Quick_max: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const Int_max: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const Big0: ::core::ffi::c_int = Frac_mask1
    | Exp_msk1 * (DBL_MAX_EXP + Bias - 1 as ::core::ffi::c_int);
pub const Big1: ::core::ffi::c_uint = 0xffffffff as ::core::ffi::c_uint;
pub const FFFFFFFF: ::core::ffi::c_ulong = 0xffffffff as ::core::ffi::c_ulong;
pub const Kmax: ::core::ffi::c_int = ZEND_STRTOD_K_MAX;
#[no_mangle]
pub unsafe extern "C" fn zend_shutdown_strtod() -> ::core::ffi::c_int {
    destroy_freelist();
    free_p5s();
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn Balloc(mut k: ::core::ffi::c_int) -> *mut _zend_strtod_bigint {
    let mut x: ::core::ffi::c_int = 0;
    let mut rv: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    if k <= Kmax
        && {
            rv = executor_globals.strtod_state.freelist[k as usize]
                as *mut _zend_strtod_bigint;
            crate::zend_type_core::ptr_is_present(rv.is_null())
        }
    {
        executor_globals.strtod_state.freelist[k as usize] = (*rv).next
            as *mut zend_strtod_bigint;
    } else {
        x = (1 as ::core::ffi::c_int) << k;
        rv = malloc(
            (::core::mem::size_of::<_zend_strtod_bigint>() as size_t)
                .wrapping_add(
                    ((x - 1 as ::core::ffi::c_int) as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                ),
        ) as *mut _zend_strtod_bigint;
        if crate::zend_type_core::ptr_is_absent(rv.is_null()) {
            zend_error_noreturn(
                E_ERROR,
                b"Balloc() failed to allocate memory\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        (*rv).k = k;
        (*rv).maxwds = x;
    }
    (*rv).wds = 0 as ::core::ffi::c_int;
    (*rv).sign = (*rv).wds;
    return rv;
}
unsafe extern "C" fn Bfree(mut v: *mut _zend_strtod_bigint) {
    if crate::zend_type_core::ptr_is_present(v.is_null()) {
        if (*v).k > Kmax {
            free(v as *mut ::core::ffi::c_void);
        } else {
            (*v).next = executor_globals.strtod_state.freelist[(*v).k as usize]
                as *mut _zend_strtod_bigint;
            executor_globals.strtod_state.freelist[(*v).k as usize] = v
                as *mut zend_strtod_bigint;
        }
    }
}
unsafe extern "C" fn multadd(
    mut b: *mut _zend_strtod_bigint,
    mut m: ::core::ffi::c_int,
    mut a: ::core::ffi::c_int,
) -> *mut _zend_strtod_bigint {
    let mut i: ::core::ffi::c_int = 0;
    let mut wds: ::core::ffi::c_int = 0;
    let mut x: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut carry: ::core::ffi::c_ulonglong = 0;
    let mut y: ::core::ffi::c_ulonglong = 0;
    let mut b1: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    wds = (*b).wds;
    x = &raw mut (*b).x as *mut uint32_t;
    i = 0 as ::core::ffi::c_int;
    carry = a as ::core::ffi::c_ulonglong;
    loop {
        y = (*x as ::core::ffi::c_ulonglong)
            .wrapping_mul(m as ::core::ffi::c_ulonglong)
            .wrapping_add(carry);
        carry = y >> 32 as ::core::ffi::c_int;
        let fresh19 = x;
        x = x.offset(1);
        *fresh19 = (y & FFFFFFFF as ::core::ffi::c_ulonglong) as uint32_t;
        i += 1;
        if !(i < wds) {
            break;
        }
    }
    if crate::zend_type_core::value_is_nonzero(carry) {
        if wds >= (*b).maxwds {
            b1 = Balloc((*b).k + 1 as ::core::ffi::c_int);
            memcpy(
                &raw mut (*b1).sign as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                &raw mut (*b).sign as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                ((*b).wds as size_t)
                    .wrapping_mul(::core::mem::size_of::<int32_t>() as size_t)
                    .wrapping_add(
                        (2 as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            ),
                    ),
            );
            Bfree(b);
            b = b1;
        }
        let fresh20 = wds;
        wds = wds + 1;
        *(&raw mut (*b).x as *mut uint32_t).offset(fresh20 as isize) = carry as uint32_t;
        (*b).wds = wds;
    }
    return b;
}
unsafe extern "C" fn s2b(
    mut s: *const ::core::ffi::c_char,
    mut nd0: ::core::ffi::c_int,
    mut nd: ::core::ffi::c_int,
    mut y9: uint32_t,
    mut dplen: ::core::ffi::c_int,
) -> *mut _zend_strtod_bigint {
    let mut b: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut x: int32_t = 0;
    let mut y: int32_t = 0;
    x = ((nd + 8 as ::core::ffi::c_int) / 9 as ::core::ffi::c_int) as int32_t;
    k = 0 as ::core::ffi::c_int;
    y = 1 as ::core::ffi::c_int as int32_t;
    while x > y {
        y <<= 1 as ::core::ffi::c_int;
        k += 1;
    }
    b = Balloc(k);
    *(&raw mut (*b).x as *mut uint32_t).offset(0 as ::core::ffi::c_int as isize) = y9;
    (*b).wds = 1 as ::core::ffi::c_int;
    i = 9 as ::core::ffi::c_int;
    if (9 as ::core::ffi::c_int) < nd0 {
        s = s.offset(9 as ::core::ffi::c_int as isize);
        loop {
            let fresh64 = s;
            s = s.offset(1);
            b = multadd(
                b,
                10 as ::core::ffi::c_int,
                *fresh64 as ::core::ffi::c_int - '0' as i32,
            );
            i += 1;
            if !(i < nd0) {
                break;
            }
        }
        s = s.offset(dplen as isize);
    } else {
        s = s.offset((dplen + 9 as ::core::ffi::c_int) as isize);
    }
    while i < nd {
        let fresh65 = s;
        s = s.offset(1);
        b = multadd(
            b,
            10 as ::core::ffi::c_int,
            *fresh65 as ::core::ffi::c_int - '0' as i32,
        );
        i += 1;
    }
    return b;
}
unsafe extern "C" fn hi0bits(mut x: uint32_t) -> ::core::ffi::c_int {
    let mut k: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if x & 0xffff0000 as uint32_t == 0 {
        k = 16 as ::core::ffi::c_int;
        x <<= 16 as ::core::ffi::c_int;
    }
    if x & 0xff000000 as uint32_t == 0 {
        k += 8 as ::core::ffi::c_int;
        x <<= 8 as ::core::ffi::c_int;
    }
    if x & 0xf0000000 as uint32_t == 0 {
        k += 4 as ::core::ffi::c_int;
        x <<= 4 as ::core::ffi::c_int;
    }
    if x & 0xc0000000 as uint32_t == 0 {
        k += 2 as ::core::ffi::c_int;
        x <<= 2 as ::core::ffi::c_int;
    }
    if x & 0x80000000 as uint32_t == 0 {
        k += 1;
        if x & 0x40000000 as uint32_t == 0 {
            return 32 as ::core::ffi::c_int;
        }
    }
    return k;
}
unsafe extern "C" fn lo0bits(mut y: *mut uint32_t) -> ::core::ffi::c_int {
    let mut k: ::core::ffi::c_int = 0;
    let mut x: uint32_t = *y;
    if x & 7 as uint32_t != 0 {
        if x & 1 as uint32_t != 0 {
            return 0 as ::core::ffi::c_int;
        }
        if x & 2 as uint32_t != 0 {
            *y = x >> 1 as ::core::ffi::c_int;
            return 1 as ::core::ffi::c_int;
        }
        *y = x >> 2 as ::core::ffi::c_int;
        return 2 as ::core::ffi::c_int;
    }
    k = 0 as ::core::ffi::c_int;
    if x & 0xffff as uint32_t == 0 {
        k = 16 as ::core::ffi::c_int;
        x >>= 16 as ::core::ffi::c_int;
    }
    if x & 0xff as uint32_t == 0 {
        k += 8 as ::core::ffi::c_int;
        x >>= 8 as ::core::ffi::c_int;
    }
    if x & 0xf as uint32_t == 0 {
        k += 4 as ::core::ffi::c_int;
        x >>= 4 as ::core::ffi::c_int;
    }
    if x & 0x3 as uint32_t == 0 {
        k += 2 as ::core::ffi::c_int;
        x >>= 2 as ::core::ffi::c_int;
    }
    if x & 1 as uint32_t == 0 {
        k += 1;
        x >>= 1 as ::core::ffi::c_int;
        if crate::zend_type_core::value_is_zero(x) {
            return 32 as ::core::ffi::c_int;
        }
    }
    *y = x;
    return k;
}
unsafe extern "C" fn i2b(mut i: ::core::ffi::c_int) -> *mut _zend_strtod_bigint {
    let mut b: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    b = Balloc(1 as ::core::ffi::c_int);
    *(&raw mut (*b).x as *mut uint32_t).offset(0 as ::core::ffi::c_int as isize) = i
        as uint32_t;
    (*b).wds = 1 as ::core::ffi::c_int;
    return b;
}
unsafe extern "C" fn mult(
    mut a: *mut _zend_strtod_bigint,
    mut b: *mut _zend_strtod_bigint,
) -> *mut _zend_strtod_bigint {
    let mut c: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    let mut k: ::core::ffi::c_int = 0;
    let mut wa: ::core::ffi::c_int = 0;
    let mut wb: ::core::ffi::c_int = 0;
    let mut wc: ::core::ffi::c_int = 0;
    let mut x: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xa: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xae: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xb: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xbe: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xc: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xc0: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut y: uint32_t = 0;
    let mut carry: ::core::ffi::c_ulonglong = 0;
    let mut z: ::core::ffi::c_ulonglong = 0;
    if (*a).wds < (*b).wds {
        c = a;
        a = b;
        b = c;
    }
    k = (*a).k;
    wa = (*a).wds;
    wb = (*b).wds;
    wc = wa + wb;
    if wc > (*a).maxwds {
        k += 1;
    }
    c = Balloc(k);
    x = &raw mut (*c).x as *mut uint32_t;
    xa = x.offset(wc as isize);
    while x < xa {
        *x = 0 as uint32_t;
        x = x.offset(1);
    }
    xa = &raw mut (*a).x as *mut uint32_t;
    xae = xa.offset(wa as isize);
    xb = &raw mut (*b).x as *mut uint32_t;
    xbe = xb.offset(wb as isize);
    xc0 = &raw mut (*c).x as *mut uint32_t;
    while xb < xbe {
        let fresh30 = xb;
        xb = xb.offset(1);
        y = *fresh30;
        if crate::zend_type_core::value_is_nonzero(y) {
            x = xa;
            xc = xc0;
            carry = 0 as ::core::ffi::c_ulonglong;
            loop {
                let fresh31 = x;
                x = x.offset(1);
                z = (*fresh31 as ::core::ffi::c_ulonglong)
                    .wrapping_mul(y as ::core::ffi::c_ulonglong)
                    .wrapping_add(*xc as ::core::ffi::c_ulonglong)
                    .wrapping_add(carry);
                carry = z >> 32 as ::core::ffi::c_int;
                let fresh32 = xc;
                xc = xc.offset(1);
                *fresh32 = (z & FFFFFFFF as ::core::ffi::c_ulonglong) as uint32_t;
                if !(x < xae) {
                    break;
                }
            }
            *xc = carry as uint32_t;
        }
        xc0 = xc0.offset(1);
    }
    xc0 = &raw mut (*c).x as *mut uint32_t;
    xc = xc0.offset(wc as isize);
    while wc > 0 as ::core::ffi::c_int
        && {
            xc = xc.offset(-1);
            *xc == 0
        }
    {
        wc -= 1;
    }
    (*c).wds = wc;
    return c;
}
unsafe extern "C" fn pow5mult(
    mut b: *mut _zend_strtod_bigint,
    mut k: ::core::ffi::c_int,
) -> *mut _zend_strtod_bigint {
    let mut b1: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut p5: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut p51: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut i: ::core::ffi::c_int = 0;
    static mut p05: [::core::ffi::c_int; 3] = [
        5 as ::core::ffi::c_int,
        25 as ::core::ffi::c_int,
        125 as ::core::ffi::c_int,
    ];
    i = k & 3 as ::core::ffi::c_int;
    if crate::zend_type_core::value_is_nonzero(i) {
        b = multadd(
            b,
            p05[(i - 1 as ::core::ffi::c_int) as usize],
            0 as ::core::ffi::c_int,
        );
    }
    k >>= 2 as ::core::ffi::c_int;
    if crate::zend_type_core::value_is_zero(k) {
        return b;
    }
    p5 = executor_globals.strtod_state.p5s as *mut _zend_strtod_bigint;
    if crate::zend_type_core::ptr_is_absent(p5.is_null()) {
        executor_globals.strtod_state.p5s = i2b(625 as ::core::ffi::c_int)
            as *mut zend_strtod_bigint;
        p5 = executor_globals.strtod_state.p5s as *mut _zend_strtod_bigint;
        (*p5).next = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    }
    loop {
        if k & 1 as ::core::ffi::c_int != 0 {
            b1 = mult(b, p5);
            Bfree(b);
            b = b1;
        }
        k >>= 1 as ::core::ffi::c_int;
        if crate::zend_type_core::value_is_zero(k) {
            break;
        }
        p51 = (*p5).next as *mut _zend_strtod_bigint;
        if crate::zend_type_core::ptr_is_absent(p51.is_null()) {
            (*p5).next = mult(p5, p5) as *mut _zend_strtod_bigint;
            p51 = (*p5).next as *mut _zend_strtod_bigint;
            (*p51).next = ::core::ptr::null_mut::<_zend_strtod_bigint>();
        }
        p5 = p51;
    }
    return b;
}
unsafe extern "C" fn lshift(
    mut b: *mut _zend_strtod_bigint,
    mut k: ::core::ffi::c_int,
) -> *mut _zend_strtod_bigint {
    let mut i: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut b1: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut x: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut x1: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xe: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut z: uint32_t = 0;
    n = k >> 5 as ::core::ffi::c_int;
    k1 = (*b).k;
    n1 = n + (*b).wds + 1 as ::core::ffi::c_int;
    i = (*b).maxwds;
    while n1 > i {
        k1 += 1;
        i <<= 1 as ::core::ffi::c_int;
    }
    b1 = Balloc(k1);
    x1 = &raw mut (*b1).x as *mut uint32_t;
    i = 0 as ::core::ffi::c_int;
    while i < n {
        let fresh14 = x1;
        x1 = x1.offset(1);
        *fresh14 = 0 as uint32_t;
        i += 1;
    }
    x = &raw mut (*b).x as *mut uint32_t;
    xe = x.offset((*b).wds as isize);
    k &= 0x1f as ::core::ffi::c_int;
    if crate::zend_type_core::value_is_nonzero(k) {
        k1 = 32 as ::core::ffi::c_int - k;
        z = 0 as uint32_t;
        loop {
            let fresh15 = x1;
            x1 = x1.offset(1);
            *fresh15 = *x << k | z;
            let fresh16 = x;
            x = x.offset(1);
            z = *fresh16 >> k1;
            if !(x < xe) {
                break;
            }
        }
        *x1 = z;
        if *x1 != 0 {
            n1 += 1;
        }
    } else {
        loop {
            let fresh17 = x;
            x = x.offset(1);
            let fresh18 = x1;
            x1 = x1.offset(1);
            *fresh18 = *fresh17;
            if !(x < xe) {
                break;
            }
        }
    }
    (*b1).wds = n1 - 1 as ::core::ffi::c_int;
    Bfree(b);
    return b1;
}
unsafe extern "C" fn cmp(
    mut a: *mut _zend_strtod_bigint,
    mut b: *mut _zend_strtod_bigint,
) -> ::core::ffi::c_int {
    let mut xa: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xa0: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xb: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xb0: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    i = (*a).wds;
    j = (*b).wds;
    i -= j;
    if crate::zend_type_core::value_is_nonzero(i) {
        return i;
    }
    xa0 = &raw mut (*a).x as *mut uint32_t;
    xa = xa0.offset(j as isize);
    xb0 = &raw mut (*b).x as *mut uint32_t;
    xb = xb0.offset(j as isize);
    loop {
        xa = xa.offset(-1);
        xb = xb.offset(-1);
        if *xa != *xb {
            return if *xa < *xb {
                -(1 as ::core::ffi::c_int)
            } else {
                1 as ::core::ffi::c_int
            };
        }
        if xa <= xa0 {
            break;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn diff(
    mut a: *mut _zend_strtod_bigint,
    mut b: *mut _zend_strtod_bigint,
) -> *mut _zend_strtod_bigint {
    let mut c: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    let mut i: ::core::ffi::c_int = 0;
    let mut wa: ::core::ffi::c_int = 0;
    let mut wb: ::core::ffi::c_int = 0;
    let mut xa: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xae: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xb: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xbe: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xc: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut borrow: ::core::ffi::c_ulonglong = 0;
    let mut y: ::core::ffi::c_ulonglong = 0;
    i = cmp(a, b);
    if crate::zend_type_core::value_is_zero(i) {
        c = Balloc(0 as ::core::ffi::c_int);
        (*c).wds = 1 as ::core::ffi::c_int;
        *(&raw mut (*c).x as *mut uint32_t).offset(0 as ::core::ffi::c_int as isize) = 0
            as uint32_t;
        return c;
    }
    if i < 0 as ::core::ffi::c_int {
        c = a;
        a = b;
        b = c;
        i = 1 as ::core::ffi::c_int;
    } else {
        i = 0 as ::core::ffi::c_int;
    }
    c = Balloc((*a).k);
    (*c).sign = i;
    wa = (*a).wds;
    xa = &raw mut (*a).x as *mut uint32_t;
    xae = xa.offset(wa as isize);
    wb = (*b).wds;
    xb = &raw mut (*b).x as *mut uint32_t;
    xbe = xb.offset(wb as isize);
    xc = &raw mut (*c).x as *mut uint32_t;
    borrow = 0 as ::core::ffi::c_ulonglong;
    loop {
        let fresh25 = xa;
        xa = xa.offset(1);
        let fresh26 = xb;
        xb = xb.offset(1);
        y = (*fresh25 as ::core::ffi::c_ulonglong)
            .wrapping_sub(*fresh26 as ::core::ffi::c_ulonglong)
            .wrapping_sub(borrow);
        borrow = y >> 32 as ::core::ffi::c_int
            & 1 as ::core::ffi::c_int as uint32_t as ::core::ffi::c_ulonglong;
        let fresh27 = xc;
        xc = xc.offset(1);
        *fresh27 = (y & FFFFFFFF as ::core::ffi::c_ulonglong) as uint32_t;
        if !(xb < xbe) {
            break;
        }
    }
    while xa < xae {
        let fresh28 = xa;
        xa = xa.offset(1);
        y = (*fresh28 as ::core::ffi::c_ulonglong).wrapping_sub(borrow);
        borrow = y >> 32 as ::core::ffi::c_int
            & 1 as ::core::ffi::c_int as uint32_t as ::core::ffi::c_ulonglong;
        let fresh29 = xc;
        xc = xc.offset(1);
        *fresh29 = (y & FFFFFFFF as ::core::ffi::c_ulonglong) as uint32_t;
    }
    loop {
        xc = xc.offset(-1);
        if !(*xc == 0) {
            break;
        }
        wa -= 1;
    }
    (*c).wds = wa;
    return c;
}
unsafe extern "C" fn ulp(mut x: *mut U) -> ::core::ffi::c_double {
    let mut L: int32_t = 0;
    let mut u: U = U { d: 0. };
    L = ((*x).L[1 as ::core::ffi::c_int as usize] & Exp_mask as uint32_t)
        .wrapping_sub(((P - 1 as ::core::ffi::c_int) * Exp_msk1) as uint32_t) as int32_t;
    u.L[1 as ::core::ffi::c_int as usize] = L as uint32_t;
    u.L[0 as ::core::ffi::c_int as usize] = 0 as uint32_t;
    return u.d;
}
unsafe extern "C" fn b2d(
    mut a: *mut _zend_strtod_bigint,
    mut e: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut xa: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut xa0: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut w: uint32_t = 0;
    let mut y: uint32_t = 0;
    let mut z: uint32_t = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut d: U = U { d: 0. };
    xa0 = &raw mut (*a).x as *mut uint32_t;
    xa = xa0.offset((*a).wds as isize);
    xa = xa.offset(-1);
    y = *xa;
    k = hi0bits(y);
    *e = 32 as ::core::ffi::c_int - k;
    if k < Ebits {
        d.L[1 as ::core::ffi::c_int as usize] = Exp_1 as uint32_t | y >> Ebits - k;
        w = if xa > xa0 {
            xa = xa.offset(-1);
            *xa
        } else {
            0 as uint32_t
        };
        d.L[0 as ::core::ffi::c_int as usize] = y << 32 as ::core::ffi::c_int - Ebits + k
            | w >> Ebits - k;
    } else {
        z = if xa > xa0 {
            xa = xa.offset(-1);
            *xa
        } else {
            0 as uint32_t
        };
        k -= Ebits;
        if crate::zend_type_core::value_is_nonzero(k) {
            d.L[1 as ::core::ffi::c_int as usize] = Exp_1 as uint32_t | y << k
                | z >> 32 as ::core::ffi::c_int - k;
            y = if xa > xa0 {
                xa = xa.offset(-1);
                *xa
            } else {
                0 as uint32_t
            };
            d.L[0 as ::core::ffi::c_int as usize] = z << k
                | y >> 32 as ::core::ffi::c_int - k;
        } else {
            d.L[1 as ::core::ffi::c_int as usize] = Exp_1 as uint32_t | y;
            d.L[0 as ::core::ffi::c_int as usize] = z;
        }
    }
    return d.d;
}
unsafe extern "C" fn d2b(
    mut d: *mut U,
    mut e: *mut ::core::ffi::c_int,
    mut bits: *mut ::core::ffi::c_int,
) -> *mut _zend_strtod_bigint {
    let mut b: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    let mut de: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut x: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut y: uint32_t = 0;
    let mut z: uint32_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    b = Balloc(1 as ::core::ffi::c_int);
    x = &raw mut (*b).x as *mut uint32_t;
    z = (*d).L[1 as ::core::ffi::c_int as usize] & Frac_mask as uint32_t;
    (*d).L[1 as ::core::ffi::c_int as usize] &= 0x7fffffff as uint32_t;
    de = ((*d).L[1 as ::core::ffi::c_int as usize] >> Exp_shift) as ::core::ffi::c_int;
    if crate::zend_type_core::value_is_nonzero(de) {
        z |= Exp_msk1 as uint32_t;
    }
    y = (*d).L[0 as ::core::ffi::c_int as usize];
    if crate::zend_type_core::value_is_nonzero(y) {
        k = lo0bits(&raw mut y);
        if crate::zend_type_core::value_is_nonzero(k) {
            *x.offset(0 as ::core::ffi::c_int as isize) = y
                | z << 32 as ::core::ffi::c_int - k;
            z >>= k;
        } else {
            *x.offset(0 as ::core::ffi::c_int as isize) = y;
        }
        let ref mut fresh33 = *x.offset(1 as ::core::ffi::c_int as isize);
        *fresh33 = z;
        (*b).wds = if *fresh33 != 0 {
            2 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        };
        i = (*b).wds;
    } else {
        k = lo0bits(&raw mut z);
        *x.offset(0 as ::core::ffi::c_int as isize) = z;
        (*b).wds = 1 as ::core::ffi::c_int;
        i = (*b).wds;
        k += 32 as ::core::ffi::c_int;
    }
    if crate::zend_type_core::value_is_nonzero(de) {
        *e = de - Bias - (P - 1 as ::core::ffi::c_int) + k;
        *bits = P - k;
    } else {
        *e = de - Bias - (P - 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int + k;
        *bits = 32 as ::core::ffi::c_int * i
            - hi0bits(*x.offset((i - 1 as ::core::ffi::c_int) as isize));
    }
    return b;
}
unsafe extern "C" fn ratio(
    mut a: *mut _zend_strtod_bigint,
    mut b: *mut _zend_strtod_bigint,
) -> ::core::ffi::c_double {
    let mut da: U = U { d: 0. };
    let mut db: U = U { d: 0. };
    let mut k: ::core::ffi::c_int = 0;
    let mut ka: ::core::ffi::c_int = 0;
    let mut kb: ::core::ffi::c_int = 0;
    da.d = b2d(a, &raw mut ka);
    db.d = b2d(b, &raw mut kb);
    k = ka - kb + 32 as ::core::ffi::c_int * ((*a).wds - (*b).wds);
    if k > 0 as ::core::ffi::c_int {
        da.L[1 as ::core::ffi::c_int as usize] = da
            .L[1 as ::core::ffi::c_int as usize]
            .wrapping_add((k * Exp_msk1) as uint32_t);
    } else {
        k = -k;
        db.L[1 as ::core::ffi::c_int as usize] = db
            .L[1 as ::core::ffi::c_int as usize]
            .wrapping_add((k * Exp_msk1) as uint32_t);
    }
    return da.d / db.d;
}
static mut tens: [::core::ffi::c_double; 23] = [
    1e0f64,
    1e1f64,
    1e2f64,
    1e3f64,
    1e4f64,
    1e5f64,
    1e6f64,
    1e7f64,
    1e8f64,
    1e9f64,
    1e10f64,
    1e11f64,
    1e12f64,
    1e13f64,
    1e14f64,
    1e15f64,
    1e16f64,
    1e17f64,
    1e18f64,
    1e19f64,
    1e20f64,
    1e21f64,
    1e22f64,
];
static mut bigtens: [::core::ffi::c_double; 5] = [
    1e16f64,
    1e32f64,
    1e64f64,
    1e128f64,
    1e256f64,
];
static mut tinytens: [::core::ffi::c_double; 5] = [
    1e-16f64,
    1e-32f64,
    1e-64f64,
    1e-128f64,
    9007199254740992.0f64 * 9007199254740992.0e-256f64,
];
pub const Scale_Bit: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const n_bigtens: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const kmask: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
unsafe extern "C" fn dshift(
    mut b: *mut _zend_strtod_bigint,
    mut p2: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut rv: ::core::ffi::c_int = hi0bits(
        *(&raw mut (*b).x as *mut uint32_t)
            .offset(((*b).wds - 1 as ::core::ffi::c_int) as isize),
    ) - 4 as ::core::ffi::c_int;
    if p2 > 0 as ::core::ffi::c_int {
        rv -= p2;
    }
    return rv & kmask;
}
unsafe extern "C" fn quorem(
    mut b: *mut _zend_strtod_bigint,
    mut S: *mut _zend_strtod_bigint,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut bx: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut bxe: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut q: uint32_t = 0;
    let mut sx: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut sxe: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    let mut borrow: ::core::ffi::c_ulonglong = 0;
    let mut carry: ::core::ffi::c_ulonglong = 0;
    let mut y: ::core::ffi::c_ulonglong = 0;
    let mut ys: ::core::ffi::c_ulonglong = 0;
    n = (*S).wds;
    if (*b).wds < n {
        return 0 as ::core::ffi::c_int;
    }
    sx = &raw mut (*S).x as *mut uint32_t;
    n -= 1;
    sxe = sx.offset(n as isize);
    bx = &raw mut (*b).x as *mut uint32_t;
    bxe = bx.offset(n as isize);
    q = (*bxe).wrapping_div((*sxe).wrapping_add(1 as uint32_t));
    if crate::zend_type_core::value_is_nonzero(q) {
        borrow = 0 as ::core::ffi::c_ulonglong;
        carry = 0 as ::core::ffi::c_ulonglong;
        loop {
            let fresh21 = sx;
            sx = sx.offset(1);
            ys = (*fresh21 as ::core::ffi::c_ulonglong)
                .wrapping_mul(q as ::core::ffi::c_ulonglong)
                .wrapping_add(carry);
            carry = ys >> 32 as ::core::ffi::c_int;
            y = (*bx as ::core::ffi::c_ulonglong)
                .wrapping_sub(ys & FFFFFFFF as ::core::ffi::c_ulonglong)
                .wrapping_sub(borrow);
            borrow = y >> 32 as ::core::ffi::c_int
                & 1 as ::core::ffi::c_int as uint32_t as ::core::ffi::c_ulonglong;
            let fresh22 = bx;
            bx = bx.offset(1);
            *fresh22 = (y & FFFFFFFF as ::core::ffi::c_ulonglong) as uint32_t;
            if !(sx <= sxe) {
                break;
            }
        }
        if *bxe == 0 {
            bx = &raw mut (*b).x as *mut uint32_t;
            loop {
                bxe = bxe.offset(-1);
                if !(bxe > bx && *bxe == 0) {
                    break;
                }
                n -= 1;
            }
            (*b).wds = n;
        }
    }
    if cmp(b, S) >= 0 as ::core::ffi::c_int {
        q = q.wrapping_add(1);
        borrow = 0 as ::core::ffi::c_ulonglong;
        carry = 0 as ::core::ffi::c_ulonglong;
        bx = &raw mut (*b).x as *mut uint32_t;
        sx = &raw mut (*S).x as *mut uint32_t;
        loop {
            let fresh23 = sx;
            sx = sx.offset(1);
            ys = (*fresh23 as ::core::ffi::c_ulonglong).wrapping_add(carry);
            carry = ys >> 32 as ::core::ffi::c_int;
            y = (*bx as ::core::ffi::c_ulonglong)
                .wrapping_sub(ys & FFFFFFFF as ::core::ffi::c_ulonglong)
                .wrapping_sub(borrow);
            borrow = y >> 32 as ::core::ffi::c_int
                & 1 as ::core::ffi::c_int as uint32_t as ::core::ffi::c_ulonglong;
            let fresh24 = bx;
            bx = bx.offset(1);
            *fresh24 = (y & FFFFFFFF as ::core::ffi::c_ulonglong) as uint32_t;
            if !(sx <= sxe) {
                break;
            }
        }
        bx = &raw mut (*b).x as *mut uint32_t;
        bxe = bx.offset(n as isize);
        if *bxe == 0 {
            loop {
                bxe = bxe.offset(-1);
                if !(bxe > bx && *bxe == 0) {
                    break;
                }
                n -= 1;
            }
            (*b).wds = n;
        }
    }
    return q as ::core::ffi::c_int;
}
unsafe extern "C" fn sulp(mut x: *mut U, mut bc: *mut BCinfo) -> ::core::ffi::c_double {
    let mut u: U = U { d: 0. };
    let mut rv: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    rv = ulp(x);
    if crate::zend_type_core::value_is_zero((*bc).scale)
        || {
            i = ((2 as ::core::ffi::c_int * P + 1 as ::core::ffi::c_int) as uint32_t)
                .wrapping_sub(
                    ((*x).L[1 as ::core::ffi::c_int as usize] & Exp_mask as uint32_t)
                        >> Exp_shift,
                ) as ::core::ffi::c_int;
            i <= 0 as ::core::ffi::c_int
        }
    {
        return rv;
    }
    u.L[1 as ::core::ffi::c_int as usize] = (Exp_1 + (i << Exp_shift)) as uint32_t;
    u.L[0 as ::core::ffi::c_int as usize] = 0 as uint32_t;
    return rv * u.d;
}
unsafe extern "C" fn bigcomp(
    mut rv: *mut U,
    mut s0: *const ::core::ffi::c_char,
    mut bc: *mut BCinfo,
) {
    let mut current_block: u64;
    let mut b: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    let mut d: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    let mut b2: ::core::ffi::c_int = 0;
    let mut bbits: ::core::ffi::c_int = 0;
    let mut d2: ::core::ffi::c_int = 0;
    let mut dd: ::core::ffi::c_int = 0;
    let mut dig: ::core::ffi::c_int = 0;
    let mut dsign: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut nd: ::core::ffi::c_int = 0;
    let mut nd0: ::core::ffi::c_int = 0;
    let mut p2: ::core::ffi::c_int = 0;
    let mut p5: ::core::ffi::c_int = 0;
    let mut speccase: ::core::ffi::c_int = 0;
    dsign = (*bc).dsign;
    nd = (*bc).nd;
    nd0 = (*bc).nd0;
    p5 = nd + (*bc).e0 - 1 as ::core::ffi::c_int;
    speccase = 0 as ::core::ffi::c_int;
    if (*rv).d == 0.0f64 {
        b = i2b(1 as ::core::ffi::c_int);
        p2 = Emin - P + 1 as ::core::ffi::c_int;
        bbits = 1 as ::core::ffi::c_int;
        (*rv).L[1 as ::core::ffi::c_int as usize] = ((P + 2 as ::core::ffi::c_int)
            << Exp_shift) as uint32_t;
        i = 0 as ::core::ffi::c_int;
        speccase = 1 as ::core::ffi::c_int;
        p2 -= 1;
        dsign = 0 as ::core::ffi::c_int;
    } else {
        b = d2b(rv, &raw mut p2, &raw mut bbits);
        p2 -= (*bc).scale;
        i = P - bbits;
        j = P - Emin - 1 as ::core::ffi::c_int + p2;
        if i > j {
            i = j;
        }
        i += 1;
        b = lshift(b, i);
        *(&raw mut (*b).x as *mut uint32_t).offset(0 as ::core::ffi::c_int as isize)
            |= 1 as uint32_t;
    }
    p2 -= p5 + i;
    d = i2b(1 as ::core::ffi::c_int);
    if p5 > 0 as ::core::ffi::c_int {
        d = pow5mult(d, p5);
    } else if p5 < 0 as ::core::ffi::c_int {
        b = pow5mult(b, -p5);
    }
    if p2 > 0 as ::core::ffi::c_int {
        b2 = p2;
        d2 = 0 as ::core::ffi::c_int;
    } else {
        b2 = 0 as ::core::ffi::c_int;
        d2 = -p2;
    }
    i = dshift(d, d2);
    b2 += i;
    if b2 > 0 as ::core::ffi::c_int {
        b = lshift(b, b2);
    }
    d2 += i;
    if d2 > 0 as ::core::ffi::c_int {
        d = lshift(d, d2);
    }
    dig = quorem(b, d);
    if crate::zend_type_core::value_is_zero(dig) {
        b = multadd(b, 10 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        dig = quorem(b, d);
    }
    i = 0 as ::core::ffi::c_int;
    loop {
        if !(i < nd0) {
            current_block = 18435049525520518667;
            break;
        }
        let fresh61 = i;
        i = i + 1;
        dd = *s0.offset(fresh61 as isize) as ::core::ffi::c_int - '0' as i32 - dig;
        if crate::zend_type_core::value_is_nonzero(dd) {
            current_block = 11728910710048678347;
            break;
        }
        if *(&raw mut (*b).x as *mut uint32_t).offset(0 as ::core::ffi::c_int as isize)
            == 0 && (*b).wds == 1 as ::core::ffi::c_int
        {
            if i < nd {
                dd = 1 as ::core::ffi::c_int;
            }
            current_block = 11728910710048678347;
            break;
        } else {
            b = multadd(b, 10 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            dig = quorem(b, d);
        }
    }
    match current_block {
        18435049525520518667 => {
            j = (*bc).dp1;
            loop {
                let fresh62 = i;
                i = i + 1;
                if !(fresh62 < nd) {
                    current_block = 13460095289871124136;
                    break;
                }
                let fresh63 = j;
                j = j + 1;
                dd = *s0.offset(fresh63 as isize) as ::core::ffi::c_int - '0' as i32
                    - dig;
                if crate::zend_type_core::value_is_nonzero(dd) {
                    current_block = 11728910710048678347;
                    break;
                }
                if *(&raw mut (*b).x as *mut uint32_t)
                    .offset(0 as ::core::ffi::c_int as isize) == 0
                    && (*b).wds == 1 as ::core::ffi::c_int
                {
                    if i < nd {
                        dd = 1 as ::core::ffi::c_int;
                    }
                    current_block = 11728910710048678347;
                    break;
                } else {
                    b = multadd(b, 10 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
                    dig = quorem(b, d);
                }
            }
            match current_block {
                11728910710048678347 => {}
                _ => {
                    if dig > 0 as ::core::ffi::c_int
                        || *(&raw mut (*b).x as *mut uint32_t)
                            .offset(0 as ::core::ffi::c_int as isize) != 0
                        || (*b).wds > 1 as ::core::ffi::c_int
                    {
                        dd = -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        _ => {}
    }
    Bfree(b);
    Bfree(d);
    if crate::zend_type_core::value_is_nonzero(speccase) {
        if dd <= 0 as ::core::ffi::c_int {
            (*rv).d = 0.0f64;
        }
    } else {
        if dd < 0 as ::core::ffi::c_int {
            if crate::zend_type_core::value_is_zero(dsign) {
                current_block = 12693251684698060229;
            } else {
                current_block = 12961834331865314435;
            }
        } else {
            if dd > 0 as ::core::ffi::c_int {
                if crate::zend_type_core::value_is_nonzero(dsign) {
                    current_block = 13861577757973400115;
                } else {
                    current_block = 12961834331865314435;
                }
            } else {
                j = (((*rv).L[1 as ::core::ffi::c_int as usize] & Exp_mask as uint32_t)
                    >> Exp_shift)
                    .wrapping_sub((*bc).scale as uint32_t) as ::core::ffi::c_int;
                if j <= 0 as ::core::ffi::c_int {
                    i = 1 as ::core::ffi::c_int - j;
                    if i <= 31 as ::core::ffi::c_int {
                        if (*rv).L[0 as ::core::ffi::c_int as usize]
                            & ((0x1 as ::core::ffi::c_int) << i) as uint32_t != 0
                        {
                            current_block = 18289388745535292702;
                        } else {
                            current_block = 12961834331865314435;
                        }
                    } else if (*rv).L[1 as ::core::ffi::c_int as usize]
                        & ((0x1 as ::core::ffi::c_int) << i - 32 as ::core::ffi::c_int)
                            as uint32_t != 0
                    {
                        current_block = 18289388745535292702;
                    } else {
                        current_block = 12961834331865314435;
                    }
                } else if (*rv).L[0 as ::core::ffi::c_int as usize] & 1 as uint32_t != 0
                {
                    current_block = 18289388745535292702;
                } else {
                    current_block = 12961834331865314435;
                }
                match current_block {
                    12961834331865314435 => {}
                    _ => {
                        if crate::zend_type_core::value_is_nonzero(dsign) {
                            current_block = 13861577757973400115;
                        } else {
                            current_block = 12693251684698060229;
                        }
                    }
                }
            }
            match current_block {
                12693251684698060229 => {}
                12961834331865314435 => {}
                _ => {
                    (*rv).d += sulp(rv, bc);
                    current_block = 12961834331865314435;
                }
            }
        }
        match current_block {
            12961834331865314435 => {}
            _ => {
                (*rv).d -= sulp(rv, bc);
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_strtod(
    mut s00: *const ::core::ffi::c_char,
    mut se: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    let mut current_block: u64;
    let mut bb2: ::core::ffi::c_int = 0;
    let mut bb5: ::core::ffi::c_int = 0;
    let mut bbe: ::core::ffi::c_int = 0;
    let mut bd2: ::core::ffi::c_int = 0;
    let mut bd5: ::core::ffi::c_int = 0;
    let mut bbbits: ::core::ffi::c_int = 0;
    let mut bs2: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut e: ::core::ffi::c_int = 0;
    let mut e1: ::core::ffi::c_int = 0;
    let mut esign: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut nd: ::core::ffi::c_int = 0;
    let mut nd0: ::core::ffi::c_int = 0;
    let mut nf: ::core::ffi::c_int = 0;
    let mut nz: ::core::ffi::c_int = 0;
    let mut nz0: ::core::ffi::c_int = 0;
    let mut nz1: ::core::ffi::c_int = 0;
    let mut sign: ::core::ffi::c_int = 0;
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut s0: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut s1: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut aadj: ::core::ffi::c_double = 0.;
    let mut aadj1: ::core::ffi::c_double = 0.;
    let mut L: int32_t = 0;
    let mut aadj2: U = U { d: 0. };
    let mut adj: U = U { d: 0. };
    let mut rv: U = U { d: 0. };
    let mut rv0: U = U { d: 0. };
    let mut y: uint32_t = 0;
    let mut z: uint32_t = 0;
    let mut bc: BCinfo = BCinfo {
        dp0: 0,
        dp1: 0,
        dplen: 0,
        dsign: 0,
        e0: 0,
        inexact: 0,
        nd: 0,
        nd0: 0,
        rounding: 0,
        scale: 0,
        uflchk: 0,
    };
    let mut bb: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut bb1: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut bd: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut bd0: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut bs: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut delta: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut Lsb: uint32_t = 0;
    let mut Lsb1: uint32_t = 0;
    let mut req_bigcomp: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    bc.uflchk = 0 as ::core::ffi::c_int;
    bc.dplen = bc.uflchk;
    nz = bc.dplen;
    nz1 = nz;
    nz0 = nz1;
    sign = nz0;
    rv.d = 0.0f64;
    s = s00;
    loop {
        match *s as ::core::ffi::c_int {
            45 => {
                sign = 1 as ::core::ffi::c_int;
            }
            43 => {}
            0 => {
                current_block = 9293791142837453619;
                break;
            }
            9 | 10 | 11 | 12 | 13 | 32 => {
                s = s.offset(1);
                continue;
            }
            _ => {
                current_block = 6100932781708696826;
                break;
            }
        }
        s = s.offset(1);
        if *s != 0 {
            current_block = 6100932781708696826;
            break;
        } else {
            current_block = 9293791142837453619;
            break;
        }
    }
    match current_block {
        6100932781708696826 => {
            if *s as ::core::ffi::c_int == '0' as i32 {
                nz0 = 1 as ::core::ffi::c_int;
                loop {
                    s = s.offset(1);
                    if !(*s as ::core::ffi::c_int == '0' as i32) {
                        break;
                    }
                }
                if *s == 0 {
                    current_block = 17018381803545760436;
                } else {
                    current_block = 13797916685926291137;
                }
            } else {
                current_block = 13797916685926291137;
            }
            match current_block {
                17018381803545760436 => {}
                _ => {
                    s0 = s;
                    z = 0 as uint32_t;
                    y = z;
                    nf = 0 as ::core::ffi::c_int;
                    nd = nf;
                    loop {
                        c = *s as ::core::ffi::c_int;
                        if !(c >= '0' as i32 && c <= '9' as i32) {
                            break;
                        }
                        if nd < 9 as ::core::ffi::c_int {
                            y = (10 as uint32_t)
                                .wrapping_mul(y)
                                .wrapping_add(c as uint32_t)
                                .wrapping_sub('0' as i32 as uint32_t);
                        } else if nd < DBL_DIG + 2 as ::core::ffi::c_int {
                            z = (10 as uint32_t)
                                .wrapping_mul(z)
                                .wrapping_add(c as uint32_t)
                                .wrapping_sub('0' as i32 as uint32_t);
                        }
                        nd += 1;
                        s = s.offset(1);
                    }
                    nd0 = nd;
                    bc.dp1 = s.offset_from(s0) as ::core::ffi::c_long
                        as ::core::ffi::c_int;
                    bc.dp0 = bc.dp1;
                    s1 = s;
                    while s1 > s0
                        && {
                            s1 = s1.offset(-1);
                            *s1 as ::core::ffi::c_int == '0' as i32
                        }
                    {
                        nz1 += 1;
                    }
                    if c == '.' as i32 {
                        s = s.offset(1);
                        c = *s as ::core::ffi::c_int;
                        bc.dp1 = s.offset_from(s0) as ::core::ffi::c_long
                            as ::core::ffi::c_int;
                        bc.dplen = bc.dp1 - bc.dp0;
                        if crate::zend_type_core::value_is_zero(nd) {
                            while c == '0' as i32 {
                                nz += 1;
                                s = s.offset(1);
                                c = *s as ::core::ffi::c_int;
                            }
                            if c > '0' as i32 && c <= '9' as i32 {
                                bc.dp0 = s0.offset_from(s) as ::core::ffi::c_long
                                    as ::core::ffi::c_int;
                                bc.dp1 = bc.dp0 + bc.dplen;
                                s0 = s;
                                nf += nz;
                                nz = 0 as ::core::ffi::c_int;
                                current_block = 1201256122271241699;
                            } else {
                                current_block = 913682068463225766;
                            }
                        } else {
                            current_block = 18435049525520518667;
                        }
                        match current_block {
                            913682068463225766 => {}
                            _ => {
                                loop {
                                    match current_block {
                                        18435049525520518667 => {
                                            if c >= '0' as i32 && c <= '9' as i32 {
                                                current_block = 1201256122271241699;
                                            } else {
                                                break;
                                            }
                                        }
                                        _ => {
                                            nz += 1;
                                            c -= '0' as i32;
                                            if crate::zend_type_core::value_is_nonzero(c) {
                                                nf += nz;
                                                i = 1 as ::core::ffi::c_int;
                                                while i < nz {
                                                    let fresh58 = nd;
                                                    nd = nd + 1;
                                                    if fresh58 < 9 as ::core::ffi::c_int {
                                                        y = y.wrapping_mul(10 as uint32_t);
                                                    } else if nd <= DBL_DIG + 2 as ::core::ffi::c_int {
                                                        z = z.wrapping_mul(10 as uint32_t);
                                                    }
                                                    i += 1;
                                                }
                                                let fresh59 = nd;
                                                nd = nd + 1;
                                                if fresh59 < 9 as ::core::ffi::c_int {
                                                    y = (10 as uint32_t)
                                                        .wrapping_mul(y)
                                                        .wrapping_add(c as uint32_t);
                                                } else if nd <= DBL_DIG + 2 as ::core::ffi::c_int {
                                                    z = (10 as uint32_t)
                                                        .wrapping_mul(z)
                                                        .wrapping_add(c as uint32_t);
                                                }
                                                nz1 = 0 as ::core::ffi::c_int;
                                                nz = nz1;
                                            }
                                            s = s.offset(1);
                                            c = *s as ::core::ffi::c_int;
                                            current_block = 18435049525520518667;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if nd < 0 as ::core::ffi::c_int {
                        nd = DBL_DIG + 2 as ::core::ffi::c_int;
                    }
                    if nf < 0 as ::core::ffi::c_int {
                        nf = DBL_DIG + 2 as ::core::ffi::c_int;
                    }
                    e = 0 as ::core::ffi::c_int;
                    if c == 'e' as i32 || c == 'E' as i32 {
                        if crate::zend_type_core::value_is_zero(nd) && crate::zend_type_core::value_is_zero(nz) && crate::zend_type_core::value_is_zero(nz0) {
                            current_block = 9293791142837453619;
                        } else {
                            s00 = s;
                            esign = 0 as ::core::ffi::c_int;
                            let mut current_block_58: u64;
                            s = s.offset(1);
                            c = *s as ::core::ffi::c_int;
                            match c {
                                45 => {
                                    esign = 1 as ::core::ffi::c_int;
                                    current_block_58 = 377912794853624097;
                                }
                                43 => {
                                    current_block_58 = 377912794853624097;
                                }
                                _ => {
                                    current_block_58 = 18038362259723567392;
                                }
                            }
                            match current_block_58 {
                                377912794853624097 => {
                                    s = s.offset(1);
                                    c = *s as ::core::ffi::c_int;
                                }
                                _ => {}
                            }
                            if c >= '0' as i32 && c <= '9' as i32 {
                                while c == '0' as i32 {
                                    s = s.offset(1);
                                    c = *s as ::core::ffi::c_int;
                                }
                                if c > '0' as i32 && c <= '9' as i32 {
                                    L = (c - '0' as i32) as int32_t;
                                    s1 = s;
                                    loop {
                                        s = s.offset(1);
                                        c = *s as ::core::ffi::c_int;
                                        if !(c >= '0' as i32 && c <= '9' as i32) {
                                            break;
                                        }
                                        L = (10 as uint32_t)
                                            .wrapping_mul(L as uint32_t)
                                            .wrapping_add((c - '0' as i32) as uint32_t) as int32_t;
                                    }
                                    if s.offset_from(s1) as ::core::ffi::c_long
                                        > 8 as ::core::ffi::c_long || L > 19999 as int32_t
                                    {
                                        e = 19999 as ::core::ffi::c_int;
                                    } else {
                                        e = L as ::core::ffi::c_int;
                                    }
                                    if crate::zend_type_core::value_is_nonzero(esign) {
                                        e = -e;
                                    }
                                } else {
                                    e = 0 as ::core::ffi::c_int;
                                }
                            } else {
                                s = s00;
                            }
                            current_block = 2310077433060450808;
                        }
                    } else {
                        current_block = 2310077433060450808;
                    }
                    match current_block {
                        9293791142837453619 => {}
                        _ => {
                            if crate::zend_type_core::value_is_zero(nd) {
                                if crate::zend_type_core::value_is_zero(nz) && crate::zend_type_core::value_is_zero(nz0) {
                                    current_block = 9293791142837453619;
                                } else {
                                    current_block = 17018381803545760436;
                                }
                            } else {
                                e -= nf;
                                e1 = e;
                                bc.e0 = e1;
                                if crate::zend_type_core::value_is_zero(nd0) {
                                    nd0 = nd;
                                }
                                k = if nd < DBL_DIG + 2 as ::core::ffi::c_int {
                                    nd
                                } else {
                                    DBL_DIG + 2 as ::core::ffi::c_int
                                };
                                rv.d = y as ::core::ffi::c_double;
                                if k > 9 as ::core::ffi::c_int {
                                    rv.d = tens[(k - 9 as ::core::ffi::c_int) as usize] * rv.d
                                        + z as ::core::ffi::c_double;
                                }
                                bd0 = ::core::ptr::null_mut::<_zend_strtod_bigint>();
                                if nd <= DBL_DIG && 1i32 == 1 as ::core::ffi::c_int {
                                    if crate::zend_type_core::value_is_zero(e) {
                                        current_block = 17018381803545760436;
                                    } else if e > 0 as ::core::ffi::c_int {
                                        if e <= Ten_pmax {
                                            rv.d *= tens[e as usize];
                                            current_block = 17018381803545760436;
                                        } else {
                                            i = DBL_DIG - nd;
                                            if e <= Ten_pmax + i {
                                                e -= i;
                                                rv.d *= tens[i as usize];
                                                rv.d *= tens[e as usize];
                                                current_block = 17018381803545760436;
                                            } else {
                                                current_block = 3812947724376655173;
                                            }
                                        }
                                    } else if e >= -Ten_pmax {
                                        rv.d /= tens[-e as usize];
                                        current_block = 17018381803545760436;
                                    } else {
                                        current_block = 3812947724376655173;
                                    }
                                } else {
                                    current_block = 3812947724376655173;
                                }
                                match current_block {
                                    17018381803545760436 => {}
                                    _ => {
                                        e1 += nd - k;
                                        bc.scale = 0 as ::core::ffi::c_int;
                                        if e1 > 0 as ::core::ffi::c_int {
                                            i = e1 & 15 as ::core::ffi::c_int;
                                            if crate::zend_type_core::value_is_nonzero(i) {
                                                rv.d *= tens[i as usize];
                                            }
                                            e1 &= !(15 as ::core::ffi::c_int);
                                            if crate::zend_type_core::value_is_nonzero(e1) {
                                                if e1 > DBL_MAX_10_EXP {
                                                    current_block = 2395852607639144691;
                                                } else {
                                                    e1 >>= 4 as ::core::ffi::c_int;
                                                    j = 0 as ::core::ffi::c_int;
                                                    while e1 > 1 as ::core::ffi::c_int {
                                                        if e1 & 1 as ::core::ffi::c_int != 0 {
                                                            rv.d *= bigtens[j as usize];
                                                        }
                                                        j += 1;
                                                        e1 >>= 1 as ::core::ffi::c_int;
                                                    }
                                                    rv.L[1 as ::core::ffi::c_int as usize] = rv
                                                        .L[1 as ::core::ffi::c_int as usize]
                                                        .wrapping_sub((P * Exp_msk1) as uint32_t);
                                                    rv.d *= bigtens[j as usize];
                                                    z = rv.L[1 as ::core::ffi::c_int as usize]
                                                        & Exp_mask as uint32_t;
                                                    if z > (Exp_msk1 * (DBL_MAX_EXP + Bias - P)) as uint32_t {
                                                        current_block = 2395852607639144691;
                                                    } else {
                                                        if z
                                                            > (Exp_msk1
                                                                * (DBL_MAX_EXP + Bias - 1 as ::core::ffi::c_int - P))
                                                                as uint32_t
                                                        {
                                                            rv.L[1 as ::core::ffi::c_int as usize] = Big0 as uint32_t;
                                                            rv.L[0 as ::core::ffi::c_int as usize] = Big1 as uint32_t;
                                                        } else {
                                                            rv.L[1 as ::core::ffi::c_int as usize] = rv
                                                                .L[1 as ::core::ffi::c_int as usize]
                                                                .wrapping_add((P * Exp_msk1) as uint32_t);
                                                        }
                                                        current_block = 2838755337219234678;
                                                    }
                                                }
                                            } else {
                                                current_block = 2838755337219234678;
                                            }
                                        } else if e1 < 0 as ::core::ffi::c_int {
                                            e1 = -e1;
                                            i = e1 & 15 as ::core::ffi::c_int;
                                            if crate::zend_type_core::value_is_nonzero(i) {
                                                rv.d /= tens[i as usize];
                                            }
                                            e1 >>= 4 as ::core::ffi::c_int;
                                            if crate::zend_type_core::value_is_nonzero(e1) {
                                                if e1 >= (1 as ::core::ffi::c_int) << n_bigtens {
                                                    current_block = 10045522243039434087;
                                                } else {
                                                    if e1 & Scale_Bit != 0 {
                                                        bc.scale = 2 as ::core::ffi::c_int * P;
                                                    }
                                                    j = 0 as ::core::ffi::c_int;
                                                    while e1 > 0 as ::core::ffi::c_int {
                                                        if e1 & 1 as ::core::ffi::c_int != 0 {
                                                            rv.d *= tinytens[j as usize];
                                                        }
                                                        j += 1;
                                                        e1 >>= 1 as ::core::ffi::c_int;
                                                    }
                                                    if crate::zend_type_core::value_is_nonzero(bc.scale)
                                                        && {
                                                            j = ((2 as ::core::ffi::c_int * P + 1 as ::core::ffi::c_int)
                                                                as uint32_t)
                                                                .wrapping_sub(
                                                                    (rv.L[1 as ::core::ffi::c_int as usize]
                                                                        & Exp_mask as uint32_t) >> Exp_shift,
                                                                ) as ::core::ffi::c_int;
                                                            j > 0 as ::core::ffi::c_int
                                                        }
                                                    {
                                                        if j >= 32 as ::core::ffi::c_int {
                                                            if j > 54 as ::core::ffi::c_int {
                                                                current_block = 10045522243039434087;
                                                            } else {
                                                                rv.L[0 as ::core::ffi::c_int as usize] = 0 as uint32_t;
                                                                if j >= 53 as ::core::ffi::c_int {
                                                                    rv.L[1 as ::core::ffi::c_int as usize] = ((P
                                                                        + 2 as ::core::ffi::c_int) * Exp_msk1) as uint32_t;
                                                                } else {
                                                                    rv.L[1 as ::core::ffi::c_int as usize] = (rv
                                                                        .L[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
                                                                        & (0xffffffff as ::core::ffi::c_uint)
                                                                            << j - 32 as ::core::ffi::c_int) as uint32_t;
                                                                }
                                                                current_block = 4976922244085895320;
                                                            }
                                                        } else {
                                                            rv.L[0 as ::core::ffi::c_int as usize] = (rv
                                                                .L[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
                                                                & (0xffffffff as ::core::ffi::c_uint) << j) as uint32_t;
                                                            current_block = 4976922244085895320;
                                                        }
                                                    } else {
                                                        current_block = 4976922244085895320;
                                                    }
                                                    match current_block {
                                                        10045522243039434087 => {}
                                                        _ => {
                                                            if rv.d == 0. {
                                                                current_block = 10045522243039434087;
                                                            } else {
                                                                current_block = 2838755337219234678;
                                                            }
                                                        }
                                                    }
                                                }
                                            } else {
                                                current_block = 2838755337219234678;
                                            }
                                        } else {
                                            current_block = 2838755337219234678;
                                        }
                                        match current_block {
                                            2838755337219234678 => {
                                                bc.nd = nd - nz1;
                                                bc.nd0 = nd0;
                                                if nd > strtod_diglim {
                                                    j = 18 as ::core::ffi::c_int;
                                                    i = j;
                                                    if i > nd0 {
                                                        j += bc.dplen;
                                                    }
                                                    loop {
                                                        j -= 1;
                                                        if j < bc.dp1 && j >= bc.dp0 {
                                                            j = bc.dp0 - 1 as ::core::ffi::c_int;
                                                        }
                                                        if *s0.offset(j as isize) as ::core::ffi::c_int
                                                            != '0' as i32
                                                        {
                                                            break;
                                                        }
                                                        i -= 1;
                                                    }
                                                    e += nd - i;
                                                    nd = i;
                                                    if nd0 > nd {
                                                        nd0 = nd;
                                                    }
                                                    if nd < 9 as ::core::ffi::c_int {
                                                        y = 0 as uint32_t;
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < nd0 {
                                                            y = (10 as uint32_t)
                                                                .wrapping_mul(y)
                                                                .wrapping_add(*s0.offset(i as isize) as uint32_t)
                                                                .wrapping_sub('0' as i32 as uint32_t);
                                                            i += 1;
                                                        }
                                                        j = bc.dp1;
                                                        while i < nd {
                                                            let fresh60 = j;
                                                            j = j + 1;
                                                            y = (10 as uint32_t)
                                                                .wrapping_mul(y)
                                                                .wrapping_add(*s0.offset(fresh60 as isize) as uint32_t)
                                                                .wrapping_sub('0' as i32 as uint32_t);
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                bd0 = s2b(s0, nd0, nd, y, bc.dplen);
                                                loop {
                                                    bd = Balloc((*bd0).k);
                                                    memcpy(
                                                        &raw mut (*bd).sign as *mut ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_void,
                                                        &raw mut (*bd0).sign as *mut ::core::ffi::c_char
                                                            as *const ::core::ffi::c_void,
                                                        ((*bd0).wds as size_t)
                                                            .wrapping_mul(::core::mem::size_of::<int32_t>() as size_t)
                                                            .wrapping_add(
                                                                (2 as size_t)
                                                                    .wrapping_mul(
                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                    ),
                                                            ),
                                                    );
                                                    bb = d2b(&raw mut rv, &raw mut bbe, &raw mut bbbits);
                                                    bs = i2b(1 as ::core::ffi::c_int);
                                                    if e >= 0 as ::core::ffi::c_int {
                                                        bb5 = 0 as ::core::ffi::c_int;
                                                        bb2 = bb5;
                                                        bd5 = e;
                                                        bd2 = bd5;
                                                    } else {
                                                        bb5 = -e;
                                                        bb2 = bb5;
                                                        bd5 = 0 as ::core::ffi::c_int;
                                                        bd2 = bd5;
                                                    }
                                                    if bbe >= 0 as ::core::ffi::c_int {
                                                        bb2 += bbe;
                                                    } else {
                                                        bd2 -= bbe;
                                                    }
                                                    bs2 = bb2;
                                                    Lsb = LSB as uint32_t;
                                                    Lsb1 = 0 as uint32_t;
                                                    j = bbe - bc.scale;
                                                    i = j + bbbits - 1 as ::core::ffi::c_int;
                                                    j = P + 1 as ::core::ffi::c_int - bbbits;
                                                    if i < Emin {
                                                        i = Emin - i;
                                                        j -= i;
                                                        if i < 32 as ::core::ffi::c_int {
                                                            Lsb <<= i;
                                                        } else if i < 52 as ::core::ffi::c_int {
                                                            Lsb1 = Lsb << i - 32 as ::core::ffi::c_int;
                                                        } else {
                                                            Lsb1 = Exp_mask as uint32_t;
                                                        }
                                                    }
                                                    bb2 += j;
                                                    bd2 += j;
                                                    bd2 += bc.scale;
                                                    i = if bb2 < bd2 { bb2 } else { bd2 };
                                                    if i > bs2 {
                                                        i = bs2;
                                                    }
                                                    if i > 0 as ::core::ffi::c_int {
                                                        bb2 -= i;
                                                        bd2 -= i;
                                                        bs2 -= i;
                                                    }
                                                    if bb5 > 0 as ::core::ffi::c_int {
                                                        bs = pow5mult(bs, bb5);
                                                        bb1 = mult(bs, bb);
                                                        Bfree(bb);
                                                        bb = bb1;
                                                    }
                                                    if bb2 > 0 as ::core::ffi::c_int {
                                                        bb = lshift(bb, bb2);
                                                    }
                                                    if bd5 > 0 as ::core::ffi::c_int {
                                                        bd = pow5mult(bd, bd5);
                                                    }
                                                    if bd2 > 0 as ::core::ffi::c_int {
                                                        bd = lshift(bd, bd2);
                                                    }
                                                    if bs2 > 0 as ::core::ffi::c_int {
                                                        bs = lshift(bs, bs2);
                                                    }
                                                    delta = diff(bb, bd);
                                                    bc.dsign = (*delta).sign;
                                                    (*delta).sign = 0 as ::core::ffi::c_int;
                                                    i = cmp(delta, bs);
                                                    if bc.nd > nd && i <= 0 as ::core::ffi::c_int {
                                                        if crate::zend_type_core::value_is_nonzero(bc.dsign) {
                                                            req_bigcomp = 1 as ::core::ffi::c_int;
                                                            current_block = 11165373645405170214;
                                                            break;
                                                        } else {
                                                            i = -(1 as ::core::ffi::c_int);
                                                        }
                                                    }
                                                    if i < 0 as ::core::ffi::c_int {
                                                        if crate::zend_type_core::value_is_nonzero(bc.dsign)
                                                            || rv.L[0 as ::core::ffi::c_int as usize] != 0
                                                            || rv.L[1 as ::core::ffi::c_int as usize]
                                                                & Bndry_mask as uint32_t != 0
                                                            || rv.L[1 as ::core::ffi::c_int as usize]
                                                                & Exp_mask as uint32_t
                                                                <= ((2 as ::core::ffi::c_int * P + 1 as ::core::ffi::c_int)
                                                                    * Exp_msk1) as uint32_t
                                                        {
                                                            current_block = 11165373645405170214;
                                                            break;
                                                        }
                                                        if *(&raw mut (*delta).x as *mut uint32_t)
                                                            .offset(0 as ::core::ffi::c_int as isize) == 0
                                                            && (*delta).wds <= 1 as ::core::ffi::c_int
                                                        {
                                                            current_block = 11165373645405170214;
                                                            break;
                                                        }
                                                        delta = lshift(delta, Log2P);
                                                        if !(cmp(delta, bs) > 0 as ::core::ffi::c_int) {
                                                            current_block = 11165373645405170214;
                                                            break;
                                                        }
                                                        current_block = 13132612089906370832;
                                                    } else if i == 0 as ::core::ffi::c_int {
                                                        if crate::zend_type_core::value_is_nonzero(bc.dsign) {
                                                            if rv.L[1 as ::core::ffi::c_int as usize]
                                                                & Bndry_mask1 as uint32_t == Bndry_mask1 as uint32_t
                                                                && rv.L[0 as ::core::ffi::c_int as usize]
                                                                    == (if crate::zend_type_core::value_is_nonzero(bc.scale)
                                                                        && {
                                                                            y = rv.L[1 as ::core::ffi::c_int as usize]
                                                                                & Exp_mask as uint32_t;
                                                                            y <= (2 as ::core::ffi::c_int * P * Exp_msk1) as uint32_t
                                                                        }
                                                                    {
                                                                        0xffffffff as uint32_t
                                                                            & (0xffffffff as uint32_t)
                                                                                << ((2 as ::core::ffi::c_int * P + 1 as ::core::ffi::c_int)
                                                                                    as uint32_t)
                                                                                    .wrapping_sub(y >> Exp_shift)
                                                                    } else {
                                                                        0xffffffff as uint32_t
                                                                    })
                                                            {
                                                                if rv.L[1 as ::core::ffi::c_int as usize]
                                                                    == Big0 as uint32_t
                                                                    && rv.L[0 as ::core::ffi::c_int as usize]
                                                                        == Big1 as uint32_t
                                                                {
                                                                    current_block = 2395852607639144691;
                                                                    break;
                                                                }
                                                                rv.L[1 as ::core::ffi::c_int as usize] = (rv
                                                                    .L[1 as ::core::ffi::c_int as usize] & Exp_mask as uint32_t)
                                                                    .wrapping_add(Exp_msk1 as uint32_t);
                                                                rv.L[0 as ::core::ffi::c_int as usize] = 0 as uint32_t;
                                                                bc.dsign = 0 as ::core::ffi::c_int;
                                                                current_block = 11165373645405170214;
                                                                break;
                                                            } else {
                                                                current_block = 2036310225502455630;
                                                            }
                                                        } else if rv.L[1 as ::core::ffi::c_int as usize]
                                                            & Bndry_mask as uint32_t == 0
                                                            && rv.L[0 as ::core::ffi::c_int as usize] == 0
                                                        {
                                                            current_block = 13132612089906370832;
                                                        } else {
                                                            current_block = 2036310225502455630;
                                                        }
                                                        match current_block {
                                                            13132612089906370832 => {}
                                                            _ => {
                                                                if crate::zend_type_core::value_is_nonzero(Lsb1) {
                                                                    if rv.L[1 as ::core::ffi::c_int as usize] & Lsb1 == 0 {
                                                                        current_block = 11165373645405170214;
                                                                        break;
                                                                    }
                                                                } else if rv.L[0 as ::core::ffi::c_int as usize] & Lsb == 0
                                                                {
                                                                    current_block = 11165373645405170214;
                                                                    break;
                                                                }
                                                                if crate::zend_type_core::value_is_nonzero(bc.dsign) {
                                                                    rv.d += sulp(&raw mut rv, &raw mut bc);
                                                                } else {
                                                                    rv.d -= sulp(&raw mut rv, &raw mut bc);
                                                                    if rv.d == 0. {
                                                                        if !(bc.nd > nd) {
                                                                            current_block = 10045522243039434087;
                                                                            break;
                                                                        }
                                                                        bc.uflchk = 1 as ::core::ffi::c_int;
                                                                        current_block = 11165373645405170214;
                                                                        break;
                                                                    }
                                                                }
                                                                bc.dsign = 1 as ::core::ffi::c_int - bc.dsign;
                                                                current_block = 11165373645405170214;
                                                                break;
                                                            }
                                                        }
                                                    } else {
                                                        ::core::ptr::write_volatile(
                                                            &mut aadj as *mut ::core::ffi::c_double,
                                                            ratio(delta, bs),
                                                        );
                                                        if ::core::ptr::read_volatile::<
                                                            ::core::ffi::c_double,
                                                        >(&aadj as *const ::core::ffi::c_double) <= 2.0f64
                                                        {
                                                            if crate::zend_type_core::value_is_nonzero(bc.dsign) {
                                                                ::core::ptr::write_volatile(
                                                                    &mut aadj1 as *mut ::core::ffi::c_double,
                                                                    1.0f64,
                                                                );
                                                                ::core::ptr::write_volatile(
                                                                    &mut aadj as *mut ::core::ffi::c_double,
                                                                    ::core::ptr::read_volatile::<
                                                                        ::core::ffi::c_double,
                                                                    >(&aadj1 as *const ::core::ffi::c_double),
                                                                );
                                                            } else if rv.L[0 as ::core::ffi::c_int as usize] != 0
                                                                || rv.L[1 as ::core::ffi::c_int as usize]
                                                                    & Bndry_mask as uint32_t != 0
                                                            {
                                                                if rv.L[0 as ::core::ffi::c_int as usize]
                                                                    == Tiny1 as uint32_t
                                                                    && rv.L[1 as ::core::ffi::c_int as usize] == 0
                                                                {
                                                                    if !(bc.nd > nd) {
                                                                        current_block = 10045522243039434087;
                                                                        break;
                                                                    }
                                                                    bc.uflchk = 1 as ::core::ffi::c_int;
                                                                    current_block = 11165373645405170214;
                                                                    break;
                                                                } else {
                                                                    ::core::ptr::write_volatile(
                                                                        &mut aadj as *mut ::core::ffi::c_double,
                                                                        1.0f64,
                                                                    );
                                                                    ::core::ptr::write_volatile(
                                                                        &mut aadj1 as *mut ::core::ffi::c_double,
                                                                        -1.0f64,
                                                                    );
                                                                }
                                                            } else {
                                                                if aadj < 2.0f64 / FLT_RADIX as ::core::ffi::c_double {
                                                                    ::core::ptr::write_volatile(
                                                                        &mut aadj as *mut ::core::ffi::c_double,
                                                                        1.0f64 / FLT_RADIX as ::core::ffi::c_double,
                                                                    );
                                                                } else {
                                                                    ::core::ptr::write_volatile(
                                                                        &mut aadj as *mut ::core::ffi::c_double,
                                                                        ::core::ptr::read_volatile::<
                                                                            ::core::ffi::c_double,
                                                                        >(&aadj as *const ::core::ffi::c_double) * 0.5f64,
                                                                    );
                                                                }
                                                                ::core::ptr::write_volatile(
                                                                    &mut aadj1 as *mut ::core::ffi::c_double,
                                                                    -aadj,
                                                                );
                                                            }
                                                        } else {
                                                            ::core::ptr::write_volatile(
                                                                &mut aadj as *mut ::core::ffi::c_double,
                                                                ::core::ptr::read_volatile::<
                                                                    ::core::ffi::c_double,
                                                                >(&aadj as *const ::core::ffi::c_double) * 0.5f64,
                                                            );
                                                            ::core::ptr::write_volatile(
                                                                &mut aadj1 as *mut ::core::ffi::c_double,
                                                                if crate::zend_type_core::value_is_nonzero(bc.dsign) { aadj } else { -aadj },
                                                            );
                                                            if 1i32 == 0 as ::core::ffi::c_int {
                                                                ::core::ptr::write_volatile(
                                                                    &mut aadj1 as *mut ::core::ffi::c_double,
                                                                    ::core::ptr::read_volatile::<
                                                                        ::core::ffi::c_double,
                                                                    >(&aadj1 as *const ::core::ffi::c_double) + 0.5f64,
                                                                );
                                                            }
                                                        }
                                                        y = rv.L[1 as ::core::ffi::c_int as usize]
                                                            & Exp_mask as uint32_t;
                                                        if y
                                                            == (Exp_msk1
                                                                * (DBL_MAX_EXP + Bias - 1 as ::core::ffi::c_int))
                                                                as uint32_t
                                                        {
                                                            rv0.d = rv.d;
                                                            rv.L[1 as ::core::ffi::c_int as usize] = rv
                                                                .L[1 as ::core::ffi::c_int as usize]
                                                                .wrapping_sub((P * Exp_msk1) as uint32_t);
                                                            adj.d = aadj1 * ulp(&raw mut rv);
                                                            rv.d += adj.d;
                                                            if rv.L[1 as ::core::ffi::c_int as usize]
                                                                & Exp_mask as uint32_t
                                                                >= (Exp_msk1 * (DBL_MAX_EXP + Bias - P)) as uint32_t
                                                            {
                                                                if rv0.L[1 as ::core::ffi::c_int as usize]
                                                                    == Big0 as uint32_t
                                                                    && rv0.L[0 as ::core::ffi::c_int as usize]
                                                                        == Big1 as uint32_t
                                                                {
                                                                    current_block = 2395852607639144691;
                                                                    break;
                                                                }
                                                                rv.L[1 as ::core::ffi::c_int as usize] = Big0 as uint32_t;
                                                                rv.L[0 as ::core::ffi::c_int as usize] = Big1 as uint32_t;
                                                                current_block = 12057470423347130112;
                                                            } else {
                                                                rv.L[1 as ::core::ffi::c_int as usize] = rv
                                                                    .L[1 as ::core::ffi::c_int as usize]
                                                                    .wrapping_add((P * Exp_msk1) as uint32_t);
                                                                current_block = 958128786106592581;
                                                            }
                                                        } else {
                                                            if crate::zend_type_core::value_is_nonzero(bc.scale)
                                                                && y <= (2 as ::core::ffi::c_int * P * Exp_msk1) as uint32_t
                                                            {
                                                                if aadj
                                                                    <= 0x7fffffff as ::core::ffi::c_int as ::core::ffi::c_double
                                                                {
                                                                    z = aadj as uint32_t;
                                                                    if crate::zend_type_core::value_is_nonpositive(z) {
                                                                        z = 1 as uint32_t;
                                                                    }
                                                                    ::core::ptr::write_volatile(
                                                                        &mut aadj as *mut ::core::ffi::c_double,
                                                                        z as ::core::ffi::c_double,
                                                                    );
                                                                    ::core::ptr::write_volatile(
                                                                        &mut aadj1 as *mut ::core::ffi::c_double,
                                                                        if crate::zend_type_core::value_is_nonzero(bc.dsign) { aadj } else { -aadj },
                                                                    );
                                                                }
                                                                aadj2.d = aadj1;
                                                                aadj2.L[1 as ::core::ffi::c_int as usize] = aadj2
                                                                    .L[1 as ::core::ffi::c_int as usize]
                                                                    .wrapping_add(
                                                                        (((2 as ::core::ffi::c_int * P + 1 as ::core::ffi::c_int)
                                                                            * Exp_msk1) as uint32_t)
                                                                            .wrapping_sub(y),
                                                                    );
                                                                ::core::ptr::write_volatile(
                                                                    &mut aadj1 as *mut ::core::ffi::c_double,
                                                                    aadj2.d,
                                                                );
                                                                adj.d = aadj1 * ulp(&raw mut rv);
                                                                rv.d += adj.d;
                                                                if rv.d == 0.0f64 {
                                                                    req_bigcomp = 1 as ::core::ffi::c_int;
                                                                    current_block = 11165373645405170214;
                                                                    break;
                                                                }
                                                            } else {
                                                                adj.d = aadj1 * ulp(&raw mut rv);
                                                                rv.d += adj.d;
                                                            }
                                                            current_block = 958128786106592581;
                                                        }
                                                        match current_block {
                                                            12057470423347130112 => {}
                                                            _ => {
                                                                z = rv.L[1 as ::core::ffi::c_int as usize]
                                                                    & Exp_mask as uint32_t;
                                                                if bc.nd == nd {
                                                                    if crate::zend_type_core::value_is_zero(bc.scale) {
                                                                        if y == z {
                                                                            L = aadj as int32_t;
                                                                            ::core::ptr::write_volatile(
                                                                                &mut aadj as *mut ::core::ffi::c_double,
                                                                                ::core::ptr::read_volatile::<
                                                                                    ::core::ffi::c_double,
                                                                                >(&aadj as *const ::core::ffi::c_double)
                                                                                    - L as ::core::ffi::c_double,
                                                                            );
                                                                            if crate::zend_type_core::value_is_nonzero(bc.dsign)
                                                                                || rv.L[0 as ::core::ffi::c_int as usize] != 0
                                                                                || rv.L[1 as ::core::ffi::c_int as usize]
                                                                                    & Bndry_mask as uint32_t != 0
                                                                            {
                                                                                if aadj < 0.4999999f64 || aadj > 0.5000001f64 {
                                                                                    current_block = 11165373645405170214;
                                                                                    break;
                                                                                }
                                                                            } else if aadj
                                                                                < 0.4999999f64 / FLT_RADIX as ::core::ffi::c_double
                                                                            {
                                                                                current_block = 11165373645405170214;
                                                                                break;
                                                                            }
                                                                            current_block = 12057470423347130112;
                                                                        } else {
                                                                            current_block = 12057470423347130112;
                                                                        }
                                                                    } else {
                                                                        current_block = 12057470423347130112;
                                                                    }
                                                                } else {
                                                                    current_block = 12057470423347130112;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    match current_block {
                                                        13132612089906370832 => {
                                                            if crate::zend_type_core::value_is_nonzero(bc.scale) {
                                                                L = (rv.L[1 as ::core::ffi::c_int as usize]
                                                                    & Exp_mask as uint32_t) as int32_t;
                                                                if L
                                                                    <= (2 as int32_t * P as int32_t + 1 as int32_t)
                                                                        * Exp_msk1 as int32_t
                                                                {
                                                                    if L > (P as int32_t + 2 as int32_t) * Exp_msk1 as int32_t {
                                                                        current_block = 11165373645405170214;
                                                                        break;
                                                                    }
                                                                    if !(bc.nd > nd) {
                                                                        current_block = 10045522243039434087;
                                                                        break;
                                                                    }
                                                                    bc.uflchk = 1 as ::core::ffi::c_int;
                                                                    current_block = 11165373645405170214;
                                                                    break;
                                                                }
                                                            }
                                                            L = (rv.L[1 as ::core::ffi::c_int as usize]
                                                                & Exp_mask as uint32_t)
                                                                .wrapping_sub(Exp_msk1 as uint32_t) as int32_t;
                                                            rv.L[1 as ::core::ffi::c_int as usize] = (L
                                                                | Bndry_mask1 as int32_t) as uint32_t;
                                                            rv.L[0 as ::core::ffi::c_int as usize] = 0xffffffff
                                                                as ::core::ffi::c_uint as uint32_t;
                                                            if !(bc.nd > nd) {
                                                                current_block = 11165373645405170214;
                                                                break;
                                                            }
                                                        }
                                                        _ => {}
                                                    }
                                                    Bfree(bb);
                                                    Bfree(bd);
                                                    Bfree(bs);
                                                    Bfree(delta);
                                                }
                                                match current_block {
                                                    10045522243039434087 => {}
                                                    2395852607639144691 => {}
                                                    _ => {
                                                        Bfree(bb);
                                                        Bfree(bd);
                                                        Bfree(bs);
                                                        Bfree(bd0);
                                                        Bfree(delta);
                                                        if crate::zend_type_core::value_is_nonzero(req_bigcomp) {
                                                            bd0 = ::core::ptr::null_mut::<_zend_strtod_bigint>();
                                                            bc.e0 += nz1;
                                                            bigcomp(&raw mut rv, s0, &raw mut bc);
                                                            y = rv.L[1 as ::core::ffi::c_int as usize]
                                                                & Exp_mask as uint32_t;
                                                            if y == Exp_mask as uint32_t {
                                                                current_block = 2395852607639144691;
                                                            } else if crate::zend_type_core::value_is_zero(y) && rv.d == 0.0f64 {
                                                                current_block = 10045522243039434087;
                                                            } else {
                                                                current_block = 10313911150873838611;
                                                            }
                                                        } else {
                                                            current_block = 10313911150873838611;
                                                        }
                                                        match current_block {
                                                            10045522243039434087 => {}
                                                            2395852607639144691 => {}
                                                            _ => {
                                                                if crate::zend_type_core::value_is_nonzero(bc.scale) {
                                                                    rv0.L[1 as ::core::ffi::c_int as usize] = (Exp_1
                                                                        - 2 as ::core::ffi::c_int * P * Exp_msk1) as uint32_t;
                                                                    rv0.L[0 as ::core::ffi::c_int as usize] = 0 as uint32_t;
                                                                    rv.d *= rv0.d;
                                                                }
                                                                current_block = 17018381803545760436;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            _ => {}
                                        }
                                        match current_block {
                                            17018381803545760436 => {}
                                            _ => {
                                                match current_block {
                                                    10045522243039434087 => {
                                                        rv.d = 0.0f64;
                                                    }
                                                    _ => {
                                                        rv.L[1 as ::core::ffi::c_int as usize] = Exp_mask
                                                            as uint32_t;
                                                        rv.L[0 as ::core::ffi::c_int as usize] = 0 as uint32_t;
                                                    }
                                                }
                                                if crate::zend_type_core::ptr_is_present(bd0.is_null()) {
                                                    Bfree(bb);
                                                    Bfree(bd);
                                                    Bfree(bs);
                                                    Bfree(bd0);
                                                    Bfree(delta);
                                                }
                                                current_block = 17018381803545760436;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    match current_block {
        9293791142837453619 => {
            s = s00;
            sign = 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    if crate::zend_type_core::ptr_is_present(se.is_null()) {
        *se = s as *mut ::core::ffi::c_char;
    }
    return if crate::zend_type_core::value_is_nonzero(sign) { -rv.d } else { rv.d };
}
unsafe extern "C" fn rv_alloc(mut i: ::core::ffi::c_int) -> *mut ::core::ffi::c_char {
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut r: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut rem: size_t = 0;
    rem = (::core::mem::size_of::<_zend_strtod_bigint>() as usize)
        .wrapping_sub(::core::mem::size_of::<uint32_t>() as usize)
        .wrapping_sub(::core::mem::size_of::<::core::ffi::c_int>() as usize) as size_t;
    j = ::core::mem::size_of::<uint32_t>() as ::core::ffi::c_int;
    if i as size_t > ((INT_MAX >> 2 as ::core::ffi::c_int) as size_t).wrapping_add(rem) {
        i = ((INT_MAX >> 2 as ::core::ffi::c_int) as size_t).wrapping_add(rem)
            as ::core::ffi::c_int;
    }
    k = 0 as ::core::ffi::c_int;
    while rem.wrapping_add(j as size_t) <= i as size_t {
        k += 1;
        j <<= 1 as ::core::ffi::c_int;
    }
    r = Balloc(k) as *mut ::core::ffi::c_int;
    *r = k;
    executor_globals.strtod_state.result = r.offset(1 as ::core::ffi::c_int as isize)
        as *mut ::core::ffi::c_char;
    return executor_globals.strtod_state.result;
}
unsafe extern "C" fn nrv_alloc(
    mut s: *const ::core::ffi::c_char,
    mut rve: *mut *mut ::core::ffi::c_char,
    mut n: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut rv: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut t: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    rv = rv_alloc(n);
    t = rv;
    loop {
        let fresh34 = s;
        s = s.offset(1);
        *t = *fresh34;
        if !(*t != 0) {
            break;
        }
        t = t.offset(1);
    }
    if crate::zend_type_core::ptr_is_present(rve.is_null()) {
        *rve = t;
    }
    return rv;
}
#[no_mangle]
pub unsafe extern "C" fn zend_freedtoa(mut s: *mut ::core::ffi::c_char) {
    let mut b: *mut _zend_strtod_bigint = (s as *mut ::core::ffi::c_int)
        .offset(-(1 as ::core::ffi::c_int as isize)) as *mut _zend_strtod_bigint;
    (*b).k = *(b as *mut ::core::ffi::c_int);
    (*b).maxwds = (1 as ::core::ffi::c_int) << (*b).k;
    Bfree(b);
    if s == executor_globals.strtod_state.result {
        executor_globals.strtod_state.result = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_dtoa(
    mut dd: ::core::ffi::c_double,
    mut mode: ::core::ffi::c_int,
    mut ndigits: ::core::ffi::c_int,
    mut decpt: *mut ::core::ffi::c_int,
    mut sign: *mut bool,
    mut rve: *mut *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut current_block: u64;
    let mut bbits: ::core::ffi::c_int = 0;
    let mut b2: ::core::ffi::c_int = 0;
    let mut b5: ::core::ffi::c_int = 0;
    let mut be: ::core::ffi::c_int = 0;
    let mut dig: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut ieps: ::core::ffi::c_int = 0;
    let mut ilim: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ilim0: ::core::ffi::c_int = 0;
    let mut ilim1: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut k: ::core::ffi::c_int = 0;
    let mut k0: ::core::ffi::c_int = 0;
    let mut k_check: ::core::ffi::c_int = 0;
    let mut leftright: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut m5: ::core::ffi::c_int = 0;
    let mut s2: ::core::ffi::c_int = 0;
    let mut s5: ::core::ffi::c_int = 0;
    let mut spec_case: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut try_quick: ::core::ffi::c_int = 0;
    let mut L: int32_t = 0;
    let mut denorm: ::core::ffi::c_int = 0;
    let mut x: uint32_t = 0;
    let mut b: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    let mut b1: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut delta: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut mlo: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut mhi: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    let mut S: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<_zend_strtod_bigint>();
    let mut d2: U = U { d: 0. };
    let mut eps: U = U { d: 0. };
    let mut u: U = U { d: 0. };
    let mut ds: ::core::ffi::c_double = 0.;
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut eps1: U = U { d: 0. };
    if crate::zend_type_core::ptr_is_present(executor_globals.strtod_state.result.is_null()) {
        zend_freedtoa(executor_globals.strtod_state.result);
        executor_globals.strtod_state.result = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    u.d = dd;
    if u.L[1 as ::core::ffi::c_int as usize] & Sign_bit as uint32_t != 0 {
        *sign = 1 as ::core::ffi::c_int != 0;
        u.L[1 as ::core::ffi::c_int as usize] = (u.L[1 as ::core::ffi::c_int as usize]
            as ::core::ffi::c_uint & !Sign_bit) as uint32_t;
    } else {
        *sign = 0 as ::core::ffi::c_int != 0;
    }
    if u.L[1 as ::core::ffi::c_int as usize] & Exp_mask as uint32_t
        == Exp_mask as uint32_t
    {
        *decpt = 9999 as ::core::ffi::c_int;
        if u.L[0 as ::core::ffi::c_int as usize] == 0
            && u.L[1 as ::core::ffi::c_int as usize] & 0xfffff as uint32_t == 0
        {
            return nrv_alloc(
                b"Infinity\0" as *const u8 as *const ::core::ffi::c_char,
                rve,
                8 as ::core::ffi::c_int,
            );
        }
        return nrv_alloc(
            b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
            rve,
            3 as ::core::ffi::c_int,
        );
    }
    if u.d == 0. {
        *decpt = 1 as ::core::ffi::c_int;
        return nrv_alloc(
            b"0\0" as *const u8 as *const ::core::ffi::c_char,
            rve,
            1 as ::core::ffi::c_int,
        );
    }
    b = d2b(&raw mut u, &raw mut be, &raw mut bbits);
    i = (u.L[1 as ::core::ffi::c_int as usize] >> Exp_shift1
        & (Exp_mask >> Exp_shift1) as uint32_t) as ::core::ffi::c_int;
    if crate::zend_type_core::value_is_nonzero(i) {
        d2.d = u.d;
        d2.L[1 as ::core::ffi::c_int as usize] &= Frac_mask1 as uint32_t;
        d2.L[1 as ::core::ffi::c_int as usize] |= Exp_11 as uint32_t;
        i -= Bias;
        denorm = 0 as ::core::ffi::c_int;
    } else {
        i = bbits + be
            + (Bias + (P - 1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
        x = if i > 32 as ::core::ffi::c_int {
            u.L[1 as ::core::ffi::c_int as usize] << 64 as ::core::ffi::c_int - i
                | u.L[0 as ::core::ffi::c_int as usize] >> i - 32 as ::core::ffi::c_int
        } else {
            u.L[0 as ::core::ffi::c_int as usize] << 32 as ::core::ffi::c_int - i
        };
        d2.d = x as ::core::ffi::c_double;
        d2.L[1 as ::core::ffi::c_int as usize] = d2
            .L[1 as ::core::ffi::c_int as usize]
            .wrapping_sub((31 as ::core::ffi::c_int * Exp_msk1) as uint32_t);
        i
            -= Bias + (P - 1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
        denorm = 1 as ::core::ffi::c_int;
    }
    ds = (d2.d - 1.5f64) * 0.289529654602168f64 + 0.1760912590558f64
        + i as ::core::ffi::c_double * 0.301029995663981f64;
    k = ds as ::core::ffi::c_int;
    if ds < 0.0f64 && ds != k as ::core::ffi::c_double {
        k -= 1;
    }
    k_check = 1 as ::core::ffi::c_int;
    if k >= 0 as ::core::ffi::c_int && k <= Ten_pmax {
        if u.d < tens[k as usize] {
            k -= 1;
        }
        k_check = 0 as ::core::ffi::c_int;
    }
    j = bbits - i - 1 as ::core::ffi::c_int;
    if j >= 0 as ::core::ffi::c_int {
        b2 = 0 as ::core::ffi::c_int;
        s2 = j;
    } else {
        b2 = -j;
        s2 = 0 as ::core::ffi::c_int;
    }
    if k >= 0 as ::core::ffi::c_int {
        b5 = 0 as ::core::ffi::c_int;
        s5 = k;
        s2 += k;
    } else {
        b2 -= k;
        b5 = -k;
        s5 = 0 as ::core::ffi::c_int;
    }
    if mode < 0 as ::core::ffi::c_int || mode > 9 as ::core::ffi::c_int {
        mode = 0 as ::core::ffi::c_int;
    }
    try_quick = 1 as ::core::ffi::c_int;
    if mode > 5 as ::core::ffi::c_int {
        mode -= 4 as ::core::ffi::c_int;
        try_quick = 0 as ::core::ffi::c_int;
    }
    leftright = 1 as ::core::ffi::c_int;
    ilim1 = -(1 as ::core::ffi::c_int);
    ilim = ilim1;
    let mut current_block_84: u64;
    match mode {
        0 | 1 => {
            i = 18 as ::core::ffi::c_int;
            ndigits = 0 as ::core::ffi::c_int;
            current_block_84 = 12758904613967585247;
        }
        2 => {
            leftright = 0 as ::core::ffi::c_int;
            current_block_84 = 6899657415515212837;
        }
        4 => {
            current_block_84 = 6899657415515212837;
        }
        3 => {
            leftright = 0 as ::core::ffi::c_int;
            current_block_84 = 4360434650939162514;
        }
        5 => {
            current_block_84 = 4360434650939162514;
        }
        _ => {
            current_block_84 = 12758904613967585247;
        }
    }
    match current_block_84 {
        4360434650939162514 => {
            i = ndigits + k + 1 as ::core::ffi::c_int;
            ilim = i;
            ilim1 = i - 1 as ::core::ffi::c_int;
            if i <= 0 as ::core::ffi::c_int {
                i = 1 as ::core::ffi::c_int;
            }
        }
        6899657415515212837 => {
            if ndigits <= 0 as ::core::ffi::c_int {
                ndigits = 1 as ::core::ffi::c_int;
            }
            i = ndigits;
            ilim1 = i;
            ilim = ilim1;
        }
        _ => {}
    }
    s0 = rv_alloc(i);
    s = s0;
    if ilim >= 0 as ::core::ffi::c_int && ilim <= Quick_max && crate::zend_type_core::value_is_nonzero(try_quick) {
        i = 0 as ::core::ffi::c_int;
        d2.d = u.d;
        k0 = k;
        ilim0 = ilim;
        ieps = 2 as ::core::ffi::c_int;
        if k > 0 as ::core::ffi::c_int {
            ds = tens[(k & 0xf as ::core::ffi::c_int) as usize];
            j = k >> 4 as ::core::ffi::c_int;
            if j & Bletch != 0 {
                j &= Bletch - 1 as ::core::ffi::c_int;
                u.d /= bigtens[(n_bigtens - 1 as ::core::ffi::c_int) as usize];
                ieps += 1;
            }
            while crate::zend_type_core::value_is_nonzero(j) {
                if j & 1 as ::core::ffi::c_int != 0 {
                    ieps += 1;
                    ds *= bigtens[i as usize];
                }
                j >>= 1 as ::core::ffi::c_int;
                i += 1;
            }
            u.d /= ds;
        } else {
            j1 = -k;
            if crate::zend_type_core::value_is_nonzero(j1) {
                u.d *= tens[(j1 & 0xf as ::core::ffi::c_int) as usize];
                j = j1 >> 4 as ::core::ffi::c_int;
                while crate::zend_type_core::value_is_nonzero(j) {
                    if j & 1 as ::core::ffi::c_int != 0 {
                        ieps += 1;
                        u.d *= bigtens[i as usize];
                    }
                    j >>= 1 as ::core::ffi::c_int;
                    i += 1;
                }
            }
        }
        if crate::zend_type_core::value_is_nonzero(k_check) && u.d < 1.0f64 && ilim > 0 as ::core::ffi::c_int {
            if ilim1 <= 0 as ::core::ffi::c_int {
                current_block = 10836278028507960697;
            } else {
                ilim = ilim1;
                k -= 1;
                u.d *= 10.0f64;
                ieps += 1;
                current_block = 18425699056680496821;
            }
        } else {
            current_block = 18425699056680496821;
        }
        match current_block {
            18425699056680496821 => {
                eps.d = ieps as ::core::ffi::c_double * u.d + 7.0f64;
                eps.L[1 as ::core::ffi::c_int as usize] = eps
                    .L[1 as ::core::ffi::c_int as usize]
                    .wrapping_sub(
                        ((P - 1 as ::core::ffi::c_int) * Exp_msk1) as uint32_t,
                    );
                if ilim == 0 as ::core::ffi::c_int {
                    mhi = ::core::ptr::null_mut::<_zend_strtod_bigint>();
                    S = mhi;
                    u.d -= 5.0f64;
                    if u.d > eps.d {
                        current_block = 1304847908531748313;
                    } else if u.d < -eps.d {
                        current_block = 1904496638772900086;
                    } else {
                        current_block = 10836278028507960697;
                    }
                } else if crate::zend_type_core::value_is_nonzero(leftright) {
                    eps.d = 0.5f64 / tens[(ilim - 1 as ::core::ffi::c_int) as usize]
                        - eps.d;
                    if k0 < 0 as ::core::ffi::c_int && j1 >= 307 as ::core::ffi::c_int {
                        eps1.d = 1.01e256f64;
                        eps1.L[1 as ::core::ffi::c_int as usize] = eps1
                            .L[1 as ::core::ffi::c_int as usize]
                            .wrapping_sub(
                                (Exp_msk1 * (Bias + P - 1 as ::core::ffi::c_int))
                                    as uint32_t,
                            );
                        eps1.d *= tens[(j1 & 0xf as ::core::ffi::c_int) as usize];
                        i = 0 as ::core::ffi::c_int;
                        j = j1 - 256 as ::core::ffi::c_int >> 4 as ::core::ffi::c_int;
                        while crate::zend_type_core::value_is_nonzero(j) {
                            if j & 1 as ::core::ffi::c_int != 0 {
                                eps1.d *= bigtens[i as usize];
                            }
                            j >>= 1 as ::core::ffi::c_int;
                            i += 1;
                        }
                        if eps.d < eps1.d {
                            eps.d = eps1.d;
                        }
                    }
                    i = 0 as ::core::ffi::c_int;
                    loop {
                        L = u.d as int32_t;
                        u.d -= L as ::core::ffi::c_double;
                        let fresh0 = s;
                        s = s.offset(1);
                        *fresh0 = ('0' as i32 + L as ::core::ffi::c_int)
                            as ::core::ffi::c_char;
                        if 1.0f64 - u.d < eps.d {
                            current_block = 14169956710588712921;
                            break;
                        }
                        if u.d < eps.d {
                            current_block = 13337984628637181016;
                            break;
                        }
                        i += 1;
                        if i >= ilim {
                            current_block = 10836278028507960697;
                            break;
                        }
                        eps.d *= 10.0f64;
                        u.d *= 10.0f64;
                    }
                } else {
                    eps.d *= tens[(ilim - 1 as ::core::ffi::c_int) as usize];
                    i = 1 as ::core::ffi::c_int;
                    loop {
                        L = u.d as int32_t;
                        u.d -= L as ::core::ffi::c_double;
                        if u.d == 0. {
                            ilim = i;
                        }
                        let fresh1 = s;
                        s = s.offset(1);
                        *fresh1 = ('0' as i32 + L as ::core::ffi::c_int)
                            as ::core::ffi::c_char;
                        if i == ilim {
                            if u.d > 0.5f64 + eps.d {
                                current_block = 14169956710588712921;
                                break;
                            }
                            if !(u.d < 0.5f64 - eps.d) {
                                current_block = 10836278028507960697;
                                break;
                            }
                            loop {
                                s = s.offset(-1);
                                if !(*s as ::core::ffi::c_int == '0' as i32) {
                                    break;
                                }
                            }
                            s = s.offset(1);
                            current_block = 13337984628637181016;
                            break;
                        } else {
                            i += 1;
                            u.d *= 10.0f64;
                        }
                    }
                }
            }
            _ => {}
        }
        match current_block {
            13337984628637181016 => {}
            1304847908531748313 => {}
            1904496638772900086 => {}
            14169956710588712921 => {}
            _ => {
                s = s0;
                u.d = d2.d;
                k = k0;
                ilim = ilim0;
                current_block = 9587810615301548814;
            }
        }
    } else {
        current_block = 9587810615301548814;
    }
    match current_block {
        9587810615301548814 => {
            if be >= 0 as ::core::ffi::c_int && k <= Int_max {
                ds = tens[k as usize];
                if ndigits < 0 as ::core::ffi::c_int && ilim <= 0 as ::core::ffi::c_int {
                    mhi = ::core::ptr::null_mut::<_zend_strtod_bigint>();
                    S = mhi;
                    if ilim < 0 as ::core::ffi::c_int
                        || u.d <= 5 as ::core::ffi::c_int as ::core::ffi::c_double * ds
                    {
                        current_block = 1904496638772900086;
                    } else {
                        current_block = 1304847908531748313;
                    }
                } else {
                    i = 1 as ::core::ffi::c_int;
                    loop {
                        L = (u.d / ds) as int32_t;
                        u.d -= L as ::core::ffi::c_double * ds;
                        let fresh2 = s;
                        s = s.offset(1);
                        *fresh2 = ('0' as i32 + L as ::core::ffi::c_int)
                            as ::core::ffi::c_char;
                        if u.d == 0. {
                            current_block = 13337984628637181016;
                            break;
                        }
                        if i == ilim {
                            u.d += u.d;
                            if u.d > ds || u.d == ds && L & 1 as int32_t != 0 {
                                current_block = 14169956710588712921;
                                break;
                            } else {
                                current_block = 13337984628637181016;
                                break;
                            }
                        } else {
                            i += 1;
                            u.d *= 10.0f64;
                        }
                    }
                }
            } else {
                m2 = b2;
                m5 = b5;
                mlo = ::core::ptr::null_mut::<_zend_strtod_bigint>();
                mhi = mlo;
                if crate::zend_type_core::value_is_nonzero(leftright) {
                    i = if crate::zend_type_core::value_is_nonzero(denorm) {
                        be
                            + (Bias + (P - 1 as ::core::ffi::c_int)
                                - 1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    } else {
                        1 as ::core::ffi::c_int + P - bbits
                    };
                    b2 += i;
                    s2 += i;
                    mhi = i2b(1 as ::core::ffi::c_int);
                }
                if m2 > 0 as ::core::ffi::c_int && s2 > 0 as ::core::ffi::c_int {
                    i = if m2 < s2 { m2 } else { s2 };
                    b2 -= i;
                    m2 -= i;
                    s2 -= i;
                }
                if b5 > 0 as ::core::ffi::c_int {
                    if crate::zend_type_core::value_is_nonzero(leftright) {
                        if m5 > 0 as ::core::ffi::c_int {
                            mhi = pow5mult(mhi, m5);
                            b1 = mult(mhi, b);
                            Bfree(b);
                            b = b1;
                        }
                        j = b5 - m5;
                        if crate::zend_type_core::value_is_nonzero(j) {
                            b = pow5mult(b, j);
                        }
                    } else {
                        b = pow5mult(b, b5);
                    }
                }
                S = i2b(1 as ::core::ffi::c_int);
                if s5 > 0 as ::core::ffi::c_int {
                    S = pow5mult(S, s5);
                }
                spec_case = 0 as ::core::ffi::c_int;
                if mode < 2 as ::core::ffi::c_int || crate::zend_type_core::value_is_nonzero(leftright) {
                    if u.L[0 as ::core::ffi::c_int as usize] == 0
                        && u.L[1 as ::core::ffi::c_int as usize] & Bndry_mask as uint32_t
                            == 0
                        && u.L[1 as ::core::ffi::c_int as usize]
                            & (Exp_mask & !Exp_msk1) as uint32_t != 0
                    {
                        b2 += Log2P;
                        s2 += Log2P;
                        spec_case = 1 as ::core::ffi::c_int;
                    }
                }
                i = dshift(S, s2);
                b2 += i;
                m2 += i;
                s2 += i;
                if b2 > 0 as ::core::ffi::c_int {
                    b = lshift(b, b2);
                }
                if s2 > 0 as ::core::ffi::c_int {
                    S = lshift(S, s2);
                }
                if crate::zend_type_core::value_is_nonzero(k_check) {
                    if cmp(b, S) < 0 as ::core::ffi::c_int {
                        k -= 1;
                        b = multadd(
                            b,
                            10 as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                        if crate::zend_type_core::value_is_nonzero(leftright) {
                            mhi = multadd(
                                mhi,
                                10 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                            );
                        }
                        ilim = ilim1;
                    }
                }
                if ilim <= 0 as ::core::ffi::c_int
                    && (mode == 3 as ::core::ffi::c_int
                        || mode == 5 as ::core::ffi::c_int)
                {
                    if ilim < 0 as ::core::ffi::c_int
                        || {
                            S = multadd(
                                S,
                                5 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                            );
                            cmp(b, S) <= 0 as ::core::ffi::c_int
                        }
                    {
                        current_block = 1904496638772900086;
                    } else {
                        current_block = 1304847908531748313;
                    }
                } else {
                    if crate::zend_type_core::value_is_nonzero(leftright) {
                        if m2 > 0 as ::core::ffi::c_int {
                            mhi = lshift(mhi, m2);
                        }
                        mlo = mhi;
                        if crate::zend_type_core::value_is_nonzero(spec_case) {
                            mhi = Balloc((*mhi).k);
                            memcpy(
                                &raw mut (*mhi).sign as *mut ::core::ffi::c_char
                                    as *mut ::core::ffi::c_void,
                                &raw mut (*mlo).sign as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                ((*mlo).wds as size_t)
                                    .wrapping_mul(::core::mem::size_of::<int32_t>() as size_t)
                                    .wrapping_add(
                                        (2 as size_t)
                                            .wrapping_mul(
                                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                            ),
                                    ),
                            );
                            mhi = lshift(mhi, Log2P);
                        }
                        i = 1 as ::core::ffi::c_int;
                        loop {
                            dig = quorem(b, S) + '0' as i32;
                            j = cmp(b, mlo);
                            delta = diff(S, mhi);
                            j1 = if crate::zend_type_core::value_is_nonzero((*delta).sign) {
                                1 as ::core::ffi::c_int
                            } else {
                                cmp(b, delta)
                            };
                            Bfree(delta);
                            if j1 == 0 as ::core::ffi::c_int
                                && mode != 1 as ::core::ffi::c_int
                                && u.L[0 as ::core::ffi::c_int as usize] & 1 as uint32_t
                                    == 0
                            {
                                if !(dig == '9' as i32) {
                                    if j > 0 as ::core::ffi::c_int {
                                        dig += 1;
                                    }
                                    let fresh5 = s;
                                    s = s.offset(1);
                                    *fresh5 = dig as ::core::ffi::c_char;
                                    current_block = 5000345988663143883;
                                    break;
                                }
                            } else if j < 0 as ::core::ffi::c_int
                                || j == 0 as ::core::ffi::c_int
                                    && mode != 1 as ::core::ffi::c_int
                                    && u.L[0 as ::core::ffi::c_int as usize] & 1 as uint32_t
                                        == 0
                            {
                                if *(&raw mut (*b).x as *mut uint32_t)
                                    .offset(0 as ::core::ffi::c_int as isize) == 0
                                    && (*b).wds <= 1 as ::core::ffi::c_int
                                {
                                    current_block = 14576245594977646534;
                                } else if j1 > 0 as ::core::ffi::c_int {
                                    b = lshift(b, 1 as ::core::ffi::c_int);
                                    j1 = cmp(b, S);
                                    if (j1 > 0 as ::core::ffi::c_int
                                        || j1 == 0 as ::core::ffi::c_int
                                            && dig & 1 as ::core::ffi::c_int != 0)
                                        && {
                                            let fresh6 = dig;
                                            dig = dig + 1;
                                            fresh6 == '9' as i32
                                        }
                                    {
                                        current_block = 10166777621139174427;
                                    } else {
                                        current_block = 14576245594977646534;
                                    }
                                } else {
                                    current_block = 14576245594977646534;
                                }
                                match current_block {
                                    10166777621139174427 => {}
                                    _ => {
                                        let fresh7 = s;
                                        s = s.offset(1);
                                        *fresh7 = dig as ::core::ffi::c_char;
                                        current_block = 5000345988663143883;
                                        break;
                                    }
                                }
                            } else if j1 > 0 as ::core::ffi::c_int {
                                if !(dig == '9' as i32) {
                                    let fresh9 = s;
                                    s = s.offset(1);
                                    *fresh9 = (dig + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_char;
                                    current_block = 5000345988663143883;
                                    break;
                                }
                            } else {
                                let fresh10 = s;
                                s = s.offset(1);
                                *fresh10 = dig as ::core::ffi::c_char;
                                if i == ilim {
                                    current_block = 2627007089909013891;
                                    break;
                                }
                                b = multadd(
                                    b,
                                    10 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                );
                                if mlo == mhi {
                                    mhi = multadd(
                                        mhi,
                                        10 as ::core::ffi::c_int,
                                        0 as ::core::ffi::c_int,
                                    );
                                    mlo = mhi;
                                } else {
                                    mlo = multadd(
                                        mlo,
                                        10 as ::core::ffi::c_int,
                                        0 as ::core::ffi::c_int,
                                    );
                                    mhi = multadd(
                                        mhi,
                                        10 as ::core::ffi::c_int,
                                        0 as ::core::ffi::c_int,
                                    );
                                }
                                i += 1;
                                continue;
                            }
                            let fresh8 = s;
                            s = s.offset(1);
                            *fresh8 = '9' as i32 as ::core::ffi::c_char;
                            current_block = 8744643727662760496;
                            break;
                        }
                    } else {
                        i = 1 as ::core::ffi::c_int;
                        loop {
                            dig = quorem(b, S) + '0' as i32;
                            let fresh11 = s;
                            s = s.offset(1);
                            *fresh11 = dig as ::core::ffi::c_char;
                            if *(&raw mut (*b).x as *mut uint32_t)
                                .offset(0 as ::core::ffi::c_int as isize) == 0
                                && (*b).wds <= 1 as ::core::ffi::c_int
                            {
                                current_block = 5000345988663143883;
                                break;
                            }
                            if i >= ilim {
                                current_block = 2627007089909013891;
                                break;
                            }
                            b = multadd(
                                b,
                                10 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                            );
                            i += 1;
                        }
                    }
                    match current_block {
                        5000345988663143883 => {}
                        _ => {
                            match current_block {
                                2627007089909013891 => {
                                    b = lshift(b, 1 as ::core::ffi::c_int);
                                    j = cmp(b, S);
                                    if j > 0 as ::core::ffi::c_int
                                        || j == 0 as ::core::ffi::c_int
                                            && dig & 1 as ::core::ffi::c_int != 0
                                    {
                                        current_block = 8744643727662760496;
                                    } else {
                                        loop {
                                            s = s.offset(-1);
                                            if !(*s as ::core::ffi::c_int == '0' as i32) {
                                                break;
                                            }
                                        }
                                        s = s.offset(1);
                                        current_block = 5000345988663143883;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                5000345988663143883 => {}
                                _ => {
                                    loop {
                                        s = s.offset(-1);
                                        if !(*s as ::core::ffi::c_int == '9' as i32) {
                                            current_block = 5064563347926114487;
                                            break;
                                        }
                                        if !(s == s0) {
                                            continue;
                                        }
                                        k += 1;
                                        let fresh12 = s;
                                        s = s.offset(1);
                                        *fresh12 = '1' as i32 as ::core::ffi::c_char;
                                        current_block = 5000345988663143883;
                                        break;
                                    }
                                    match current_block {
                                        5000345988663143883 => {}
                                        _ => {
                                            let fresh13 = s;
                                            s = s.offset(1);
                                            *fresh13 += 1;
                                            current_block = 5000345988663143883;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    match current_block {
        1304847908531748313 => {
            let fresh4 = s;
            s = s.offset(1);
            *fresh4 = '1' as i32 as ::core::ffi::c_char;
            k += 1;
            current_block = 5000345988663143883;
        }
        14169956710588712921 => {
            loop {
                s = s.offset(-1);
                if !(*s as ::core::ffi::c_int == '9' as i32) {
                    break;
                }
                if !(s == s0) {
                    continue;
                }
                k += 1;
                *s = '0' as i32 as ::core::ffi::c_char;
                break;
            }
            let fresh3 = s;
            s = s.offset(1);
            *fresh3 += 1;
            current_block = 13337984628637181016;
        }
        1904496638772900086 => {
            k = -(1 as ::core::ffi::c_int) - ndigits;
            current_block = 5000345988663143883;
        }
        _ => {}
    }
    match current_block {
        5000345988663143883 => {
            Bfree(S);
            if crate::zend_type_core::ptr_is_present(mhi.is_null()) {
                if crate::zend_type_core::ptr_is_present(mlo.is_null()) && mlo != mhi {
                    Bfree(mlo);
                }
                Bfree(mhi);
            }
        }
        _ => {}
    }
    Bfree(b);
    *s = 0 as ::core::ffi::c_char;
    *decpt = k + 1 as ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_present(rve.is_null()) {
        *rve = s;
    }
    return s0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hex_strtod(
    mut str: *const ::core::ffi::c_char,
    mut endptr: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    let mut s: *const ::core::ffi::c_char = str;
    let mut c: ::core::ffi::c_char = 0;
    let mut any: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut value: ::core::ffi::c_double = 0 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    if *s as ::core::ffi::c_int == '0' as i32
        && (*s.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'x' as i32
            || *s.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 'X' as i32)
    {
        s = s.offset(2 as ::core::ffi::c_int as isize);
    }
    loop {
        let fresh66 = s;
        s = s.offset(1);
        c = *fresh66;
        if !(crate::zend_type_core::value_is_nonzero(c)) {
            break;
        }
        if c as ::core::ffi::c_int >= '0' as i32 && c as ::core::ffi::c_int <= '9' as i32
        {
            c = (c as ::core::ffi::c_int - '0' as i32) as ::core::ffi::c_char;
        } else if c as ::core::ffi::c_int >= 'A' as i32
            && c as ::core::ffi::c_int <= 'F' as i32
        {
            c = (c as ::core::ffi::c_int - ('A' as i32 - 10 as ::core::ffi::c_int))
                as ::core::ffi::c_char;
        } else {
            if !(c as ::core::ffi::c_int >= 'a' as i32
                && c as ::core::ffi::c_int <= 'f' as i32)
            {
                break;
            }
            c = (c as ::core::ffi::c_int - ('a' as i32 - 10 as ::core::ffi::c_int))
                as ::core::ffi::c_char;
        }
        any = 1 as ::core::ffi::c_int;
        value = value * 16 as ::core::ffi::c_int as ::core::ffi::c_double
            + c as ::core::ffi::c_int as ::core::ffi::c_double;
    }
    if crate::zend_type_core::ptr_is_present(endptr.is_null()) {
        *endptr = if crate::zend_type_core::value_is_nonzero(any) {
            s.offset(-(1 as ::core::ffi::c_int as isize))
        } else {
            str
        };
    }
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn zend_oct_strtod(
    mut str: *const ::core::ffi::c_char,
    mut endptr: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    let mut s: *const ::core::ffi::c_char = str;
    let mut c: ::core::ffi::c_char = 0;
    let mut value: ::core::ffi::c_double = 0 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    let mut any: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
    {
        if crate::zend_type_core::ptr_is_present(endptr.is_null()) {
            *endptr = str;
        }
        return 0.0f64;
    }
    loop {
        let fresh67 = s;
        s = s.offset(1);
        c = *fresh67;
        if !(crate::zend_type_core::value_is_nonzero(c)) {
            break;
        }
        if (c as ::core::ffi::c_int) < '0' as i32 || c as ::core::ffi::c_int > '7' as i32
        {
            break;
        }
        value = value * 8 as ::core::ffi::c_int as ::core::ffi::c_double
            + c as ::core::ffi::c_int as ::core::ffi::c_double
            - '0' as i32 as ::core::ffi::c_double;
        any = 1 as ::core::ffi::c_int;
    }
    if crate::zend_type_core::ptr_is_present(endptr.is_null()) {
        *endptr = if crate::zend_type_core::value_is_nonzero(any) {
            s.offset(-(1 as ::core::ffi::c_int as isize))
        } else {
            str
        };
    }
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn zend_bin_strtod(
    mut str: *const ::core::ffi::c_char,
    mut endptr: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    let mut s: *const ::core::ffi::c_char = str;
    let mut c: ::core::ffi::c_char = 0;
    let mut value: ::core::ffi::c_double = 0 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    let mut any: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if '0' as i32 == *s as ::core::ffi::c_int
        && ('b' as i32
            == *s.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            || 'B' as i32
                == *s.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
    {
        s = s.offset(2 as ::core::ffi::c_int as isize);
    }
    loop {
        let fresh68 = s;
        s = s.offset(1);
        c = *fresh68;
        if !(crate::zend_type_core::value_is_nonzero(c)) {
            break;
        }
        if !('0' as i32 == c as ::core::ffi::c_int
            || '1' as i32 == c as ::core::ffi::c_int)
        {
            break;
        }
        value = value * 2 as ::core::ffi::c_int as ::core::ffi::c_double
            + c as ::core::ffi::c_int as ::core::ffi::c_double
            - '0' as i32 as ::core::ffi::c_double;
        any = 1 as ::core::ffi::c_int;
    }
    if crate::zend_type_core::ptr_is_present(endptr.is_null()) {
        *endptr = (if crate::zend_type_core::value_is_nonzero(any) {
            s.offset(-(1 as ::core::ffi::c_int as isize))
        } else {
            str
        }) as *mut ::core::ffi::c_char;
    }
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn zend_gcvt(
    mut value: ::core::ffi::c_double,
    mut ndigit: ::core::ffi::c_int,
    mut dec_point: ::core::ffi::c_char,
    mut exponent: ::core::ffi::c_char,
    mut buf: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut digits: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut dst: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut src: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut decpt: ::core::ffi::c_int = 0;
    let mut sign: bool = false;
    let mut mode: ::core::ffi::c_int = if ndigit >= 0 as ::core::ffi::c_int {
        2 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    if mode == 0 as ::core::ffi::c_int {
        ndigit = 17 as ::core::ffi::c_int;
    }
    digits = zend_dtoa(
        value,
        mode,
        ndigit,
        &raw mut decpt,
        &raw mut sign,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
    if decpt == 9999 as ::core::ffi::c_int {
        snprintf(
            buf,
            (ndigit + 1 as ::core::ffi::c_int) as size_t,
            b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
            if crate::zend_type_core::value_is_nonzero(sign as ::core::ffi::c_int)
                && *digits as ::core::ffi::c_int == 'I' as i32
            {
                b"-\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            if *digits as ::core::ffi::c_int == 'I' as i32 {
                b"INF\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"NAN\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        zend_freedtoa(digits);
        return buf;
    }
    dst = buf;
    if sign {
        let fresh35 = dst;
        dst = dst.offset(1);
        *fresh35 = '-' as i32 as ::core::ffi::c_char;
    }
    if decpt >= 0 as ::core::ffi::c_int && decpt > ndigit
        || decpt < -(3 as ::core::ffi::c_int)
    {
        decpt -= 1;
        if decpt < 0 as ::core::ffi::c_int {
            sign = 1 as ::core::ffi::c_int != 0;
            decpt = -decpt;
        } else {
            sign = 0 as ::core::ffi::c_int != 0;
        }
        src = digits;
        let fresh36 = src;
        src = src.offset(1);
        let fresh37 = dst;
        dst = dst.offset(1);
        *fresh37 = *fresh36;
        let fresh38 = dst;
        dst = dst.offset(1);
        *fresh38 = dec_point;
        if *src as ::core::ffi::c_int == '\0' as i32 {
            let fresh39 = dst;
            dst = dst.offset(1);
            *fresh39 = '0' as i32 as ::core::ffi::c_char;
        } else {
            loop {
                let fresh40 = src;
                src = src.offset(1);
                let fresh41 = dst;
                dst = dst.offset(1);
                *fresh41 = *fresh40;
                if !(*src as ::core::ffi::c_int != '\0' as i32) {
                    break;
                }
            }
        }
        let fresh42 = dst;
        dst = dst.offset(1);
        *fresh42 = exponent;
        if sign {
            let fresh43 = dst;
            dst = dst.offset(1);
            *fresh43 = '-' as i32 as ::core::ffi::c_char;
        } else {
            let fresh44 = dst;
            dst = dst.offset(1);
            *fresh44 = '+' as i32 as ::core::ffi::c_char;
        }
        if decpt < 10 as ::core::ffi::c_int {
            let fresh45 = dst;
            dst = dst.offset(1);
            *fresh45 = ('0' as i32 + decpt) as ::core::ffi::c_char;
            *dst = '\0' as i32 as ::core::ffi::c_char;
        } else {
            let mut n: ::core::ffi::c_int = 0;
            n = decpt;
            i = 0 as ::core::ffi::c_int;
            loop {
                n /= 10 as ::core::ffi::c_int;
                if !(n != 0 as ::core::ffi::c_int) {
                    break;
                }
                i += 1;
            }
            *dst.offset((i + 1 as ::core::ffi::c_int) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            while decpt != 0 as ::core::ffi::c_int {
                let fresh46 = i;
                i = i - 1;
                *dst.offset(fresh46 as isize) = ('0' as i32
                    + decpt % 10 as ::core::ffi::c_int) as ::core::ffi::c_char;
                decpt /= 10 as ::core::ffi::c_int;
            }
        }
    } else if decpt < 0 as ::core::ffi::c_int {
        let fresh47 = dst;
        dst = dst.offset(1);
        *fresh47 = '0' as i32 as ::core::ffi::c_char;
        let fresh48 = dst;
        dst = dst.offset(1);
        *fresh48 = dec_point;
        loop {
            let fresh49 = dst;
            dst = dst.offset(1);
            *fresh49 = '0' as i32 as ::core::ffi::c_char;
            decpt += 1;
            if !(decpt < 0 as ::core::ffi::c_int) {
                break;
            }
        }
        src = digits;
        while *src as ::core::ffi::c_int != '\0' as i32 {
            let fresh50 = src;
            src = src.offset(1);
            let fresh51 = dst;
            dst = dst.offset(1);
            *fresh51 = *fresh50;
        }
        *dst = '\0' as i32 as ::core::ffi::c_char;
    } else {
        i = 0 as ::core::ffi::c_int;
        src = digits;
        while i < decpt {
            if *src as ::core::ffi::c_int != '\0' as i32 {
                let fresh52 = src;
                src = src.offset(1);
                let fresh53 = dst;
                dst = dst.offset(1);
                *fresh53 = *fresh52;
            } else {
                let fresh54 = dst;
                dst = dst.offset(1);
                *fresh54 = '0' as i32 as ::core::ffi::c_char;
            }
            i += 1;
        }
        if *src as ::core::ffi::c_int != '\0' as i32 {
            if src == digits {
                let fresh55 = dst;
                dst = dst.offset(1);
                *fresh55 = '0' as i32 as ::core::ffi::c_char;
            }
            let fresh56 = dst;
            dst = dst.offset(1);
            *fresh56 = dec_point;
            i = decpt;
            while *digits.offset(i as isize) as ::core::ffi::c_int != '\0' as i32 {
                let fresh57 = dst;
                dst = dst.offset(1);
                *fresh57 = *digits.offset(i as isize);
                i += 1;
            }
        }
        *dst = '\0' as i32 as ::core::ffi::c_char;
    }
    zend_freedtoa(digits);
    return buf;
}
unsafe extern "C" fn destroy_freelist() {
    let mut i: ::core::ffi::c_int = 0;
    let mut tmp: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    i = 0 as ::core::ffi::c_int;
    while i <= Kmax {
        let mut listp: *mut *mut _zend_strtod_bigint = (&raw mut executor_globals
            .strtod_state
            .freelist as *mut *mut zend_strtod_bigint)
            .offset(i as isize) as *mut *mut _zend_strtod_bigint;
        loop {
            tmp = *listp;
            if crate::zend_type_core::ptr_is_absent(tmp.is_null()) {
                break;
            }
            *listp = (*tmp).next as *mut _zend_strtod_bigint;
            free(tmp as *mut ::core::ffi::c_void);
        }
        executor_globals.strtod_state.freelist[i as usize] = ::core::ptr::null_mut::<
            zend_strtod_bigint,
        >();
        i += 1;
    }
}
unsafe extern "C" fn free_p5s() {
    let mut listp: *mut *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        *mut _zend_strtod_bigint,
    >();
    let mut tmp: *mut _zend_strtod_bigint = ::core::ptr::null_mut::<
        _zend_strtod_bigint,
    >();
    listp = &raw mut executor_globals.strtod_state.p5s as *mut *mut _zend_strtod_bigint;
    loop {
        tmp = *listp;
        if crate::zend_type_core::ptr_is_absent(tmp.is_null()) {
            break;
        }
        *listp = (*tmp).next as *mut _zend_strtod_bigint;
        free(tmp as *mut ::core::ffi::c_void);
    }
    executor_globals.strtod_state.p5s = ::core::ptr::null_mut::<zend_strtod_bigint>();
}
pub const ZEND_STRTOD_K_MAX: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const FLT_RADIX: ::core::ffi::c_int = __FLT_RADIX__;
pub const DBL_DIG: ::core::ffi::c_int = __DBL_DIG__;
pub const DBL_MAX_EXP: ::core::ffi::c_int = __DBL_MAX_EXP__;
pub const DBL_MAX_10_EXP: ::core::ffi::c_int = __DBL_MAX_10_EXP__;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const __DBL_DIG__: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const __DBL_MAX_10_EXP__: ::core::ffi::c_int = 308 as ::core::ffi::c_int;
pub const __DBL_MAX_EXP__: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const __FLT_RADIX__: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
