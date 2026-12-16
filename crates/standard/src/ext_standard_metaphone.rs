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
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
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
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.lval;
    } else if check_null as ::core::ffi::c_int != 0
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if check_null as ::core::ffi::c_int != 0
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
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
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_fextend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if persistent as ::core::ffi::c_int != 0 {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if fallible as ::core::ffi::c_int != 0 {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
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
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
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
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s).len.wrapping_add(1 as size_t),
    );
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_extend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_fextend(s, len, persistent, false_0 != 0);
}
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_metaphone(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut phones: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 2168227384378665163;
            } else {
                current_block_71 = 26972500619410423;
            }
        } else {
            current_block_71 = 26972500619410423;
        }
        match current_block_71 {
            2168227384378665163 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(_arg, &raw mut str, 0 as ::core::ffi::c_int != 0, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 2168227384378665163;
                        } else {
                            current_block_71 = 13619784596304402172;
                        }
                    } else {
                        current_block_71 = 13619784596304402172;
                    }
                    match current_block_71 {
                        2168227384378665163 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut phones,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if phones < 0 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    metaphone(
        &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        (*str).len,
        phones,
        &raw mut result,
        1 as ::core::ffi::c_int,
    );
    let mut __z_1: *mut zval = return_value;
    let mut __s: *mut zend_string = result;
    (*__z_1).value.str_0 = __s as *mut zend_string;
    (*__z_1).u1.type_info =
        (if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
static mut _codes: [::core::ffi::c_char; 26] = [
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    16 as ::core::ffi::c_int as ::core::ffi::c_char,
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    16 as ::core::ffi::c_int as ::core::ffi::c_char,
    9 as ::core::ffi::c_int as ::core::ffi::c_char,
    2 as ::core::ffi::c_int as ::core::ffi::c_char,
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    16 as ::core::ffi::c_int as ::core::ffi::c_char,
    9 as ::core::ffi::c_int as ::core::ffi::c_char,
    2 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    2 as ::core::ffi::c_int as ::core::ffi::c_char,
    2 as ::core::ffi::c_int as ::core::ffi::c_char,
    2 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    2 as ::core::ffi::c_int as ::core::ffi::c_char,
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    8 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
];
#[inline(always)]
unsafe extern "C" fn encode(mut c: ::core::ffi::c_char) -> ::core::ffi::c_char {
    if *(*__ctype_b_loc()).offset(c as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        return _codes[(c as ::core::ffi::c_int - 'A' as i32) as usize];
    } else {
        return 0 as ::core::ffi::c_char;
    };
}
unsafe extern "C" fn Lookahead(
    mut word: *mut ::core::ffi::c_char,
    mut how_far: size_t,
) -> ::core::ffi::c_char {
    let mut idx: size_t = 0;
    idx = 0 as size_t;
    while *word.offset(idx as isize) as ::core::ffi::c_int != '\0' as i32 && idx < how_far {
        idx = idx.wrapping_add(1);
    }
    return *word.offset(idx as isize);
}
unsafe extern "C" fn metaphone(
    mut word: *mut ::core::ffi::c_uchar,
    mut word_len: size_t,
    mut max_phonemes: zend_long,
    mut phoned_word: *mut *mut zend_string,
    mut traditional: ::core::ffi::c_int,
) {
    let mut w_idx: size_t = 0 as size_t;
    let mut p_idx: size_t = 0 as size_t;
    let mut max_buffer_len: size_t = 0 as size_t;
    let mut curr_letter: ::core::ffi::c_char = 0;
    if max_phonemes == 0 as zend_long {
        max_buffer_len = word_len;
        *phoned_word = zend_string_alloc(
            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_mul(word_len)
                .wrapping_add(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else {
        max_buffer_len = max_phonemes as size_t;
        *phoned_word = zend_string_alloc(
            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_mul(max_phonemes as size_t)
                .wrapping_add(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    loop {
        curr_letter = *word.offset(w_idx as isize) as ::core::ffi::c_char;
        if !(*(*__ctype_b_loc())
            .offset(curr_letter as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0)
        {
            break;
        }
        if curr_letter as ::core::ffi::c_int == '\0' as i32 {
            if p_idx == max_buffer_len {
                *phoned_word = zend_string_extend(
                    *phoned_word,
                    (1 as size_t)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_add(max_buffer_len),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                max_buffer_len = max_buffer_len.wrapping_add(1 as size_t);
            }
            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char).offset(p_idx as isize) =
                '\0' as i32 as ::core::ffi::c_char;
            (**phoned_word).len = p_idx;
            return;
        }
        w_idx = w_idx.wrapping_add(1);
    }
    curr_letter = ({
        let mut __res: ::core::ffi::c_int = 0;
        if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
            if 0 != 0 {
                let mut __c: ::core::ffi::c_int =
                    curr_letter as ::core::ffi::c_uchar as ::core::ffi::c_int;
                __res = (if __c < -(128 as ::core::ffi::c_int) || __c > 255 as ::core::ffi::c_int {
                    __c as __int32_t
                } else {
                    *(*__ctype_toupper_loc()).offset(__c as isize)
                }) as ::core::ffi::c_int;
            } else {
                __res = toupper(curr_letter as ::core::ffi::c_uchar as ::core::ffi::c_int);
            }
        } else {
            __res = *(*__ctype_toupper_loc())
                .offset(curr_letter as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int;
        }
        __res
    }) as ::core::ffi::c_char;
    match curr_letter as ::core::ffi::c_int {
        65 => {
            if ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int = *word
                            .offset(w_idx.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(*word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc())
                        .offset(*word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int;
                }
                __res
            }) == 'E' as i32
            {
                if p_idx >= max_buffer_len {
                    *phoned_word = zend_string_extend(
                        *phoned_word,
                        (2 as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                            .wrapping_add(max_buffer_len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                }
                let fresh0 = p_idx;
                p_idx = p_idx.wrapping_add(1);
                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                    .offset(fresh0 as isize) = 'E' as i32 as ::core::ffi::c_char;
                (**phoned_word).len = p_idx;
                w_idx = w_idx.wrapping_add(2 as size_t);
            } else {
                if p_idx >= max_buffer_len {
                    *phoned_word = zend_string_extend(
                        *phoned_word,
                        (2 as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                            .wrapping_add(max_buffer_len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                }
                let fresh1 = p_idx;
                p_idx = p_idx.wrapping_add(1);
                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                    .offset(fresh1 as isize) = 'A' as i32 as ::core::ffi::c_char;
                (**phoned_word).len = p_idx;
                w_idx = w_idx.wrapping_add(1);
            }
        }
        71 | 75 | 80 => {
            if ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int = *word
                            .offset(w_idx.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(*word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc())
                        .offset(*word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int;
                }
                __res
            }) == 'N' as i32
            {
                if p_idx >= max_buffer_len {
                    *phoned_word = zend_string_extend(
                        *phoned_word,
                        (2 as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                            .wrapping_add(max_buffer_len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                }
                let fresh2 = p_idx;
                p_idx = p_idx.wrapping_add(1);
                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                    .offset(fresh2 as isize) = 'N' as i32 as ::core::ffi::c_char;
                (**phoned_word).len = p_idx;
                w_idx = w_idx.wrapping_add(2 as size_t);
            }
        }
        87 => {
            let mut next_letter: ::core::ffi::c_char = ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int = *word
                            .offset(w_idx.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(*word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc())
                        .offset(*word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                            as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int;
                }
                __res
            }) as ::core::ffi::c_char;
            if next_letter as ::core::ffi::c_int == 'R' as i32 {
                if p_idx >= max_buffer_len {
                    *phoned_word = zend_string_extend(
                        *phoned_word,
                        (2 as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                            .wrapping_add(max_buffer_len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                }
                let fresh3 = p_idx;
                p_idx = p_idx.wrapping_add(1);
                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                    .offset(fresh3 as isize) = 'R' as i32 as ::core::ffi::c_char;
                (**phoned_word).len = p_idx;
                w_idx = w_idx.wrapping_add(2 as size_t);
            } else if next_letter as ::core::ffi::c_int == 'H' as i32
                || encode(next_letter) as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0
            {
                if p_idx >= max_buffer_len {
                    *phoned_word = zend_string_extend(
                        *phoned_word,
                        (2 as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                            .wrapping_add(max_buffer_len),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                }
                let fresh4 = p_idx;
                p_idx = p_idx.wrapping_add(1);
                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                    .offset(fresh4 as isize) = 'W' as i32 as ::core::ffi::c_char;
                (**phoned_word).len = p_idx;
                w_idx = w_idx.wrapping_add(2 as size_t);
            }
        }
        88 => {
            if p_idx >= max_buffer_len {
                *phoned_word = zend_string_extend(
                    *phoned_word,
                    (2 as size_t)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_add(max_buffer_len),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
            }
            let fresh5 = p_idx;
            p_idx = p_idx.wrapping_add(1);
            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char).offset(fresh5 as isize) =
                'S' as i32 as ::core::ffi::c_char;
            (**phoned_word).len = p_idx;
            w_idx = w_idx.wrapping_add(1);
        }
        69 | 73 | 79 | 85 => {
            if p_idx >= max_buffer_len {
                *phoned_word = zend_string_extend(
                    *phoned_word,
                    (2 as size_t)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_add(max_buffer_len),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
            }
            let fresh6 = p_idx;
            p_idx = p_idx.wrapping_add(1);
            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char).offset(fresh6 as isize) =
                curr_letter;
            (**phoned_word).len = p_idx;
            w_idx = w_idx.wrapping_add(1);
        }
        _ => {}
    }
    loop {
        curr_letter = *word.offset(w_idx as isize) as ::core::ffi::c_char;
        if !(curr_letter as ::core::ffi::c_int != '\0' as i32
            && (max_phonemes == 0 as zend_long || p_idx < max_phonemes as size_t))
        {
            break;
        }
        let mut skip_letter: ::core::ffi::c_ushort = 0 as ::core::ffi::c_ushort;
        if !(*(*__ctype_b_loc())
            .offset(curr_letter as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0)
        {
            curr_letter = ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int =
                            curr_letter as ::core::ffi::c_uchar as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(curr_letter as ::core::ffi::c_uchar as ::core::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc())
                        .offset(curr_letter as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int;
                }
                __res
            }) as ::core::ffi::c_char;
            let mut prev_letter: ::core::ffi::c_char = (if w_idx >= 1 as size_t {
                ({
                    let mut __res: ::core::ffi::c_int = 0;
                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                        if 0 != 0 {
                            let mut __c: ::core::ffi::c_int = *word
                                .offset(w_idx.wrapping_sub(1 as size_t) as isize)
                                as ::core::ffi::c_int;
                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                || __c > 255 as ::core::ffi::c_int
                            {
                                __c as __int32_t
                            } else {
                                *(*__ctype_toupper_loc()).offset(__c as isize)
                            }) as ::core::ffi::c_int;
                        } else {
                            __res = toupper(*word.offset(w_idx.wrapping_sub(1 as size_t) as isize)
                                as ::core::ffi::c_int);
                        }
                    } else {
                        __res = *(*__ctype_toupper_loc())
                            .offset(*word.offset(w_idx.wrapping_sub(1 as size_t) as isize)
                                as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int;
                    }
                    __res
                })
            } else {
                '\0' as i32
            }) as ::core::ffi::c_char;
            if !(curr_letter as ::core::ffi::c_int == prev_letter as ::core::ffi::c_int
                && curr_letter as ::core::ffi::c_int != 'C' as i32)
            {
                match curr_letter as ::core::ffi::c_int {
                    66 => {
                        if prev_letter as ::core::ffi::c_int != 'M' as i32 {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh7 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh7 as isize) = 'B' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    67 => {
                        let mut next_letter_0: ::core::ffi::c_char = ({
                            let mut __res: ::core::ffi::c_int = 0;
                            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize
                            {
                                if 0 != 0 {
                                    let mut __c: ::core::ffi::c_int = *word
                                        .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int;
                                    __res = (if __c < -(128 as ::core::ffi::c_int)
                                        || __c > 255 as ::core::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as ::core::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int
                                        as isize,
                                ) as ::core::ffi::c_int;
                            }
                            __res
                        })
                            as ::core::ffi::c_char;
                        if encode(next_letter_0) as ::core::ffi::c_int & 8 as ::core::ffi::c_int
                            != 0
                        {
                            if next_letter_0 as ::core::ffi::c_int == 'I' as i32
                                && (if *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                    as ::core::ffi::c_int
                                    != '\0' as i32
                                {
                                    ({
                                        let mut __res: ::core::ffi::c_int = 0;
                                        if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                            > 1 as usize
                                        {
                                            if 0 != 0 {
                                                let mut __c: ::core::ffi::c_int =
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int;
                                                __res = (if __c < -(128 as ::core::ffi::c_int)
                                                    || __c > 255 as ::core::ffi::c_int
                                                {
                                                    __c as __int32_t
                                                } else {
                                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                                })
                                                    as ::core::ffi::c_int;
                                            } else {
                                                __res = toupper(
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int,
                                                );
                                            }
                                        } else {
                                            __res =
                                                *(*__ctype_toupper_loc()).offset(
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int
                                                        as isize,
                                                )
                                                    as ::core::ffi::c_int;
                                        }
                                        __res
                                    })
                                } else {
                                    '\0' as i32
                                }) == 'A' as i32
                            {
                                if p_idx >= max_buffer_len {
                                    *phoned_word = zend_string_extend(
                                        *phoned_word,
                                        (2 as size_t)
                                            .wrapping_mul(
                                                ::core::mem::size_of::<::core::ffi::c_char>()
                                                    as size_t,
                                            )
                                            .wrapping_add(max_buffer_len),
                                        0 as ::core::ffi::c_int != 0,
                                    )
                                        as *mut zend_string;
                                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                                }
                                let fresh8 = p_idx;
                                p_idx = p_idx.wrapping_add(1);
                                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                    .offset(fresh8 as isize) = 'X' as i32 as ::core::ffi::c_char;
                                (**phoned_word).len = p_idx;
                            } else if !(prev_letter as ::core::ffi::c_int == 'S' as i32) {
                                if p_idx >= max_buffer_len {
                                    *phoned_word = zend_string_extend(
                                        *phoned_word,
                                        (2 as size_t)
                                            .wrapping_mul(
                                                ::core::mem::size_of::<::core::ffi::c_char>()
                                                    as size_t,
                                            )
                                            .wrapping_add(max_buffer_len),
                                        0 as ::core::ffi::c_int != 0,
                                    )
                                        as *mut zend_string;
                                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                                }
                                let fresh9 = p_idx;
                                p_idx = p_idx.wrapping_add(1);
                                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                    .offset(fresh9 as isize) = 'S' as i32 as ::core::ffi::c_char;
                                (**phoned_word).len = p_idx;
                            }
                        } else if next_letter_0 as ::core::ffi::c_int == 'H' as i32 {
                            if traditional == 0
                                && (prev_letter as ::core::ffi::c_int == 'S' as i32
                                    || (if *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int
                                        != '\0' as i32
                                    {
                                        ({
                                            let mut __res: ::core::ffi::c_int = 0;
                                            if ::core::mem::size_of::<::core::ffi::c_uchar>()
                                                as usize
                                                > 1 as usize
                                            {
                                                if 0 != 0 {
                                                    let mut __c: ::core::ffi::c_int = *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int;
                                                    __res = (if __c < -(128 as ::core::ffi::c_int)
                                                        || __c > 255 as ::core::ffi::c_int
                                                    {
                                                        __c as __int32_t
                                                    } else {
                                                        *(*__ctype_toupper_loc())
                                                            .offset(__c as isize)
                                                    })
                                                        as ::core::ffi::c_int;
                                                } else {
                                                    __res = toupper(
                                                        *word
                                                            .offset(w_idx.wrapping_add(2 as size_t)
                                                                as isize)
                                                            as ::core::ffi::c_int,
                                                    );
                                                }
                                            } else {
                                                __res = *(*__ctype_toupper_loc()).offset(
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int
                                                        as isize,
                                                )
                                                    as ::core::ffi::c_int;
                                            }
                                            __res
                                        })
                                    } else {
                                        '\0' as i32
                                    }) == 'R' as i32)
                            {
                                if p_idx >= max_buffer_len {
                                    *phoned_word = zend_string_extend(
                                        *phoned_word,
                                        (2 as size_t)
                                            .wrapping_mul(
                                                ::core::mem::size_of::<::core::ffi::c_char>()
                                                    as size_t,
                                            )
                                            .wrapping_add(max_buffer_len),
                                        0 as ::core::ffi::c_int != 0,
                                    )
                                        as *mut zend_string;
                                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                                }
                                let fresh10 = p_idx;
                                p_idx = p_idx.wrapping_add(1);
                                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                    .offset(fresh10 as isize) = 'K' as i32 as ::core::ffi::c_char;
                                (**phoned_word).len = p_idx;
                            } else {
                                if p_idx >= max_buffer_len {
                                    *phoned_word = zend_string_extend(
                                        *phoned_word,
                                        (2 as size_t)
                                            .wrapping_mul(
                                                ::core::mem::size_of::<::core::ffi::c_char>()
                                                    as size_t,
                                            )
                                            .wrapping_add(max_buffer_len),
                                        0 as ::core::ffi::c_int != 0,
                                    )
                                        as *mut zend_string;
                                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                                }
                                let fresh11 = p_idx;
                                p_idx = p_idx.wrapping_add(1);
                                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                    .offset(fresh11 as isize) = 'X' as i32 as ::core::ffi::c_char;
                                (**phoned_word).len = p_idx;
                            }
                            skip_letter = skip_letter.wrapping_add(1);
                        } else {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh12 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh12 as isize) = 'K' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    68 => {
                        if ({
                            let mut __res: ::core::ffi::c_int = 0;
                            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize
                            {
                                if 0 != 0 {
                                    let mut __c: ::core::ffi::c_int = *word
                                        .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int;
                                    __res = (if __c < -(128 as ::core::ffi::c_int)
                                        || __c > 255 as ::core::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as ::core::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int
                                        as isize,
                                ) as ::core::ffi::c_int;
                            }
                            __res
                        }) == 'G' as i32
                            && encode(
                                (if *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                    as ::core::ffi::c_int
                                    != '\0' as i32
                                {
                                    ({
                                        let mut __res: ::core::ffi::c_int = 0;
                                        if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                            > 1 as usize
                                        {
                                            if 0 != 0 {
                                                let mut __c: ::core::ffi::c_int =
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int;
                                                __res = (if __c < -(128 as ::core::ffi::c_int)
                                                    || __c > 255 as ::core::ffi::c_int
                                                {
                                                    __c as __int32_t
                                                } else {
                                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                                })
                                                    as ::core::ffi::c_int;
                                            } else {
                                                __res = toupper(
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int,
                                                );
                                            }
                                        } else {
                                            __res =
                                                *(*__ctype_toupper_loc()).offset(
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int
                                                        as isize,
                                                )
                                                    as ::core::ffi::c_int;
                                        }
                                        __res
                                    })
                                } else {
                                    '\0' as i32
                                }) as ::core::ffi::c_char,
                            ) as ::core::ffi::c_int
                                & 8 as ::core::ffi::c_int
                                != 0
                        {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh13 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh13 as isize) = 'J' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                            skip_letter = skip_letter.wrapping_add(1);
                        } else {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh14 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh14 as isize) = 'T' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    71 => {
                        let mut next_letter_1: ::core::ffi::c_char = ({
                            let mut __res: ::core::ffi::c_int = 0;
                            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize
                            {
                                if 0 != 0 {
                                    let mut __c: ::core::ffi::c_int = *word
                                        .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int;
                                    __res = (if __c < -(128 as ::core::ffi::c_int)
                                        || __c > 255 as ::core::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as ::core::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int
                                        as isize,
                                ) as ::core::ffi::c_int;
                            }
                            __res
                        })
                            as ::core::ffi::c_char;
                        if next_letter_1 as ::core::ffi::c_int == 'H' as i32 {
                            if !(encode(
                                (if w_idx >= 3 as size_t {
                                    ({
                                        let mut __res: ::core::ffi::c_int = 0;
                                        if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                            > 1 as usize
                                        {
                                            if 0 != 0 {
                                                let mut __c: ::core::ffi::c_int =
                                                    *word
                                                        .offset(w_idx.wrapping_sub(3 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int;
                                                __res = (if __c < -(128 as ::core::ffi::c_int)
                                                    || __c > 255 as ::core::ffi::c_int
                                                {
                                                    __c as __int32_t
                                                } else {
                                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                                })
                                                    as ::core::ffi::c_int;
                                            } else {
                                                __res = toupper(
                                                    *word
                                                        .offset(w_idx.wrapping_sub(3 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int,
                                                );
                                            }
                                        } else {
                                            __res =
                                                *(*__ctype_toupper_loc()).offset(
                                                    *word
                                                        .offset(w_idx.wrapping_sub(3 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int
                                                        as isize,
                                                )
                                                    as ::core::ffi::c_int;
                                        }
                                        __res
                                    })
                                } else {
                                    '\0' as i32
                                }) as ::core::ffi::c_char,
                            ) as ::core::ffi::c_int
                                & 16 as ::core::ffi::c_int
                                != 0
                                || (if w_idx >= 4 as size_t {
                                    ({
                                        let mut __res: ::core::ffi::c_int = 0;
                                        if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                            > 1 as usize
                                        {
                                            if 0 != 0 {
                                                let mut __c: ::core::ffi::c_int =
                                                    *word
                                                        .offset(w_idx.wrapping_sub(4 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int;
                                                __res = (if __c < -(128 as ::core::ffi::c_int)
                                                    || __c > 255 as ::core::ffi::c_int
                                                {
                                                    __c as __int32_t
                                                } else {
                                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                                })
                                                    as ::core::ffi::c_int;
                                            } else {
                                                __res = toupper(
                                                    *word
                                                        .offset(w_idx.wrapping_sub(4 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int,
                                                );
                                            }
                                        } else {
                                            __res =
                                                *(*__ctype_toupper_loc()).offset(
                                                    *word
                                                        .offset(w_idx.wrapping_sub(4 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int
                                                        as isize,
                                                )
                                                    as ::core::ffi::c_int;
                                        }
                                        __res
                                    })
                                } else {
                                    '\0' as i32
                                }) == 'H' as i32)
                            {
                                if p_idx >= max_buffer_len {
                                    *phoned_word = zend_string_extend(
                                        *phoned_word,
                                        (2 as size_t)
                                            .wrapping_mul(
                                                ::core::mem::size_of::<::core::ffi::c_char>()
                                                    as size_t,
                                            )
                                            .wrapping_add(max_buffer_len),
                                        0 as ::core::ffi::c_int != 0,
                                    )
                                        as *mut zend_string;
                                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                                }
                                let fresh15 = p_idx;
                                p_idx = p_idx.wrapping_add(1);
                                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                    .offset(fresh15 as isize) = 'F' as i32 as ::core::ffi::c_char;
                                (**phoned_word).len = p_idx;
                                skip_letter = skip_letter.wrapping_add(1);
                            }
                        } else if next_letter_1 as ::core::ffi::c_int == 'N' as i32 {
                            let mut after_next_letter: ::core::ffi::c_char = (if *word
                                .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                as ::core::ffi::c_int
                                != '\0' as i32
                            {
                                ({
                                    let mut __res: ::core::ffi::c_int = 0;
                                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                        > 1 as usize
                                    {
                                        if 0 != 0 {
                                            let mut __c: ::core::ffi::c_int = *word
                                                .offset(w_idx.wrapping_add(2 as size_t) as isize)
                                                as ::core::ffi::c_int;
                                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                                || __c > 255 as ::core::ffi::c_int
                                            {
                                                __c as __int32_t
                                            } else {
                                                *(*__ctype_toupper_loc()).offset(__c as isize)
                                            })
                                                as ::core::ffi::c_int;
                                        } else {
                                            __res =
                                                toupper(
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int,
                                                );
                                        }
                                    } else {
                                        __res = *(*__ctype_toupper_loc()).offset(
                                            *word.offset(w_idx.wrapping_add(2 as size_t) as isize)
                                                as ::core::ffi::c_int
                                                as isize,
                                        )
                                            as ::core::ffi::c_int;
                                    }
                                    __res
                                })
                            } else {
                                '\0' as i32
                            })
                                as ::core::ffi::c_char;
                            if !(*(*__ctype_b_loc()).offset(
                                after_next_letter as ::core::ffi::c_uchar as ::core::ffi::c_int
                                    as isize,
                            ) as ::core::ffi::c_int
                                & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort
                                    as ::core::ffi::c_int
                                == 0
                                || after_next_letter as ::core::ffi::c_int == 'E' as i32
                                    && ({
                                        let mut __res: ::core::ffi::c_int = 0;
                                        if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                            > 1 as usize
                                        {
                                            if 0 != 0 {
                                                let mut __c: ::core::ffi::c_int = Lookahead(
                                                    (word as *mut ::core::ffi::c_char)
                                                        .offset(w_idx as isize),
                                                    3 as size_t,
                                                )
                                                    as ::core::ffi::c_uchar
                                                    as ::core::ffi::c_int;
                                                __res = (if __c < -(128 as ::core::ffi::c_int)
                                                    || __c > 255 as ::core::ffi::c_int
                                                {
                                                    __c as __int32_t
                                                } else {
                                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                                })
                                                    as ::core::ffi::c_int;
                                            } else {
                                                __res = toupper(Lookahead(
                                                    (word as *mut ::core::ffi::c_char)
                                                        .offset(w_idx as isize),
                                                    3 as size_t,
                                                )
                                                    as ::core::ffi::c_uchar
                                                    as ::core::ffi::c_int);
                                            }
                                        } else {
                                            __res = *(*__ctype_toupper_loc()).offset(Lookahead(
                                                (word as *mut ::core::ffi::c_char)
                                                    .offset(w_idx as isize),
                                                3 as size_t,
                                            )
                                                as ::core::ffi::c_uchar
                                                as ::core::ffi::c_int
                                                as isize)
                                                as ::core::ffi::c_int;
                                        }
                                        __res
                                    }) == 'D' as i32)
                            {
                                if p_idx >= max_buffer_len {
                                    *phoned_word = zend_string_extend(
                                        *phoned_word,
                                        (2 as size_t)
                                            .wrapping_mul(
                                                ::core::mem::size_of::<::core::ffi::c_char>()
                                                    as size_t,
                                            )
                                            .wrapping_add(max_buffer_len),
                                        0 as ::core::ffi::c_int != 0,
                                    )
                                        as *mut zend_string;
                                    max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                                }
                                let fresh16 = p_idx;
                                p_idx = p_idx.wrapping_add(1);
                                *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                    .offset(fresh16 as isize) = 'K' as i32 as ::core::ffi::c_char;
                                (**phoned_word).len = p_idx;
                            }
                        } else if encode(next_letter_1) as ::core::ffi::c_int
                            & 8 as ::core::ffi::c_int
                            != 0
                            && prev_letter as ::core::ffi::c_int != 'G' as i32
                        {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh17 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh17 as isize) = 'J' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        } else {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh18 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh18 as isize) = 'K' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    72 => {
                        if encode(
                            ({
                                let mut __res: ::core::ffi::c_int = 0;
                                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                    > 1 as usize
                                {
                                    if 0 != 0 {
                                        let mut __c: ::core::ffi::c_int = *word
                                            .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int;
                                        __res = (if __c < -(128 as ::core::ffi::c_int)
                                            || __c > 255 as ::core::ffi::c_int
                                        {
                                            __c as __int32_t
                                        } else {
                                            *(*__ctype_toupper_loc()).offset(__c as isize)
                                        })
                                            as ::core::ffi::c_int;
                                    } else {
                                        __res = toupper(
                                            *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                                as ::core::ffi::c_int,
                                        );
                                    }
                                } else {
                                    __res = *(*__ctype_toupper_loc()).offset(
                                        *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int
                                            as isize,
                                    )
                                        as ::core::ffi::c_int;
                                }
                                __res
                            }) as ::core::ffi::c_char,
                        ) as ::core::ffi::c_int
                            & 1 as ::core::ffi::c_int
                            != 0
                            && encode(prev_letter) as ::core::ffi::c_int & 4 as ::core::ffi::c_int
                                == 0
                        {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh19 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh19 as isize) = 'H' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    75 => {
                        if prev_letter as ::core::ffi::c_int != 'C' as i32 {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh20 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh20 as isize) = 'K' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    80 => {
                        if ({
                            let mut __res: ::core::ffi::c_int = 0;
                            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize
                            {
                                if 0 != 0 {
                                    let mut __c: ::core::ffi::c_int = *word
                                        .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int;
                                    __res = (if __c < -(128 as ::core::ffi::c_int)
                                        || __c > 255 as ::core::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as ::core::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int
                                        as isize,
                                ) as ::core::ffi::c_int;
                            }
                            __res
                        }) == 'H' as i32
                        {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh21 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh21 as isize) = 'F' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        } else {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh22 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh22 as isize) = 'P' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    81 => {
                        if p_idx >= max_buffer_len {
                            *phoned_word = zend_string_extend(
                                *phoned_word,
                                (2 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                    )
                                    .wrapping_add(max_buffer_len),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                            max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                        }
                        let fresh23 = p_idx;
                        p_idx = p_idx.wrapping_add(1);
                        *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                            .offset(fresh23 as isize) = 'K' as i32 as ::core::ffi::c_char;
                        (**phoned_word).len = p_idx;
                    }
                    83 => {
                        let mut next_letter_2: ::core::ffi::c_char = ({
                            let mut __res: ::core::ffi::c_int = 0;
                            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize
                            {
                                if 0 != 0 {
                                    let mut __c: ::core::ffi::c_int = *word
                                        .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int;
                                    __res = (if __c < -(128 as ::core::ffi::c_int)
                                        || __c > 255 as ::core::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as ::core::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int
                                        as isize,
                                ) as ::core::ffi::c_int;
                            }
                            __res
                        })
                            as ::core::ffi::c_char;
                        let mut after_next_letter_0: ::core::ffi::c_char = 0;
                        if next_letter_2 as ::core::ffi::c_int == 'I' as i32 && {
                            after_next_letter_0 = (if *word
                                .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                as ::core::ffi::c_int
                                != '\0' as i32
                            {
                                ({
                                    let mut __res: ::core::ffi::c_int = 0;
                                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                        > 1 as usize
                                    {
                                        if 0 != 0 {
                                            let mut __c: ::core::ffi::c_int = *word
                                                .offset(w_idx.wrapping_add(2 as size_t) as isize)
                                                as ::core::ffi::c_int;
                                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                                || __c > 255 as ::core::ffi::c_int
                                            {
                                                __c as __int32_t
                                            } else {
                                                *(*__ctype_toupper_loc()).offset(__c as isize)
                                            })
                                                as ::core::ffi::c_int;
                                        } else {
                                            __res =
                                                toupper(
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int,
                                                );
                                        }
                                    } else {
                                        __res = *(*__ctype_toupper_loc()).offset(
                                            *word.offset(w_idx.wrapping_add(2 as size_t) as isize)
                                                as ::core::ffi::c_int
                                                as isize,
                                        )
                                            as ::core::ffi::c_int;
                                    }
                                    __res
                                })
                            } else {
                                '\0' as i32
                            })
                                as ::core::ffi::c_char;
                            after_next_letter_0 as ::core::ffi::c_int == 'O' as i32
                                || after_next_letter_0 as ::core::ffi::c_int == 'A' as i32
                        } {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh24 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh24 as isize) = 'X' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        } else if next_letter_2 as ::core::ffi::c_int == 'H' as i32 {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh25 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh25 as isize) = 'X' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                            skip_letter = skip_letter.wrapping_add(1);
                        } else if traditional == 0
                            && (next_letter_2 as ::core::ffi::c_int == 'C' as i32
                                && ({
                                    let mut __res: ::core::ffi::c_int = 0;
                                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                        > 1 as usize
                                    {
                                        if 0 != 0 {
                                            let mut __c: ::core::ffi::c_int = Lookahead(
                                                (word as *mut ::core::ffi::c_char)
                                                    .offset(w_idx as isize),
                                                2 as size_t,
                                            )
                                                as ::core::ffi::c_uchar
                                                as ::core::ffi::c_int;
                                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                                || __c > 255 as ::core::ffi::c_int
                                            {
                                                __c as __int32_t
                                            } else {
                                                *(*__ctype_toupper_loc()).offset(__c as isize)
                                            })
                                                as ::core::ffi::c_int;
                                        } else {
                                            __res = toupper(Lookahead(
                                                (word as *mut ::core::ffi::c_char)
                                                    .offset(w_idx as isize),
                                                2 as size_t,
                                            )
                                                as ::core::ffi::c_uchar
                                                as ::core::ffi::c_int);
                                        }
                                    } else {
                                        __res = *(*__ctype_toupper_loc()).offset(Lookahead(
                                            (word as *mut ::core::ffi::c_char)
                                                .offset(w_idx as isize),
                                            2 as size_t,
                                        )
                                            as ::core::ffi::c_uchar
                                            as ::core::ffi::c_int
                                            as isize)
                                            as ::core::ffi::c_int;
                                    }
                                    __res
                                }) == 'H' as i32
                                && ({
                                    let mut __res: ::core::ffi::c_int = 0;
                                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                        > 1 as usize
                                    {
                                        if 0 != 0 {
                                            let mut __c: ::core::ffi::c_int = Lookahead(
                                                (word as *mut ::core::ffi::c_char)
                                                    .offset(w_idx as isize),
                                                3 as size_t,
                                            )
                                                as ::core::ffi::c_uchar
                                                as ::core::ffi::c_int;
                                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                                || __c > 255 as ::core::ffi::c_int
                                            {
                                                __c as __int32_t
                                            } else {
                                                *(*__ctype_toupper_loc()).offset(__c as isize)
                                            })
                                                as ::core::ffi::c_int;
                                        } else {
                                            __res = toupper(Lookahead(
                                                (word as *mut ::core::ffi::c_char)
                                                    .offset(w_idx as isize),
                                                3 as size_t,
                                            )
                                                as ::core::ffi::c_uchar
                                                as ::core::ffi::c_int);
                                        }
                                    } else {
                                        __res = *(*__ctype_toupper_loc()).offset(Lookahead(
                                            (word as *mut ::core::ffi::c_char)
                                                .offset(w_idx as isize),
                                            3 as size_t,
                                        )
                                            as ::core::ffi::c_uchar
                                            as ::core::ffi::c_int
                                            as isize)
                                            as ::core::ffi::c_int;
                                    }
                                    __res
                                }) == 'W' as i32)
                        {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh26 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh26 as isize) = 'X' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                            skip_letter = (skip_letter as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int)
                                as ::core::ffi::c_ushort;
                        } else {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh27 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh27 as isize) = 'S' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    84 => {
                        let mut next_letter_3: ::core::ffi::c_char = ({
                            let mut __res: ::core::ffi::c_int = 0;
                            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize
                            {
                                if 0 != 0 {
                                    let mut __c: ::core::ffi::c_int = *word
                                        .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int;
                                    __res = (if __c < -(128 as ::core::ffi::c_int)
                                        || __c > 255 as ::core::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as ::core::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                        as ::core::ffi::c_int
                                        as isize,
                                ) as ::core::ffi::c_int;
                            }
                            __res
                        })
                            as ::core::ffi::c_char;
                        let mut after_next_letter_1: ::core::ffi::c_char = 0;
                        if next_letter_3 as ::core::ffi::c_int == 'I' as i32 && {
                            after_next_letter_1 = (if *word
                                .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                as ::core::ffi::c_int
                                != '\0' as i32
                            {
                                ({
                                    let mut __res: ::core::ffi::c_int = 0;
                                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                        > 1 as usize
                                    {
                                        if 0 != 0 {
                                            let mut __c: ::core::ffi::c_int = *word
                                                .offset(w_idx.wrapping_add(2 as size_t) as isize)
                                                as ::core::ffi::c_int;
                                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                                || __c > 255 as ::core::ffi::c_int
                                            {
                                                __c as __int32_t
                                            } else {
                                                *(*__ctype_toupper_loc()).offset(__c as isize)
                                            })
                                                as ::core::ffi::c_int;
                                        } else {
                                            __res =
                                                toupper(
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int,
                                                );
                                        }
                                    } else {
                                        __res = *(*__ctype_toupper_loc()).offset(
                                            *word.offset(w_idx.wrapping_add(2 as size_t) as isize)
                                                as ::core::ffi::c_int
                                                as isize,
                                        )
                                            as ::core::ffi::c_int;
                                    }
                                    __res
                                })
                            } else {
                                '\0' as i32
                            })
                                as ::core::ffi::c_char;
                            after_next_letter_1 as ::core::ffi::c_int == 'O' as i32
                                || after_next_letter_1 as ::core::ffi::c_int == 'A' as i32
                        } {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh28 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh28 as isize) = 'X' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        } else if next_letter_3 as ::core::ffi::c_int == 'H' as i32 {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh29 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh29 as isize) = '0' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                            skip_letter = skip_letter.wrapping_add(1);
                        } else if !(next_letter_3 as ::core::ffi::c_int == 'C' as i32
                            && (if *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                as ::core::ffi::c_int
                                != '\0' as i32
                            {
                                ({
                                    let mut __res: ::core::ffi::c_int = 0;
                                    if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                        > 1 as usize
                                    {
                                        if 0 != 0 {
                                            let mut __c: ::core::ffi::c_int = *word
                                                .offset(w_idx.wrapping_add(2 as size_t) as isize)
                                                as ::core::ffi::c_int;
                                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                                || __c > 255 as ::core::ffi::c_int
                                            {
                                                __c as __int32_t
                                            } else {
                                                *(*__ctype_toupper_loc()).offset(__c as isize)
                                            })
                                                as ::core::ffi::c_int;
                                        } else {
                                            __res =
                                                toupper(
                                                    *word
                                                        .offset(w_idx.wrapping_add(2 as size_t)
                                                            as isize)
                                                        as ::core::ffi::c_int,
                                                );
                                        }
                                    } else {
                                        __res = *(*__ctype_toupper_loc()).offset(
                                            *word.offset(w_idx.wrapping_add(2 as size_t) as isize)
                                                as ::core::ffi::c_int
                                                as isize,
                                        )
                                            as ::core::ffi::c_int;
                                    }
                                    __res
                                })
                            } else {
                                '\0' as i32
                            }) == 'H' as i32)
                        {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh30 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh30 as isize) = 'T' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    86 => {
                        if p_idx >= max_buffer_len {
                            *phoned_word = zend_string_extend(
                                *phoned_word,
                                (2 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                    )
                                    .wrapping_add(max_buffer_len),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                            max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                        }
                        let fresh31 = p_idx;
                        p_idx = p_idx.wrapping_add(1);
                        *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                            .offset(fresh31 as isize) = 'F' as i32 as ::core::ffi::c_char;
                        (**phoned_word).len = p_idx;
                    }
                    87 => {
                        if encode(
                            ({
                                let mut __res: ::core::ffi::c_int = 0;
                                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                    > 1 as usize
                                {
                                    if 0 != 0 {
                                        let mut __c: ::core::ffi::c_int = *word
                                            .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int;
                                        __res = (if __c < -(128 as ::core::ffi::c_int)
                                            || __c > 255 as ::core::ffi::c_int
                                        {
                                            __c as __int32_t
                                        } else {
                                            *(*__ctype_toupper_loc()).offset(__c as isize)
                                        })
                                            as ::core::ffi::c_int;
                                    } else {
                                        __res = toupper(
                                            *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                                as ::core::ffi::c_int,
                                        );
                                    }
                                } else {
                                    __res = *(*__ctype_toupper_loc()).offset(
                                        *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int
                                            as isize,
                                    )
                                        as ::core::ffi::c_int;
                                }
                                __res
                            }) as ::core::ffi::c_char,
                        ) as ::core::ffi::c_int
                            & 1 as ::core::ffi::c_int
                            != 0
                        {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh32 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh32 as isize) = 'W' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    88 => {
                        if p_idx >= max_buffer_len {
                            *phoned_word = zend_string_extend(
                                *phoned_word,
                                (2 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                    )
                                    .wrapping_add(max_buffer_len),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                            max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                        }
                        let fresh33 = p_idx;
                        p_idx = p_idx.wrapping_add(1);
                        *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                            .offset(fresh33 as isize) = 'K' as i32 as ::core::ffi::c_char;
                        (**phoned_word).len = p_idx;
                        if p_idx >= max_buffer_len {
                            *phoned_word = zend_string_extend(
                                *phoned_word,
                                (2 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                    )
                                    .wrapping_add(max_buffer_len),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                            max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                        }
                        let fresh34 = p_idx;
                        p_idx = p_idx.wrapping_add(1);
                        *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                            .offset(fresh34 as isize) = 'S' as i32 as ::core::ffi::c_char;
                        (**phoned_word).len = p_idx;
                    }
                    89 => {
                        if encode(
                            ({
                                let mut __res: ::core::ffi::c_int = 0;
                                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize
                                    > 1 as usize
                                {
                                    if 0 != 0 {
                                        let mut __c: ::core::ffi::c_int = *word
                                            .offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int;
                                        __res = (if __c < -(128 as ::core::ffi::c_int)
                                            || __c > 255 as ::core::ffi::c_int
                                        {
                                            __c as __int32_t
                                        } else {
                                            *(*__ctype_toupper_loc()).offset(__c as isize)
                                        })
                                            as ::core::ffi::c_int;
                                    } else {
                                        __res = toupper(
                                            *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                                as ::core::ffi::c_int,
                                        );
                                    }
                                } else {
                                    __res = *(*__ctype_toupper_loc()).offset(
                                        *word.offset(w_idx.wrapping_add(1 as size_t) as isize)
                                            as ::core::ffi::c_int
                                            as isize,
                                    )
                                        as ::core::ffi::c_int;
                                }
                                __res
                            }) as ::core::ffi::c_char,
                        ) as ::core::ffi::c_int
                            & 1 as ::core::ffi::c_int
                            != 0
                        {
                            if p_idx >= max_buffer_len {
                                *phoned_word = zend_string_extend(
                                    *phoned_word,
                                    (2 as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                        )
                                        .wrapping_add(max_buffer_len),
                                    0 as ::core::ffi::c_int != 0,
                                )
                                    as *mut zend_string;
                                max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                            }
                            let fresh35 = p_idx;
                            p_idx = p_idx.wrapping_add(1);
                            *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                                .offset(fresh35 as isize) = 'Y' as i32 as ::core::ffi::c_char;
                            (**phoned_word).len = p_idx;
                        }
                    }
                    90 => {
                        if p_idx >= max_buffer_len {
                            *phoned_word = zend_string_extend(
                                *phoned_word,
                                (2 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                    )
                                    .wrapping_add(max_buffer_len),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                            max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                        }
                        let fresh36 = p_idx;
                        p_idx = p_idx.wrapping_add(1);
                        *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                            .offset(fresh36 as isize) = 'S' as i32 as ::core::ffi::c_char;
                        (**phoned_word).len = p_idx;
                    }
                    70 | 74 | 76 | 77 | 78 | 82 => {
                        if p_idx >= max_buffer_len {
                            *phoned_word = zend_string_extend(
                                *phoned_word,
                                (2 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t
                                    )
                                    .wrapping_add(max_buffer_len),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                            max_buffer_len = max_buffer_len.wrapping_add(2 as size_t);
                        }
                        let fresh37 = p_idx;
                        p_idx = p_idx.wrapping_add(1);
                        *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char)
                            .offset(fresh37 as isize) = curr_letter;
                        (**phoned_word).len = p_idx;
                    }
                    _ => {}
                }
                w_idx = w_idx.wrapping_add(skip_letter as size_t);
            }
        }
        w_idx = w_idx.wrapping_add(1);
    }
    if p_idx == max_buffer_len {
        *phoned_word = zend_string_extend(
            *phoned_word,
            (1 as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_add(max_buffer_len),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        max_buffer_len = max_buffer_len.wrapping_add(1 as size_t);
    }
    *(&raw mut (**phoned_word).val as *mut ::core::ffi::c_char).offset(p_idx as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    (**phoned_word).len = p_idx;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
