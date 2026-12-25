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
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn zend_strtod(
        s00: *const ::core::ffi::c_char,
        se: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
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
pub type php_json_error_code = ::core::ffi::c_uint;
pub const PHP_JSON_ERROR_NON_BACKED_ENUM: php_json_error_code = 11;
pub const PHP_JSON_ERROR_UTF16: php_json_error_code = 10;
pub const PHP_JSON_ERROR_INVALID_PROPERTY_NAME: php_json_error_code = 9;
pub const PHP_JSON_ERROR_UNSUPPORTED_TYPE: php_json_error_code = 8;
pub const PHP_JSON_ERROR_INF_OR_NAN: php_json_error_code = 7;
pub const PHP_JSON_ERROR_RECURSION: php_json_error_code = 6;
pub const PHP_JSON_ERROR_UTF8: php_json_error_code = 5;
pub const PHP_JSON_ERROR_SYNTAX: php_json_error_code = 4;
pub const PHP_JSON_ERROR_CTRL_CHAR: php_json_error_code = 3;
pub const PHP_JSON_ERROR_STATE_MISMATCH: php_json_error_code = 2;
pub const PHP_JSON_ERROR_DEPTH: php_json_error_code = 1;
pub const PHP_JSON_ERROR_NONE: php_json_error_code = 0;
pub type php_json_ctype = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_json_scanner {
    pub cursor: *mut php_json_ctype,
    pub token: *mut php_json_ctype,
    pub limit: *mut php_json_ctype,
    pub marker: *mut php_json_ctype,
    pub ctxmarker: *mut php_json_ctype,
    pub str_start: *mut php_json_ctype,
    pub pstr: *mut php_json_ctype,
    pub value: zval,
    pub str_esc: ::core::ffi::c_int,
    pub state: ::core::ffi::c_int,
    pub options: ::core::ffi::c_int,
    pub errcode: php_json_error_code,
    pub utf8_invalid: ::core::ffi::c_int,
    pub utf8_invalid_count: ::core::ffi::c_int,
}
pub type php_json_scanner = _php_json_scanner;
pub const yycJS: YYCONDTYPE = 0;
pub const PHP_JSON_T_ERROR: php_json_yytokentype = 266;
pub const PHP_JSON_T_STRING: php_json_yytokentype = 263;
pub const PHP_JSON_T_ESTRING: php_json_yytokentype = 264;
pub const PHP_JSON_T_FALSE: php_json_yytokentype = 260;
pub const PHP_JSON_T_TRUE: php_json_yytokentype = 259;
pub const PHP_JSON_T_NUL: php_json_yytokentype = 258;
pub const PHP_JSON_T_DOUBLE: php_json_yytokentype = 262;
pub const PHP_JSON_T_INT: php_json_yytokentype = 261;
pub const yycSTR_P1: YYCONDTYPE = 1;
pub const PHP_JSON_T_EOI: php_json_yytokentype = 265;
pub type YYCONDTYPE = ::core::ffi::c_uint;
pub const yycSTR_P2_UTF: YYCONDTYPE = 3;
pub const yycSTR_P2_BIN: YYCONDTYPE = 2;
pub type php_json_yytokentype = ::core::ffi::c_int;
pub const PHP_JSON_YYUNDEF: php_json_yytokentype = 257;
pub const PHP_JSON_YYerror: php_json_yytokentype = 256;
pub const PHP_JSON_YYEOF: php_json_yytokentype = 0;
pub const PHP_JSON_YYEMPTY: php_json_yytokentype = -2;
pub const MAX_LENGTH_OF_LONG: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const LONG_MIN_DIGITS: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"9223372036854775808\0")
};
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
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
pub const PHP_JSON_BIGINT_AS_STRING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const PHP_JSON_INVALID_UTF8_IGNORE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const PHP_JSON_INVALID_UTF8_SUBSTITUTE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const PHP_JSON_INT_MAX_LENGTH: ::core::ffi::c_int =
    MAX_LENGTH_OF_LONG - 1 as ::core::ffi::c_int;
unsafe extern "C" fn php_json_scanner_copy_string(
    mut s: *mut php_json_scanner,
    mut esc_size: size_t,
) {
    let mut len: size_t = ((*s).cursor.offset_from((*s).str_start) as ::core::ffi::c_long
        as size_t)
        .wrapping_sub(esc_size)
        .wrapping_sub(1 as size_t);
    if php_zend_type_core::value_is_nonzero(len) {
        memcpy(
            (*s).pstr as *mut ::core::ffi::c_void,
            (*s).str_start as *const ::core::ffi::c_void,
            len,
        );
        (*s).pstr = (*s).pstr.offset(len as isize);
    }
}
unsafe extern "C" fn php_json_hex_to_int(mut code: ::core::ffi::c_uchar) -> ::core::ffi::c_int {
    if code as ::core::ffi::c_int >= '0' as i32 && code as ::core::ffi::c_int <= '9' as i32 {
        return code as ::core::ffi::c_int - '0' as i32;
    } else if code as ::core::ffi::c_int >= 'A' as i32 && code as ::core::ffi::c_int <= 'F' as i32 {
        return code as ::core::ffi::c_int - ('A' as i32 - 10 as ::core::ffi::c_int);
    } else if code as ::core::ffi::c_int >= 'a' as i32 && code as ::core::ffi::c_int <= 'f' as i32 {
        return code as ::core::ffi::c_int - ('a' as i32 - 10 as ::core::ffi::c_int);
    } else {
        return -(1 as ::core::ffi::c_int);
    };
}
unsafe extern "C" fn php_json_ucs2_to_int_ex(
    mut s: *mut php_json_scanner,
    mut size: ::core::ffi::c_int,
    mut start: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut code: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut pc: *mut php_json_ctype = (*s).cursor.offset(-(start as isize));
    i = 0 as ::core::ffi::c_int;
    while i < size {
        let fresh25 = pc;
        pc = pc.offset(-1);
        code |= php_json_hex_to_int(*fresh25) << i * 4 as ::core::ffi::c_int;
        i += 1;
    }
    return code;
}
unsafe extern "C" fn php_json_ucs2_to_int(
    mut s: *mut php_json_scanner,
    mut size: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return php_json_ucs2_to_int_ex(s, size, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn php_json_scanner_init(
    mut s: *mut php_json_scanner,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut options: ::core::ffi::c_int,
) {
    (*s).cursor = str as *mut php_json_ctype;
    (*s).limit = (str as *mut php_json_ctype).offset(str_len as isize);
    (*s).options = options;
    (*s).state = yycJS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_json_scan(mut s: *mut php_json_scanner) -> ::core::ffi::c_int {
    let mut yych: php_json_ctype = 0;
    let mut yyaccept: ::core::ffi::c_uint = 0;
    static mut yybm_JS: [::core::ffi::c_uchar; 256] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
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
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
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
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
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
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut len: size_t = 0;
    let mut current_block: u64;
    (*s).value.u1.type_info = IS_NULL as uint32_t;
    loop {
        (*s).token = (*s).cursor;
        yych = 0;
        yyaccept = 0 as ::core::ffi::c_uint;
        if (*s).state < 2 as ::core::ffi::c_int {
            if !((*s).state < 1 as ::core::ffi::c_int) {
                current_block = 11294521772973752169;
                break;
            }
            yych = *(*s).cursor;
            if yych as ::core::ffi::c_int <= ']' as i32 {
                if yych as ::core::ffi::c_int <= '"' as i32 {
                    if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                        if yych as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int {
                            if yych as ::core::ffi::c_int >= 0x1 as ::core::ffi::c_int {
                                current_block = 11585438405059835135;
                                break;
                            } else {
                                current_block = 7858101417678297991;
                                break;
                            }
                        } else if yych as ::core::ffi::c_int <= '\t' as i32 {
                            current_block = 16600738651965045243;
                        } else {
                            if !(yych as ::core::ffi::c_int <= '\n' as i32) {
                                current_block = 11585438405059835135;
                                break;
                            }
                            current_block = 4758889518667884385;
                        }
                    } else if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int {
                        if !(yych as ::core::ffi::c_int <= '\r' as i32) {
                            current_block = 11585438405059835135;
                            break;
                        }
                        (*s).cursor = (*s).cursor.offset(1);
                        yych = *(*s).cursor;
                        if yych as ::core::ffi::c_int == '\n' as i32 {
                            current_block = 4758889518667884385;
                        } else {
                            current_block = 109003925354387046;
                        }
                    } else if yych as ::core::ffi::c_int <= ' ' as i32 {
                        current_block = 16600738651965045243;
                    } else if yych as ::core::ffi::c_int <= '!' as i32 {
                        current_block = 5869830048250025732;
                        break;
                    } else {
                        current_block = 15842882431798670792;
                        break;
                    }
                    match current_block {
                        4758889518667884385 => {
                            (*s).cursor = (*s).cursor.offset(1);
                            continue;
                        }
                        _ => {}
                    }
                    loop {
                        match current_block {
                            16600738651965045243 => {
                                (*s).cursor = (*s).cursor.offset(1);
                                yych = *(*s).cursor;
                                current_block = 109003925354387046;
                            }
                            _ => {
                                if yybm_JS[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                                    as usize]
                                    as ::core::ffi::c_int
                                    & 64 as ::core::ffi::c_int
                                    != 0
                                {
                                    current_block = 16600738651965045243;
                                } else {
                                    break;
                                }
                            }
                        }
                    }
                } else if yych as ::core::ffi::c_int <= '0' as i32 {
                    current_block = 15345278821338558188;
                    break;
                } else {
                    current_block = 1118134448028020070;
                    break;
                }
            } else if yych as ::core::ffi::c_int <= '}' as i32 {
                current_block = 2480299350034459858;
                break;
            } else {
                current_block = 17233182392562552756;
                break;
            }
        } else if (*s).state < 3 as ::core::ffi::c_int {
            current_block = 15000928072803123368;
            break;
        } else {
            current_block = 6399955003693774358;
            break;
        }
    }
    match current_block {
        2480299350034459858 => {
            if yych as ::core::ffi::c_int <= 's' as i32 {
                if yych as ::core::ffi::c_int <= 'f' as i32 {
                    if yych as ::core::ffi::c_int <= 'e' as i32 {
                        current_block = 5869830048250025732;
                    } else {
                        yyaccept = 1 as ::core::ffi::c_uint;
                        (*s).cursor = (*s).cursor.offset(1);
                        (*s).marker = (*s).cursor;
                        yych = *(*s).marker;
                        if yych as ::core::ffi::c_int == 'a' as i32 {
                            (*s).cursor = (*s).cursor.offset(1);
                            yych = *(*s).cursor;
                            if yych as ::core::ffi::c_int == 'l' as i32 {
                                (*s).cursor = (*s).cursor.offset(1);
                                yych = *(*s).cursor;
                                if yych as ::core::ffi::c_int == 's' as i32 {
                                    (*s).cursor = (*s).cursor.offset(1);
                                    yych = *(*s).cursor;
                                    if yych as ::core::ffi::c_int == 'e' as i32 {
                                        (*s).cursor = (*s).cursor.offset(1);
                                        (*s).value.u1.type_info = IS_FALSE as uint32_t;
                                        return PHP_JSON_T_FALSE as ::core::ffi::c_int;
                                    } else {
                                        current_block = 17140811444379063173;
                                    }
                                } else {
                                    current_block = 17140811444379063173;
                                }
                            } else {
                                current_block = 17140811444379063173;
                            }
                        } else {
                            current_block = 17655540123008193015;
                        }
                    }
                } else if yych as ::core::ffi::c_int == 'n' as i32 {
                    yyaccept = 1 as ::core::ffi::c_uint;
                    (*s).cursor = (*s).cursor.offset(1);
                    (*s).marker = (*s).cursor;
                    yych = *(*s).marker;
                    if yych as ::core::ffi::c_int == 'u' as i32 {
                        (*s).cursor = (*s).cursor.offset(1);
                        yych = *(*s).cursor;
                        if yych as ::core::ffi::c_int == 'l' as i32 {
                            (*s).cursor = (*s).cursor.offset(1);
                            yych = *(*s).cursor;
                            if yych as ::core::ffi::c_int == 'l' as i32 {
                                (*s).cursor = (*s).cursor.offset(1);
                                (*s).value.u1.type_info = IS_NULL as uint32_t;
                                return PHP_JSON_T_NUL as ::core::ffi::c_int;
                            } else {
                                current_block = 17140811444379063173;
                            }
                        } else {
                            current_block = 17140811444379063173;
                        }
                    } else {
                        current_block = 17655540123008193015;
                    }
                } else {
                    current_block = 5869830048250025732;
                }
            } else if yych as ::core::ffi::c_int <= 'z' as i32 {
                if yych as ::core::ffi::c_int <= 't' as i32 {
                    yyaccept = 1 as ::core::ffi::c_uint;
                    (*s).cursor = (*s).cursor.offset(1);
                    (*s).marker = (*s).cursor;
                    yych = *(*s).marker;
                    if yych as ::core::ffi::c_int == 'r' as i32 {
                        (*s).cursor = (*s).cursor.offset(1);
                        yych = *(*s).cursor;
                        if yych as ::core::ffi::c_int == 'u' as i32 {
                            (*s).cursor = (*s).cursor.offset(1);
                            yych = *(*s).cursor;
                            if yych as ::core::ffi::c_int == 'e' as i32 {
                                (*s).cursor = (*s).cursor.offset(1);
                                (*s).value.u1.type_info = IS_TRUE as uint32_t;
                                return PHP_JSON_T_TRUE as ::core::ffi::c_int;
                            } else {
                                current_block = 17140811444379063173;
                            }
                        } else {
                            current_block = 17140811444379063173;
                        }
                    } else {
                        current_block = 17655540123008193015;
                    }
                } else {
                    current_block = 5869830048250025732;
                }
            } else {
                if yych as ::core::ffi::c_int <= '{' as i32 {
                    (*s).cursor = (*s).cursor.offset(1);
                    return '{' as i32;
                } else if !(yych as ::core::ffi::c_int <= '|' as i32) {
                    (*s).cursor = (*s).cursor.offset(1);
                    return '}' as i32;
                }
                current_block = 5869830048250025732;
            }
        }
        17233182392562552756 => {
            if yych as ::core::ffi::c_int <= 0xec as ::core::ffi::c_int {
                if yych as ::core::ffi::c_int <= 0xc1 as ::core::ffi::c_int {
                    if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                        current_block = 5869830048250025732;
                    } else {
                        current_block = 12909867608823449366;
                    }
                } else if yych as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int {
                    (*s).cursor = (*s).cursor.offset(1);
                    yych = *(*s).cursor;
                    if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                        current_block = 3922173296779219265;
                    } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                        current_block = 5869830048250025732;
                    } else {
                        current_block = 3922173296779219265;
                    }
                } else if yych as ::core::ffi::c_int <= 0xe0 as ::core::ffi::c_int {
                    yyaccept = 2 as ::core::ffi::c_uint;
                    (*s).cursor = (*s).cursor.offset(1);
                    (*s).marker = (*s).cursor;
                    yych = *(*s).marker;
                    if yych as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int {
                        current_block = 3922173296779219265;
                    } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                        current_block = 11703477447220237316;
                    } else {
                        current_block = 3922173296779219265;
                    }
                } else {
                    current_block = 1601295715187313119;
                }
            } else {
                if yych as ::core::ffi::c_int <= 0xf0 as ::core::ffi::c_int {
                    if yych as ::core::ffi::c_int <= 0xed as ::core::ffi::c_int {
                        yyaccept = 2 as ::core::ffi::c_uint;
                        (*s).cursor = (*s).cursor.offset(1);
                        (*s).marker = (*s).cursor;
                        yych = *(*s).marker;
                        if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                            current_block = 3922173296779219265;
                        } else if yych as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int {
                            current_block = 11703477447220237316;
                        } else {
                            current_block = 3922173296779219265;
                        }
                    } else if yych as ::core::ffi::c_int <= 0xef as ::core::ffi::c_int {
                        current_block = 1601295715187313119;
                    } else {
                        yyaccept = 2 as ::core::ffi::c_uint;
                        (*s).cursor = (*s).cursor.offset(1);
                        (*s).marker = (*s).cursor;
                        yych = *(*s).marker;
                        if yych as ::core::ffi::c_int <= 0x8f as ::core::ffi::c_int {
                            current_block = 3922173296779219265;
                        } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                            current_block = 4637094164332840228;
                        } else {
                            current_block = 3922173296779219265;
                        }
                    }
                } else if yych as ::core::ffi::c_int <= 0xf3 as ::core::ffi::c_int {
                    yyaccept = 2 as ::core::ffi::c_uint;
                    (*s).cursor = (*s).cursor.offset(1);
                    (*s).marker = (*s).cursor;
                    yych = *(*s).marker;
                    if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                        current_block = 3922173296779219265;
                    } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                        current_block = 4637094164332840228;
                    } else {
                        current_block = 3922173296779219265;
                    }
                } else if yych as ::core::ffi::c_int <= 0xf4 as ::core::ffi::c_int {
                    yyaccept = 2 as ::core::ffi::c_uint;
                    (*s).cursor = (*s).cursor.offset(1);
                    (*s).marker = (*s).cursor;
                    yych = *(*s).marker;
                    if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                        current_block = 3922173296779219265;
                    } else if yych as ::core::ffi::c_int <= 0x8f as ::core::ffi::c_int {
                        current_block = 4637094164332840228;
                    } else {
                        current_block = 3922173296779219265;
                    }
                } else {
                    current_block = 12909867608823449366;
                }
                match current_block {
                    12909867608823449366 => {}
                    3922173296779219265 => {}
                    1601295715187313119 => {}
                    11703477447220237316 => {}
                    _ => {
                        (*s).cursor = (*s).cursor.offset(1);
                        yych = *(*s).cursor;
                        if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                            current_block = 17140811444379063173;
                        } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                            current_block = 11703477447220237316;
                        } else {
                            current_block = 17140811444379063173;
                        }
                    }
                }
            }
            match current_block {
                17140811444379063173 => {}
                3922173296779219265 => {}
                5869830048250025732 => {}
                _ => {
                    match current_block {
                        1601295715187313119 => {
                            yyaccept = 2 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 3922173296779219265;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 11703477447220237316;
                            } else {
                                current_block = 3922173296779219265;
                            }
                        }
                        12909867608823449366 => {
                            (*s).cursor = (*s).cursor.offset(1);
                            current_block = 3922173296779219265;
                        }
                        _ => {}
                    }
                    match current_block {
                        3922173296779219265 => {}
                        _ => {
                            (*s).cursor = (*s).cursor.offset(1);
                            yych = *(*s).cursor;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 17140811444379063173;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 5869830048250025732;
                            } else {
                                current_block = 17140811444379063173;
                            }
                        }
                    }
                }
            }
        }
        1118134448028020070 => {
            if yych as ::core::ffi::c_int <= 'Z' as i32 {
                if yych as ::core::ffi::c_int <= '9' as i32 {
                    current_block = 990978106741534296;
                } else if yych as ::core::ffi::c_int <= ':' as i32 {
                    (*s).cursor = (*s).cursor.offset(1);
                    return ':' as i32;
                } else {
                    current_block = 5869830048250025732;
                }
            } else {
                if yych as ::core::ffi::c_int <= '[' as i32 {
                    (*s).cursor = (*s).cursor.offset(1);
                    return '[' as i32;
                } else if !(yych as ::core::ffi::c_int <= '\\' as i32) {
                    (*s).cursor = (*s).cursor.offset(1);
                    return ']' as i32;
                }
                current_block = 5869830048250025732;
            }
        }
        15345278821338558188 => {
            if yych as ::core::ffi::c_int <= ',' as i32 {
                if yych as ::core::ffi::c_int <= '+' as i32 {
                    current_block = 5869830048250025732;
                } else {
                    (*s).cursor = (*s).cursor.offset(1);
                    return ',' as i32;
                }
            } else {
                if yych as ::core::ffi::c_int <= '-' as i32 {
                    (*s).cursor = (*s).cursor.offset(1);
                    yych = *(*s).cursor;
                    if yych as ::core::ffi::c_int <= '/' as i32 {
                        current_block = 17655540123008193015;
                    } else if yych as ::core::ffi::c_int <= '0' as i32 {
                        current_block = 5701406297042327661;
                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                        current_block = 990978106741534296;
                    } else {
                        current_block = 17655540123008193015;
                    }
                } else if yych as ::core::ffi::c_int <= '/' as i32 {
                    current_block = 5869830048250025732;
                } else {
                    current_block = 5701406297042327661;
                }
                match current_block {
                    17655540123008193015 => {}
                    990978106741534296 => {}
                    5869830048250025732 => {}
                    _ => {
                        yyaccept = 0 as ::core::ffi::c_uint;
                        (*s).cursor = (*s).cursor.offset(1);
                        (*s).marker = (*s).cursor;
                        yych = *(*s).marker;
                        if yych as ::core::ffi::c_int <= 'D' as i32 {
                            if yych as ::core::ffi::c_int == '.' as i32 {
                                current_block = 14959970612158618465;
                            } else {
                                current_block = 3280263033405448702;
                            }
                        } else if yych as ::core::ffi::c_int <= 'E' as i32 {
                            current_block = 17353632615276395462;
                        } else if yych as ::core::ffi::c_int == 'e' as i32 {
                            current_block = 17353632615276395462;
                        } else {
                            current_block = 3280263033405448702;
                        }
                    }
                }
            }
        }
        15842882431798670792 => {
            (*s).cursor = (*s).cursor.offset(1);
            (*s).str_start = (*s).cursor;
            (*s).str_esc = 0 as ::core::ffi::c_int;
            (*s).utf8_invalid = 0 as ::core::ffi::c_int;
            (*s).utf8_invalid_count = 0 as ::core::ffi::c_int;
            (*s).state = yycSTR_P1 as ::core::ffi::c_int;
            current_block = 11294521772973752169;
        }
        11585438405059835135 => {
            (*s).cursor = (*s).cursor.offset(1);
            (*s).errcode = PHP_JSON_ERROR_CTRL_CHAR;
            return PHP_JSON_T_ERROR as ::core::ffi::c_int;
        }
        7858101417678297991 => {
            (*s).cursor = (*s).cursor.offset(1);
            if (*s).limit < (*s).cursor {
                return PHP_JSON_T_EOI as ::core::ffi::c_int;
            } else {
                (*s).errcode = PHP_JSON_ERROR_CTRL_CHAR;
                return PHP_JSON_T_ERROR as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    match current_block {
        11294521772973752169 => {
            loop {
                yych = *(*s).cursor;
                if yych as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int {
                    if yych as ::core::ffi::c_int <= '[' as i32 {
                        if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int {
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).errcode = PHP_JSON_ERROR_CTRL_CHAR;
                            return PHP_JSON_T_ERROR as ::core::ffi::c_int;
                        } else if yych as ::core::ffi::c_int == '"' as i32 {
                            (*s).cursor = (*s).cursor.offset(1);
                            str = ::core::ptr::null_mut::<zend_string>();
                            len = ((*s).cursor.offset_from((*s).str_start) as ::core::ffi::c_long
                                - (*s).str_esc as ::core::ffi::c_long
                                - 1 as ::core::ffi::c_long
                                + (*s).utf8_invalid_count as ::core::ffi::c_long)
                                as size_t;
                            if php_zend_type_core::value_is_zero(len) {
                                (*s).state = yycJS as ::core::ffi::c_int;
                                let mut __z_3: *mut zval = &raw mut (*s).value;
                                let mut __s_0: *mut zend_string =
                                    zend_empty_string as *mut zend_string;
                                (*__z_3).value.str_0 = __s_0 as *mut zend_string;
                                (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                                return PHP_JSON_T_ESTRING as ::core::ffi::c_int;
                            }
                            str = zend_string_falloc(len, false_0 != 0, true_0 != 0)
                                as *mut zend_string;
                            if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                                return PHP_JSON_T_ERROR as ::core::ffi::c_int;
                            }
                            *(&raw mut (*str).val as *mut ::core::ffi::c_char)
                                .offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
                            let mut __z_4: *mut zval = &raw mut (*s).value;
                            let mut __s_1: *mut zend_string = str;
                            (*__z_4).value.str_0 = __s_1 as *mut zend_string;
                            (*__z_4).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                            {
                                IS_INTERNED_STRING_EX
                            } else {
                                IS_STRING_EX
                            }) as uint32_t;
                            if php_zend_type_core::value_is_nonzero((*s).str_esc) || php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                                current_block = 13567963862951993727;
                                break;
                            } else {
                                current_block = 7926734633677835471;
                                break;
                            }
                        }
                        current_block = 1249808751463850771;
                    } else if yych as ::core::ffi::c_int <= '\\' as i32 {
                        yyaccept = 0 as ::core::ffi::c_uint;
                        (*s).cursor = (*s).cursor.offset(1);
                        (*s).marker = (*s).cursor;
                        yych = *(*s).marker;
                        if yych as ::core::ffi::c_int <= 'e' as i32 {
                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                if !(yych as ::core::ffi::c_int == '"' as i32) {
                                    if !(yych as ::core::ffi::c_int >= '/' as i32) {
                                        current_block = 8012615019476956459;
                                        break;
                                    }
                                }
                            } else if yych as ::core::ffi::c_int <= '\\' as i32 {
                                if !(yych as ::core::ffi::c_int >= '\\' as i32) {
                                    current_block = 8012615019476956459;
                                    break;
                                }
                            } else if !(yych as ::core::ffi::c_int == 'b' as i32) {
                                current_block = 8012615019476956459;
                                break;
                            }
                            current_block = 4282288008059105410;
                        } else if yych as ::core::ffi::c_int <= 'q' as i32 {
                            if yych as ::core::ffi::c_int <= 'f' as i32 {
                                current_block = 4282288008059105410;
                            } else {
                                if !(yych as ::core::ffi::c_int == 'n' as i32) {
                                    current_block = 8012615019476956459;
                                    break;
                                }
                                current_block = 4282288008059105410;
                            }
                        } else if yych as ::core::ffi::c_int <= 's' as i32 {
                            if !(yych as ::core::ffi::c_int <= 'r' as i32) {
                                current_block = 8012615019476956459;
                                break;
                            }
                            current_block = 4282288008059105410;
                        } else if yych as ::core::ffi::c_int <= 't' as i32 {
                            current_block = 4282288008059105410;
                        } else {
                            if !(yych as ::core::ffi::c_int <= 'u' as i32) {
                                current_block = 8012615019476956459;
                                break;
                            }
                            (*s).cursor = (*s).cursor.offset(1);
                            yych = *(*s).cursor;
                            if yych as ::core::ffi::c_int <= 'D' as i32 {
                                if yych as ::core::ffi::c_int <= '9' as i32 {
                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                        current_block = 6939719825499662790;
                                    } else if yych as ::core::ffi::c_int <= '0' as i32 {
                                        (*s).cursor = (*s).cursor.offset(1);
                                        yych = *(*s).cursor;
                                        if yych as ::core::ffi::c_int <= '9' as i32 {
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                current_block = 6939719825499662790;
                                            } else {
                                                if yych as ::core::ffi::c_int <= '0' as i32 {
                                                    (*s).cursor = (*s).cursor.offset(1);
                                                    yych = *(*s).cursor;
                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 6939719825499662790;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '7' as i32
                                                        {
                                                            (*s).cursor = (*s).cursor.offset(1);
                                                            yych = *(*s).cursor;
                                                            if yych as ::core::ffi::c_int
                                                                <= '@' as i32
                                                            {
                                                                if yych as ::core::ffi::c_int
                                                                    <= '/' as i32
                                                                {
                                                                    current_block =
                                                                        6939719825499662790;
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= '9' as i32
                                                                {
                                                                    current_block =
                                                                        13694493059571809428;
                                                                } else {
                                                                    current_block =
                                                                        6939719825499662790;
                                                                }
                                                            } else if yych as ::core::ffi::c_int
                                                                <= 'F' as i32
                                                            {
                                                                current_block =
                                                                    13694493059571809428;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '`' as i32
                                                            {
                                                                current_block = 6939719825499662790;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= 'f' as i32
                                                            {
                                                                current_block =
                                                                    13694493059571809428;
                                                            } else {
                                                                current_block = 6939719825499662790;
                                                            }
                                                            match current_block {
                                                                6939719825499662790 => {}
                                                                _ => {
                                                                    (*s).cursor =
                                                                        (*s).cursor.offset(1);
                                                                    (*s).str_esc +=
                                                                        5 as ::core::ffi::c_int;
                                                                    continue;
                                                                }
                                                            }
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '9' as i32
                                                        {
                                                            current_block = 10102313170978734463;
                                                        } else {
                                                            current_block = 6939719825499662790;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'F' as i32
                                                    {
                                                        current_block = 10102313170978734463;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '`' as i32
                                                    {
                                                        current_block = 6939719825499662790;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'f' as i32
                                                    {
                                                        current_block = 10102313170978734463;
                                                    } else {
                                                        current_block = 6939719825499662790;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= '7' as i32 {
                                                    (*s).cursor = (*s).cursor.offset(1);
                                                    yych = *(*s).cursor;
                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 6939719825499662790;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '9' as i32
                                                        {
                                                            current_block = 10102313170978734463;
                                                        } else {
                                                            current_block = 6939719825499662790;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'F' as i32
                                                    {
                                                        current_block = 10102313170978734463;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '`' as i32
                                                    {
                                                        current_block = 6939719825499662790;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'f' as i32
                                                    {
                                                        current_block = 10102313170978734463;
                                                    } else {
                                                        current_block = 6939719825499662790;
                                                    }
                                                } else {
                                                    current_block = 5785267413610514952;
                                                }
                                                match current_block {
                                                    6939719825499662790 => {}
                                                    5785267413610514952 => {}
                                                    _ => {
                                                        (*s).cursor = (*s).cursor.offset(1);
                                                        yych = *(*s).cursor;
                                                        if yych as ::core::ffi::c_int <= '@' as i32
                                                        {
                                                            if yych as ::core::ffi::c_int
                                                                <= '/' as i32
                                                            {
                                                                current_block = 6939719825499662790;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '9' as i32
                                                            {
                                                                current_block =
                                                                    14082737141873140560;
                                                            } else {
                                                                current_block = 6939719825499662790;
                                                            }
                                                        } else if yych as ::core::ffi::c_int
                                                            <= 'F' as i32
                                                        {
                                                            current_block = 14082737141873140560;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '`' as i32
                                                        {
                                                            current_block = 6939719825499662790;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= 'f' as i32
                                                        {
                                                            current_block = 14082737141873140560;
                                                        } else {
                                                            current_block = 6939719825499662790;
                                                        }
                                                        match current_block {
                                                            6939719825499662790 => {}
                                                            _ => {
                                                                (*s).cursor = (*s).cursor.offset(1);
                                                                (*s).str_esc +=
                                                                    4 as ::core::ffi::c_int;
                                                                continue;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                            if yych as ::core::ffi::c_int <= '@' as i32 {
                                                current_block = 6939719825499662790;
                                            } else {
                                                current_block = 5785267413610514952;
                                            }
                                        } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                            current_block = 6939719825499662790;
                                        } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                            current_block = 5785267413610514952;
                                        } else {
                                            current_block = 6939719825499662790;
                                        }
                                    } else {
                                        current_block = 1736451305362926135;
                                    }
                                } else if yych as ::core::ffi::c_int <= '@' as i32 {
                                    current_block = 6939719825499662790;
                                } else if yych as ::core::ffi::c_int <= 'C' as i32 {
                                    current_block = 1736451305362926135;
                                } else {
                                    current_block = 15159374762827938555;
                                }
                            } else if yych as ::core::ffi::c_int <= 'c' as i32 {
                                if yych as ::core::ffi::c_int <= 'F' as i32 {
                                    current_block = 1736451305362926135;
                                } else if yych as ::core::ffi::c_int >= 'a' as i32 {
                                    current_block = 1736451305362926135;
                                } else {
                                    current_block = 6939719825499662790;
                                }
                            } else if yych as ::core::ffi::c_int <= 'd' as i32 {
                                current_block = 15159374762827938555;
                            } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                current_block = 1736451305362926135;
                            } else {
                                current_block = 6939719825499662790;
                            }
                            match current_block {
                                6939719825499662790 => {}
                                _ => {
                                    match current_block {
                                        15159374762827938555 => {
                                            (*s).cursor = (*s).cursor.offset(1);
                                            yych = *(*s).cursor;
                                            if yych as ::core::ffi::c_int <= 'B' as i32 {
                                                if yych as ::core::ffi::c_int <= '7' as i32 {
                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                        current_block = 6939719825499662790;
                                                    } else {
                                                        current_block = 5785267413610514952;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    current_block = 4044861360549658317;
                                                } else if yych as ::core::ffi::c_int <= '@' as i32 {
                                                    current_block = 6939719825499662790;
                                                } else {
                                                    current_block = 4044861360549658317;
                                                }
                                            } else {
                                                if yych as ::core::ffi::c_int <= '`' as i32 {
                                                    if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                        current_block = 5272799389916093064;
                                                    } else {
                                                        current_block = 6939719825499662790;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= 'b' as i32 {
                                                    current_block = 4044861360549658317;
                                                } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                                    current_block = 5272799389916093064;
                                                } else {
                                                    current_block = 6939719825499662790;
                                                }
                                                match current_block {
                                                    4044861360549658317 => {}
                                                    6939719825499662790 => {}
                                                    _ => {
                                                        (*s).cursor = (*s).cursor.offset(1);
                                                        yych = *(*s).cursor;
                                                        if yych as ::core::ffi::c_int <= '@' as i32
                                                        {
                                                            if yych as ::core::ffi::c_int
                                                                <= '/' as i32
                                                            {
                                                                current_block = 6939719825499662790;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '9' as i32
                                                            {
                                                                current_block =
                                                                    16595792326557928713;
                                                            } else {
                                                                current_block = 6939719825499662790;
                                                            }
                                                        } else if yych as ::core::ffi::c_int
                                                            <= 'F' as i32
                                                        {
                                                            current_block = 16595792326557928713;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '`' as i32
                                                        {
                                                            current_block = 6939719825499662790;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= 'f' as i32
                                                        {
                                                            current_block = 16595792326557928713;
                                                        } else {
                                                            current_block = 6939719825499662790;
                                                        }
                                                        match current_block {
                                                            6939719825499662790 => {}
                                                            _ => {
                                                                (*s).cursor = (*s).cursor.offset(1);
                                                                yych = *(*s).cursor;
                                                                if yych as ::core::ffi::c_int
                                                                    <= '@' as i32
                                                                {
                                                                    if !(yych as ::core::ffi::c_int
                                                                        <= '/' as i32)
                                                                    {
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            <= '9' as i32
                                                                        {
                                                                            current_block =
                                                                                811106067328262752;
                                                                            break;
                                                                        }
                                                                    }
                                                                } else {
                                                                    if yych as ::core::ffi::c_int
                                                                        <= 'F' as i32
                                                                    {
                                                                        current_block =
                                                                            811106067328262752;
                                                                        break;
                                                                    }
                                                                    if !(yych as ::core::ffi::c_int
                                                                        <= '`' as i32)
                                                                    {
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            <= 'f' as i32
                                                                        {
                                                                            current_block =
                                                                                811106067328262752;
                                                                            break;
                                                                        }
                                                                    }
                                                                }
                                                                current_block = 6939719825499662790;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            match current_block {
                                                6939719825499662790 => {}
                                                5785267413610514952 => {}
                                                _ => {
                                                    (*s).cursor = (*s).cursor.offset(1);
                                                    yych = *(*s).cursor;
                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 6939719825499662790;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '9' as i32
                                                        {
                                                            current_block = 13586230815243510438;
                                                        } else {
                                                            current_block = 6939719825499662790;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'F' as i32
                                                    {
                                                        current_block = 13586230815243510438;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '`' as i32
                                                    {
                                                        current_block = 6939719825499662790;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'f' as i32
                                                    {
                                                        current_block = 13586230815243510438;
                                                    } else {
                                                        current_block = 6939719825499662790;
                                                    }
                                                    match current_block {
                                                        6939719825499662790 => {}
                                                        _ => {
                                                            (*s).cursor = (*s).cursor.offset(1);
                                                            yych = *(*s).cursor;
                                                            if yych as ::core::ffi::c_int
                                                                <= '@' as i32
                                                            {
                                                                if yych as ::core::ffi::c_int
                                                                    <= '/' as i32
                                                                {
                                                                    current_block =
                                                                        6939719825499662790;
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= '9' as i32
                                                                {
                                                                    current_block =
                                                                        10330668616399944210;
                                                                } else {
                                                                    current_block =
                                                                        6939719825499662790;
                                                                }
                                                            } else if yych as ::core::ffi::c_int
                                                                <= 'F' as i32
                                                            {
                                                                current_block =
                                                                    10330668616399944210;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '`' as i32
                                                            {
                                                                current_block = 6939719825499662790;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= 'f' as i32
                                                            {
                                                                current_block =
                                                                    10330668616399944210;
                                                            } else {
                                                                current_block = 6939719825499662790;
                                                            }
                                                            match current_block {
                                                                6939719825499662790 => {}
                                                                _ => {
                                                                    yyaccept =
                                                                        2 as ::core::ffi::c_uint;
                                                                    (*s).cursor =
                                                                        (*s).cursor.offset(1);
                                                                    (*s).marker = (*s).cursor;
                                                                    yych = *(*s).marker;
                                                                    if !(yych as ::core::ffi::c_int
                                                                        == '\\' as i32)
                                                                    {
                                                                        current_block =
                                                                            9455103713974387570;
                                                                        break;
                                                                    }
                                                                    (*s).cursor =
                                                                        (*s).cursor.offset(1);
                                                                    yych = *(*s).cursor;
                                                                    if yych as ::core::ffi::c_int
                                                                        != 'u' as i32
                                                                    {
                                                                        current_block =
                                                                            6939719825499662790;
                                                                    } else {
                                                                        (*s).cursor =
                                                                            (*s).cursor.offset(1);
                                                                        yych = *(*s).cursor;
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            == 'D' as i32
                                                                        {
                                                                            current_block =
                                                                                2697479602534335148;
                                                                        } else if yych
                                                                            as ::core::ffi::c_int
                                                                            != 'd' as i32
                                                                        {
                                                                            current_block =
                                                                                6939719825499662790;
                                                                        } else {
                                                                            current_block =
                                                                                2697479602534335148;
                                                                        }
                                                                        match current_block {
                                                                            6939719825499662790 => {
                                                                            }
                                                                            _ => {
                                                                                (*s).cursor = (*s)
                                                                                    .cursor
                                                                                    .offset(1);
                                                                                yych = *(*s).cursor;
                                                                                if yych as ::core::ffi::c_int <= 'B' as i32 {
                                                                                    current_block = 6939719825499662790;
                                                                                } else {
                                                                                    if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                                                        current_block = 6038242100802258945;
                                                                                    } else if yych as ::core::ffi::c_int <= 'b' as i32 {
                                                                                        current_block = 6939719825499662790;
                                                                                    } else if yych as ::core::ffi::c_int >= 'g' as i32 {
                                                                                        current_block = 6939719825499662790;
                                                                                    } else {
                                                                                        current_block = 6038242100802258945;
                                                                                    }
                                                                                    match current_block {
                                                                                        6939719825499662790 => {}
                                                                                        _ => {
                                                                                            (*s).cursor = (*s).cursor.offset(1);
                                                                                            yych = *(*s).cursor;
                                                                                            if yych as ::core::ffi::c_int <= '@' as i32 {
                                                                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                    current_block = 6939719825499662790;
                                                                                                } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                                                                                    current_block = 6939719825499662790;
                                                                                                } else {
                                                                                                    current_block = 14479361546455340315;
                                                                                                }
                                                                                            } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                                                                current_block = 14479361546455340315;
                                                                                            } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                                                                current_block = 6939719825499662790;
                                                                                            } else if yych as ::core::ffi::c_int >= 'g' as i32 {
                                                                                                current_block = 6939719825499662790;
                                                                                            } else {
                                                                                                current_block = 14479361546455340315;
                                                                                            }
                                                                                            match current_block {
                                                                                                6939719825499662790 => {}
                                                                                                _ => {
                                                                                                    (*s).cursor = (*s).cursor.offset(1);
                                                                                                    yych = *(*s).cursor;
                                                                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                                                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                            current_block = 6939719825499662790;
                                                                                                        } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                                                                                            current_block = 6939719825499662790;
                                                                                                        } else {
                                                                                                            current_block = 11637429797921244630;
                                                                                                        }
                                                                                                    } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                                                                        current_block = 11637429797921244630;
                                                                                                    } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                                                                        current_block = 6939719825499662790;
                                                                                                    } else if yych as ::core::ffi::c_int >= 'g' as i32 {
                                                                                                        current_block = 6939719825499662790;
                                                                                                    } else {
                                                                                                        current_block = 11637429797921244630;
                                                                                                    }
                                                                                                    match current_block {
                                                                                                        6939719825499662790 => {}
                                                                                                        _ => {
                                                                                                            (*s).cursor = (*s).cursor.offset(1);
                                                                                                            (*s).str_esc += 8 as ::core::ffi::c_int;
                                                                                                            continue;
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
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        1736451305362926135 => {
                                            (*s).cursor = (*s).cursor.offset(1);
                                            yych = *(*s).cursor;
                                            if yych as ::core::ffi::c_int <= '@' as i32 {
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 6939719825499662790;
                                                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    current_block = 5785267413610514952;
                                                } else {
                                                    current_block = 6939719825499662790;
                                                }
                                            } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                current_block = 5785267413610514952;
                                            } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                current_block = 6939719825499662790;
                                            } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                                current_block = 5785267413610514952;
                                            } else {
                                                current_block = 6939719825499662790;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        6939719825499662790 => {}
                                        _ => {
                                            (*s).cursor = (*s).cursor.offset(1);
                                            yych = *(*s).cursor;
                                            if yych as ::core::ffi::c_int <= '@' as i32 {
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 6939719825499662790;
                                                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    current_block = 2853908293372506842;
                                                } else {
                                                    current_block = 6939719825499662790;
                                                }
                                            } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                current_block = 2853908293372506842;
                                            } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                current_block = 6939719825499662790;
                                            } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                                current_block = 2853908293372506842;
                                            } else {
                                                current_block = 6939719825499662790;
                                            }
                                            match current_block {
                                                6939719825499662790 => {}
                                                _ => {
                                                    (*s).cursor = (*s).cursor.offset(1);
                                                    yych = *(*s).cursor;
                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 6939719825499662790;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '9' as i32
                                                        {
                                                            current_block = 12273184405800149532;
                                                        } else {
                                                            current_block = 6939719825499662790;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'F' as i32
                                                    {
                                                        current_block = 12273184405800149532;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '`' as i32
                                                    {
                                                        current_block = 6939719825499662790;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'f' as i32
                                                    {
                                                        current_block = 12273184405800149532;
                                                    } else {
                                                        current_block = 6939719825499662790;
                                                    }
                                                    match current_block {
                                                        6939719825499662790 => {}
                                                        _ => {
                                                            (*s).cursor = (*s).cursor.offset(1);
                                                            (*s).str_esc += 3 as ::core::ffi::c_int;
                                                            continue;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        match current_block {
                            6939719825499662790 => {}
                            _ => {
                                (*s).cursor = (*s).cursor.offset(1);
                                (*s).str_esc += 1;
                                continue;
                            }
                        }
                    } else if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                        current_block = 1249808751463850771;
                    } else if yych as ::core::ffi::c_int <= 0xc1 as ::core::ffi::c_int {
                        current_block = 16911278635733459856;
                    } else {
                        (*s).cursor = (*s).cursor.offset(1);
                        yych = *(*s).cursor;
                        if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                            current_block = 14290811757060112175;
                        } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                            current_block = 1249808751463850771;
                        } else {
                            current_block = 14290811757060112175;
                        }
                    }
                } else {
                    if yych as ::core::ffi::c_int <= 0xef as ::core::ffi::c_int {
                        if yych as ::core::ffi::c_int <= 0xe0 as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int {
                                current_block = 14290811757060112175;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 16541675398654164646;
                            } else {
                                current_block = 14290811757060112175;
                            }
                        } else if yych as ::core::ffi::c_int == 0xed as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 14290811757060112175;
                            } else if yych as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int {
                                current_block = 16541675398654164646;
                            } else {
                                current_block = 14290811757060112175;
                            }
                        } else {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 14290811757060112175;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 16541675398654164646;
                            } else {
                                current_block = 14290811757060112175;
                            }
                        }
                    } else {
                        if yych as ::core::ffi::c_int <= 0xf0 as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x8f as ::core::ffi::c_int {
                                current_block = 14290811757060112175;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 3297377156111443781;
                            } else {
                                current_block = 14290811757060112175;
                            }
                        } else if yych as ::core::ffi::c_int <= 0xf3 as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 14290811757060112175;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 3297377156111443781;
                            } else {
                                current_block = 14290811757060112175;
                            }
                        } else if yych as ::core::ffi::c_int <= 0xf4 as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 14290811757060112175;
                            } else if yych as ::core::ffi::c_int <= 0x8f as ::core::ffi::c_int {
                                current_block = 3297377156111443781;
                            } else {
                                current_block = 14290811757060112175;
                            }
                        } else {
                            current_block = 16911278635733459856;
                        }
                        match current_block {
                            16911278635733459856 => {}
                            14290811757060112175 => {}
                            _ => {
                                (*s).cursor = (*s).cursor.offset(1);
                                yych = *(*s).cursor;
                                if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                    current_block = 6939719825499662790;
                                } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                    current_block = 16541675398654164646;
                                } else {
                                    current_block = 6939719825499662790;
                                }
                            }
                        }
                    }
                    match current_block {
                        6939719825499662790 => {}
                        16911278635733459856 => {}
                        14290811757060112175 => {}
                        _ => {
                            (*s).cursor = (*s).cursor.offset(1);
                            yych = *(*s).cursor;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 6939719825499662790;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 1249808751463850771;
                            } else {
                                current_block = 6939719825499662790;
                            }
                        }
                    }
                }
                match current_block {
                    6939719825499662790 => {
                        (*s).cursor = (*s).marker;
                        if !(yyaccept <= 1 as ::core::ffi::c_uint) {
                            current_block = 9455103713974387570;
                            break;
                        }
                        if yyaccept == 0 as ::core::ffi::c_uint {
                            current_block = 8012615019476956459;
                            break;
                        }
                    }
                    1249808751463850771 => {
                        (*s).cursor = (*s).cursor.offset(1);
                        continue;
                    }
                    16911278635733459856 => {
                        (*s).cursor = (*s).cursor.offset(1);
                    }
                    _ => {}
                }
                if (*s).options & (PHP_JSON_INVALID_UTF8_IGNORE | PHP_JSON_INVALID_UTF8_SUBSTITUTE)
                    != 0
                {
                    if php_zend_type_core::flags_any_set((*s).options, PHP_JSON_INVALID_UTF8_SUBSTITUTE) {
                        if (*s).utf8_invalid_count > INT_MAX - 2 as ::core::ffi::c_int {
                            (*s).errcode = PHP_JSON_ERROR_UTF8;
                            return PHP_JSON_T_ERROR as ::core::ffi::c_int;
                        }
                        (*s).utf8_invalid_count += 2 as ::core::ffi::c_int;
                    } else {
                        (*s).utf8_invalid_count -= 1;
                    }
                    (*s).utf8_invalid = 1 as ::core::ffi::c_int;
                } else {
                    (*s).errcode = PHP_JSON_ERROR_UTF8;
                    return PHP_JSON_T_ERROR as ::core::ffi::c_int;
                }
            }
            match current_block {
                13567963862951993727 => {
                    (*s).pstr = &raw mut (*(*s).value.value.str_0).val as *mut ::core::ffi::c_char
                        as *mut php_json_ctype;
                    (*s).cursor = (*s).str_start;
                    if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                        current_block = 15000928072803123368;
                    } else {
                        current_block = 6399955003693774358;
                    }
                }
                811106067328262752 => {
                    (*s).cursor = (*s).cursor.offset(1);
                    current_block = 9455103713974387570;
                }
                8012615019476956459 => {
                    (*s).errcode = PHP_JSON_ERROR_SYNTAX;
                    return PHP_JSON_T_ERROR as ::core::ffi::c_int;
                }
                7926734633677835471 => {
                    memcpy(
                        &raw mut (*(*s).value.value.str_0).val as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        (*s).str_start as *const ::core::ffi::c_void,
                        len,
                    );
                    (*s).state = yycJS as ::core::ffi::c_int;
                    return PHP_JSON_T_STRING as ::core::ffi::c_int;
                }
                _ => {}
            }
            match current_block {
                15000928072803123368 => {}
                6399955003693774358 => {}
                _ => {
                    (*s).errcode = PHP_JSON_ERROR_UTF16;
                    return PHP_JSON_T_ERROR as ::core::ffi::c_int;
                }
            }
        }
        990978106741534296 => {
            loop {
                yyaccept = 0 as ::core::ffi::c_uint;
                (*s).cursor = (*s).cursor.offset(1);
                (*s).marker = (*s).cursor;
                yych = *(*s).marker;
                if !(yybm_JS[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int
                    & 128 as ::core::ffi::c_int
                    != 0)
                {
                    break;
                }
            }
            if yych as ::core::ffi::c_int <= 'D' as i32 {
                if yych as ::core::ffi::c_int == '.' as i32 {
                    current_block = 14959970612158618465;
                } else {
                    current_block = 3280263033405448702;
                }
            } else if yych as ::core::ffi::c_int <= 'E' as i32 {
                current_block = 17353632615276395462;
            } else if yych as ::core::ffi::c_int == 'e' as i32 {
                current_block = 17353632615276395462;
            } else {
                current_block = 3280263033405448702;
            }
        }
        5869830048250025732 => {
            (*s).cursor = (*s).cursor.offset(1);
            current_block = 17655540123008193015;
        }
        _ => {}
    }
    match current_block {
        14959970612158618465 => {
            (*s).cursor = (*s).cursor.offset(1);
            yych = *(*s).cursor;
            if yych as ::core::ffi::c_int <= '/' as i32 {
                current_block = 17140811444379063173;
            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                loop {
                    yyaccept = 3 as ::core::ffi::c_uint;
                    (*s).cursor = (*s).cursor.offset(1);
                    (*s).marker = (*s).cursor;
                    yych = *(*s).marker;
                    if yych as ::core::ffi::c_int <= 'D' as i32 {
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            current_block = 1455066225421996858;
                            break;
                        }
                        if !(yych as ::core::ffi::c_int <= '9' as i32) {
                            current_block = 1455066225421996858;
                            break;
                        }
                    } else if yych as ::core::ffi::c_int <= 'E' as i32 {
                        current_block = 17353632615276395462;
                        break;
                    } else {
                        current_block = 1254794021369287194;
                        break;
                    }
                }
                match current_block {
                    1455066225421996858 => {}
                    17353632615276395462 => {}
                    _ => {
                        if yych as ::core::ffi::c_int == 'e' as i32 {
                            current_block = 17353632615276395462;
                        } else {
                            current_block = 1455066225421996858;
                        }
                    }
                }
            } else {
                current_block = 17140811444379063173;
            }
        }
        _ => {}
    }
    match current_block {
        17353632615276395462 => {
            (*s).cursor = (*s).cursor.offset(1);
            yych = *(*s).cursor;
            if yych as ::core::ffi::c_int <= ',' as i32 {
                if yych as ::core::ffi::c_int == '+' as i32 {
                    current_block = 18413402713099076357;
                } else {
                    current_block = 17140811444379063173;
                }
            } else if yych as ::core::ffi::c_int <= '-' as i32 {
                current_block = 18413402713099076357;
            } else if yych as ::core::ffi::c_int <= '/' as i32 {
                current_block = 17140811444379063173;
            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                current_block = 2778321753318144083;
            } else {
                current_block = 17140811444379063173;
            }
            match current_block {
                17140811444379063173 => {}
                _ => {
                    match current_block {
                        18413402713099076357 => {
                            (*s).cursor = (*s).cursor.offset(1);
                            yych = *(*s).cursor;
                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                current_block = 17140811444379063173;
                            } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                current_block = 17140811444379063173;
                            } else {
                                current_block = 2778321753318144083;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        17140811444379063173 => {}
                        _ => {
                            loop {
                                (*s).cursor = (*s).cursor.offset(1);
                                yych = *(*s).cursor;
                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                    break;
                                }
                                if !(yych as ::core::ffi::c_int <= '9' as i32) {
                                    break;
                                }
                            }
                            current_block = 1455066225421996858;
                        }
                    }
                }
            }
        }
        _ => {}
    }
    match current_block {
        17140811444379063173 => {
            (*s).cursor = (*s).marker;
            if yyaccept <= 1 as ::core::ffi::c_uint {
                if yyaccept == 0 as ::core::ffi::c_uint {
                    current_block = 3280263033405448702;
                } else {
                    current_block = 17655540123008193015;
                }
            } else if yyaccept == 2 as ::core::ffi::c_uint {
                current_block = 3922173296779219265;
            } else {
                current_block = 1455066225421996858;
            }
        }
        _ => {}
    }
    match current_block {
        17655540123008193015 => {
            (*s).errcode = PHP_JSON_ERROR_SYNTAX;
            return PHP_JSON_T_ERROR as ::core::ffi::c_int;
        }
        3922173296779219265 => {
            (*s).errcode = PHP_JSON_ERROR_UTF8;
            return PHP_JSON_T_ERROR as ::core::ffi::c_int;
        }
        3280263033405448702 => {
            let mut bigint: bool = 0 as ::core::ffi::c_int != 0;
            let mut negative: bool = *(*s).token.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                == '-' as i32;
            let mut digits: size_t = ((*s).cursor.offset_from((*s).token) as ::core::ffi::c_long
                - negative as ::core::ffi::c_long) as size_t;
            if digits >= PHP_JSON_INT_MAX_LENGTH as size_t {
                if digits == PHP_JSON_INT_MAX_LENGTH as size_t {
                    let mut cmp: ::core::ffi::c_int = strncmp(
                        (*s).token.offset(negative as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char,
                        LONG_MIN_DIGITS.as_ptr(),
                        PHP_JSON_INT_MAX_LENGTH as size_t,
                    );
                    if !(cmp < 0 as ::core::ffi::c_int
                        || cmp == 0 as ::core::ffi::c_int && php_zend_type_core::value_is_nonzero(negative as ::core::ffi::c_int))
                    {
                        bigint = 1 as ::core::ffi::c_int != 0;
                    }
                } else {
                    bigint = 1 as ::core::ffi::c_int != 0;
                }
            }
            if !bigint {
                let mut __z: *mut zval = &raw mut (*s).value;
                (*__z).value.lval = strtoll(
                    (*s).token as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                    10 as ::core::ffi::c_int,
                ) as zend_long;
                (*__z).u1.type_info = IS_LONG as uint32_t;
                return PHP_JSON_T_INT as ::core::ffi::c_int;
            } else if php_zend_type_core::flags_any_set((*s).options, PHP_JSON_BIGINT_AS_STRING) {
                let mut __z_0: *mut zval = &raw mut (*s).value;
                let mut __s: *mut zend_string = zend_string_init(
                    (*s).token as *mut ::core::ffi::c_char,
                    (*s).cursor.offset_from((*s).token) as ::core::ffi::c_long as size_t,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_0).value.str_0 = __s as *mut zend_string;
                (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                return PHP_JSON_T_STRING as ::core::ffi::c_int;
            } else {
                let mut __z_1: *mut zval = &raw mut (*s).value;
                (*__z_1).value.dval = zend_strtod(
                    (*s).token as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                );
                (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
                return PHP_JSON_T_DOUBLE as ::core::ffi::c_int;
            }
        }
        1455066225421996858 => {
            let mut __z_2: *mut zval = &raw mut (*s).value;
            (*__z_2).value.dval = zend_strtod(
                (*s).token as *mut ::core::ffi::c_char,
                ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
            );
            (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
            return PHP_JSON_T_DOUBLE as ::core::ffi::c_int;
        }
        _ => {}
    }
    loop {
        match current_block {
            15000928072803123368 => {
                yych = *(*s).cursor;
                if yych as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int {
                    if yych as ::core::ffi::c_int <= '[' as i32 {
                        if yych as ::core::ffi::c_int == '"' as i32 {
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).state = yycJS as ::core::ffi::c_int;
                            php_json_scanner_copy_string(s, 0 as size_t);
                            return PHP_JSON_T_STRING as ::core::ffi::c_int;
                        } else {
                            current_block = 12225134572927595233;
                        }
                    } else if yych as ::core::ffi::c_int <= '\\' as i32 {
                        yyaccept = 0 as ::core::ffi::c_uint;
                        (*s).cursor = (*s).cursor.offset(1);
                        (*s).marker = (*s).cursor;
                        yych = *(*s).marker;
                        if yych as ::core::ffi::c_int == 'u' as i32 {
                            (*s).cursor = (*s).cursor.offset(1);
                            yych = *(*s).cursor;
                            if yych as ::core::ffi::c_int <= 'D' as i32 {
                                if yych as ::core::ffi::c_int <= '9' as i32 {
                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                        current_block = 14657434980226252352;
                                    } else if yych as ::core::ffi::c_int <= '0' as i32 {
                                        (*s).cursor = (*s).cursor.offset(1);
                                        yych = *(*s).cursor;
                                        if yych as ::core::ffi::c_int <= '9' as i32 {
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                current_block = 14657434980226252352;
                                            } else {
                                                if yych as ::core::ffi::c_int <= '0' as i32 {
                                                    (*s).cursor = (*s).cursor.offset(1);
                                                    yych = *(*s).cursor;
                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 14657434980226252352;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '7' as i32
                                                        {
                                                            (*s).cursor = (*s).cursor.offset(1);
                                                            yych = *(*s).cursor;
                                                            if yych as ::core::ffi::c_int
                                                                <= '@' as i32
                                                            {
                                                                if yych as ::core::ffi::c_int
                                                                    <= '/' as i32
                                                                {
                                                                    current_block =
                                                                        14657434980226252352;
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= '9' as i32
                                                                {
                                                                    current_block =
                                                                        8413722771622072309;
                                                                } else {
                                                                    current_block =
                                                                        14657434980226252352;
                                                                }
                                                            } else if yych as ::core::ffi::c_int
                                                                <= 'F' as i32
                                                            {
                                                                current_block = 8413722771622072309;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '`' as i32
                                                            {
                                                                current_block =
                                                                    14657434980226252352;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= 'f' as i32
                                                            {
                                                                current_block = 8413722771622072309;
                                                            } else {
                                                                current_block =
                                                                    14657434980226252352;
                                                            }
                                                            match current_block {
                                                                14657434980226252352 => {}
                                                                _ => {
                                                                    (*s).cursor =
                                                                        (*s).cursor.offset(1);
                                                                    let mut utf16: ::core::ffi::c_int = php_json_ucs2_to_int(
                                                                        s,
                                                                        2 as ::core::ffi::c_int,
                                                                    );
                                                                    php_json_scanner_copy_string(
                                                                        s,
                                                                        5 as size_t,
                                                                    );
                                                                    let fresh4 = (*s).pstr;
                                                                    (*s).pstr = (*s).pstr.offset(1);
                                                                    *fresh4 = utf16
                                                                        as ::core::ffi::c_uchar
                                                                        as php_json_ctype;
                                                                    (*s).str_start = (*s).cursor;
                                                                    if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                                                                        current_block =
                                                                            15000928072803123368;
                                                                        continue;
                                                                    } else {
                                                                        current_block =
                                                                            6399955003693774358;
                                                                        continue;
                                                                    }
                                                                }
                                                            }
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '9' as i32
                                                        {
                                                            current_block = 8326674773821104478;
                                                        } else {
                                                            current_block = 14657434980226252352;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'F' as i32
                                                    {
                                                        current_block = 8326674773821104478;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '`' as i32
                                                    {
                                                        current_block = 14657434980226252352;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'f' as i32
                                                    {
                                                        current_block = 8326674773821104478;
                                                    } else {
                                                        current_block = 14657434980226252352;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= '7' as i32 {
                                                    (*s).cursor = (*s).cursor.offset(1);
                                                    yych = *(*s).cursor;
                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 14657434980226252352;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '9' as i32
                                                        {
                                                            current_block = 8326674773821104478;
                                                        } else {
                                                            current_block = 14657434980226252352;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'F' as i32
                                                    {
                                                        current_block = 8326674773821104478;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '`' as i32
                                                    {
                                                        current_block = 14657434980226252352;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'f' as i32
                                                    {
                                                        current_block = 8326674773821104478;
                                                    } else {
                                                        current_block = 14657434980226252352;
                                                    }
                                                } else {
                                                    current_block = 13002806141240837584;
                                                }
                                                match current_block {
                                                    14657434980226252352 => {}
                                                    13002806141240837584 => {}
                                                    _ => {
                                                        (*s).cursor = (*s).cursor.offset(1);
                                                        yych = *(*s).cursor;
                                                        if yych as ::core::ffi::c_int <= '@' as i32
                                                        {
                                                            if yych as ::core::ffi::c_int
                                                                <= '/' as i32
                                                            {
                                                                current_block =
                                                                    14657434980226252352;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '9' as i32
                                                            {
                                                                current_block = 2064593934961629628;
                                                            } else {
                                                                current_block =
                                                                    14657434980226252352;
                                                            }
                                                        } else if yych as ::core::ffi::c_int
                                                            <= 'F' as i32
                                                        {
                                                            current_block = 2064593934961629628;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '`' as i32
                                                        {
                                                            current_block = 14657434980226252352;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= 'f' as i32
                                                        {
                                                            current_block = 2064593934961629628;
                                                        } else {
                                                            current_block = 14657434980226252352;
                                                        }
                                                        match current_block {
                                                            14657434980226252352 => {}
                                                            _ => {
                                                                (*s).cursor = (*s).cursor.offset(1);
                                                                let mut utf16_0: ::core::ffi::c_int = php_json_ucs2_to_int(
                                                                    s,
                                                                    3 as ::core::ffi::c_int,
                                                                );
                                                                php_json_scanner_copy_string(
                                                                    s,
                                                                    5 as size_t,
                                                                );
                                                                let fresh5 = (*s).pstr;
                                                                (*s).pstr = (*s).pstr.offset(1);
                                                                *fresh5 = (0xc0
                                                                    as ::core::ffi::c_int
                                                                    | utf16_0
                                                                        >> 6 as ::core::ffi::c_int)
                                                                    as ::core::ffi::c_uchar
                                                                    as php_json_ctype;
                                                                let fresh6 = (*s).pstr;
                                                                (*s).pstr = (*s).pstr.offset(1);
                                                                *fresh6 = (0x80
                                                                    as ::core::ffi::c_int
                                                                    | utf16_0
                                                                        & 0x3f
                                                                            as ::core::ffi::c_int)
                                                                    as ::core::ffi::c_uchar
                                                                    as php_json_ctype;
                                                                (*s).str_start = (*s).cursor;
                                                                if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                                                                    current_block =
                                                                        15000928072803123368;
                                                                    continue;
                                                                } else {
                                                                    current_block =
                                                                        6399955003693774358;
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                            if yych as ::core::ffi::c_int <= '@' as i32 {
                                                current_block = 14657434980226252352;
                                            } else {
                                                current_block = 13002806141240837584;
                                            }
                                        } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                            current_block = 14657434980226252352;
                                        } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                            current_block = 13002806141240837584;
                                        } else {
                                            current_block = 14657434980226252352;
                                        }
                                    } else {
                                        current_block = 352072607080103409;
                                    }
                                } else if yych as ::core::ffi::c_int <= '@' as i32 {
                                    current_block = 14657434980226252352;
                                } else if yych as ::core::ffi::c_int <= 'C' as i32 {
                                    current_block = 352072607080103409;
                                } else {
                                    current_block = 15362305821912227648;
                                }
                            } else if yych as ::core::ffi::c_int <= 'c' as i32 {
                                if yych as ::core::ffi::c_int <= 'F' as i32 {
                                    current_block = 352072607080103409;
                                } else if yych as ::core::ffi::c_int >= 'a' as i32 {
                                    current_block = 352072607080103409;
                                } else {
                                    current_block = 14657434980226252352;
                                }
                            } else if yych as ::core::ffi::c_int <= 'd' as i32 {
                                current_block = 15362305821912227648;
                            } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                current_block = 352072607080103409;
                            } else {
                                current_block = 14657434980226252352;
                            }
                            match current_block {
                                14657434980226252352 => {}
                                _ => {
                                    match current_block {
                                        15362305821912227648 => {
                                            (*s).cursor = (*s).cursor.offset(1);
                                            yych = *(*s).cursor;
                                            if yych as ::core::ffi::c_int <= '@' as i32 {
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 14657434980226252352;
                                                } else if yych as ::core::ffi::c_int <= '7' as i32 {
                                                    current_block = 13002806141240837584;
                                                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    current_block = 2565159456580232604;
                                                } else {
                                                    current_block = 14657434980226252352;
                                                }
                                            } else if yych as ::core::ffi::c_int <= 'B' as i32 {
                                                current_block = 2565159456580232604;
                                            } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                current_block = 14657434980226252352;
                                            } else if yych as ::core::ffi::c_int <= 'b' as i32 {
                                                current_block = 2565159456580232604;
                                            } else {
                                                current_block = 14657434980226252352;
                                            }
                                            match current_block {
                                                14657434980226252352 => {}
                                                13002806141240837584 => {}
                                                _ => {
                                                    (*s).cursor = (*s).cursor.offset(1);
                                                    yych = *(*s).cursor;
                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 14657434980226252352;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '9' as i32
                                                        {
                                                            current_block = 1778436843424281226;
                                                        } else {
                                                            current_block = 14657434980226252352;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'F' as i32
                                                    {
                                                        current_block = 1778436843424281226;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '`' as i32
                                                    {
                                                        current_block = 14657434980226252352;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'f' as i32
                                                    {
                                                        current_block = 1778436843424281226;
                                                    } else {
                                                        current_block = 14657434980226252352;
                                                    }
                                                    match current_block {
                                                        14657434980226252352 => {}
                                                        _ => {
                                                            (*s).cursor = (*s).cursor.offset(1);
                                                            yych = *(*s).cursor;
                                                            if yych as ::core::ffi::c_int
                                                                <= '@' as i32
                                                            {
                                                                if yych as ::core::ffi::c_int
                                                                    <= '/' as i32
                                                                {
                                                                    current_block =
                                                                        14657434980226252352;
                                                                } else if yych as ::core::ffi::c_int
                                                                    <= '9' as i32
                                                                {
                                                                    current_block =
                                                                        8616288482995803156;
                                                                } else {
                                                                    current_block =
                                                                        14657434980226252352;
                                                                }
                                                            } else if yych as ::core::ffi::c_int
                                                                <= 'F' as i32
                                                            {
                                                                current_block = 8616288482995803156;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '`' as i32
                                                            {
                                                                current_block =
                                                                    14657434980226252352;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= 'f' as i32
                                                            {
                                                                current_block = 8616288482995803156;
                                                            } else {
                                                                current_block =
                                                                    14657434980226252352;
                                                            }
                                                            match current_block {
                                                                14657434980226252352 => {}
                                                                _ => {
                                                                    (*s).cursor =
                                                                        (*s).cursor.offset(1);
                                                                    yych = *(*s).cursor;
                                                                    if yych as ::core::ffi::c_int
                                                                        != '\\' as i32
                                                                    {
                                                                        current_block =
                                                                            14657434980226252352;
                                                                    } else {
                                                                        (*s).cursor =
                                                                            (*s).cursor.offset(1);
                                                                        yych = *(*s).cursor;
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            != 'u' as i32
                                                                        {
                                                                            current_block = 14657434980226252352;
                                                                        } else {
                                                                            (*s).cursor = (*s)
                                                                                .cursor
                                                                                .offset(1);
                                                                            yych = *(*s).cursor;
                                                                            if yych as ::core::ffi::c_int == 'D' as i32 {
                                                                                current_block = 16675781839122687813;
                                                                            } else if yych as ::core::ffi::c_int != 'd' as i32 {
                                                                                current_block = 14657434980226252352;
                                                                            } else {
                                                                                current_block = 16675781839122687813;
                                                                            }
                                                                            match current_block {
                                                                                14657434980226252352 => {}
                                                                                _ => {
                                                                                    (*s).cursor = (*s).cursor.offset(1);
                                                                                    yych = *(*s).cursor;
                                                                                    if yych as ::core::ffi::c_int <= 'B' as i32 {
                                                                                        current_block = 14657434980226252352;
                                                                                    } else {
                                                                                        if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                                                            current_block = 8826666040095256439;
                                                                                        } else if yych as ::core::ffi::c_int <= 'b' as i32 {
                                                                                            current_block = 14657434980226252352;
                                                                                        } else if yych as ::core::ffi::c_int >= 'g' as i32 {
                                                                                            current_block = 14657434980226252352;
                                                                                        } else {
                                                                                            current_block = 8826666040095256439;
                                                                                        }
                                                                                        match current_block {
                                                                                            14657434980226252352 => {}
                                                                                            _ => {
                                                                                                (*s).cursor = (*s).cursor.offset(1);
                                                                                                yych = *(*s).cursor;
                                                                                                if yych as ::core::ffi::c_int <= '@' as i32 {
                                                                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                        current_block = 14657434980226252352;
                                                                                                    } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                                                                                        current_block = 14657434980226252352;
                                                                                                    } else {
                                                                                                        current_block = 8216380069527046429;
                                                                                                    }
                                                                                                } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                                                                    current_block = 8216380069527046429;
                                                                                                } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                                                                    current_block = 14657434980226252352;
                                                                                                } else if yych as ::core::ffi::c_int >= 'g' as i32 {
                                                                                                    current_block = 14657434980226252352;
                                                                                                } else {
                                                                                                    current_block = 8216380069527046429;
                                                                                                }
                                                                                                match current_block {
                                                                                                    14657434980226252352 => {}
                                                                                                    _ => {
                                                                                                        (*s).cursor = (*s).cursor.offset(1);
                                                                                                        yych = *(*s).cursor;
                                                                                                        if yych as ::core::ffi::c_int <= '@' as i32 {
                                                                                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                                current_block = 14657434980226252352;
                                                                                                            } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                                                                                                current_block = 14657434980226252352;
                                                                                                            } else {
                                                                                                                current_block = 170175080340792441;
                                                                                                            }
                                                                                                        } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                                                                            current_block = 170175080340792441;
                                                                                                        } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                                                                            current_block = 14657434980226252352;
                                                                                                        } else if yych as ::core::ffi::c_int >= 'g' as i32 {
                                                                                                            current_block = 14657434980226252352;
                                                                                                        } else {
                                                                                                            current_block = 170175080340792441;
                                                                                                        }
                                                                                                        match current_block {
                                                                                                            14657434980226252352 => {}
                                                                                                            _ => {
                                                                                                                (*s).cursor = (*s).cursor.offset(1);
                                                                                                                let mut utf32: ::core::ffi::c_int = 0;
                                                                                                                let mut utf16_hi: ::core::ffi::c_int = 0;
                                                                                                                let mut utf16_lo: ::core::ffi::c_int = 0;
                                                                                                                utf16_hi = php_json_ucs2_to_int(s, 4 as ::core::ffi::c_int);
                                                                                                                utf16_lo = php_json_ucs2_to_int_ex(
                                                                                                                    s,
                                                                                                                    4 as ::core::ffi::c_int,
                                                                                                                    7 as ::core::ffi::c_int,
                                                                                                                );
                                                                                                                utf32 = ((utf16_lo & 0x3ff as ::core::ffi::c_int)
                                                                                                                    << 10 as ::core::ffi::c_int)
                                                                                                                    + (utf16_hi & 0x3ff as ::core::ffi::c_int)
                                                                                                                    + 0x10000 as ::core::ffi::c_int;
                                                                                                                php_json_scanner_copy_string(s, 11 as size_t);
                                                                                                                let fresh10 = (*s).pstr;
                                                                                                                (*s).pstr = (*s).pstr.offset(1);
                                                                                                                *fresh10 = (0xf0 as ::core::ffi::c_int
                                                                                                                    | utf32 >> 18 as ::core::ffi::c_int) as ::core::ffi::c_uchar
                                                                                                                    as php_json_ctype;
                                                                                                                let fresh11 = (*s).pstr;
                                                                                                                (*s).pstr = (*s).pstr.offset(1);
                                                                                                                *fresh11 = (0x80 as ::core::ffi::c_int
                                                                                                                    | utf32 >> 12 as ::core::ffi::c_int
                                                                                                                        & 0x3f as ::core::ffi::c_int) as ::core::ffi::c_uchar
                                                                                                                    as php_json_ctype;
                                                                                                                let fresh12 = (*s).pstr;
                                                                                                                (*s).pstr = (*s).pstr.offset(1);
                                                                                                                *fresh12 = (0x80 as ::core::ffi::c_int
                                                                                                                    | utf32 >> 6 as ::core::ffi::c_int
                                                                                                                        & 0x3f as ::core::ffi::c_int) as ::core::ffi::c_uchar
                                                                                                                    as php_json_ctype;
                                                                                                                let fresh13 = (*s).pstr;
                                                                                                                (*s).pstr = (*s).pstr.offset(1);
                                                                                                                *fresh13 = (0x80 as ::core::ffi::c_int
                                                                                                                    | utf32 & 0x3f as ::core::ffi::c_int)
                                                                                                                    as ::core::ffi::c_uchar as php_json_ctype;
                                                                                                                (*s).str_start = (*s).cursor;
                                                                                                                if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                                                                                                                    current_block = 15000928072803123368;
                                                                                                                    continue;
                                                                                                                } else {
                                                                                                                    current_block = 6399955003693774358;
                                                                                                                    continue;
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
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        352072607080103409 => {
                                            (*s).cursor = (*s).cursor.offset(1);
                                            yych = *(*s).cursor;
                                            if yych as ::core::ffi::c_int <= '@' as i32 {
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 14657434980226252352;
                                                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    current_block = 13002806141240837584;
                                                } else {
                                                    current_block = 14657434980226252352;
                                                }
                                            } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                current_block = 13002806141240837584;
                                            } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                current_block = 14657434980226252352;
                                            } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                                current_block = 13002806141240837584;
                                            } else {
                                                current_block = 14657434980226252352;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block {
                                        14657434980226252352 => {}
                                        _ => {
                                            (*s).cursor = (*s).cursor.offset(1);
                                            yych = *(*s).cursor;
                                            if yych as ::core::ffi::c_int <= '@' as i32 {
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 14657434980226252352;
                                                } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                    current_block = 3854366508375978916;
                                                } else {
                                                    current_block = 14657434980226252352;
                                                }
                                            } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                current_block = 3854366508375978916;
                                            } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                current_block = 14657434980226252352;
                                            } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                                current_block = 3854366508375978916;
                                            } else {
                                                current_block = 14657434980226252352;
                                            }
                                            match current_block {
                                                14657434980226252352 => {}
                                                _ => {
                                                    (*s).cursor = (*s).cursor.offset(1);
                                                    yych = *(*s).cursor;
                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 14657434980226252352;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '9' as i32
                                                        {
                                                            current_block = 12207088082825016566;
                                                        } else {
                                                            current_block = 14657434980226252352;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'F' as i32
                                                    {
                                                        current_block = 12207088082825016566;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '`' as i32
                                                    {
                                                        current_block = 14657434980226252352;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'f' as i32
                                                    {
                                                        current_block = 12207088082825016566;
                                                    } else {
                                                        current_block = 14657434980226252352;
                                                    }
                                                    match current_block {
                                                        14657434980226252352 => {}
                                                        _ => {
                                                            (*s).cursor = (*s).cursor.offset(1);
                                                            let mut utf16_1: ::core::ffi::c_int =
                                                                php_json_ucs2_to_int(
                                                                    s,
                                                                    4 as ::core::ffi::c_int,
                                                                );
                                                            php_json_scanner_copy_string(
                                                                s,
                                                                5 as size_t,
                                                            );
                                                            let fresh7 = (*s).pstr;
                                                            (*s).pstr = (*s).pstr.offset(1);
                                                            *fresh7 = (0xe0 as ::core::ffi::c_int
                                                                | utf16_1
                                                                    >> 12 as ::core::ffi::c_int)
                                                                as ::core::ffi::c_uchar
                                                                as php_json_ctype;
                                                            let fresh8 = (*s).pstr;
                                                            (*s).pstr = (*s).pstr.offset(1);
                                                            *fresh8 = (0x80 as ::core::ffi::c_int
                                                                | utf16_1
                                                                    >> 6 as ::core::ffi::c_int
                                                                    & 0x3f as ::core::ffi::c_int)
                                                                as ::core::ffi::c_uchar
                                                                as php_json_ctype;
                                                            let fresh9 = (*s).pstr;
                                                            (*s).pstr = (*s).pstr.offset(1);
                                                            *fresh9 = (0x80 as ::core::ffi::c_int
                                                                | utf16_1
                                                                    & 0x3f as ::core::ffi::c_int)
                                                                as ::core::ffi::c_uchar
                                                                as php_json_ctype;
                                                            (*s).str_start = (*s).cursor;
                                                            if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                                                                current_block =
                                                                    15000928072803123368;
                                                                continue;
                                                            } else {
                                                                current_block = 6399955003693774358;
                                                                continue;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            current_block = 15826704491191897766;
                        }
                    } else if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                        current_block = 12225134572927595233;
                    } else if yych as ::core::ffi::c_int <= 0xc1 as ::core::ffi::c_int {
                        current_block = 12780218351131250527;
                    } else {
                        (*s).cursor = (*s).cursor.offset(1);
                        yych = *(*s).cursor;
                        if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                            current_block = 5797965191200279867;
                        } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                            current_block = 12225134572927595233;
                        } else {
                            current_block = 5797965191200279867;
                        }
                    }
                } else {
                    if yych as ::core::ffi::c_int <= 0xef as ::core::ffi::c_int {
                        if yych as ::core::ffi::c_int <= 0xe0 as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int {
                                current_block = 5797965191200279867;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 17310056662341299301;
                            } else {
                                current_block = 5797965191200279867;
                            }
                        } else if yych as ::core::ffi::c_int == 0xed as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 5797965191200279867;
                            } else if yych as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int {
                                current_block = 17310056662341299301;
                            } else {
                                current_block = 5797965191200279867;
                            }
                        } else {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 5797965191200279867;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 17310056662341299301;
                            } else {
                                current_block = 5797965191200279867;
                            }
                        }
                    } else {
                        if yych as ::core::ffi::c_int <= 0xf0 as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x8f as ::core::ffi::c_int {
                                current_block = 5797965191200279867;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 7188856504890785071;
                            } else {
                                current_block = 5797965191200279867;
                            }
                        } else if yych as ::core::ffi::c_int <= 0xf3 as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 5797965191200279867;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 7188856504890785071;
                            } else {
                                current_block = 5797965191200279867;
                            }
                        } else if yych as ::core::ffi::c_int <= 0xf4 as ::core::ffi::c_int {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            (*s).cursor = (*s).cursor.offset(1);
                            (*s).marker = (*s).cursor;
                            yych = *(*s).marker;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 5797965191200279867;
                            } else if yych as ::core::ffi::c_int <= 0x8f as ::core::ffi::c_int {
                                current_block = 7188856504890785071;
                            } else {
                                current_block = 5797965191200279867;
                            }
                        } else {
                            current_block = 12780218351131250527;
                        }
                        match current_block {
                            12780218351131250527 => {}
                            5797965191200279867 => {}
                            _ => {
                                (*s).cursor = (*s).cursor.offset(1);
                                yych = *(*s).cursor;
                                if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                    current_block = 14657434980226252352;
                                } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                    current_block = 17310056662341299301;
                                } else {
                                    current_block = 14657434980226252352;
                                }
                            }
                        }
                    }
                    match current_block {
                        14657434980226252352 => {}
                        12780218351131250527 => {}
                        5797965191200279867 => {}
                        _ => {
                            (*s).cursor = (*s).cursor.offset(1);
                            yych = *(*s).cursor;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 14657434980226252352;
                            } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                                current_block = 12225134572927595233;
                            } else {
                                current_block = 14657434980226252352;
                            }
                        }
                    }
                }
                match current_block {
                    14657434980226252352 => {
                        (*s).cursor = (*s).marker;
                        if yyaccept == 0 as ::core::ffi::c_uint {
                            current_block = 15826704491191897766;
                        } else {
                            current_block = 5797965191200279867;
                        }
                    }
                    12225134572927595233 => {
                        (*s).cursor = (*s).cursor.offset(1);
                        current_block = 15000928072803123368;
                        continue;
                    }
                    12780218351131250527 => {
                        (*s).cursor = (*s).cursor.offset(1);
                        current_block = 5797965191200279867;
                    }
                    _ => {}
                }
                match current_block {
                    5797965191200279867 => {
                        if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                            php_json_scanner_copy_string(s, 0 as size_t);
                            if php_zend_type_core::flags_any_set((*s).options, PHP_JSON_INVALID_UTF8_SUBSTITUTE) {
                                let fresh1 = (*s).pstr;
                                (*s).pstr = (*s).pstr.offset(1);
                                *fresh1 = (0xe0 as ::core::ffi::c_int
                                    | 0xfffd as ::core::ffi::c_int >> 12 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as php_json_ctype;
                                let fresh2 = (*s).pstr;
                                (*s).pstr = (*s).pstr.offset(1);
                                *fresh2 = (0x80 as ::core::ffi::c_int
                                    | 0xfffd as ::core::ffi::c_int >> 6 as ::core::ffi::c_int
                                        & 0x3f as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as php_json_ctype;
                                let fresh3 = (*s).pstr;
                                (*s).pstr = (*s).pstr.offset(1);
                                *fresh3 = (0x80 as ::core::ffi::c_int
                                    | 0xfffd as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                                    as ::core::ffi::c_uchar
                                    as php_json_ctype;
                            }
                            (*s).str_start = (*s).cursor;
                        }
                        current_block = 15000928072803123368;
                    }
                    _ => {
                        let mut esc: ::core::ffi::c_uchar = 0;
                        php_json_scanner_copy_string(s, 0 as size_t);
                        match *(*s).cursor as ::core::ffi::c_int {
                            98 => {
                                esc = '\u{8}' as i32 as ::core::ffi::c_uchar;
                            }
                            102 => {
                                esc = '\u{c}' as i32 as ::core::ffi::c_uchar;
                            }
                            110 => {
                                esc = '\n' as i32 as ::core::ffi::c_uchar;
                            }
                            114 => {
                                esc = '\r' as i32 as ::core::ffi::c_uchar;
                            }
                            116 => {
                                esc = '\t' as i32 as ::core::ffi::c_uchar;
                            }
                            92 | 47 | 34 => {
                                esc = *(*s).cursor as ::core::ffi::c_uchar;
                            }
                            _ => {
                                (*s).errcode = PHP_JSON_ERROR_SYNTAX;
                                return PHP_JSON_T_ERROR as ::core::ffi::c_int;
                            }
                        }
                        let fresh0 = (*s).pstr;
                        (*s).pstr = (*s).pstr.offset(1);
                        *fresh0 = esc as php_json_ctype;
                        (*s).cursor = (*s).cursor.offset(1);
                        (*s).str_start = (*s).cursor;
                        if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                            current_block = 15000928072803123368;
                        } else {
                            current_block = 6399955003693774358;
                        }
                    }
                }
            }
            _ => {
                yych = *(*s).cursor;
                if yych as ::core::ffi::c_int == '"' as i32 {
                    (*s).cursor = (*s).cursor.offset(1);
                    (*s).state = yycJS as ::core::ffi::c_int;
                    php_json_scanner_copy_string(s, 0 as size_t);
                    return PHP_JSON_T_STRING as ::core::ffi::c_int;
                } else if yych as ::core::ffi::c_int == '\\' as i32 {
                    (*s).cursor = (*s).cursor.offset(1);
                    (*s).marker = (*s).cursor;
                    yych = *(*s).marker;
                    if yych as ::core::ffi::c_int == 'u' as i32 {
                        (*s).cursor = (*s).cursor.offset(1);
                        yych = *(*s).cursor;
                        if yych as ::core::ffi::c_int <= 'D' as i32 {
                            if yych as ::core::ffi::c_int <= '9' as i32 {
                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                    current_block = 11672007609878244754;
                                } else if yych as ::core::ffi::c_int <= '0' as i32 {
                                    (*s).cursor = (*s).cursor.offset(1);
                                    yych = *(*s).cursor;
                                    if yych as ::core::ffi::c_int <= '9' as i32 {
                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                            current_block = 11672007609878244754;
                                        } else {
                                            if yych as ::core::ffi::c_int <= '0' as i32 {
                                                (*s).cursor = (*s).cursor.offset(1);
                                                yych = *(*s).cursor;
                                                if yych as ::core::ffi::c_int <= '@' as i32 {
                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                        current_block = 11672007609878244754;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '7' as i32
                                                    {
                                                        (*s).cursor = (*s).cursor.offset(1);
                                                        yych = *(*s).cursor;
                                                        if yych as ::core::ffi::c_int <= '@' as i32
                                                        {
                                                            if yych as ::core::ffi::c_int
                                                                <= '/' as i32
                                                            {
                                                                current_block =
                                                                    11672007609878244754;
                                                            } else if yych as ::core::ffi::c_int
                                                                <= '9' as i32
                                                            {
                                                                current_block =
                                                                    15749660006667060344;
                                                            } else {
                                                                current_block =
                                                                    11672007609878244754;
                                                            }
                                                        } else if yych as ::core::ffi::c_int
                                                            <= 'F' as i32
                                                        {
                                                            current_block = 15749660006667060344;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '`' as i32
                                                        {
                                                            current_block = 11672007609878244754;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= 'f' as i32
                                                        {
                                                            current_block = 15749660006667060344;
                                                        } else {
                                                            current_block = 11672007609878244754;
                                                        }
                                                        match current_block {
                                                            11672007609878244754 => {}
                                                            _ => {
                                                                (*s).cursor = (*s).cursor.offset(1);
                                                                let mut utf16_2: ::core::ffi::c_int = php_json_ucs2_to_int(
                                                                    s,
                                                                    2 as ::core::ffi::c_int,
                                                                );
                                                                php_json_scanner_copy_string(
                                                                    s,
                                                                    5 as size_t,
                                                                );
                                                                let fresh15 = (*s).pstr;
                                                                (*s).pstr = (*s).pstr.offset(1);
                                                                *fresh15 = utf16_2
                                                                    as ::core::ffi::c_uchar
                                                                    as php_json_ctype;
                                                                (*s).str_start = (*s).cursor;
                                                                if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                                                                    current_block =
                                                                        15000928072803123368;
                                                                    continue;
                                                                } else {
                                                                    current_block =
                                                                        6399955003693774358;
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '9' as i32
                                                    {
                                                        current_block = 1190573249027853484;
                                                    } else {
                                                        current_block = 11672007609878244754;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                    current_block = 1190573249027853484;
                                                } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                    current_block = 11672007609878244754;
                                                } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                                    current_block = 1190573249027853484;
                                                } else {
                                                    current_block = 11672007609878244754;
                                                }
                                            } else if yych as ::core::ffi::c_int <= '7' as i32 {
                                                (*s).cursor = (*s).cursor.offset(1);
                                                yych = *(*s).cursor;
                                                if yych as ::core::ffi::c_int <= '@' as i32 {
                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                        current_block = 11672007609878244754;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '9' as i32
                                                    {
                                                        current_block = 1190573249027853484;
                                                    } else {
                                                        current_block = 11672007609878244754;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                    current_block = 1190573249027853484;
                                                } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                    current_block = 11672007609878244754;
                                                } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                                    current_block = 1190573249027853484;
                                                } else {
                                                    current_block = 11672007609878244754;
                                                }
                                            } else {
                                                current_block = 17537404098805020007;
                                            }
                                            match current_block {
                                                11672007609878244754 => {}
                                                17537404098805020007 => {}
                                                _ => {
                                                    (*s).cursor = (*s).cursor.offset(1);
                                                    yych = *(*s).cursor;
                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                        if yych as ::core::ffi::c_int <= '/' as i32
                                                        {
                                                            current_block = 11672007609878244754;
                                                        } else if yych as ::core::ffi::c_int
                                                            <= '9' as i32
                                                        {
                                                            current_block = 3339041847536349333;
                                                        } else {
                                                            current_block = 11672007609878244754;
                                                        }
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'F' as i32
                                                    {
                                                        current_block = 3339041847536349333;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '`' as i32
                                                    {
                                                        current_block = 11672007609878244754;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= 'f' as i32
                                                    {
                                                        current_block = 3339041847536349333;
                                                    } else {
                                                        current_block = 11672007609878244754;
                                                    }
                                                    match current_block {
                                                        11672007609878244754 => {}
                                                        _ => {
                                                            (*s).cursor = (*s).cursor.offset(1);
                                                            let mut utf16_3: ::core::ffi::c_int =
                                                                php_json_ucs2_to_int(
                                                                    s,
                                                                    3 as ::core::ffi::c_int,
                                                                );
                                                            php_json_scanner_copy_string(
                                                                s,
                                                                5 as size_t,
                                                            );
                                                            let fresh16 = (*s).pstr;
                                                            (*s).pstr = (*s).pstr.offset(1);
                                                            *fresh16 = (0xc0 as ::core::ffi::c_int
                                                                | utf16_3
                                                                    >> 6 as ::core::ffi::c_int)
                                                                as ::core::ffi::c_uchar
                                                                as php_json_ctype;
                                                            let fresh17 = (*s).pstr;
                                                            (*s).pstr = (*s).pstr.offset(1);
                                                            *fresh17 = (0x80 as ::core::ffi::c_int
                                                                | utf16_3
                                                                    & 0x3f as ::core::ffi::c_int)
                                                                as ::core::ffi::c_uchar
                                                                as php_json_ctype;
                                                            (*s).str_start = (*s).cursor;
                                                            if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                                                                current_block =
                                                                    15000928072803123368;
                                                                continue;
                                                            } else {
                                                                current_block = 6399955003693774358;
                                                                continue;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                        if yych as ::core::ffi::c_int <= '@' as i32 {
                                            current_block = 11672007609878244754;
                                        } else {
                                            current_block = 17537404098805020007;
                                        }
                                    } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                        current_block = 11672007609878244754;
                                    } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                        current_block = 17537404098805020007;
                                    } else {
                                        current_block = 11672007609878244754;
                                    }
                                } else {
                                    current_block = 1641182717604323027;
                                }
                            } else if yych as ::core::ffi::c_int <= '@' as i32 {
                                current_block = 11672007609878244754;
                            } else if yych as ::core::ffi::c_int <= 'C' as i32 {
                                current_block = 1641182717604323027;
                            } else {
                                current_block = 3664703469072196514;
                            }
                        } else if yych as ::core::ffi::c_int <= 'c' as i32 {
                            if yych as ::core::ffi::c_int <= 'F' as i32 {
                                current_block = 1641182717604323027;
                            } else if yych as ::core::ffi::c_int >= 'a' as i32 {
                                current_block = 1641182717604323027;
                            } else {
                                current_block = 11672007609878244754;
                            }
                        } else if yych as ::core::ffi::c_int <= 'd' as i32 {
                            current_block = 3664703469072196514;
                        } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                            current_block = 1641182717604323027;
                        } else {
                            current_block = 11672007609878244754;
                        }
                        match current_block {
                            3664703469072196514 => {
                                (*s).cursor = (*s).cursor.offset(1);
                                yych = *(*s).cursor;
                                if yych as ::core::ffi::c_int <= '@' as i32 {
                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                        current_block = 11672007609878244754;
                                    } else if yych as ::core::ffi::c_int <= '7' as i32 {
                                        current_block = 17537404098805020007;
                                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                        current_block = 3790093333289822725;
                                    } else {
                                        current_block = 11672007609878244754;
                                    }
                                } else if yych as ::core::ffi::c_int <= 'B' as i32 {
                                    current_block = 3790093333289822725;
                                } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                    current_block = 11672007609878244754;
                                } else if yych as ::core::ffi::c_int <= 'b' as i32 {
                                    current_block = 3790093333289822725;
                                } else {
                                    current_block = 11672007609878244754;
                                }
                                match current_block {
                                    11672007609878244754 => {}
                                    17537404098805020007 => {}
                                    _ => {
                                        (*s).cursor = (*s).cursor.offset(1);
                                        yych = *(*s).cursor;
                                        if yych as ::core::ffi::c_int <= '@' as i32 {
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                current_block = 11672007609878244754;
                                            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                current_block = 4574514716148470961;
                                            } else {
                                                current_block = 11672007609878244754;
                                            }
                                        } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                            current_block = 4574514716148470961;
                                        } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                            current_block = 11672007609878244754;
                                        } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                            current_block = 4574514716148470961;
                                        } else {
                                            current_block = 11672007609878244754;
                                        }
                                        match current_block {
                                            11672007609878244754 => {}
                                            _ => {
                                                (*s).cursor = (*s).cursor.offset(1);
                                                yych = *(*s).cursor;
                                                if yych as ::core::ffi::c_int <= '@' as i32 {
                                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                                        current_block = 11672007609878244754;
                                                    } else if yych as ::core::ffi::c_int
                                                        <= '9' as i32
                                                    {
                                                        current_block = 2839392546405298521;
                                                    } else {
                                                        current_block = 11672007609878244754;
                                                    }
                                                } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                    current_block = 2839392546405298521;
                                                } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                    current_block = 11672007609878244754;
                                                } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                                    current_block = 2839392546405298521;
                                                } else {
                                                    current_block = 11672007609878244754;
                                                }
                                                match current_block {
                                                    11672007609878244754 => {}
                                                    _ => {
                                                        (*s).cursor = (*s).cursor.offset(1);
                                                        yych = *(*s).cursor;
                                                        if yych as ::core::ffi::c_int != '\\' as i32
                                                        {
                                                            current_block = 11672007609878244754;
                                                        } else {
                                                            (*s).cursor = (*s).cursor.offset(1);
                                                            yych = *(*s).cursor;
                                                            if yych as ::core::ffi::c_int
                                                                != 'u' as i32
                                                            {
                                                                current_block =
                                                                    11672007609878244754;
                                                            } else {
                                                                (*s).cursor = (*s).cursor.offset(1);
                                                                yych = *(*s).cursor;
                                                                if yych as ::core::ffi::c_int
                                                                    == 'D' as i32
                                                                {
                                                                    current_block =
                                                                        15158318784583277349;
                                                                } else if yych as ::core::ffi::c_int
                                                                    != 'd' as i32
                                                                {
                                                                    current_block =
                                                                        11672007609878244754;
                                                                } else {
                                                                    current_block =
                                                                        15158318784583277349;
                                                                }
                                                                match current_block {
                                                                    11672007609878244754 => {}
                                                                    _ => {
                                                                        (*s).cursor =
                                                                            (*s).cursor.offset(1);
                                                                        yych = *(*s).cursor;
                                                                        if yych
                                                                            as ::core::ffi::c_int
                                                                            <= 'B' as i32
                                                                        {
                                                                            current_block = 11672007609878244754;
                                                                        } else {
                                                                            if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                                                current_block = 2242358790488832846;
                                                                            } else if yych as ::core::ffi::c_int <= 'b' as i32 {
                                                                                current_block = 11672007609878244754;
                                                                            } else if yych as ::core::ffi::c_int >= 'g' as i32 {
                                                                                current_block = 11672007609878244754;
                                                                            } else {
                                                                                current_block = 2242358790488832846;
                                                                            }
                                                                            match current_block {
                                                                                11672007609878244754 => {}
                                                                                _ => {
                                                                                    (*s).cursor = (*s).cursor.offset(1);
                                                                                    yych = *(*s).cursor;
                                                                                    if yych as ::core::ffi::c_int <= '@' as i32 {
                                                                                        if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                            current_block = 11672007609878244754;
                                                                                        } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                                                                            current_block = 11672007609878244754;
                                                                                        } else {
                                                                                            current_block = 18296747847117955817;
                                                                                        }
                                                                                    } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                                                        current_block = 18296747847117955817;
                                                                                    } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                                                        current_block = 11672007609878244754;
                                                                                    } else if yych as ::core::ffi::c_int >= 'g' as i32 {
                                                                                        current_block = 11672007609878244754;
                                                                                    } else {
                                                                                        current_block = 18296747847117955817;
                                                                                    }
                                                                                    match current_block {
                                                                                        11672007609878244754 => {}
                                                                                        _ => {
                                                                                            (*s).cursor = (*s).cursor.offset(1);
                                                                                            yych = *(*s).cursor;
                                                                                            if yych as ::core::ffi::c_int <= '@' as i32 {
                                                                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                                                                    current_block = 11672007609878244754;
                                                                                                } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                                                                                    current_block = 11672007609878244754;
                                                                                                } else {
                                                                                                    current_block = 11547634879476491126;
                                                                                                }
                                                                                            } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                                                                                current_block = 11547634879476491126;
                                                                                            } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                                                                                current_block = 11672007609878244754;
                                                                                            } else if yych as ::core::ffi::c_int >= 'g' as i32 {
                                                                                                current_block = 11672007609878244754;
                                                                                            } else {
                                                                                                current_block = 11547634879476491126;
                                                                                            }
                                                                                            match current_block {
                                                                                                11672007609878244754 => {}
                                                                                                _ => {
                                                                                                    (*s).cursor = (*s).cursor.offset(1);
                                                                                                    let mut utf32_0: ::core::ffi::c_int = 0;
                                                                                                    let mut utf16_hi_0: ::core::ffi::c_int = 0;
                                                                                                    let mut utf16_lo_0: ::core::ffi::c_int = 0;
                                                                                                    utf16_hi_0 = php_json_ucs2_to_int(
                                                                                                        s,
                                                                                                        4 as ::core::ffi::c_int,
                                                                                                    );
                                                                                                    utf16_lo_0 = php_json_ucs2_to_int_ex(
                                                                                                        s,
                                                                                                        4 as ::core::ffi::c_int,
                                                                                                        7 as ::core::ffi::c_int,
                                                                                                    );
                                                                                                    utf32_0 = ((utf16_lo_0 & 0x3ff as ::core::ffi::c_int)
                                                                                                        << 10 as ::core::ffi::c_int)
                                                                                                        + (utf16_hi_0 & 0x3ff as ::core::ffi::c_int)
                                                                                                        + 0x10000 as ::core::ffi::c_int;
                                                                                                    php_json_scanner_copy_string(s, 11 as size_t);
                                                                                                    let fresh21 = (*s).pstr;
                                                                                                    (*s).pstr = (*s).pstr.offset(1);
                                                                                                    *fresh21 = (0xf0 as ::core::ffi::c_int
                                                                                                        | utf32_0 >> 18 as ::core::ffi::c_int)
                                                                                                        as ::core::ffi::c_uchar as php_json_ctype;
                                                                                                    let fresh22 = (*s).pstr;
                                                                                                    (*s).pstr = (*s).pstr.offset(1);
                                                                                                    *fresh22 = (0x80 as ::core::ffi::c_int
                                                                                                        | utf32_0 >> 12 as ::core::ffi::c_int
                                                                                                            & 0x3f as ::core::ffi::c_int) as ::core::ffi::c_uchar
                                                                                                        as php_json_ctype;
                                                                                                    let fresh23 = (*s).pstr;
                                                                                                    (*s).pstr = (*s).pstr.offset(1);
                                                                                                    *fresh23 = (0x80 as ::core::ffi::c_int
                                                                                                        | utf32_0 >> 6 as ::core::ffi::c_int
                                                                                                            & 0x3f as ::core::ffi::c_int) as ::core::ffi::c_uchar
                                                                                                        as php_json_ctype;
                                                                                                    let fresh24 = (*s).pstr;
                                                                                                    (*s).pstr = (*s).pstr.offset(1);
                                                                                                    *fresh24 = (0x80 as ::core::ffi::c_int
                                                                                                        | utf32_0 & 0x3f as ::core::ffi::c_int)
                                                                                                        as ::core::ffi::c_uchar as php_json_ctype;
                                                                                                    (*s).str_start = (*s).cursor;
                                                                                                    if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                                                                                                        current_block = 15000928072803123368;
                                                                                                        continue;
                                                                                                    } else {
                                                                                                        current_block = 6399955003693774358;
                                                                                                        continue;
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
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            1641182717604323027 => {
                                (*s).cursor = (*s).cursor.offset(1);
                                yych = *(*s).cursor;
                                if yych as ::core::ffi::c_int <= '@' as i32 {
                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                        current_block = 11672007609878244754;
                                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                        current_block = 17537404098805020007;
                                    } else {
                                        current_block = 11672007609878244754;
                                    }
                                } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                    current_block = 17537404098805020007;
                                } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                    current_block = 11672007609878244754;
                                } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                    current_block = 17537404098805020007;
                                } else {
                                    current_block = 11672007609878244754;
                                }
                            }
                            _ => {}
                        }
                        match current_block {
                            17537404098805020007 => {
                                (*s).cursor = (*s).cursor.offset(1);
                                yych = *(*s).cursor;
                                if yych as ::core::ffi::c_int <= '@' as i32 {
                                    if yych as ::core::ffi::c_int <= '/' as i32 {
                                        current_block = 11672007609878244754;
                                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                        current_block = 5152381341668622605;
                                    } else {
                                        current_block = 11672007609878244754;
                                    }
                                } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                    current_block = 5152381341668622605;
                                } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                    current_block = 11672007609878244754;
                                } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                    current_block = 5152381341668622605;
                                } else {
                                    current_block = 11672007609878244754;
                                }
                                match current_block {
                                    11672007609878244754 => {}
                                    _ => {
                                        (*s).cursor = (*s).cursor.offset(1);
                                        yych = *(*s).cursor;
                                        if yych as ::core::ffi::c_int <= '@' as i32 {
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                current_block = 11672007609878244754;
                                            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                current_block = 10401906623289398090;
                                            } else {
                                                current_block = 11672007609878244754;
                                            }
                                        } else if yych as ::core::ffi::c_int <= 'F' as i32 {
                                            current_block = 10401906623289398090;
                                        } else if yych as ::core::ffi::c_int <= '`' as i32 {
                                            current_block = 11672007609878244754;
                                        } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                                            current_block = 10401906623289398090;
                                        } else {
                                            current_block = 11672007609878244754;
                                        }
                                        match current_block {
                                            11672007609878244754 => {}
                                            _ => {
                                                (*s).cursor = (*s).cursor.offset(1);
                                                let mut utf16_4: ::core::ffi::c_int =
                                                    php_json_ucs2_to_int(
                                                        s,
                                                        4 as ::core::ffi::c_int,
                                                    );
                                                php_json_scanner_copy_string(s, 5 as size_t);
                                                let fresh18 = (*s).pstr;
                                                (*s).pstr = (*s).pstr.offset(1);
                                                *fresh18 = (0xe0 as ::core::ffi::c_int
                                                    | utf16_4 >> 12 as ::core::ffi::c_int)
                                                    as ::core::ffi::c_uchar
                                                    as php_json_ctype;
                                                let fresh19 = (*s).pstr;
                                                (*s).pstr = (*s).pstr.offset(1);
                                                *fresh19 = (0x80 as ::core::ffi::c_int
                                                    | utf16_4 >> 6 as ::core::ffi::c_int
                                                        & 0x3f as ::core::ffi::c_int)
                                                    as ::core::ffi::c_uchar
                                                    as php_json_ctype;
                                                let fresh20 = (*s).pstr;
                                                (*s).pstr = (*s).pstr.offset(1);
                                                *fresh20 = (0x80 as ::core::ffi::c_int
                                                    | utf16_4 & 0x3f as ::core::ffi::c_int)
                                                    as ::core::ffi::c_uchar
                                                    as php_json_ctype;
                                                (*s).str_start = (*s).cursor;
                                                if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                                                    current_block = 15000928072803123368;
                                                    continue;
                                                } else {
                                                    current_block = 6399955003693774358;
                                                    continue;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                        (*s).cursor = (*s).marker;
                    }
                    let mut esc_0: ::core::ffi::c_uchar = 0;
                    php_json_scanner_copy_string(s, 0 as size_t);
                    match *(*s).cursor as ::core::ffi::c_int {
                        98 => {
                            esc_0 = '\u{8}' as i32 as ::core::ffi::c_uchar;
                        }
                        102 => {
                            esc_0 = '\u{c}' as i32 as ::core::ffi::c_uchar;
                        }
                        110 => {
                            esc_0 = '\n' as i32 as ::core::ffi::c_uchar;
                        }
                        114 => {
                            esc_0 = '\r' as i32 as ::core::ffi::c_uchar;
                        }
                        116 => {
                            esc_0 = '\t' as i32 as ::core::ffi::c_uchar;
                        }
                        92 | 47 | 34 => {
                            esc_0 = *(*s).cursor as ::core::ffi::c_uchar;
                        }
                        _ => {
                            (*s).errcode = PHP_JSON_ERROR_SYNTAX;
                            return PHP_JSON_T_ERROR as ::core::ffi::c_int;
                        }
                    }
                    let fresh14 = (*s).pstr;
                    (*s).pstr = (*s).pstr.offset(1);
                    *fresh14 = esc_0 as php_json_ctype;
                    (*s).cursor = (*s).cursor.offset(1);
                    (*s).str_start = (*s).cursor;
                    if php_zend_type_core::value_is_nonzero((*s).utf8_invalid) {
                        current_block = 15000928072803123368;
                    } else {
                        current_block = 6399955003693774358;
                    }
                } else {
                    (*s).cursor = (*s).cursor.offset(1);
                    current_block = 6399955003693774358;
                }
            }
        }
    }
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
