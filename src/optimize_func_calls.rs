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
    fn zend_get_call_op(
        init_op: *const zend_op,
        fbc: *mut zend_function,
        result_used: bool,
    ) -> uint8_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zend_optimizer_convert_to_free_op1(op_array: *mut zend_op_array, opline: *mut zend_op);
    fn zend_optimizer_add_literal(
        op_array: *mut zend_op_array,
        zv: *const zval,
    ) -> ::core::ffi::c_int;
    fn zend_optimizer_get_called_func(
        script: *mut zend_script,
        op_array: *mut zend_op_array,
        opline: *mut zend_op,
        is_prototype: *mut bool,
    ) -> *mut zend_function;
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
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_optimizer_ctx {
    pub arena: *mut zend_arena,
    pub script: *mut zend_script,
    pub constants: *mut HashTable,
    pub optimization_level: zend_long,
    pub debug_level: zend_long,
}
pub type zend_optimizer_ctx = _zend_optimizer_ctx;
pub type optimizer_call_info = _optimizer_call_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _optimizer_call_info {
    pub func: *mut zend_function,
    pub opline: *mut zend_op,
    pub last_check_func_arg_opline: *mut zend_op,
    pub is_prototype: bool,
    pub try_inline: bool,
    pub func_arg_num: uint32_t,
}
pub const _ZEND_TYPE_EXTRA_FLAGS_SHIFT: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_STATIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_TYPE_HINTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT_CLONE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_ACC_NODISCARD: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_SEND_BY_REF: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const ZEND_SEND_PREFER_REF: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
pub const _ZEND_SEND_MODE_SHIFT: ::core::ffi::c_int = _ZEND_TYPE_EXTRA_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_check_arg_send_type(
    mut zf: *const zend_function,
    mut arg_num: uint32_t,
    mut mask: uint32_t,
) -> bool {
    arg_num = arg_num.wrapping_sub(1);
    if (arg_num >= (*zf).common.num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if ((*zf).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int) as uint32_t
            == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return 0 as ::core::ffi::c_int != 0;
        }
        arg_num = (*zf).common.num_args;
    }
    return ((*(*zf).common.arg_info.offset(arg_num as isize))
        .type_0
        .type_mask
        >> 25 as ::core::ffi::c_int
        & 3 as uint32_t
        & mask
        != 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
}
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const ZEND_SEND_VAR_NO_REF_EX: ::core::ffi::c_int = 50;
pub const ZEND_INIT_FCALL_BY_NAME: ::core::ffi::c_int = 59;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60;
pub const ZEND_INIT_FCALL: ::core::ffi::c_int = 61;
pub const ZEND_RETURN: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const ZEND_SEND_VAL: ::core::ffi::c_int = 65;
pub const ZEND_SEND_VAR_EX: ::core::ffi::c_int = 66;
pub const ZEND_SEND_REF: ::core::ffi::c_int = 67;
pub const ZEND_NEW: ::core::ffi::c_int = 68;
pub const ZEND_INIT_NS_FCALL_BY_NAME: ::core::ffi::c_int = 69;
pub const ZEND_FETCH_FUNC_ARG: ::core::ffi::c_int = 92;
pub const ZEND_FETCH_DIM_FUNC_ARG: ::core::ffi::c_int = 93 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_FUNC_ARG: ::core::ffi::c_int = 94 as ::core::ffi::c_int;
pub const ZEND_CHECK_FUNC_ARG: ::core::ffi::c_int = 100;
pub const ZEND_SEND_VAR_NO_REF: ::core::ffi::c_int = 106 as ::core::ffi::c_int;
pub const ZEND_INIT_METHOD_CALL: ::core::ffi::c_int = 112;
pub const ZEND_INIT_STATIC_METHOD_CALL: ::core::ffi::c_int = 113;
pub const ZEND_SEND_VAL_EX: ::core::ffi::c_int = 116;
pub const ZEND_SEND_VAR: ::core::ffi::c_int = 117;
pub const ZEND_INIT_USER_CALL: ::core::ffi::c_int = 118;
pub const ZEND_SEND_ARRAY: ::core::ffi::c_int = 119;
pub const ZEND_SEND_USER: ::core::ffi::c_int = 120;
pub const ZEND_INIT_DYNAMIC_CALL: ::core::ffi::c_int = 128;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131;
pub const ZEND_SEND_UNPACK: ::core::ffi::c_int = 165;
pub const ZEND_FETCH_STATIC_PROP_R: ::core::ffi::c_int = 173 as ::core::ffi::c_int;
pub const ZEND_FETCH_STATIC_PROP_W: ::core::ffi::c_int = 174 as ::core::ffi::c_int;
pub const ZEND_FETCH_STATIC_PROP_FUNC_ARG: ::core::ffi::c_int = 177 as ::core::ffi::c_int;
pub const ZEND_SEND_FUNC_ARG: ::core::ffi::c_int = 185;
pub const ZEND_CALLABLE_CONVERT: ::core::ffi::c_int = 202;
pub const ZEND_INIT_PARENT_PROPERTY_HOOK_CALL: ::core::ffi::c_int = 209;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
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
    // (Same replacement as round 3's fixup-zend_alloc.py.)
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
#[inline(always)]
unsafe extern "C" fn zend_arena_checkpoint(mut arena: *mut zend_arena) -> *mut ::core::ffi::c_void {
    return (*arena).ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_release(
    mut arena_ptr: *mut *mut zend_arena,
    mut checkpoint: *mut ::core::ffi::c_void,
) {
    let mut arena: *mut zend_arena = *arena_ptr;
    while (checkpoint as *mut ::core::ffi::c_char > (*arena).end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || (checkpoint as *mut ::core::ffi::c_char <= arena as *mut ::core::ffi::c_char)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        *arena_ptr = arena;
    }
    (*arena).ptr = checkpoint as *mut ::core::ffi::c_char;
}
#[inline(always)]
unsafe extern "C" fn zend_vm_calc_used_stack(
    mut num_args: uint32_t,
    mut func: *mut zend_function,
) -> uint32_t {
    let mut used_stack: uint32_t = (ZEND_CALL_FRAME_SLOT as uint32_t)
        .wrapping_add(num_args)
        .wrapping_add((*func).common.T);
    if (crate::zend_type_core::value_is_not_one((*func).type_0 as ::core::ffi::c_int)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        used_stack = used_stack.wrapping_add(((*func).op_array.last_var as uint32_t).wrapping_sub(
            (if (*func).op_array.num_args < num_args {
                (*func).op_array.num_args
            } else {
                num_args
            }),
        ));
    }
    return (used_stack as usize).wrapping_mul(::core::mem::size_of::<zval>() as usize) as uint32_t;
}
pub const ZEND_OPTIMIZER_PASS_16: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
unsafe extern "C" fn zend_delete_call_instructions(
    mut op_array: *mut zend_op_array,
    mut opline: *mut zend_op,
) {
    let mut call: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        let mut current_block_23: u64;
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_INIT_FCALL_BY_NAME
            | ZEND_INIT_NS_FCALL_BY_NAME
            | ZEND_INIT_STATIC_METHOD_CALL
            | ZEND_INIT_METHOD_CALL
            | ZEND_INIT_FCALL
            | ZEND_INIT_PARENT_PROPERTY_HOOK_CALL => {
                if call == 0 as ::core::ffi::c_int {
                    (*opline).opcode = ZEND_NOP as uint8_t;
                    (*opline).op1_type = IS_UNUSED as uint8_t;
                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).result_type = IS_UNUSED as uint8_t;
                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    return;
                }
                current_block_23 = 8366597546141276253;
            }
            ZEND_NEW | ZEND_INIT_DYNAMIC_CALL | ZEND_INIT_USER_CALL => {
                current_block_23 = 8366597546141276253;
            }
            ZEND_DO_FCALL
            | ZEND_DO_ICALL
            | ZEND_DO_UCALL
            | ZEND_DO_FCALL_BY_NAME
            | ZEND_CALLABLE_CONVERT => {
                call += 1;
                current_block_23 = 13550086250199790493;
            }
            ZEND_SEND_VAL | ZEND_SEND_VAR => {
                if call == 0 as ::core::ffi::c_int {
                    zend_optimizer_convert_to_free_op1(op_array, opline as *mut zend_op);
                }
                current_block_23 = 13550086250199790493;
            }
            _ => {
                current_block_23 = 13550086250199790493;
            }
        }
        match current_block_23 {
            8366597546141276253 => {
                call -= 1;
            }
            _ => {}
        }
        opline = opline.offset(-1);
    }
}
unsafe extern "C" fn zend_try_inline_call(
    mut op_array: *mut zend_op_array,
    mut fcall: *mut zend_op,
    mut opline: *mut zend_op,
    mut func: *mut zend_function,
) {
    let no_discard: uint32_t = (if (*opline).result_type as ::core::ffi::c_int != IS_UNUSED {
        0 as ::core::ffi::c_int
    } else {
        ZEND_ACC_NODISCARD
    }) as uint32_t;
    if (*func).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        && (*func).op_array.fn_flags
            & ((ZEND_ACC_ABSTRACT | ZEND_ACC_HAS_TYPE_HINTS | ZEND_ACC_DEPRECATED) as uint32_t
                | no_discard)
            == 0
        && (*func).op_array.fn_flags
            & ((1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int) as uint32_t
            == 0
        && (*fcall).extended_value >= (*func).op_array.required_num_args
        && (*(*func)
            .op_array
            .opcodes
            .offset((*func).op_array.num_args as isize))
        .opcode as ::core::ffi::c_int
            == ZEND_RETURN
    {
        let mut ret_opline: *mut zend_op = (*func)
            .op_array
            .opcodes
            .offset((*func).op_array.num_args as isize);
        if (*ret_opline).op1_type as ::core::ffi::c_int == IS_CONST {
            let mut i: uint32_t = 0;
            let mut num_args: uint32_t = (*func).op_array.num_args;
            num_args = num_args.wrapping_add(
                (crate::zend_type_core::flags_any_set((*func).op_array.fn_flags, ZEND_ACC_VARIADIC as uint32_t))
                    as ::core::ffi::c_int as uint32_t,
            );
            if (*fcall).opcode as ::core::ffi::c_int == ZEND_INIT_STATIC_METHOD_CALL
                && crate::zend_type_core::flags_are_clear((*func).op_array.fn_flags, ZEND_ACC_STATIC as uint32_t)
            {
                return;
            }
            i = 0 as uint32_t;
            while i < num_args {
                if (*(*func).op_array.arg_info.offset(i as isize))
                    .type_0
                    .type_mask
                    >> _ZEND_SEND_MODE_SHIFT
                    & 3 as uint32_t
                    != 0
                {
                    return;
                }
                i = i.wrapping_add(1);
            }
            if (*fcall).extended_value < (*func).op_array.num_args {
                i = (*fcall).extended_value;
                loop {
                    if zval_get_type(
                        (if (*func).op_array.fn_flags
                            & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                            != 0
                        {
                            ((*func).op_array.opcodes.offset(i as isize) as *mut zend_op
                                as *mut ::core::ffi::c_char)
                                .offset(
                                    (*(*func).op_array.opcodes.offset(i as isize)).op2.constant
                                        as int32_t as isize,
                                ) as *mut zval
                        } else {
                            (*func).op_array.literals.offset(
                                (*(*func).op_array.opcodes.offset(i as isize)).op2.constant
                                    as isize,
                            )
                        }),
                    ) as ::core::ffi::c_int
                        == IS_CONSTANT_AST
                    {
                        return;
                    }
                    i = i.wrapping_add(1);
                    if !(i < (*func).op_array.num_args) {
                        break;
                    }
                }
            }
            if (*opline).result_type as ::core::ffi::c_int != IS_UNUSED {
                let mut zv: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut _z1: *mut zval = &raw mut zv;
                let mut _z2: *const zval = if (*func).op_array.fn_flags
                    & ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int) as uint32_t
                    != 0
                {
                    (ret_opline as *mut ::core::ffi::c_char)
                        .offset((*ret_opline).op1.constant as int32_t as isize)
                        as *mut zval
                } else {
                    (*func)
                        .op_array
                        .literals
                        .offset((*ret_opline).op1.constant as isize)
                };
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                (*opline).op1_type = IS_CONST as uint8_t;
                (*opline).op1.constant =
                    zend_optimizer_add_literal(op_array, &raw mut zv) as uint32_t;
                (*opline).op2_type = IS_UNUSED as uint8_t;
                (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
            } else {
                (*opline).opcode = ZEND_NOP as uint8_t;
                (*opline).op1_type = IS_UNUSED as uint8_t;
                (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                (*opline).op2_type = IS_UNUSED as uint8_t;
                (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                (*opline).result_type = IS_UNUSED as uint8_t;
                (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
            }
            zend_delete_call_instructions(
                op_array,
                opline.offset(-(1 as ::core::ffi::c_int as isize)),
            );
        }
    }
}
unsafe extern "C" fn has_known_send_mode(
    mut info: *const optimizer_call_info,
    mut arg_num: uint32_t,
) -> bool {
    if (*info).func.is_null() {
        return false_0 != 0;
    }
    return !(*info).is_prototype
        || arg_num <= (*(*info).func).common.num_args
        || crate::zend_type_core::flags_any_set((*(*info).func).common.fn_flags, ZEND_ACC_VARIADIC as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimize_func_calls(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut opline: *mut zend_op = (*op_array).opcodes as *mut zend_op;
    let mut end: *mut zend_op = opline.offset((*op_array).last as isize);
    let mut call: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut checkpoint: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut call_stack: *mut optimizer_call_info = ::core::ptr::null_mut::<optimizer_call_info>();
    if (*op_array).last < 2 as uint32_t {
        return;
    }
    checkpoint = zend_arena_checkpoint((*ctx).arena);
    call_stack = zend_arena_calloc(
        &raw mut (*ctx).arena,
        (*op_array).last.wrapping_div(2 as uint32_t) as size_t,
        ::core::mem::size_of::<optimizer_call_info>() as size_t,
    ) as *mut optimizer_call_info;
    while opline < end {
        let mut current_block_124: u64;
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_INIT_FCALL_BY_NAME
            | ZEND_INIT_NS_FCALL_BY_NAME
            | ZEND_INIT_STATIC_METHOD_CALL
            | ZEND_INIT_METHOD_CALL
            | ZEND_INIT_FCALL
            | ZEND_NEW
            | ZEND_INIT_PARENT_PROPERTY_HOOK_CALL => {
                let ref mut fresh6 = (*call_stack.offset(call as isize)).func;
                *fresh6 = zend_optimizer_get_called_func(
                    (*ctx).script,
                    op_array,
                    opline as *mut zend_op,
                    &raw mut (*call_stack.offset(call as isize)).is_prototype,
                );
                (*call_stack.offset(call as isize)).try_inline =
                    !(*call_stack.offset(call as isize)).is_prototype
                        && (*opline).opcode as ::core::ffi::c_int != ZEND_NEW
                        && (*opline).opcode as ::core::ffi::c_int
                            != ZEND_INIT_PARENT_PROPERTY_HOOK_CALL;
                current_block_124 = 1213498587586534330;
            }
            ZEND_INIT_DYNAMIC_CALL | ZEND_INIT_USER_CALL => {
                current_block_124 = 1213498587586534330;
            }
            ZEND_DO_FCALL
            | ZEND_DO_ICALL
            | ZEND_DO_UCALL
            | ZEND_DO_FCALL_BY_NAME
            | ZEND_CALLABLE_CONVERT => {
                call -= 1;
                if !(*call_stack.offset(call as isize)).func.is_null()
                    && !(*call_stack.offset(call as isize)).opline.is_null()
                {
                    let mut fcall: *mut zend_op = (*call_stack.offset(call as isize)).opline;
                    if !((*fcall).opcode as ::core::ffi::c_int == ZEND_INIT_FCALL) {
                        if (*fcall).opcode as ::core::ffi::c_int == ZEND_INIT_FCALL_BY_NAME {
                            (*fcall).opcode = ZEND_INIT_FCALL as uint8_t;
                            (*fcall).op1.num = zend_vm_calc_used_stack(
                                (*fcall).extended_value,
                                (*call_stack.offset(call as isize)).func,
                            );
                            zval_ptr_dtor_nogc(
                                (*op_array).literals.offset((*fcall).op2.constant as isize)
                                    as *mut zval,
                            );
                            (*(*op_array).literals.offset((*fcall).op2.constant as isize))
                                .u1
                                .type_info = IS_NULL as uint32_t;
                            (*fcall).op2.constant =
                                (*fcall).op2.constant.wrapping_add(1 as uint32_t);
                        } else if (*fcall).opcode as ::core::ffi::c_int
                            == ZEND_INIT_NS_FCALL_BY_NAME
                        {
                            (*fcall).opcode = ZEND_INIT_FCALL as uint8_t;
                            (*fcall).op1.num = zend_vm_calc_used_stack(
                                (*fcall).extended_value,
                                (*call_stack.offset(call as isize)).func,
                            );
                            zval_ptr_dtor_nogc(
                                (*op_array).literals.offset((*fcall).op2.constant as isize)
                                    as *mut zval,
                            );
                            (*(*op_array).literals.offset((*fcall).op2.constant as isize))
                                .u1
                                .type_info = IS_NULL as uint32_t;
                            zval_ptr_dtor_nogc(
                                (*op_array).literals.offset(
                                    (*fcall).op2.constant.wrapping_add(2 as uint32_t) as isize,
                                ) as *mut zval,
                            );
                            (*(*op_array).literals.offset(
                                (*fcall).op2.constant.wrapping_add(2 as uint32_t) as isize,
                            ))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                            (*fcall).op2.constant =
                                (*fcall).op2.constant.wrapping_add(1 as uint32_t);
                        } else if (*fcall).opcode as ::core::ffi::c_int
                            == ZEND_INIT_STATIC_METHOD_CALL
                            || (*fcall).opcode as ::core::ffi::c_int == ZEND_INIT_METHOD_CALL
                            || (*fcall).opcode as ::core::ffi::c_int
                                == ZEND_INIT_PARENT_PROPERTY_HOOK_CALL
                            || (*fcall).opcode as ::core::ffi::c_int == ZEND_NEW
                        {
                        } else {
                            unreachable!();
                        }
                    }
                    if (*opline).opcode as ::core::ffi::c_int != ZEND_CALLABLE_CONVERT {
                        (*opline).opcode = zend_get_call_op(
                            fcall,
                            (*call_stack.offset(call as isize)).func,
                            !((*opline).result_type as ::core::ffi::c_int == IS_UNUSED),
                        );
                    }
                    if ZEND_OPTIMIZER_PASS_16 as zend_long & (*ctx).optimization_level != 0
                        && crate::zend_type_core::value_is_nonzero((*call_stack.offset(call as isize)).try_inline as ::core::ffi::c_int)
                        && (*opline).opcode as ::core::ffi::c_int != ZEND_CALLABLE_CONVERT
                    {
                        zend_try_inline_call(
                            op_array,
                            fcall,
                            opline,
                            (*call_stack.offset(call as isize)).func,
                        );
                    }
                }
                let ref mut fresh8 = (*call_stack.offset(call as isize)).func;
                *fresh8 = ::core::ptr::null_mut::<zend_function>();
                let ref mut fresh9 = (*call_stack.offset(call as isize)).opline;
                *fresh9 = ::core::ptr::null_mut::<zend_op>();
                (*call_stack.offset(call as isize)).try_inline = 0 as ::core::ffi::c_int != 0;
                (*call_stack.offset(call as isize)).func_arg_num =
                    -(1 as ::core::ffi::c_int) as uint32_t;
                current_block_124 = 12625034345703806147;
            }
            ZEND_FETCH_FUNC_ARG
            | ZEND_FETCH_STATIC_PROP_FUNC_ARG
            | ZEND_FETCH_OBJ_FUNC_ARG
            | ZEND_FETCH_DIM_FUNC_ARG => {
                if (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).func_arg_num
                    != -(1 as ::core::ffi::c_int) as uint32_t
                    && !(*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                        .last_check_func_arg_opline
                        .is_null()
                    && has_known_send_mode(
                        call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)
                            as *mut optimizer_call_info,
                        (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                            .func_arg_num,
                    ) as ::core::ffi::c_int
                        != 0
                {
                    if zend_check_arg_send_type(
                        (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).func,
                        (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                            .func_arg_num,
                        ZEND_SEND_BY_REF as uint32_t | ZEND_SEND_PREFER_REF as uint32_t,
                    ) {
                        if ((*opline).opcode as ::core::ffi::c_int == ZEND_FETCH_OBJ_FUNC_ARG
                            || (*opline).opcode as ::core::ffi::c_int == ZEND_FETCH_DIM_FUNC_ARG)
                            && (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                        {
                            let ref mut fresh10 = (*call_stack
                                .offset((call - 1 as ::core::ffi::c_int) as isize))
                            .last_check_func_arg_opline;
                            *fresh10 = ::core::ptr::null_mut::<zend_op>();
                        } else if (*opline).opcode as ::core::ffi::c_int
                            != ZEND_FETCH_STATIC_PROP_FUNC_ARG
                        {
                            (*opline).opcode = ((*opline).opcode as ::core::ffi::c_int
                                - 9 as ::core::ffi::c_int)
                                as uint8_t;
                        } else {
                            (*opline).opcode = ZEND_FETCH_STATIC_PROP_W as uint8_t;
                        }
                    } else if (*opline).opcode as ::core::ffi::c_int == ZEND_FETCH_DIM_FUNC_ARG
                        && (*opline).op2_type as ::core::ffi::c_int == IS_UNUSED
                    {
                        (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                            .try_inline = 0 as ::core::ffi::c_int != 0;
                        let ref mut fresh11 = (*call_stack
                            .offset((call - 1 as ::core::ffi::c_int) as isize))
                        .last_check_func_arg_opline;
                        *fresh11 = ::core::ptr::null_mut::<zend_op>();
                    } else if (*opline).opcode as ::core::ffi::c_int
                        != ZEND_FETCH_STATIC_PROP_FUNC_ARG
                    {
                        (*opline).opcode = ((*opline).opcode as ::core::ffi::c_int
                            - 12 as ::core::ffi::c_int)
                            as uint8_t;
                    } else {
                        (*opline).opcode = ZEND_FETCH_STATIC_PROP_R as uint8_t;
                    }
                    current_block_124 = 12625034345703806147;
                } else {
                    current_block_124 = 12625034345703806147;
                }
            }
            ZEND_SEND_VAL_EX => {
                if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
                    (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).try_inline =
                        0 as ::core::ffi::c_int != 0;
                } else if has_known_send_mode(
                    call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)
                        as *mut optimizer_call_info,
                    (*opline).op2.num,
                ) {
                    if !zend_check_arg_send_type(
                        (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).func,
                        (*opline).op2.num,
                        ZEND_SEND_BY_REF as uint32_t,
                    ) {
                        (*opline).opcode = ZEND_SEND_VAL as uint8_t;
                    }
                }
                current_block_124 = 12625034345703806147;
            }
            ZEND_CHECK_FUNC_ARG => {
                if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
                    (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).try_inline =
                        0 as ::core::ffi::c_int != 0;
                    (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).func_arg_num =
                        -(1 as ::core::ffi::c_int) as uint32_t;
                } else if has_known_send_mode(
                    call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)
                        as *mut optimizer_call_info,
                    (*opline).op2.num,
                ) {
                    (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).func_arg_num =
                        (*opline).op2.num;
                    let ref mut fresh12 = (*call_stack
                        .offset((call - 1 as ::core::ffi::c_int) as isize))
                    .last_check_func_arg_opline;
                    *fresh12 = opline;
                }
                current_block_124 = 12625034345703806147;
            }
            ZEND_SEND_FUNC_ARG => {
                if (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                    .last_check_func_arg_opline
                    .is_null()
                {
                    if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
                        (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                            .try_inline = 0 as ::core::ffi::c_int != 0;
                    }
                    current_block_124 = 12625034345703806147;
                } else {
                    (*(*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                        .last_check_func_arg_opline)
                        .opcode = ZEND_NOP as uint8_t;
                    (*(*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                        .last_check_func_arg_opline)
                        .op1_type = IS_UNUSED as uint8_t;
                    (*(*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                        .last_check_func_arg_opline)
                        .op1
                        .num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*(*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                        .last_check_func_arg_opline)
                        .op2_type = IS_UNUSED as uint8_t;
                    (*(*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                        .last_check_func_arg_opline)
                        .op2
                        .num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*(*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                        .last_check_func_arg_opline)
                        .result_type = IS_UNUSED as uint8_t;
                    (*(*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize))
                        .last_check_func_arg_opline)
                        .result
                        .num = -(1 as ::core::ffi::c_int) as uint32_t;
                    let ref mut fresh13 = (*call_stack
                        .offset((call - 1 as ::core::ffi::c_int) as isize))
                    .last_check_func_arg_opline;
                    *fresh13 = ::core::ptr::null_mut::<zend_op>();
                    current_block_124 = 4080204487285008422;
                }
            }
            ZEND_SEND_VAR_EX => {
                current_block_124 = 4080204487285008422;
            }
            ZEND_SEND_VAR_NO_REF_EX => {
                if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
                    (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).try_inline =
                        0 as ::core::ffi::c_int != 0;
                } else if has_known_send_mode(
                    call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)
                        as *mut optimizer_call_info,
                    (*opline).op2.num,
                ) {
                    if zend_check_arg_send_type(
                        (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).func,
                        (*opline).op2.num,
                        ZEND_SEND_BY_REF as uint32_t,
                    ) {
                        (*opline).opcode = ZEND_SEND_VAR_NO_REF as uint8_t;
                    } else if zend_check_arg_send_type(
                        (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).func,
                        (*opline).op2.num,
                        ZEND_SEND_PREFER_REF as uint32_t,
                    ) {
                        (*opline).opcode = ZEND_SEND_VAL as uint8_t;
                    } else {
                        (*opline).opcode = ZEND_SEND_VAR as uint8_t;
                    }
                }
                current_block_124 = 12625034345703806147;
            }
            ZEND_SEND_VAL | ZEND_SEND_VAR | ZEND_SEND_REF => {
                if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
                    (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).try_inline =
                        0 as ::core::ffi::c_int != 0;
                    current_block_124 = 12625034345703806147;
                } else {
                    current_block_124 = 12625034345703806147;
                }
            }
            ZEND_SEND_UNPACK | ZEND_SEND_USER | ZEND_SEND_ARRAY => {
                (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).try_inline =
                    0 as ::core::ffi::c_int != 0;
                current_block_124 = 12625034345703806147;
            }
            _ => {
                current_block_124 = 12625034345703806147;
            }
        }
        match current_block_124 {
            4080204487285008422 => {
                if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
                    (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).try_inline =
                        0 as ::core::ffi::c_int != 0;
                } else if has_known_send_mode(
                    call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)
                        as *mut optimizer_call_info,
                    (*opline).op2.num,
                ) {
                    (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).func_arg_num =
                        -(1 as ::core::ffi::c_int) as uint32_t;
                    if zend_check_arg_send_type(
                        (*call_stack.offset((call - 1 as ::core::ffi::c_int) as isize)).func,
                        (*opline).op2.num,
                        ZEND_SEND_BY_REF as uint32_t | ZEND_SEND_PREFER_REF as uint32_t,
                    ) {
                        (*opline).opcode = ZEND_SEND_REF as uint8_t;
                    } else {
                        (*opline).opcode = ZEND_SEND_VAR as uint8_t;
                    }
                }
            }
            1213498587586534330 => {
                let ref mut fresh7 = (*call_stack.offset(call as isize)).opline;
                *fresh7 = opline;
                (*call_stack.offset(call as isize)).func_arg_num =
                    -(1 as ::core::ffi::c_int) as uint32_t;
                call += 1;
            }
            _ => {}
        }
        opline = opline.offset(1);
    }
    zend_arena_release(&raw mut (*ctx).arena, checkpoint);
}
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
