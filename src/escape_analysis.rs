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

extern "C" {
    fn zend_std_get_constructor(object: *mut zend_object) -> *mut zend_function;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_objects_destroy_object(object: *mut zend_object);
    fn zend_optimizer_get_class_entry_from_op1(
        script: *const zend_script,
        op_array: *const zend_op_array,
        opline: *const zend_op,
    ) -> *mut zend_class_entry;
    fn zend_array_type_info(zv: *const zval) -> uint32_t;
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
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_range {
    pub min: zend_long,
    pub max: zend_long,
    pub underflow: bool,
    pub overflow: bool,
}
pub type zend_ssa_range = _zend_ssa_range;
pub type _zend_ssa_negative_lat = ::core::ffi::c_uint;
pub const NEG_UNKNOWN: _zend_ssa_negative_lat = 5;
pub const NEG_USE_GT: _zend_ssa_negative_lat = 4;
pub const NEG_USE_LT: _zend_ssa_negative_lat = 3;
pub const NEG_INVARIANT: _zend_ssa_negative_lat = 2;
pub const NEG_INIT: _zend_ssa_negative_lat = 1;
pub const NEG_NONE: _zend_ssa_negative_lat = 0;
pub type zend_ssa_negative_lat = _zend_ssa_negative_lat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_range_constraint {
    pub range: zend_ssa_range,
    pub min_var: ::core::ffi::c_int,
    pub max_var: ::core::ffi::c_int,
    pub min_ssa_var: ::core::ffi::c_int,
    pub max_ssa_var: ::core::ffi::c_int,
    pub negative: zend_ssa_negative_lat,
}
pub type zend_ssa_range_constraint = _zend_ssa_range_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_type_constraint {
    pub type_mask: uint32_t,
    pub ce: *mut zend_class_entry,
}
pub type zend_ssa_type_constraint = _zend_ssa_type_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_ssa_pi_constraint {
    pub range: zend_ssa_range_constraint,
    pub type_0: zend_ssa_type_constraint,
}
pub type zend_ssa_pi_constraint = _zend_ssa_pi_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_phi {
    pub next: *mut zend_ssa_phi,
    pub pi: ::core::ffi::c_int,
    pub constraint: zend_ssa_pi_constraint,
    pub var: ::core::ffi::c_int,
    pub ssa_var: ::core::ffi::c_int,
    pub block: ::core::ffi::c_int,
    pub has_range_constraint: bool,
    pub use_chains: *mut *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
    pub sources: *mut ::core::ffi::c_int,
}
pub type zend_ssa_phi = _zend_ssa_phi;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_block {
    pub phis: *mut zend_ssa_phi,
}
pub type zend_ssa_block = _zend_ssa_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_op {
    pub op1_use: ::core::ffi::c_int,
    pub op2_use: ::core::ffi::c_int,
    pub result_use: ::core::ffi::c_int,
    pub op1_def: ::core::ffi::c_int,
    pub op2_def: ::core::ffi::c_int,
    pub result_def: ::core::ffi::c_int,
    pub op1_use_chain: ::core::ffi::c_int,
    pub op2_use_chain: ::core::ffi::c_int,
    pub res_use_chain: ::core::ffi::c_int,
}
pub type zend_ssa_op = _zend_ssa_op;
pub type _zend_ssa_escape_state = ::core::ffi::c_uint;
pub const ESCAPE_STATE_GLOBAL_ESCAPE: _zend_ssa_escape_state = 3;
pub const ESCAPE_STATE_FUNCTION_ESCAPE: _zend_ssa_escape_state = 2;
pub const ESCAPE_STATE_NO_ESCAPE: _zend_ssa_escape_state = 1;
pub const ESCAPE_STATE_UNKNOWN: _zend_ssa_escape_state = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_var {
    pub var: ::core::ffi::c_int,
    pub scc: ::core::ffi::c_int,
    pub definition: ::core::ffi::c_int,
    pub use_chain: ::core::ffi::c_int,
    pub definition_phi: *mut zend_ssa_phi,
    pub phi_use_chain: *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
    pub no_val_scc_entry_alias_escape_state: [u8; 1],
    pub c2rust_padding: [u8; 7],
}

// Hand-written bitfield accessors (round 10): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors Zend/Optimizer/zend_ssa.h; the storage byte holds
// no_val (bit 0), scc_entry (bit 1), alias (bits 2..=3),
// escape_state (bits 4..=5).
impl _zend_ssa_var {
    pub fn alias(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 2) & 0b11) as u32
    }
    pub fn escape_state(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 4) & 0b11) as u32
    }
    pub fn set_escape_state(&mut self, value: u32) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !(0b11 << 4)) | (((value as u8) & 0b11) << 4);
    }
}
pub type zend_ssa_var = _zend_ssa_var;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_var_info {
    pub type_0: uint32_t,
    pub has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference:
        [u8; 1],
    pub c2rust_padding: [u8; 3],
    pub range: zend_ssa_range,
    pub ce: *mut zend_class_entry,
}

// Hand-written bitfield accessor (round 10): is_instanceof is bit 1
// of the storage byte (bit 0 is has_range); see zend_ssa.h.
impl _zend_ssa_var_info {
    pub fn is_instanceof(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 1) & 1 != 0
    }
}
pub type zend_ssa_var_info = _zend_ssa_var_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa {
    pub cfg: zend_cfg,
    pub vars_count: ::core::ffi::c_int,
    pub sccs: ::core::ffi::c_int,
    pub blocks: *mut zend_ssa_block,
    pub ops: *mut zend_ssa_op,
    pub vars: *mut zend_ssa_var,
    pub var_info: *mut zend_ssa_var_info,
}
pub type zend_ssa = _zend_ssa;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const ZEND_ACC_EXPLICIT_ABSTRACT_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_INTERFACE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_IMPLICIT_ABSTRACT_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_CONSTANTS_UPDATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ARRAY_ELEMENT_REF: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26;
pub const ZEND_ASSIGN_DIM_OP: ::core::ffi::c_int = 27;
pub const ZEND_ASSIGN_OBJ_OP: ::core::ffi::c_int = 28;
pub const ZEND_ASSIGN_STATIC_PROP_OP: ::core::ffi::c_int = 29;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31;
pub const ZEND_ASSIGN_OBJ_REF: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const ZEND_NEW: ::core::ffi::c_int = 68;
pub const ZEND_INIT_ARRAY: ::core::ffi::c_int = 71 as ::core::ffi::c_int;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_R: ::core::ffi::c_int = 81;
pub const ZEND_FETCH_OBJ_R: ::core::ffi::c_int = 82;
pub const ZEND_FETCH_DIM_IS: ::core::ffi::c_int = 90;
pub const ZEND_FETCH_OBJ_IS: ::core::ffi::c_int = 91;
pub const ZEND_ISSET_ISEMPTY_DIM_OBJ: ::core::ffi::c_int = 115;
pub const ZEND_PRE_INC_OBJ: ::core::ffi::c_int = 132;
pub const ZEND_PRE_DEC_OBJ: ::core::ffi::c_int = 133;
pub const ZEND_POST_INC_OBJ: ::core::ffi::c_int = 134;
pub const ZEND_POST_DEC_OBJ: ::core::ffi::c_int = 135;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_PROP_OBJ: ::core::ffi::c_int = 148;
#[inline(always)]
unsafe extern "C" fn zend_ssa_next_use(
    mut ssa_op: *const zend_ssa_op,
    mut var: ::core::ffi::c_int,
    mut use_0: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    ssa_op = ssa_op.offset(use_0 as isize);
    if (*ssa_op).op1_use == var {
        return (*ssa_op).op1_use_chain;
    } else if (*ssa_op).op2_use == var {
        return (*ssa_op).op2_use_chain;
    } else {
        return (*ssa_op).res_use_chain;
    };
}
#[inline(always)]
unsafe extern "C" fn union_find_init(
    mut parent: *mut ::core::ffi::c_int,
    mut size: *mut ::core::ffi::c_int,
    mut count: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        *parent.offset(i as isize) = i;
        *size.offset(i as isize) = 1 as ::core::ffi::c_int;
        i += 1;
    }
}
#[inline(always)]
unsafe extern "C" fn union_find_root(
    mut parent: *mut ::core::ffi::c_int,
    mut i: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: ::core::ffi::c_int = *parent.offset(i as isize);
    while i != p {
        p = *parent.offset(p as isize);
        *parent.offset(i as isize) = p;
        i = p;
        p = *parent.offset(i as isize);
    }
    return i;
}
#[inline(always)]
unsafe extern "C" fn union_find_unite(
    mut parent: *mut ::core::ffi::c_int,
    mut size: *mut ::core::ffi::c_int,
    mut i: ::core::ffi::c_int,
    mut j: ::core::ffi::c_int,
) {
    let mut r1: ::core::ffi::c_int = union_find_root(parent, i);
    let mut r2: ::core::ffi::c_int = union_find_root(parent, j);
    if r1 != r2 {
        if *size.offset(r1 as isize) < *size.offset(r2 as isize) {
            *parent.offset(r1 as isize) = r2;
            *size.offset(r2 as isize) += *size.offset(r1 as isize);
        } else {
            *parent.offset(r2 as isize) = r1;
            *size.offset(r1 as isize) += *size.offset(r2 as isize);
        }
    }
}
unsafe extern "C" fn zend_build_equi_escape_sets(
    mut parent: *mut ::core::ffi::c_int,
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
) -> zend_result {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut ssa_vars: *mut zend_ssa_var = (*ssa).vars;
    let mut ssa_vars_count: ::core::ffi::c_int = (*ssa).vars_count;
    let mut p: *mut zend_ssa_phi = ::core::ptr::null_mut::<zend_ssa_phi>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut use_heap: bool = false;
    use_heap = ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
        .wrapping_mul(ssa_vars_count as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    size = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(ssa_vars_count as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(ssa_vars_count as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(ssa_vars_count as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_absent(size.is_null()) {
        return FAILURE;
    }
    union_find_init(parent, size, ssa_vars_count);
    i = 0 as ::core::ffi::c_int;
    while i < ssa_vars_count {
        if !(*ssa_vars.offset(i as isize)).definition_phi.is_null() {
            p = (*ssa_vars.offset(i as isize)).definition_phi;
            if (*p).pi >= 0 as ::core::ffi::c_int {
                union_find_unite(
                    parent,
                    size,
                    i,
                    *(*p).sources.offset(0 as ::core::ffi::c_int as isize),
                );
            } else {
                j = 0 as ::core::ffi::c_int;
                while j < (*(*ssa).cfg.blocks.offset((*p).block as isize)).predecessors_count {
                    union_find_unite(parent, size, i, *(*p).sources.offset(j as isize));
                    j += 1;
                }
            }
        } else if (*ssa_vars.offset(i as isize)).definition >= 0 as ::core::ffi::c_int {
            let mut def: ::core::ffi::c_int = (*ssa_vars.offset(i as isize)).definition;
            let mut op: *mut zend_ssa_op = (*ssa).ops.offset(def as isize);
            let mut opline: *mut zend_op = (*op_array).opcodes.offset(def as isize);
            if (*op).op1_def >= 0 as ::core::ffi::c_int {
                if (*op).op1_use >= 0 as ::core::ffi::c_int {
                    if (*opline).opcode as ::core::ffi::c_int != ZEND_ASSIGN {
                        union_find_unite(parent, size, (*op).op1_def, (*op).op1_use);
                    }
                }
                if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN
                    && (*op).op2_use >= 0 as ::core::ffi::c_int
                {
                    union_find_unite(parent, size, (*op).op1_def, (*op).op2_use);
                }
            }
            if (*op).op2_def >= 0 as ::core::ffi::c_int {
                if (*op).op2_use >= 0 as ::core::ffi::c_int {
                    union_find_unite(parent, size, (*op).op2_def, (*op).op2_use);
                }
            }
            if (*op).result_def >= 0 as ::core::ffi::c_int {
                if (*op).result_use >= 0 as ::core::ffi::c_int {
                    if (*opline).opcode as ::core::ffi::c_int != ZEND_QM_ASSIGN {
                        union_find_unite(parent, size, (*op).result_def, (*op).result_use);
                    }
                }
                if (*opline).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN
                    && (*op).op1_use >= 0 as ::core::ffi::c_int
                {
                    union_find_unite(parent, size, (*op).result_def, (*op).op1_use);
                }
                if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN
                    && (*op).op2_use >= 0 as ::core::ffi::c_int
                {
                    union_find_unite(parent, size, (*op).result_def, (*op).op2_use);
                }
                if (*opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN
                    && (*op).op1_def >= 0 as ::core::ffi::c_int
                {
                    union_find_unite(parent, size, (*op).result_def, (*op).op1_def);
                }
            }
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < ssa_vars_count {
        *parent.offset(i as isize) = union_find_root(parent, i);
        i += 1;
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(size as *mut ::core::ffi::c_void);
    }
    return SUCCESS;
}
unsafe extern "C" fn is_allocation_def(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut def: ::core::ffi::c_int,
    mut var: ::core::ffi::c_int,
    mut script: *const zend_script,
) -> bool {
    let mut ssa_op: *mut zend_ssa_op = (*ssa).ops.offset(def as isize);
    let mut opline: *mut zend_op = (*op_array).opcodes.offset(def as isize);
    if (*ssa_op).result_def == var {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_INIT_ARRAY => return 1 as ::core::ffi::c_int != 0,
            ZEND_NEW => {
                let mut ce: *mut zend_class_entry =
                    zend_optimizer_get_class_entry_from_op1(script, op_array, opline);
                let mut forbidden_flags: uint32_t = (ZEND_ACC_IMPLICIT_ABSTRACT_CLASS
                    | ZEND_ACC_EXPLICIT_ABSTRACT_CLASS
                    | ZEND_ACC_INTERFACE
                    | ZEND_ACC_TRAIT)
                    as uint32_t;
                if crate::zend_type_core::ptr_is_present(ce.is_null())
                    && crate::zend_type_core::ptr_is_absent((*ce).c2rust_unnamed.parent.is_null())
                    && (*ce).c2rust_unnamed_0.create_object.is_none()
                    && (*(*ce).default_object_handlers).get_constructor
                        == Some(
                            zend_std_get_constructor
                                as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
                        )
                    && (*(*ce).default_object_handlers).dtor_obj
                        == Some(
                            zend_objects_destroy_object
                                as unsafe extern "C" fn(*mut zend_object) -> (),
                        )
                    && crate::zend_type_core::ptr_is_absent((*ce).constructor.is_null())
                    && crate::zend_type_core::ptr_is_absent((*ce).destructor.is_null())
                    && crate::zend_type_core::ptr_is_absent((*ce).__get.is_null())
                    && crate::zend_type_core::ptr_is_absent((*ce).__set.is_null())
                    && crate::zend_type_core::ptr_is_absent((*ce).__isset.is_null())
                    && crate::zend_type_core::value_is_zero((*ce).num_hooked_props)
                    && (*ce).ce_flags & forbidden_flags == 0
                    && crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_CONSTANTS_UPDATED as uint32_t)
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            ZEND_QM_ASSIGN => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type(
                        (if (*op_array).fn_flags
                            & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                            != 0
                        {
                            (opline as *mut ::core::ffi::c_char)
                                .offset((*opline).op1.constant as int32_t as isize)
                                as *mut zval
                        } else {
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                        }),
                    ) as ::core::ffi::c_int
                        == IS_ARRAY
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
                if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                    && crate::zend_type_core::flags_any_set(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_BE_ARRAY as uint32_t)
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            ZEND_ASSIGN => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                    && crate::zend_type_core::flags_any_set(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_BE_ARRAY as uint32_t)
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            _ => {}
        }
    } else if (*ssa_op).op1_def == var {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_ASSIGN => {
                if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type(
                        (if (*op_array).fn_flags
                            & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                            != 0
                        {
                            (opline as *mut ::core::ffi::c_char)
                                .offset((*opline).op2.constant as int32_t as isize)
                                as *mut zval
                        } else {
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                        }),
                    ) as ::core::ffi::c_int
                        == IS_ARRAY
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
                if (*opline).op2_type as ::core::ffi::c_int == IS_CV
                    && crate::zend_type_core::flags_any_set(_ssa_op2_info(op_array, ssa, opline, ssa_op), MAY_BE_ARRAY as uint32_t)
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            ZEND_ASSIGN_DIM => {
                if _ssa_op1_info(op_array, ssa, opline, ssa_op)
                    & (MAY_BE_UNDEF | MAY_BE_NULL | MAY_BE_FALSE) as uint32_t
                    != 0
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            _ => {}
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn is_local_def(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut def: ::core::ffi::c_int,
    mut var: ::core::ffi::c_int,
    mut script: *const zend_script,
) -> bool {
    let mut op: *mut zend_ssa_op = (*ssa).ops.offset(def as isize);
    let mut opline: *mut zend_op = (*op_array).opcodes.offset(def as isize);
    if (*op).result_def == var {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_INIT_ARRAY | ZEND_ADD_ARRAY_ELEMENT | ZEND_QM_ASSIGN | ZEND_ASSIGN => {
                return 1 as ::core::ffi::c_int != 0;
            }
            ZEND_NEW => {
                let mut ce: *mut zend_class_entry =
                    zend_optimizer_get_class_entry_from_op1(script, op_array, opline);
                if crate::zend_type_core::ptr_is_present(ce.is_null())
                    && (*ce).c2rust_unnamed_0.create_object.is_none()
                    && (*(*ce).default_object_handlers).get_constructor
                        == Some(
                            zend_std_get_constructor
                                as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
                        )
                    && (*(*ce).default_object_handlers).dtor_obj
                        == Some(
                            zend_objects_destroy_object
                                as unsafe extern "C" fn(*mut zend_object) -> (),
                        )
                    && crate::zend_type_core::ptr_is_absent((*ce).constructor.is_null())
                    && crate::zend_type_core::ptr_is_absent((*ce).destructor.is_null())
                    && crate::zend_type_core::ptr_is_absent((*ce).__get.is_null())
                    && crate::zend_type_core::ptr_is_absent((*ce).__set.is_null())
                    && crate::zend_type_core::ptr_is_absent((*ce).__isset.is_null())
                    && crate::zend_type_core::value_is_zero((*ce).num_hooked_props)
                    && crate::zend_type_core::ptr_is_absent((*ce).c2rust_unnamed.parent.is_null())
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            _ => {}
        }
    } else if (*op).op1_def == var {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_ASSIGN | ZEND_ASSIGN_DIM | ZEND_ASSIGN_OBJ | ZEND_ASSIGN_OBJ_REF
            | ZEND_ASSIGN_DIM_OP | ZEND_ASSIGN_OBJ_OP | ZEND_PRE_INC_OBJ | ZEND_PRE_DEC_OBJ
            | ZEND_POST_INC_OBJ | ZEND_POST_DEC_OBJ => return 1 as ::core::ffi::c_int != 0,
            _ => {}
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn may_be_array_access(mut info: *const zend_ssa_var_info) -> bool {
    if crate::zend_type_core::flags_are_clear((*info).type_0, MAY_BE_OBJECT as uint32_t) {
        return 0 as ::core::ffi::c_int != 0;
    }
    let mut ce: *const zend_class_entry = (*info).ce;
    if crate::zend_type_core::ptr_is_absent(ce.is_null()) || crate::zend_type_core::value_is_nonzero((*info).is_instanceof() as ::core::ffi::c_int) {
        return 1 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t) {
        return crate::zend_type_core::ptr_is_present((*ce).arrayaccess_funcs_ptr.is_null());
    }
    return crate::zend_type_core::value_is_nonzero((*ce).num_interfaces) || crate::zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null());
}
unsafe extern "C" fn is_escape_use(
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
    mut use_0: ::core::ffi::c_int,
    mut var: ::core::ffi::c_int,
) -> bool {
    let mut ssa_op: *mut zend_ssa_op = (*ssa).ops.offset(use_0 as isize);
    let mut opline: *mut zend_op = (*op_array).opcodes.offset(use_0 as isize);
    if (*ssa_op).op1_use == var {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_QM_ASSIGN => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                    if crate::zend_type_core::flags_any_set(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_BE_OBJECT as uint32_t)
                    {
                        return 1 as ::core::ffi::c_int != 0;
                    }
                }
            }
            ZEND_ISSET_ISEMPTY_DIM_OBJ
            | ZEND_FETCH_DIM_R
            | ZEND_FETCH_DIM_IS
            | ZEND_ASSIGN_DIM_OP
            | ZEND_ASSIGN_DIM => {
                if may_be_array_access(
                    (*ssa).var_info.offset((*ssa_op).op1_use as isize) as *mut zend_ssa_var_info
                ) {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            ZEND_ASSIGN_OP => return 1 as ::core::ffi::c_int != 0,
            ZEND_ASSIGN_OBJ_REF => return true_0 != 0,
            ZEND_ASSIGN
            | ZEND_ISSET_ISEMPTY_PROP_OBJ
            | ZEND_FETCH_OBJ_R
            | ZEND_FETCH_OBJ_IS
            | ZEND_ASSIGN_OBJ_OP
            | ZEND_ASSIGN_STATIC_PROP_OP
            | ZEND_ASSIGN_OBJ
            | ZEND_PRE_INC_OBJ
            | ZEND_PRE_DEC_OBJ
            | ZEND_POST_INC_OBJ
            | ZEND_POST_DEC_OBJ => {}
            ZEND_INIT_ARRAY | ZEND_ADD_ARRAY_ELEMENT => {
                if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_ARRAY_ELEMENT_REF as uint32_t) {
                    return 1 as ::core::ffi::c_int != 0;
                }
                if crate::zend_type_core::flags_any_set(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_BE_OBJECT as uint32_t) {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            ZEND_OP_DATA => {
                if (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                    as ::core::ffi::c_int
                    != ZEND_ASSIGN_DIM
                    && (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                        as ::core::ffi::c_int
                        != ZEND_ASSIGN_OBJ
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
                if crate::zend_type_core::flags_any_set(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_BE_OBJECT as uint32_t) {
                    return 1 as ::core::ffi::c_int != 0;
                }
                opline = opline.offset(-1);
                ssa_op = ssa_op.offset(-1);
                if (*opline).op1_type as ::core::ffi::c_int != IS_CV
                    || crate::zend_type_core::flags_any_set(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_BE_REF as uint32_t)
                    || (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
                        && (*(*ssa).vars.offset((*ssa_op).op1_def as isize)).alias()
                            as ::core::ffi::c_int
                            != 0
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
            }
            _ => return 1 as ::core::ffi::c_int != 0,
        }
    }
    if (*ssa_op).op2_use == var {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_ASSIGN => {
                if (*opline).op1_type as ::core::ffi::c_int != IS_CV
                    || crate::zend_type_core::flags_any_set(_ssa_op1_info(op_array, ssa, opline, ssa_op), MAY_BE_REF as uint32_t)
                    || (*ssa_op).op1_def >= 0 as ::core::ffi::c_int
                        && (*(*ssa).vars.offset((*ssa_op).op1_def as isize)).alias()
                            as ::core::ffi::c_int
                            != 0
                {
                    return 1 as ::core::ffi::c_int != 0;
                }
                if (*opline).op2_type as ::core::ffi::c_int == IS_CV
                    || (*opline).result_type as ::core::ffi::c_int != IS_UNUSED
                {
                    if crate::zend_type_core::flags_any_set(_ssa_op2_info(op_array, ssa, opline, ssa_op), MAY_BE_OBJECT as uint32_t)
                    {
                        return 1 as ::core::ffi::c_int != 0;
                    }
                }
            }
            _ => return 1 as ::core::ffi::c_int != 0,
        }
    }
    if (*ssa_op).result_use == var {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_ASSIGN | ZEND_QM_ASSIGN | ZEND_INIT_ARRAY | ZEND_ADD_ARRAY_ELEMENT => {}
            _ => return 1 as ::core::ffi::c_int != 0,
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ssa_escape_analysis(
    mut script: *const zend_script,
    mut op_array: *mut zend_op_array,
    mut ssa: *mut zend_ssa,
) -> zend_result {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut ssa_vars: *mut zend_ssa_var = (*ssa).vars;
    let mut ssa_vars_count: ::core::ffi::c_int = (*ssa).vars_count;
    let mut i: ::core::ffi::c_int = 0;
    let mut root: ::core::ffi::c_int = 0;
    let mut use_0: ::core::ffi::c_int = 0;
    let mut ees: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut has_allocations: bool = false;
    let mut num_non_escaped: ::core::ffi::c_int = 0;
    let mut use_heap: bool = false;
    if crate::zend_type_core::ptr_is_absent(ssa_vars.is_null()) {
        return SUCCESS;
    }
    has_allocations = 0 as ::core::ffi::c_int != 0;
    i = (*op_array).last_var;
    while i < ssa_vars_count {
        if (*ssa_vars.offset(i as isize)).definition >= 0 as ::core::ffi::c_int
            && (*(*ssa).var_info.offset(i as isize)).type_0
                & (MAY_BE_ARRAY | MAY_BE_OBJECT) as uint32_t
                != 0
            && is_allocation_def(
                op_array,
                ssa,
                (*ssa_vars.offset(i as isize)).definition,
                i,
                script,
            ) as ::core::ffi::c_int
                != 0
        {
            has_allocations = 1 as ::core::ffi::c_int != 0;
            break;
        } else {
            i += 1;
        }
    }
    if !has_allocations {
        return SUCCESS;
    }
    use_heap = ((::core::mem::size_of::<::core::ffi::c_int>() as usize)
        .wrapping_mul(ssa_vars_count as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    ees = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(ssa_vars_count as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(ssa_vars_count as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(ssa_vars_count as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(ssa_vars_count as usize) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_absent(ees.is_null()) {
        return FAILURE;
    }
    if zend_build_equi_escape_sets(ees, op_array, ssa) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(ees as *mut ::core::ffi::c_void);
        }
        return FAILURE;
    }
    num_non_escaped = 0 as ::core::ffi::c_int;
    i = (*op_array).last_var;
    while i < ssa_vars_count {
        root = *ees.offset(i as isize);
        if !((*ssa_vars.offset(root as isize)).escape_state() as ::core::ffi::c_int
            > ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int)
        {
            if (*ssa_vars.offset(i as isize)).alias() as ::core::ffi::c_int != 0
                && crate::zend_type_core::flags_any_set((*(*ssa).var_info.offset(i as isize)).type_0, MAY_BE_REF as uint32_t)
            {
                if (*ssa_vars.offset(root as isize)).escape_state() as ::core::ffi::c_int
                    == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
                {
                    num_non_escaped -= 1;
                }
                let ref mut fresh0 = *ssa_vars.offset(root as isize);
                (*fresh0).set_escape_state(
                    ESCAPE_STATE_GLOBAL_ESCAPE as ::core::ffi::c_int as ::core::ffi::c_uint
                        as ::core::ffi::c_uint,
                );
            } else if (*ssa_vars.offset(i as isize)).definition >= 0 as ::core::ffi::c_int
                && (*(*ssa).var_info.offset(i as isize)).type_0
                    & (MAY_BE_ARRAY | MAY_BE_OBJECT) as uint32_t
                    != 0
            {
                if !is_local_def(
                    op_array,
                    ssa,
                    (*ssa_vars.offset(i as isize)).definition,
                    i,
                    script,
                ) {
                    if (*ssa_vars.offset(root as isize)).escape_state() as ::core::ffi::c_int
                        == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
                    {
                        num_non_escaped -= 1;
                    }
                    let ref mut fresh1 = *ssa_vars.offset(root as isize);
                    (*fresh1).set_escape_state(
                        ESCAPE_STATE_GLOBAL_ESCAPE as ::core::ffi::c_int as ::core::ffi::c_uint
                            as ::core::ffi::c_uint,
                    );
                } else if (*ssa_vars.offset(root as isize)).escape_state() as ::core::ffi::c_int
                    == ESCAPE_STATE_UNKNOWN as ::core::ffi::c_int
                    && is_allocation_def(
                        op_array,
                        ssa,
                        (*ssa_vars.offset(i as isize)).definition,
                        i,
                        script,
                    ) as ::core::ffi::c_int
                        != 0
                {
                    let ref mut fresh2 = *ssa_vars.offset(root as isize);
                    (*fresh2).set_escape_state(
                        ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int as ::core::ffi::c_uint
                            as ::core::ffi::c_uint,
                    );
                    num_non_escaped += 1;
                }
            }
        }
        i += 1;
    }
    if crate::zend_type_core::value_is_nonzero(num_non_escaped) {
        i = 0 as ::core::ffi::c_int;
        while i < ssa_vars_count {
            if (*ssa_vars.offset(i as isize)).use_chain >= 0 as ::core::ffi::c_int {
                root = *ees.offset(i as isize);
                if (*ssa_vars.offset(root as isize)).escape_state() as ::core::ffi::c_int
                    == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
                {
                    let mut _var_num: ::core::ffi::c_int =
                        ssa_vars.offset(i as isize).offset_from((*ssa).vars) as ::core::ffi::c_long
                            as ::core::ffi::c_int;
                    let mut next: ::core::ffi::c_int = 0;
                    use_0 = (*ssa_vars.offset(i as isize)).use_chain;
                    while use_0 >= 0 as ::core::ffi::c_int {
                        next = zend_ssa_next_use((*ssa).ops, _var_num, use_0);
                        if is_escape_use(op_array, ssa, use_0, i) {
                            let ref mut fresh3 = *ssa_vars.offset(root as isize);
                            (*fresh3).set_escape_state(
                                ESCAPE_STATE_GLOBAL_ESCAPE as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                    as ::core::ffi::c_uint,
                            );
                            num_non_escaped -= 1;
                            if num_non_escaped == 0 as ::core::ffi::c_int {
                                i = ssa_vars_count;
                            }
                            break;
                        } else {
                            use_0 = next;
                        }
                    }
                }
            }
            i += 1;
        }
    }
    if crate::zend_type_core::value_is_nonzero(num_non_escaped) {
        let mut changed: bool = false;
        loop {
            changed = 0 as ::core::ffi::c_int != 0;
            i = 0 as ::core::ffi::c_int;
            while i < ssa_vars_count {
                if (*ssa_vars.offset(i as isize)).use_chain >= 0 as ::core::ffi::c_int {
                    root = *ees.offset(i as isize);
                    if (*ssa_vars.offset(root as isize)).escape_state() as ::core::ffi::c_int
                        == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
                    {
                        let mut _var_num_0: ::core::ffi::c_int =
                            ssa_vars.offset(i as isize).offset_from((*ssa).vars)
                                as ::core::ffi::c_long
                                as ::core::ffi::c_int;
                        let mut next_0: ::core::ffi::c_int = 0;
                        let mut current_block_87: u64;
                        use_0 = (*ssa_vars.offset(i as isize)).use_chain;
                        while use_0 >= 0 as ::core::ffi::c_int {
                            next_0 = zend_ssa_next_use((*ssa).ops, _var_num_0, use_0);
                            let mut op: *mut zend_ssa_op = (*ssa).ops.offset(use_0 as isize);
                            let mut opline: *mut zend_op =
                                (*op_array).opcodes.offset(use_0 as isize);
                            let mut enclosing_root: ::core::ffi::c_int = 0;
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_OP_DATA
                                && ((*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                    as ::core::ffi::c_int
                                    == ZEND_ASSIGN_DIM
                                    || (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_ASSIGN_OBJ
                                    || (*opline.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                                        as ::core::ffi::c_int
                                        == ZEND_ASSIGN_OBJ_REF)
                                && (*op).op1_use == i
                                && (*op.offset(-(1 as ::core::ffi::c_int as isize))).op1_use
                                    >= 0 as ::core::ffi::c_int
                            {
                                enclosing_root = *ees.offset(
                                    (*op.offset(-(1 as ::core::ffi::c_int as isize))).op1_use
                                        as isize,
                                );
                                current_block_87 = 15514718523126015390;
                            } else if ((*opline).opcode as ::core::ffi::c_int == ZEND_INIT_ARRAY
                                || (*opline).opcode as ::core::ffi::c_int == ZEND_ADD_ARRAY_ELEMENT)
                                && (*op).op1_use == i
                                && (*op).result_def >= 0 as ::core::ffi::c_int
                            {
                                enclosing_root = *ees.offset((*op).result_def as isize);
                                current_block_87 = 15514718523126015390;
                            } else {
                                current_block_87 = 2606304779496145856;
                            }
                            match current_block_87 {
                                15514718523126015390 => {
                                    if (*ssa_vars.offset(enclosing_root as isize)).escape_state()
                                        as ::core::ffi::c_int
                                        == ESCAPE_STATE_UNKNOWN as ::core::ffi::c_int
                                        || (*ssa_vars.offset(enclosing_root as isize))
                                            .escape_state()
                                            as ::core::ffi::c_int
                                            > (*ssa_vars.offset(root as isize)).escape_state()
                                                as ::core::ffi::c_int
                                    {
                                        if (*ssa_vars.offset(enclosing_root as isize))
                                            .escape_state()
                                            as ::core::ffi::c_int
                                            == ESCAPE_STATE_UNKNOWN as ::core::ffi::c_int
                                        {
                                            let ref mut fresh4 = *ssa_vars.offset(root as isize);
                                            (*fresh4).set_escape_state(
                                                ESCAPE_STATE_GLOBAL_ESCAPE as ::core::ffi::c_int
                                                    as ::core::ffi::c_uint
                                                    as ::core::ffi::c_uint,
                                            );
                                        } else {
                                            let ref mut fresh5 = *ssa_vars.offset(root as isize);
                                            (*fresh5).set_escape_state(
                                                (*ssa_vars.offset(enclosing_root as isize))
                                                    .escape_state()
                                                    as ::core::ffi::c_uint,
                                            );
                                        }
                                        if (*ssa_vars.offset(root as isize)).escape_state()
                                            as ::core::ffi::c_int
                                            == ESCAPE_STATE_GLOBAL_ESCAPE as ::core::ffi::c_int
                                        {
                                            num_non_escaped -= 1;
                                            if num_non_escaped == 0 as ::core::ffi::c_int {
                                                changed = 0 as ::core::ffi::c_int != 0;
                                            } else {
                                                changed = 1 as ::core::ffi::c_int != 0;
                                            }
                                            break;
                                        } else {
                                            changed = 1 as ::core::ffi::c_int != 0;
                                        }
                                    }
                                }
                                _ => {}
                            }
                            use_0 = next_0;
                        }
                    }
                }
                i += 1;
            }
            if !changed {
                break;
            }
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < ssa_vars_count {
        root = *ees.offset(i as isize);
        if i != root {
            let ref mut fresh6 = *ssa_vars.offset(i as isize);
            (*fresh6).set_escape_state(
                (*ssa_vars.offset(root as isize)).escape_state() as ::core::ffi::c_uint
            );
        }
        i += 1;
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(ees as *mut ::core::ffi::c_void);
    }
    return SUCCESS;
}
#[inline(always)]
unsafe extern "C" fn _const_op_type(mut zv: *const zval) -> uint32_t {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_CONSTANT_AST {
        return MAY_BE_RC1 as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t;
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
        return zend_array_type_info(zv);
    } else {
        let mut tmp: uint32_t =
            ((1 as ::core::ffi::c_int) << zval_get_type(zv) as ::core::ffi::c_int) as uint32_t;
        if crate::zend_type_core::value_is_nonzero((*zv).u1.v.type_flags as ::core::ffi::c_int) {
            tmp = (tmp as ::core::ffi::c_uint | (MAY_BE_RC1 as ::core::ffi::c_uint | MAY_BE_RCN))
                as uint32_t;
        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
            tmp = (tmp as ::core::ffi::c_uint | MAY_BE_RCN) as uint32_t;
        }
        return tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn get_ssa_var_info(
    mut ssa: *const zend_ssa,
    mut ssa_var_num: ::core::ffi::c_int,
) -> uint32_t {
    if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) && ssa_var_num >= 0 as ::core::ffi::c_int {
        return (*(*ssa).var_info.offset(ssa_var_num as isize)).type_0;
    } else {
        return (MAY_BE_UNDEF | MAY_BE_RC1) as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_REF as uint32_t
            | MAY_BE_INDIRECT as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t
            | MAY_BE_ARRAY_OF_REF as uint32_t;
    };
}
#[inline(always)]
unsafe extern "C" fn _ssa_op1_info(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> uint32_t {
    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
        return _const_op_type(
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op1.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op1.constant as isize)
            },
        );
    } else {
        return get_ssa_var_info(
            ssa,
            if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
                (*ssa_op).op1_use
            } else {
                -(1 as ::core::ffi::c_int)
            },
        );
    };
}
#[inline(always)]
unsafe extern "C" fn _ssa_op2_info(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> uint32_t {
    if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
        return _const_op_type(
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op2.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op2.constant as isize)
            },
        );
    } else {
        return get_ssa_var_info(
            ssa,
            if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
                (*ssa_op).op2_use
            } else {
                -(1 as ::core::ffi::c_int)
            },
        );
    };
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAY_BE_UNDEF: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_UNDEF;
pub const MAY_BE_NULL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_NULL;
pub const MAY_BE_FALSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_FALSE;
pub const MAY_BE_TRUE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_TRUE;
pub const MAY_BE_LONG: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_LONG;
pub const MAY_BE_DOUBLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_DOUBLE;
pub const MAY_BE_STRING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_STRING;
pub const MAY_BE_ARRAY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_ARRAY;
pub const MAY_BE_OBJECT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_OBJECT;
pub const MAY_BE_RESOURCE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_RESOURCE;
pub const MAY_BE_ANY: ::core::ffi::c_int = MAY_BE_NULL
    | MAY_BE_FALSE
    | MAY_BE_TRUE
    | MAY_BE_LONG
    | MAY_BE_DOUBLE
    | MAY_BE_STRING
    | MAY_BE_ARRAY
    | MAY_BE_OBJECT
    | MAY_BE_RESOURCE;
pub const MAY_BE_REF: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_REFERENCE;
pub const MAY_BE_ARRAY_SHIFT: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_OF_ANY: ::core::ffi::c_int = MAY_BE_ANY << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_REF: ::core::ffi::c_int = MAY_BE_REF << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_NUMERIC_HASH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_STRING_HASH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_EMPTY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_KEY_LONG: ::core::ffi::c_int =
    MAY_BE_ARRAY_PACKED | MAY_BE_ARRAY_NUMERIC_HASH;
pub const MAY_BE_ARRAY_KEY_STRING: ::core::ffi::c_int = MAY_BE_ARRAY_STRING_HASH;
pub const MAY_BE_ARRAY_KEY_ANY: ::core::ffi::c_int =
    MAY_BE_ARRAY_KEY_LONG | MAY_BE_ARRAY_KEY_STRING | MAY_BE_ARRAY_EMPTY;
pub const MAY_BE_INDIRECT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const MAY_BE_RC1: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const MAY_BE_RCN: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
