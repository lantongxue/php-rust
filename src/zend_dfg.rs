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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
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
pub type zend_bitset = *mut zend_ulong;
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
pub struct _zend_dfg {
    pub vars: ::core::ffi::c_int,
    pub size: uint32_t,
    pub tmp: zend_bitset,
    pub def: zend_bitset,
    pub use_0: zend_bitset,
    pub in_0: zend_bitset,
    pub out: zend_bitset,
}
pub type zend_dfg = _zend_dfg;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_BIND_REF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_ARRAY_ELEMENT_REF: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24;
pub const ZEND_ASSIGN_STATIC_PROP: ::core::ffi::c_int = 25;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26;
pub const ZEND_ASSIGN_DIM_OP: ::core::ffi::c_int = 27;
pub const ZEND_ASSIGN_OBJ_OP: ::core::ffi::c_int = 28;
pub const ZEND_ASSIGN_STATIC_PROP_OP: ::core::ffi::c_int = 29;
pub const ZEND_ASSIGN_REF: ::core::ffi::c_int = 30;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31;
pub const ZEND_ASSIGN_OBJ_REF: ::core::ffi::c_int = 32;
pub const ZEND_ASSIGN_STATIC_PROP_REF: ::core::ffi::c_int = 33;
pub const ZEND_PRE_INC: ::core::ffi::c_int = 34;
pub const ZEND_PRE_DEC: ::core::ffi::c_int = 35;
pub const ZEND_POST_INC: ::core::ffi::c_int = 36;
pub const ZEND_POST_DEC: ::core::ffi::c_int = 37;
pub const ZEND_SEND_VAR_NO_REF_EX: ::core::ffi::c_int = 50;
pub const ZEND_CAST: ::core::ffi::c_int = 51;
pub const ZEND_RECV: ::core::ffi::c_int = 63 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_EX: ::core::ffi::c_int = 66;
pub const ZEND_SEND_REF: ::core::ffi::c_int = 67;
pub const ZEND_INIT_ARRAY: ::core::ffi::c_int = 71;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72;
pub const ZEND_UNSET_DIM: ::core::ffi::c_int = 75;
pub const ZEND_UNSET_OBJ: ::core::ffi::c_int = 76;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78;
pub const ZEND_FETCH_DIM_W: ::core::ffi::c_int = 84;
pub const ZEND_FETCH_DIM_RW: ::core::ffi::c_int = 87;
pub const ZEND_FETCH_DIM_FUNC_ARG: ::core::ffi::c_int = 93;
pub const ZEND_FETCH_DIM_UNSET: ::core::ffi::c_int = 96;
pub const ZEND_SEND_VAR_NO_REF: ::core::ffi::c_int = 106;
pub const ZEND_SEND_VAR: ::core::ffi::c_int = 117;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126;
pub const ZEND_PRE_INC_OBJ: ::core::ffi::c_int = 132;
pub const ZEND_PRE_DEC_OBJ: ::core::ffi::c_int = 133;
pub const ZEND_POST_INC_OBJ: ::core::ffi::c_int = 134;
pub const ZEND_POST_DEC_OBJ: ::core::ffi::c_int = 135;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_MAKE_REF: ::core::ffi::c_int = 140;
pub const ZEND_ADD_ARRAY_UNPACK: ::core::ffi::c_int = 147;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_UNSET_CV: ::core::ffi::c_int = 153;
pub const ZEND_FETCH_LIST_W: ::core::ffi::c_int = 155;
pub const ZEND_YIELD: ::core::ffi::c_int = 160;
pub const ZEND_SEND_UNPACK: ::core::ffi::c_int = 165;
pub const ZEND_BIND_GLOBAL: ::core::ffi::c_int = 168;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_BIND_LEXICAL: ::core::ffi::c_int = 182;
pub const ZEND_BIND_STATIC: ::core::ffi::c_int = 183;
pub const ZEND_SEND_FUNC_ARG: ::core::ffi::c_int = 185;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207;
pub const ZEND_BB_REACHABLE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_SSA_RC_INFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_SSA_USE_CV_RESULTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn _zend_dfg_add_use_def_op(
    mut op_array: *const zend_op_array,
    mut opline: *const zend_op,
    mut build_flags: uint32_t,
    mut use_0: zend_bitset,
    mut def: zend_bitset,
) {
    let mut current_block: u64;
    let mut var_num: uint32_t = 0;
    let mut next: *const zend_op = ::core::ptr::null::<zend_op>();
    if (*opline).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
        var_num = ((*opline).op1.var as usize)
            .wrapping_div(::core::mem::size_of::<zval>() as usize)
            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
        if !zend_bitset_in(def, var_num) {
            zend_bitset_incl(use_0, var_num);
        }
    }
    if (*opline).op2_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 as ::core::ffi::c_int
        && (*opline).opcode as ::core::ffi::c_int != ZEND_FE_FETCH_R
        && (*opline).opcode as ::core::ffi::c_int != ZEND_FE_FETCH_RW
        || (*opline).op2_type as ::core::ffi::c_int == IS_CV
    {
        var_num = ((*opline).op2.var as usize)
            .wrapping_div(::core::mem::size_of::<zval>() as usize)
            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
        if !zend_bitset_in(def, var_num) {
            zend_bitset_incl(use_0, var_num);
        }
    }
    if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_USE_CV_RESULTS as uint32_t)
        && (*opline).result_type as ::core::ffi::c_int == IS_CV
        && (*opline).opcode as ::core::ffi::c_int != ZEND_RECV
    {
        var_num = ((*opline).result.var as usize)
            .wrapping_div(::core::mem::size_of::<zval>() as usize)
            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
        if !zend_bitset_in(def, var_num) {
            zend_bitset_incl(use_0, var_num);
        }
    }
    match (*opline).opcode as ::core::ffi::c_int {
        ZEND_ASSIGN => {
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                && (*opline).op2_type as ::core::ffi::c_int == IS_CV
            {
                zend_bitset_incl(
                    def,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_REF => {
            if (*opline).op2_type as ::core::ffi::c_int == IS_CV {
                zend_bitset_incl(
                    def,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_DIM | ZEND_ASSIGN_OBJ => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
                if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                    && (*next).op1_type as ::core::ffi::c_int == IS_CV
                {
                    zend_bitset_incl(def, var_num);
                }
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_OBJ_REF => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
                if (*next).op1_type as ::core::ffi::c_int == IS_CV {
                    zend_bitset_incl(def, var_num);
                }
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_STATIC_PROP => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
                if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                    && (*next).op1_type as ::core::ffi::c_int == IS_CV
                {
                    zend_bitset_incl(def, var_num);
                }
            }
            current_block = 6665878751423064961;
        }
        ZEND_ASSIGN_STATIC_PROP_REF => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
                if (*next).op1_type as ::core::ffi::c_int == IS_CV {
                    zend_bitset_incl(def, var_num);
                }
            }
            current_block = 6665878751423064961;
        }
        ZEND_ASSIGN_STATIC_PROP_OP | ZEND_FRAMELESS_ICALL_3 => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
            }
            current_block = 6665878751423064961;
        }
        ZEND_ASSIGN_DIM_OP | ZEND_ASSIGN_OBJ_OP => {
            next = opline.offset(1 as ::core::ffi::c_int as isize);
            if (*next).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
                var_num = ((*next).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                    as uint32_t;
                if !zend_bitset_in(def, var_num) {
                    zend_bitset_incl(use_0, var_num);
                }
            }
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ASSIGN_OP
        | ZEND_PRE_INC
        | ZEND_PRE_DEC
        | ZEND_POST_INC
        | ZEND_POST_DEC
        | ZEND_BIND_GLOBAL
        | ZEND_BIND_STATIC
        | ZEND_BIND_INIT_STATIC_OR_JMP
        | ZEND_SEND_VAR_NO_REF
        | ZEND_SEND_VAR_NO_REF_EX
        | ZEND_SEND_VAR_EX
        | ZEND_SEND_FUNC_ARG
        | ZEND_SEND_REF
        | ZEND_SEND_UNPACK
        | ZEND_FE_RESET_RW
        | ZEND_MAKE_REF
        | ZEND_PRE_INC_OBJ
        | ZEND_PRE_DEC_OBJ
        | ZEND_POST_INC_OBJ
        | ZEND_POST_DEC_OBJ
        | ZEND_UNSET_DIM
        | ZEND_UNSET_OBJ
        | ZEND_FETCH_DIM_W
        | ZEND_FETCH_DIM_RW
        | ZEND_FETCH_DIM_FUNC_ARG
        | ZEND_FETCH_DIM_UNSET
        | ZEND_FETCH_LIST_W => {
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_SEND_VAR | ZEND_CAST | ZEND_QM_ASSIGN | ZEND_JMP_SET | ZEND_COALESCE
        | ZEND_FE_RESET_R => {
            if crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                && (*opline).op1_type as ::core::ffi::c_int == IS_CV
            {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_ADD_ARRAY_UNPACK => {
            var_num = ((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
            if !zend_bitset_in(def, var_num) {
                zend_bitset_incl(use_0, var_num);
            }
            current_block = 6665878751423064961;
        }
        ZEND_ADD_ARRAY_ELEMENT => {
            var_num = ((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t;
            if !zend_bitset_in(def, var_num) {
                zend_bitset_incl(use_0, var_num);
            }
            current_block = 15518150445997938703;
        }
        ZEND_INIT_ARRAY => {
            current_block = 15518150445997938703;
        }
        ZEND_YIELD => {
            if (*opline).op1_type as ::core::ffi::c_int == IS_CV
                && (crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t)
                    || crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t))
            {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_UNSET_CV => {
            current_block = 4349660428026027609;
        }
        ZEND_VERIFY_RETURN_TYPE => {
            if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR | IS_CV) != 0 {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
            zend_bitset_incl(
                def,
                ((*opline).op2.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
            );
            current_block = 6665878751423064961;
        }
        ZEND_BIND_LEXICAL => {
            if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_BIND_REF as uint32_t)
                || crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
            {
                zend_bitset_incl(
                    def,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            current_block = 6665878751423064961;
        }
        _ => {
            current_block = 6665878751423064961;
        }
    }
    match current_block {
        15518150445997938703 => {
            if (crate::zend_type_core::flags_any_set(build_flags, ZEND_SSA_RC_INFERENCE as uint32_t)
                || crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_ARRAY_ELEMENT_REF as uint32_t))
                && (*opline).op1_type as ::core::ffi::c_int == IS_CV
            {
                current_block = 4349660428026027609;
            } else {
                current_block = 6665878751423064961;
            }
        }
        _ => {}
    }
    match current_block {
        4349660428026027609 => {
            zend_bitset_incl(
                def,
                ((*opline).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
            );
        }
        _ => {}
    }
    if (*opline).result_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
        zend_bitset_incl(
            def,
            ((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_dfg_add_use_def_op(
    mut op_array: *const zend_op_array,
    mut opline: *const zend_op,
    mut build_flags: uint32_t,
    mut use_0: zend_bitset,
    mut def: zend_bitset,
) {
    _zend_dfg_add_use_def_op(op_array, opline, build_flags, use_0, def);
}
#[no_mangle]
pub unsafe extern "C" fn zend_build_dfg(
    mut op_array: *const zend_op_array,
    mut cfg: *const zend_cfg,
    mut dfg: *mut zend_dfg,
    mut build_flags: uint32_t,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut set_size: ::core::ffi::c_int = 0;
    let mut blocks: *mut zend_basic_block = (*cfg).blocks;
    let mut blocks_count: ::core::ffi::c_int = (*cfg).blocks_count;
    let mut tmp: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut def: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut use_0: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut in_0: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut out: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut k: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    set_size = (*dfg).size as ::core::ffi::c_int;
    tmp = (*dfg).tmp;
    def = (*dfg).def;
    use_0 = (*dfg).use_0;
    in_0 = (*dfg).in_0;
    out = (*dfg).out;
    j = 0 as ::core::ffi::c_int;
    while j < blocks_count {
        let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
        let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
        let mut b_use: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
        let mut b_def: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
        if !(crate::zend_type_core::flags_are_clear((*blocks.offset(j as isize)).flags, ZEND_BB_REACHABLE as uint32_t)) {
            opline = (*op_array)
                .opcodes
                .offset((*blocks.offset(j as isize)).start as isize);
            end = opline.offset((*blocks.offset(j as isize)).len as isize);
            b_use = use_0.offset((j * set_size) as isize);
            b_def = def.offset((j * set_size) as isize);
            while opline < end {
                if (*opline).opcode as ::core::ffi::c_int != ZEND_OP_DATA {
                    _zend_dfg_add_use_def_op(op_array, opline, build_flags, b_use, b_def);
                }
                opline = opline.offset(1);
            }
        }
        j += 1;
    }
    let mut worklist_len: uint32_t = zend_bitset_len(blocks_count as uint32_t);
    let mut worklist: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut use_heap: bool = false;
    use_heap = ((worklist_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    worklist = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if (worklist_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (worklist_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (worklist_len as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
                )
            } else {
                _emalloc_huge(
                    (worklist_len as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
                )
            }
        } else {
            _emalloc(
                (worklist_len as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (worklist_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as zend_bitset;
    memset(
        worklist as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (worklist_len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
    j = 0 as ::core::ffi::c_int;
    while j < blocks_count {
        zend_bitset_incl(worklist, j as uint32_t);
        j += 1;
    }
    while !zend_bitset_empty(worklist, worklist_len) {
        j = zend_bitset_last(worklist, worklist_len);
        zend_bitset_excl(worklist, j as uint32_t);
        if crate::zend_type_core::flags_are_clear((*blocks.offset(j as isize)).flags, ZEND_BB_REACHABLE as uint32_t) {
            continue;
        }
        if (*blocks.offset(j as isize)).successors_count != 0 as ::core::ffi::c_int {
            zend_bitset_copy(
                out.offset((j * set_size) as isize),
                in_0.offset(
                    (*(*blocks.offset(j as isize))
                        .successors
                        .offset(0 as ::core::ffi::c_int as isize)
                        * set_size) as isize,
                ),
                set_size as uint32_t,
            );
            k = 1 as ::core::ffi::c_int;
            while k < (*blocks.offset(j as isize)).successors_count {
                zend_bitset_union(
                    out.offset((j * set_size) as isize),
                    in_0.offset(
                        (*(*blocks.offset(j as isize)).successors.offset(k as isize) * set_size)
                            as isize,
                    ),
                    set_size as uint32_t,
                );
                k += 1;
            }
        } else {
            zend_bitset_clear(out.offset((j * set_size) as isize), set_size as uint32_t);
        }
        zend_bitset_union_with_difference(
            tmp,
            use_0.offset((j * set_size) as isize),
            out.offset((j * set_size) as isize),
            def.offset((j * set_size) as isize),
            set_size as uint32_t,
        );
        if !zend_bitset_equal(
            in_0.offset((j * set_size) as isize),
            tmp,
            set_size as uint32_t,
        ) {
            zend_bitset_copy(
                in_0.offset((j * set_size) as isize),
                tmp,
                set_size as uint32_t,
            );
            let mut predecessors: *mut ::core::ffi::c_int = (*cfg)
                .predecessors
                .offset((*blocks.offset(j as isize)).predecessor_offset as isize)
                as *mut ::core::ffi::c_int;
            k = 0 as ::core::ffi::c_int;
            while k < (*blocks.offset(j as isize)).predecessors_count {
                zend_bitset_incl(worklist, *predecessors.offset(k as isize) as uint32_t);
                k += 1;
            }
        }
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(worklist as *mut ::core::ffi::c_void);
    }
}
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
    let ref mut fresh0 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh0 = (*fresh0 as ::core::ffi::c_ulong
        | (1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong))
        as zend_ulong;
}
#[inline]
unsafe extern "C" fn zend_bitset_excl(mut set: zend_bitset, mut n: uint32_t) {
    let ref mut fresh1 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh1 = (*fresh1 as ::core::ffi::c_ulong
        & !((1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong)))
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
unsafe extern "C" fn zend_bitset_empty(mut set: zend_bitset, mut len: uint32_t) -> bool {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        if *set.offset(i as isize) != 0 {
            return 0 as ::core::ffi::c_int != 0;
        }
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn zend_bitset_equal(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) -> bool {
    return memcmp(
        set1 as *const ::core::ffi::c_void,
        set2 as *const ::core::ffi::c_void,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    ) == 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn zend_bitset_copy(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) {
    memcpy(
        set1 as *mut ::core::ffi::c_void,
        set2 as *const ::core::ffi::c_void,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
}
#[inline]
unsafe extern "C" fn zend_bitset_union(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        *set1.offset(i as isize) |= *set2.offset(i as isize);
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe extern "C" fn zend_bitset_union_with_difference(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut set3: zend_bitset,
    mut set4: zend_bitset,
    mut len: uint32_t,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        *set1.offset(i as isize) =
            *set2.offset(i as isize) | *set3.offset(i as isize) & !*set4.offset(i as isize);
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe extern "C" fn zend_bitset_last(
    mut set: zend_bitset,
    mut len: uint32_t,
) -> ::core::ffi::c_int {
    let mut i: uint32_t = len;
    while crate::zend_type_core::value_is_positive(i) {
        i = i.wrapping_sub(1);
        if *set.offset(i as isize) != 0 {
            let mut j: ::core::ffi::c_int = (ZEND_BITSET_ELM_SIZE as usize)
                .wrapping_mul(8 as usize)
                .wrapping_mul(i as usize)
                .wrapping_sub(1 as usize)
                as ::core::ffi::c_int;
            let mut x: zend_ulong = *set.offset(i as isize);
            while crate::zend_type_core::value_is_nonzero(x) {
                x = x >> 1 as ::core::ffi::c_ulong;
                j += 1;
            }
            return j;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
