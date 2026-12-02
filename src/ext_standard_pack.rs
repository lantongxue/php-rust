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
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}

extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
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
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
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
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_string_concat2(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
    ) -> *mut zend_string;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int8_t = __int8_t;
pub type int16_t = __int16_t;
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
pub type zend_uchar = ::core::ffi::c_uchar;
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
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
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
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
pub type php_pack_endianness = ::core::ffi::c_uint;
pub const PHP_BIG_ENDIAN: php_pack_endianness = 1;
pub const PHP_LITTLE_ENDIAN: php_pack_endianness = 0;
pub type unaligned_uint16_t = uint16_t;
pub type unaligned_uint32_t = uint32_t;
pub type unaligned_uint64_t = uint64_t;
pub type unaligned_uint = ::core::ffi::c_uint;
pub type unaligned_int = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub union Swap64 {
    pub i: uint64_t,
    pub ul: [uint32_t; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union Copy32 {
    pub f: ::core::ffi::c_float,
    pub i: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union Copy64 {
    pub d: ::core::ffi::c_double,
    pub i: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union Copy32_0 {
    pub f: ::core::ffi::c_float,
    pub i: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union Copy64_0 {
    pub d: ::core::ffi::c_double,
    pub i: uint64_t,
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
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
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
    let mut current_block_3: u64;
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        current_block_3 = 18088007599891946824;
    } else {
        current_block_3 = 4644295000439058019;
    }
    match current_block_3 {
        18088007599891946824 => {
            (*p).refcount = (*p).refcount.wrapping_sub(1);
        }
        _ => {}
    };
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_UNEXPECTED_EXTRA_NAMED: ::core::ffi::c_int = 11
    as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    let mut current_block_1: u64;
    if check_null {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        18088007599891946824 => {
            *is_null = 0 as ::core::ffi::c_int != 0;
        }
        _ => {}
    }
    let mut current_block_14: u64;
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_14 = 14916268686031723178;
    } else {
        current_block_14 = 14155750587950065367;
    }
    match current_block_14 {
        14155750587950065367 => {
            let mut current_block_13: u64;
            if check_null as ::core::ffi::c_int != 0
                && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
            {
                current_block_13 = 735147466149431745;
            } else {
                current_block_13 = 7502529970979898288;
            }
            match current_block_13 {
                7502529970979898288 => {
                    let mut current_block_11: u64;
                    if frameless {
                        current_block_11 = 7351195479953500246;
                    } else {
                        current_block_11 = 7815301370352969686;
                    }
                    match current_block_11 {
                        7815301370352969686 => {
                            return zend_parse_arg_long_slow(arg, dest, arg_num);
                        }
                        _ => return zend_flf_parse_arg_long_slow(arg, dest, arg_num),
                    }
                }
                _ => {
                    *is_null = 1 as ::core::ffi::c_int != 0;
                    *dest = 0 as zend_long;
                }
            }
        }
        _ => {
            *dest = (*arg).value.lval;
        }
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
    let mut current_block_10: u64;
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_10 = 18088007599891946824;
    } else {
        current_block_10 = 9188997750422900590;
    }
    match current_block_10 {
        9188997750422900590 => {
            let mut current_block_9: u64;
            if check_null as ::core::ffi::c_int != 0
                && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
            {
                current_block_9 = 8258075665625361029;
            } else {
                current_block_9 = 4988723283678924448;
            }
            match current_block_9 {
                4988723283678924448 => {
                    let mut current_block_7: u64;
                    if frameless {
                        current_block_7 = 715039052867723359;
                    } else {
                        current_block_7 = 735147466149431745;
                    }
                    match current_block_7 {
                        735147466149431745 => {
                            return zend_parse_arg_str_slow(arg, dest, arg_num);
                        }
                        _ => return zend_flf_parse_arg_str_slow(arg, dest, arg_num),
                    }
                }
                _ => {
                    *dest = ::core::ptr::null_mut::<zend_string>();
                }
            }
        }
        _ => {
            *dest = (*arg).value.str_0 as *mut zend_string;
        }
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
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut current_block_1: u64;
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        6239978542346980191 => {}
        _ => return 0 as ::core::ffi::c_int != 0,
    }
    let mut current_block_8: u64;
    if check_null as ::core::ffi::c_int != 0
        && str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_8 = 14916268686031723178;
    } else {
        current_block_8 = 14155750587950065367;
    }
    match current_block_8 {
        14155750587950065367 => {
            *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
            *dest_len = (*str).len;
        }
        _ => {
            *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
            *dest_len = 0 as size_t;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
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
    let mut current_block_1: u64;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        6239978542346980191 => {}
        _ => return ret,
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
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_falloc(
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
    let mut current_block_1: u64;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        6239978542346980191 => {}
        _ => return ret,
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_safe_falloc(
        len,
        1 as size_t,
        0 as size_t,
        persistent,
        fallible,
    );
    let mut current_block_1: u64;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        6239978542346980191 => {}
        _ => return ::core::ptr::null_mut::<zend_string>(),
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    let mut current_block_6: u64;
    if len > 1 as size_t {
        current_block_6 = 18088007599891946824;
    } else {
        current_block_6 = 9188997750422900590;
    }
    match current_block_6 {
        9188997750422900590 => {
            let mut current_block_5: u64;
            if len == 0 as size_t {
                current_block_5 = 6239978542346980191;
            } else {
                current_block_5 = 16559507199688588974;
            }
            match current_block_5 {
                16559507199688588974 => {
                    return zend_one_char_string[*str as zend_uchar as usize];
                }
                _ => return zend_empty_string,
            }
        }
        _ => return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible),
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_init_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_string {
    return zend_string_finit_fast(str, len, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    let mut current_block_9: u64;
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        current_block_9 = 18088007599891946824;
    } else {
        current_block_9 = 14523784380283086299;
    }
    match current_block_9 {
        18088007599891946824 => {
            let mut current_block_7: u64;
            if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
                current_block_7 = 9386390421034826751;
            } else {
                current_block_7 = 10879442775620481940;
            }
            match current_block_7 {
                9386390421034826751 => {
                    let mut current_block_5: u64;
                    if persistent {
                        current_block_5 = 16668937799742929182;
                    } else {
                        current_block_5 = 12237857397564741460;
                    }
                    match current_block_5 {
                        12237857397564741460 => {
                            _efree(s as *mut ::core::ffi::c_void);
                        }
                        _ => {
                            free(s as *mut ::core::ffi::c_void);
                        }
                    }
                }
                _ => {}
            }
        }
        _ => {}
    };
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    let mut current_block_10: u64;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_10 = 792017965103506125;
    } else {
        current_block_10 = 9386390421034826751;
    }
    match current_block_10 {
        792017965103506125 => return 0 as ::core::ffi::c_int != 0,
        _ => {
            let mut current_block_9: u64;
            if (*tmp as ::core::ffi::c_int) < '0' as i32 {
                current_block_9 = 8258075665625361029;
            } else {
                current_block_9 = 6937071982253665452;
            }
            match current_block_9 {
                8258075665625361029 => {
                    let mut current_block_3: u64;
                    if *tmp as ::core::ffi::c_int != '-' as i32 {
                        current_block_3 = 14155750587950065367;
                    } else {
                        current_block_3 = 17778012151635330486;
                    }
                    match current_block_3 {
                        17778012151635330486 => {}
                        _ => return 0 as ::core::ffi::c_int != 0,
                    }
                    tmp = tmp.offset(1);
                    let mut current_block_7: u64;
                    if *tmp as ::core::ffi::c_int > '9' as i32
                        || (*tmp as ::core::ffi::c_int) < '0' as i32
                    {
                        current_block_7 = 15240798224410183470;
                    } else {
                        current_block_7 = 2473556513754201174;
                    }
                    match current_block_7 {
                        2473556513754201174 => {}
                        _ => return 0 as ::core::ffi::c_int != 0,
                    }
                }
                _ => {}
            }
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    let mut current_block_3: u64;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        current_block_3 = 792017965103506125;
    } else {
        current_block_3 = 9386390421034826751;
    }
    match current_block_3 {
        9386390421034826751 => return zend_hash_update(ht, key, pData),
        _ => return zend_hash_index_update(ht, idx, pData),
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_double(mut op: *const zval) -> ::core::ffi::c_double {
    return if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.dval
    } else {
        zval_get_double_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    let mut current_block_4: u64;
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_4 = 18088007599891946824;
    } else {
        current_block_4 = 9188997750422900590;
    }
    match current_block_4 {
        9188997750422900590 => {
            *tmp = zval_get_string_func(op);
            return *tmp;
        }
        _ => {
            *tmp = ::core::ptr::null_mut::<zend_string>();
            return (*op).value.str_0 as *mut zend_string;
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    let mut current_block_1: u64;
    if !tmp.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        18088007599891946824 => {
            zend_string_release_ex(
                tmp as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        _ => {}
    };
}
#[inline(always)]
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    let mut current_block_1: u64;
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 16668937799742929182;
    }
    match current_block_1 {
        16668937799742929182 => {}
        _ => return 1 as ::core::ffi::c_int != 0,
    }
    return _try_convert_to_string(op);
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    *buf = '\0' as i32 as ::core::ffi::c_char;
    loop {
        buf = buf.offset(-1);
        *buf = (num.wrapping_rem(10 as zend_ulong) as ::core::ffi::c_char
            as ::core::ffi::c_int + '0' as i32) as ::core::ffi::c_char;
        num = num.wrapping_div(10 as zend_ulong);
        if !(num > 0 as zend_ulong) {
            break;
        }
    }
    return buf;
}
pub const MACHINE_LITTLE_ENDIAN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn php_pack(
    mut val: *const zval,
    mut size: size_t,
    mut endianness: php_pack_endianness,
    mut output: *mut ::core::ffi::c_char,
) {
    let mut zl: zend_ulong = zval_get_long(val as *const zval) as zend_ulong;
    let mut current_block_3: u64;
    if (endianness as ::core::ffi::c_uint
        == PHP_LITTLE_ENDIAN as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int != MACHINE_LITTLE_ENDIAN
    {
        current_block_3 = 792017965103506125;
    } else {
        current_block_3 = 4644295000439058019;
    }
    match current_block_3 {
        792017965103506125 => {
            zl = zl.swap_bytes() as zend_ulong;
            zl
                >>= (::core::mem::size_of::<zend_ulong>() as usize)
                    .wrapping_sub(size as usize)
                    .wrapping_mul(8 as usize);
        }
        _ => {}
    }
    memcpy(
        output as *mut ::core::ffi::c_void,
        &raw mut zl as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        size,
    );
}
#[inline]
unsafe extern "C" fn php_pack_reverse_int16(mut arg: uint16_t) -> uint16_t {
    return ((arg as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
        << 8 as ::core::ffi::c_int
        | arg as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
            & 0xff as ::core::ffi::c_int) as uint16_t;
}
#[inline]
unsafe extern "C" fn php_pack_reverse_int32(mut arg: uint32_t) -> uint32_t {
    return arg.swap_bytes();
}
#[inline]
unsafe extern "C" fn php_pack_reverse_int64(mut arg: uint64_t) -> uint64_t {
    let mut tmp: Swap64 = Swap64 { i: 0 };
    let mut result: Swap64 = Swap64 { i: 0 };
    tmp.i = arg;
    result.ul[0 as ::core::ffi::c_int as usize] = php_pack_reverse_int32(
        tmp.ul[1 as ::core::ffi::c_int as usize],
    );
    result.ul[1 as ::core::ffi::c_int as usize] = php_pack_reverse_int32(
        tmp.ul[0 as ::core::ffi::c_int as usize],
    );
    return result.i;
}
unsafe extern "C" fn php_pack_copy_float(
    mut is_little_endian: ::core::ffi::c_int,
    mut dst: *mut ::core::ffi::c_void,
    mut f: ::core::ffi::c_float,
) {
    let mut m: Copy32 = Copy32 { f: 0. };
    m.f = f;
    let mut current_block_2: u64;
    if is_little_endian == 0 {
        current_block_2 = 10771263883588581193;
    } else {
        current_block_2 = 14155750587950065367;
    }
    match current_block_2 {
        10771263883588581193 => {
            m.i = php_pack_reverse_int32(m.i);
        }
        _ => {}
    }
    memcpy(
        dst,
        &raw mut m.f as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
    );
}
unsafe extern "C" fn php_pack_copy_double(
    mut is_little_endian: ::core::ffi::c_int,
    mut dst: *mut ::core::ffi::c_void,
    mut d: ::core::ffi::c_double,
) {
    let mut m: Copy64 = Copy64 { d: 0. };
    m.d = d;
    let mut current_block_2: u64;
    if is_little_endian == 0 {
        current_block_2 = 10771263883588581193;
    } else {
        current_block_2 = 14155750587950065367;
    }
    match current_block_2 {
        10771263883588581193 => {
            m.i = php_pack_reverse_int64(m.i);
        }
        _ => {}
    }
    memcpy(
        dst,
        &raw mut m.d as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
    );
}
unsafe extern "C" fn php_pack_parse_float(
    mut is_little_endian: ::core::ffi::c_int,
    mut src: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_float {
    let mut m: Copy32_0 = Copy32_0 { f: 0. };
    memcpy(
        &raw mut m.i as *mut ::core::ffi::c_void,
        src,
        ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
    );
    let mut current_block_2: u64;
    if is_little_endian == 0 {
        current_block_2 = 10771263883588581193;
    } else {
        current_block_2 = 14155750587950065367;
    }
    match current_block_2 {
        10771263883588581193 => {
            m.i = php_pack_reverse_int32(m.i);
        }
        _ => {}
    }
    return m.f;
}
unsafe extern "C" fn php_pack_parse_double(
    mut is_little_endian: ::core::ffi::c_int,
    mut src: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_double {
    let mut m: Copy64_0 = Copy64_0 { d: 0. };
    memcpy(
        &raw mut m.i as *mut ::core::ffi::c_void,
        src,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
    );
    let mut current_block_2: u64;
    if is_little_endian == 0 {
        current_block_2 = 10771263883588581193;
    } else {
        current_block_2 = 14155750587950065367;
    }
    match current_block_2 {
        10771263883588581193 => {
            m.i = php_pack_reverse_int64(m.i);
        }
        _ => {}
    }
    return m.d;
}
#[no_mangle]
pub unsafe extern "C" fn zif_pack(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut argv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut num_args: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: size_t = 0;
    let mut currentarg: ::core::ffi::c_int = 0;
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut formatlen: size_t = 0;
    let mut formatcodes: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut formatargs: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    let mut formatcount: size_t = 0 as size_t;
    let mut outputpos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outputsize: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut output: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_52: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_52 = 17860125682698302841;
    } else {
        current_block_52 = 6057473163062296781;
    }
    match current_block_52 {
        17860125682698302841 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 9606288038608642794;
            } else {
                current_block_8 = 15976848397966268834;
            }
            match current_block_8 {
                9606288038608642794 => {
                    zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
                }
                _ => {}
            }
            _error_code = ZPP_ERROR_FAILURE;
        }
        _ => {
            _real_arg = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i = _i.wrapping_add(1);
            if _optional {
                current_block_52 = 5783071609795492627;
            } else {
                current_block_52 = 11298138898191919651;
            }
            match current_block_52 {
                5783071609795492627 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_52 = 11441799814184323368;
                    } else {
                        current_block_52 = 11298138898191919651;
                    }
                }
                _ => {}
            }
            match current_block_52 {
                11441799814184323368 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    if !zend_parse_arg_string(
                        _arg,
                        &raw mut format,
                        &raw mut formatlen,
                        0 as ::core::ffi::c_int != 0,
                        _i,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_52 = 12381812505308290051;
                    } else {
                        current_block_52 = 12497913735442871383;
                    }
                    match current_block_52 {
                        12497913735442871383 => {
                            let mut current_block_50: u64;
                            let mut _num_varargs: uint32_t = _num_args
                                .wrapping_sub(_i)
                                .wrapping_sub(0 as uint32_t);
                            let mut current_block_48: u64;
                            if (_num_varargs > 0 as uint32_t) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_48 = 13619784596304402172;
                            } else {
                                current_block_48 = 3689906465960840878;
                            }
                            match current_block_48 {
                                3689906465960840878 => {
                                    argv = ::core::ptr::null_mut::<zval>();
                                    num_args = 0 as ::core::ffi::c_int;
                                }
                                _ => {
                                    argv = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                                    num_args = _num_varargs as ::core::ffi::c_int;
                                    _i = _i.wrapping_add(_num_varargs);
                                    _real_arg = _real_arg.offset(_num_varargs as isize);
                                }
                            }
                            if ((*execute_data).This.u1.type_info
                                & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int)
                                    as uint32_t != 0) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_50 = 8347882395825654554;
                            } else {
                                current_block_50 = 9241535491006583629;
                            }
                            match current_block_50 {
                                8347882395825654554 => {
                                    _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
                                }
                                _ => {}
                            }
                        }
                        _ => {
                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                    }
                }
            }
        }
    }
    let mut current_block_58: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_58 = 17836213544692497527;
    } else {
        current_block_58 = 13125627826496529465;
    }
    match current_block_58 {
        13125627826496529465 => {}
        _ => {
            let mut current_block_55: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_55 = 3546145585875536353;
            } else {
                current_block_55 = 12930649117290160518;
            }
            match current_block_55 {
                3546145585875536353 => {
                    zend_wrong_parameter_error(
                        _error_code,
                        _i,
                        _error,
                        _expected_type,
                        _arg,
                    );
                }
                _ => {}
            }
            return;
        }
    }
    formatcodes = _safe_emalloc(
        formatlen,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        0 as size_t,
    ) as *mut ::core::ffi::c_char;
    formatargs = _safe_emalloc(
        formatlen,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        0 as size_t,
    ) as *mut ::core::ffi::c_int;
    currentarg = 0 as ::core::ffi::c_int;
    i = 0 as size_t;
    while i < formatlen {
        let fresh0 = i;
        i = i.wrapping_add(1);
        let mut code: ::core::ffi::c_char = *format.offset(fresh0 as isize);
        let mut arg: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        let mut current_block_76: u64;
        if i < formatlen {
            current_block_76 = 13484060386966298149;
        } else {
            current_block_76 = 17485376261910781866;
        }
        match current_block_76 {
            13484060386966298149 => {
                let mut c: ::core::ffi::c_char = *format.offset(i as isize);
                let mut current_block_74: u64;
                if c as ::core::ffi::c_int == '*' as i32 {
                    current_block_74 = 7178192492338286402;
                } else {
                    current_block_74 = 7419121793134201633;
                }
                match current_block_74 {
                    7419121793134201633 => {
                        let mut current_block_73: u64;
                        if c as ::core::ffi::c_int >= '0' as i32
                            && c as ::core::ffi::c_int <= '9' as i32
                        {
                            current_block_73 = 4746626699541760585;
                        } else {
                            current_block_73 = 1352918242886884122;
                        }
                        match current_block_73 {
                            4746626699541760585 => {
                                arg = atoi(
                                    format.offset(i as isize) as *mut ::core::ffi::c_char,
                                );
                                while *format.offset(i as isize) as ::core::ffi::c_int
                                    >= '0' as i32
                                    && *format.offset(i as isize) as ::core::ffi::c_int
                                        <= '9' as i32 && i < formatlen
                                {
                                    i = i.wrapping_add(1);
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {
                        arg = -(1 as ::core::ffi::c_int);
                        i = i.wrapping_add(1);
                    }
                }
            }
            _ => {}
        }
        let mut current_block_127: u64;
        match code as ::core::ffi::c_int {
            120 => {
                current_block_127 = 9176215077164454009;
            }
            88 => {
                current_block_127 = 9176215077164454009;
            }
            64 => {
                current_block_127 = 9176215077164454009;
            }
            97 => {
                current_block_127 = 1381957806676197279;
            }
            65 => {
                current_block_127 = 1381957806676197279;
            }
            90 => {
                current_block_127 = 1381957806676197279;
            }
            104 => {
                current_block_127 = 1381957806676197279;
            }
            72 => {
                current_block_127 = 1381957806676197279;
            }
            113 => {
                current_block_127 = 2864760977920837554;
            }
            81 => {
                current_block_127 = 2864760977920837554;
            }
            74 => {
                current_block_127 = 2864760977920837554;
            }
            80 => {
                current_block_127 = 2864760977920837554;
            }
            99 => {
                current_block_127 = 2864760977920837554;
            }
            67 => {
                current_block_127 = 2864760977920837554;
            }
            115 => {
                current_block_127 = 2864760977920837554;
            }
            83 => {
                current_block_127 = 2864760977920837554;
            }
            105 => {
                current_block_127 = 2864760977920837554;
            }
            73 => {
                current_block_127 = 2864760977920837554;
            }
            108 => {
                current_block_127 = 2864760977920837554;
            }
            76 => {
                current_block_127 = 2864760977920837554;
            }
            110 => {
                current_block_127 = 2864760977920837554;
            }
            78 => {
                current_block_127 = 2864760977920837554;
            }
            118 => {
                current_block_127 = 2864760977920837554;
            }
            86 => {
                current_block_127 = 2864760977920837554;
            }
            102 => {
                current_block_127 = 2864760977920837554;
            }
            103 => {
                current_block_127 = 8228259047812606902;
            }
            71 => {
                current_block_127 = 2557657285697125092;
            }
            100 => {
                current_block_127 = 3000501412468808958;
            }
            101 => {
                current_block_127 = 6514539371441177422;
            }
            69 => {
                current_block_127 = 6514539371441177422;
            }
            _ => {
                current_block_127 = 12317274622728158756;
            }
        }
        match current_block_127 {
            12317274622728158756 => {
                _efree(formatcodes as *mut ::core::ffi::c_void);
                _efree(formatargs as *mut ::core::ffi::c_void);
                zend_value_error(
                    b"Type %c: unknown format code\0" as *const u8
                        as *const ::core::ffi::c_char,
                    code as ::core::ffi::c_int,
                );
                return;
            }
            1381957806676197279 => {
                let mut current_block_90: u64;
                if currentarg >= num_args {
                    current_block_90 = 8062065914618164218;
                } else {
                    current_block_90 = 10369920510435091891;
                }
                match current_block_90 {
                    10369920510435091891 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: not enough arguments\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                let mut current_block_105: u64;
                if arg < 0 as ::core::ffi::c_int {
                    current_block_105 = 6014157347423944569;
                } else {
                    current_block_105 = 5265702136860997526;
                }
                match current_block_105 {
                    6014157347423944569 => {
                        let mut current_block_99: u64;
                        if !try_convert_to_string(
                            argv.offset(currentarg as isize) as *mut zval,
                        ) {
                            current_block_99 = 17995254032144898061;
                        } else {
                            current_block_99 = 796174441944384681;
                        }
                        match current_block_99 {
                            796174441944384681 => {}
                            _ => {
                                _efree(formatcodes as *mut ::core::ffi::c_void);
                                _efree(formatargs as *mut ::core::ffi::c_void);
                                return;
                            }
                        }
                        arg = (*(*argv.offset(currentarg as isize)).value.str_0).len
                            as ::core::ffi::c_int;
                        let mut current_block_103: u64;
                        if code as ::core::ffi::c_int == 'Z' as i32 {
                            current_block_103 = 4691324637564808323;
                        } else {
                            current_block_103 = 562309032768341766;
                        }
                        match current_block_103 {
                            4691324637564808323 => {
                                arg += 1;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
                currentarg += 1;
                current_block_127 = 3921975509081277429;
            }
            9176215077164454009 => {
                let mut current_block_80: u64;
                if arg < 0 as ::core::ffi::c_int {
                    current_block_80 = 576355610076403033;
                } else {
                    current_block_80 = 8716029205547827362;
                }
                match current_block_80 {
                    576355610076403033 => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Type %c: '*' ignored\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code as ::core::ffi::c_int,
                        );
                        arg = 1 as ::core::ffi::c_int;
                    }
                    _ => {}
                }
                current_block_127 = 3921975509081277429;
            }
            2864760977920837554 => {
                current_block_127 = 8228259047812606902;
            }
            _ => {}
        }
        match current_block_127 {
            8228259047812606902 => {
                current_block_127 = 2557657285697125092;
            }
            _ => {}
        }
        match current_block_127 {
            2557657285697125092 => {
                current_block_127 = 3000501412468808958;
            }
            _ => {}
        }
        match current_block_127 {
            3000501412468808958 => {
                current_block_127 = 6514539371441177422;
            }
            _ => {}
        }
        match current_block_127 {
            6514539371441177422 => {
                let mut current_block_109: u64;
                if arg < 0 as ::core::ffi::c_int {
                    current_block_109 = 15586796709793571329;
                } else {
                    current_block_109 = 4983594971376015098;
                }
                match current_block_109 {
                    15586796709793571329 => {
                        arg = num_args - currentarg;
                    }
                    _ => {}
                }
                if currentarg > INT_MAX - arg {
                    current_block_127 = 11879370708808832997;
                } else {
                    current_block_127 = 8533724845731836612;
                }
                match current_block_127 {
                    8533724845731836612 => {
                        currentarg += arg;
                        if currentarg > num_args {
                            current_block_127 = 11879370708808832997;
                        } else {
                            current_block_127 = 3921975509081277429;
                        }
                    }
                    _ => {}
                }
                match current_block_127 {
                    3921975509081277429 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: too few arguments\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
            }
            _ => {}
        }
        *formatcodes.offset(formatcount as isize) = code;
        *formatargs.offset(formatcount as isize) = arg;
        formatcount = formatcount.wrapping_add(1);
    }
    let mut current_block_134: u64;
    if currentarg < num_args {
        current_block_134 = 3024573345131975588;
    } else {
        current_block_134 = 14579489411542934868;
    }
    match current_block_134 {
        3024573345131975588 => {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%d arguments unused\0" as *const u8 as *const ::core::ffi::c_char,
                num_args - currentarg,
            );
        }
        _ => {}
    }
    i = 0 as size_t;
    while i < formatcount {
        let mut code_0: ::core::ffi::c_char = *formatcodes.offset(i as isize);
        let mut arg_0: ::core::ffi::c_int = *formatargs.offset(i as isize);
        let mut current_block_230: u64;
        match code_0 as ::core::ffi::c_int {
            104 => {
                current_block_230 = 8991874679327187021;
            }
            72 => {
                current_block_230 = 8991874679327187021;
            }
            97 => {
                current_block_230 = 17368347989169389515;
            }
            65 => {
                current_block_230 = 17368347989169389515;
            }
            90 => {
                current_block_230 = 17368347989169389515;
            }
            99 => {
                current_block_230 = 17368347989169389515;
            }
            67 => {
                current_block_230 = 17368347989169389515;
            }
            120 => {
                current_block_230 = 17368347989169389515;
            }
            115 => {
                current_block_230 = 3274697163799757228;
            }
            83 => {
                current_block_230 = 3274697163799757228;
            }
            110 => {
                current_block_230 = 3274697163799757228;
            }
            118 => {
                current_block_230 = 3274697163799757228;
            }
            105 => {
                current_block_230 = 11766463383648800409;
            }
            73 => {
                current_block_230 = 11766463383648800409;
            }
            108 => {
                current_block_230 = 2241583301939525985;
            }
            76 => {
                current_block_230 = 2241583301939525985;
            }
            78 => {
                current_block_230 = 2241583301939525985;
            }
            86 => {
                current_block_230 = 2241583301939525985;
            }
            113 => {
                current_block_230 = 11576064607511414098;
            }
            81 => {
                current_block_230 = 11576064607511414098;
            }
            74 => {
                current_block_230 = 11576064607511414098;
            }
            80 => {
                current_block_230 = 11576064607511414098;
            }
            102 => {
                current_block_230 = 17935895190395145204;
            }
            103 => {
                current_block_230 = 1023852841213928093;
            }
            71 => {
                current_block_230 = 1023852841213928093;
            }
            100 => {
                current_block_230 = 5997738895719906433;
            }
            101 => {
                current_block_230 = 1099801016976032910;
            }
            69 => {
                current_block_230 = 1099801016976032910;
            }
            88 => {
                current_block_230 = 12515610188400436231;
            }
            64 => {
                current_block_230 = 9760038751804309743;
            }
            _ => {
                current_block_230 = 4497948414247713119;
            }
        }
        match current_block_230 {
            12515610188400436231 => {
                outputpos -= arg_0;
                let mut current_block_228: u64;
                if outputpos < 0 as ::core::ffi::c_int {
                    current_block_228 = 5331008529648877144;
                } else {
                    current_block_228 = 17419946814775977432;
                }
                match current_block_228 {
                    5331008529648877144 => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Type %c: outside of string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_0 as ::core::ffi::c_int,
                        );
                        outputpos = 0 as ::core::ffi::c_int;
                    }
                    _ => {}
                }
                current_block_230 = 4497948414247713119;
            }
            11576064607511414098 => {
                let mut current_block_200: u64;
                if arg_0 < 0 as ::core::ffi::c_int
                    || ((INT_MAX - outputpos) / 8 as ::core::ffi::c_int) < arg_0
                {
                    current_block_200 = 17418136423408909163;
                } else {
                    current_block_200 = 12717620301112128284;
                }
                match current_block_200 {
                    12717620301112128284 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: integer overflow in format string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_0 as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                outputpos += arg_0 * 8 as ::core::ffi::c_int;
                current_block_230 = 4497948414247713119;
            }
            2241583301939525985 => {
                let mut current_block_189: u64;
                if arg_0 < 0 as ::core::ffi::c_int
                    || ((INT_MAX - outputpos) / 4 as ::core::ffi::c_int) < arg_0
                {
                    current_block_189 = 13598848910332274892;
                } else {
                    current_block_189 = 3849035140635207932;
                }
                match current_block_189 {
                    3849035140635207932 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: integer overflow in format string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_0 as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                outputpos += arg_0 * 4 as ::core::ffi::c_int;
                current_block_230 = 4497948414247713119;
            }
            11766463383648800409 => {
                let mut current_block_178: u64;
                if arg_0 < 0 as ::core::ffi::c_int
                    || ((INT_MAX - outputpos)
                        / ::core::mem::size_of::<::core::ffi::c_int>()
                            as ::core::ffi::c_int) < arg_0
                {
                    current_block_178 = 14521667540801688076;
                } else {
                    current_block_178 = 242220637564940144;
                }
                match current_block_178 {
                    242220637564940144 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: integer overflow in format string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_0 as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                outputpos = (outputpos as ::core::ffi::c_ulong)
                    .wrapping_add(
                        (arg_0 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            ) as ::core::ffi::c_ulong,
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
                current_block_230 = 4497948414247713119;
            }
            3274697163799757228 => {
                let mut current_block_167: u64;
                if arg_0 < 0 as ::core::ffi::c_int
                    || ((INT_MAX - outputpos) / 2 as ::core::ffi::c_int) < arg_0
                {
                    current_block_167 = 17294538204572434997;
                } else {
                    current_block_167 = 4183419379601546972;
                }
                match current_block_167 {
                    4183419379601546972 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: integer overflow in format string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_0 as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                outputpos += arg_0 * 2 as ::core::ffi::c_int;
                current_block_230 = 4497948414247713119;
            }
            17368347989169389515 => {
                let mut current_block_156: u64;
                if arg_0 < 0 as ::core::ffi::c_int
                    || ((INT_MAX - outputpos) / 1 as ::core::ffi::c_int) < arg_0
                {
                    current_block_156 = 14957879348977399331;
                } else {
                    current_block_156 = 10784681114964964746;
                }
                match current_block_156 {
                    10784681114964964746 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: integer overflow in format string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_0 as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                outputpos += arg_0 * 1 as ::core::ffi::c_int;
                current_block_230 = 4497948414247713119;
            }
            8991874679327187021 => {
                let mut current_block_145: u64;
                if (arg_0 / 2 as ::core::ffi::c_int + arg_0 % 2 as ::core::ffi::c_int)
                    < 0 as ::core::ffi::c_int
                    || ((INT_MAX - outputpos) / 1 as ::core::ffi::c_int)
                        < arg_0 / 2 as ::core::ffi::c_int
                            + arg_0 % 2 as ::core::ffi::c_int
                {
                    current_block_145 = 13174377073168946860;
                } else {
                    current_block_145 = 4871270227279186910;
                }
                match current_block_145 {
                    4871270227279186910 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: integer overflow in format string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_0 as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                outputpos
                    += (arg_0 / 2 as ::core::ffi::c_int
                        + arg_0 % 2 as ::core::ffi::c_int) * 1 as ::core::ffi::c_int;
                current_block_230 = 4497948414247713119;
            }
            17935895190395145204 => {
                current_block_230 = 1023852841213928093;
            }
            5997738895719906433 => {
                current_block_230 = 1099801016976032910;
            }
            9760038751804309743 => {
                outputpos = arg_0;
                current_block_230 = 4497948414247713119;
            }
            _ => {}
        }
        match current_block_230 {
            1099801016976032910 => {
                let mut current_block_222: u64;
                if arg_0 < 0 as ::core::ffi::c_int
                    || ((INT_MAX - outputpos)
                        / ::core::mem::size_of::<::core::ffi::c_double>()
                            as ::core::ffi::c_int) < arg_0
                {
                    current_block_222 = 8487579351791723214;
                } else {
                    current_block_222 = 12788783625999190409;
                }
                match current_block_222 {
                    12788783625999190409 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: integer overflow in format string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_0 as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                outputpos = (outputpos as ::core::ffi::c_ulong)
                    .wrapping_add(
                        (arg_0 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                            ) as ::core::ffi::c_ulong,
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            1023852841213928093 => {
                let mut current_block_211: u64;
                if arg_0 < 0 as ::core::ffi::c_int
                    || ((INT_MAX - outputpos)
                        / ::core::mem::size_of::<::core::ffi::c_float>()
                            as ::core::ffi::c_int) < arg_0
                {
                    current_block_211 = 3705522161509601321;
                } else {
                    current_block_211 = 5638484086777907119;
                }
                match current_block_211 {
                    5638484086777907119 => {}
                    _ => {
                        _efree(formatcodes as *mut ::core::ffi::c_void);
                        _efree(formatargs as *mut ::core::ffi::c_void);
                        zend_value_error(
                            b"Type %c: integer overflow in format string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_0 as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                outputpos = (outputpos as ::core::ffi::c_ulong)
                    .wrapping_add(
                        (arg_0 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                            ) as ::core::ffi::c_ulong,
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            _ => {}
        }
        let mut current_block_233: u64;
        if outputsize < outputpos {
            current_block_233 = 13198394165140872611;
        } else {
            current_block_233 = 10024259685434459487;
        }
        match current_block_233 {
            13198394165140872611 => {
                outputsize = outputpos;
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    output = zend_string_alloc(outputsize as size_t, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    outputpos = 0 as ::core::ffi::c_int;
    currentarg = 0 as ::core::ffi::c_int;
    i = 0 as size_t;
    while i < formatcount {
        let mut code_1: ::core::ffi::c_char = *formatcodes.offset(i as isize);
        let mut arg_1: ::core::ffi::c_int = *formatargs.offset(i as isize);
        let mut current_block_344: u64;
        match code_1 as ::core::ffi::c_int {
            97 => {
                current_block_344 = 8193737063574930042;
            }
            65 => {
                current_block_344 = 8193737063574930042;
            }
            90 => {
                current_block_344 = 8193737063574930042;
            }
            104 => {
                current_block_344 = 6160215453157368027;
            }
            72 => {
                current_block_344 = 6160215453157368027;
            }
            99 => {
                current_block_344 = 2271630899287063616;
            }
            67 => {
                current_block_344 = 2271630899287063616;
            }
            115 => {
                current_block_344 = 5570191647560941737;
            }
            83 => {
                current_block_344 = 5570191647560941737;
            }
            110 => {
                current_block_344 = 5570191647560941737;
            }
            118 => {
                current_block_344 = 5570191647560941737;
            }
            105 => {
                current_block_344 = 11339351418577264684;
            }
            73 => {
                current_block_344 = 11339351418577264684;
            }
            108 => {
                current_block_344 = 9779573156760539169;
            }
            76 => {
                current_block_344 = 9779573156760539169;
            }
            78 => {
                current_block_344 = 9779573156760539169;
            }
            86 => {
                current_block_344 = 9779573156760539169;
            }
            113 => {
                current_block_344 = 14123347050775008060;
            }
            81 => {
                current_block_344 = 14123347050775008060;
            }
            74 => {
                current_block_344 = 14123347050775008060;
            }
            80 => {
                current_block_344 = 14123347050775008060;
            }
            102 => {
                current_block_344 = 1951962394199537633;
            }
            103 => {
                current_block_344 = 8145001134476292673;
            }
            71 => {
                current_block_344 = 5333604943833105405;
            }
            100 => {
                current_block_344 = 11231108819225936288;
            }
            101 => {
                current_block_344 = 4347182642961927639;
            }
            69 => {
                current_block_344 = 14829938724230399649;
            }
            120 => {
                current_block_344 = 15893502649239305396;
            }
            88 => {
                current_block_344 = 260732247140277322;
            }
            64 => {
                current_block_344 = 3474107573719560061;
            }
            _ => {
                current_block_344 = 11579725430234891816;
            }
        }
        match current_block_344 {
            3474107573719560061 => {
                let mut current_block_342: u64;
                if arg_1 > outputpos {
                    current_block_342 = 7980536299692117337;
                } else {
                    current_block_342 = 11621794873954941966;
                }
                match current_block_342 {
                    7980536299692117337 => {
                        memset(
                            (&raw mut (*output).val as *mut ::core::ffi::c_char)
                                .offset(outputpos as isize) as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_void,
                            '\0' as i32,
                            (arg_1 - outputpos) as size_t,
                        );
                    }
                    _ => {}
                }
                outputpos = arg_1;
            }
            260732247140277322 => {
                outputpos -= arg_1;
                let mut current_block_339: u64;
                if outputpos < 0 as ::core::ffi::c_int {
                    current_block_339 = 8625465213201146391;
                } else {
                    current_block_339 = 17516435607569348500;
                }
                match current_block_339 {
                    8625465213201146391 => {
                        outputpos = 0 as ::core::ffi::c_int;
                    }
                    _ => {}
                }
            }
            15893502649239305396 => {
                memset(
                    (&raw mut (*output).val as *mut ::core::ffi::c_char)
                        .offset(outputpos as isize) as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    '\0' as i32,
                    arg_1 as size_t,
                );
                outputpos += arg_1;
            }
            14123347050775008060 => {
                let mut endianness_1: php_pack_endianness = PHP_LITTLE_ENDIAN;
                let mut current_block_305: u64;
                if code_1 as ::core::ffi::c_int == 'J' as i32 {
                    current_block_305 = 1081720233073713980;
                } else {
                    current_block_305 = 11122898340782283131;
                }
                match current_block_305 {
                    11122898340782283131 => {
                        let mut current_block_304: u64;
                        if code_1 as ::core::ffi::c_int == 'P' as i32 {
                            current_block_304 = 15737493854269785664;
                        } else {
                            current_block_304 = 3316925224002568308;
                        }
                        match current_block_304 {
                            15737493854269785664 => {
                                endianness_1 = PHP_LITTLE_ENDIAN;
                            }
                            _ => {}
                        }
                    }
                    _ => {
                        endianness_1 = PHP_BIG_ENDIAN;
                    }
                }
                loop {
                    let fresh15 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh15 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh16 = currentarg;
                    currentarg = currentarg + 1;
                    php_pack(
                        argv.offset(fresh16 as isize) as *mut zval,
                        8 as size_t,
                        endianness_1,
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char,
                    );
                    outputpos += 8 as ::core::ffi::c_int;
                }
            }
            9779573156760539169 => {
                let mut endianness_0: php_pack_endianness = PHP_LITTLE_ENDIAN;
                let mut current_block_295: u64;
                if code_1 as ::core::ffi::c_int == 'N' as i32 {
                    current_block_295 = 7344615536999694015;
                } else {
                    current_block_295 = 717878598772063298;
                }
                match current_block_295 {
                    717878598772063298 => {
                        let mut current_block_294: u64;
                        if code_1 as ::core::ffi::c_int == 'V' as i32 {
                            current_block_294 = 724040696317447590;
                        } else {
                            current_block_294 = 11911614146017124710;
                        }
                        match current_block_294 {
                            724040696317447590 => {
                                endianness_0 = PHP_LITTLE_ENDIAN;
                            }
                            _ => {}
                        }
                    }
                    _ => {
                        endianness_0 = PHP_BIG_ENDIAN;
                    }
                }
                loop {
                    let fresh13 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh13 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh14 = currentarg;
                    currentarg = currentarg + 1;
                    php_pack(
                        argv.offset(fresh14 as isize) as *mut zval,
                        4 as size_t,
                        endianness_0,
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char,
                    );
                    outputpos += 4 as ::core::ffi::c_int;
                }
            }
            5570191647560941737 => {
                let mut endianness: php_pack_endianness = PHP_LITTLE_ENDIAN;
                let mut current_block_281: u64;
                if code_1 as ::core::ffi::c_int == 'n' as i32 {
                    current_block_281 = 5564518856185825108;
                } else {
                    current_block_281 = 9567781456482637466;
                }
                match current_block_281 {
                    9567781456482637466 => {
                        let mut current_block_280: u64;
                        if code_1 as ::core::ffi::c_int == 'v' as i32 {
                            current_block_280 = 12910424172428147174;
                        } else {
                            current_block_280 = 10453323034968249808;
                        }
                        match current_block_280 {
                            12910424172428147174 => {
                                endianness = PHP_LITTLE_ENDIAN;
                            }
                            _ => {}
                        }
                    }
                    _ => {
                        endianness = PHP_BIG_ENDIAN;
                    }
                }
                loop {
                    let fresh9 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh9 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh10 = currentarg;
                    currentarg = currentarg + 1;
                    php_pack(
                        argv.offset(fresh10 as isize) as *mut zval,
                        2 as size_t,
                        endianness,
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char,
                    );
                    outputpos += 2 as ::core::ffi::c_int;
                }
            }
            6160215453157368027 => {
                let mut nibbleshift: ::core::ffi::c_int = if code_1 as ::core::ffi::c_int
                    == 'h' as i32
                {
                    0 as ::core::ffi::c_int
                } else {
                    4 as ::core::ffi::c_int
                };
                let mut first: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                let mut tmp_str_0: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                let fresh2 = currentarg;
                currentarg = currentarg + 1;
                let mut str_0: *mut zend_string = zval_get_tmp_string(
                    argv.offset(fresh2 as isize) as *mut zval,
                    &raw mut tmp_str_0,
                );
                let mut v: *mut ::core::ffi::c_char = &raw mut (*str_0).val
                    as *mut ::core::ffi::c_char;
                outputpos -= 1;
                let mut current_block_248: u64;
                if arg_1 as size_t > (*str_0).len {
                    current_block_248 = 1030684006266329021;
                } else {
                    current_block_248 = 13114814261106982490;
                }
                match current_block_248 {
                    1030684006266329021 => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Type %c: not enough characters in string\0" as *const u8
                                as *const ::core::ffi::c_char,
                            code_1 as ::core::ffi::c_int,
                        );
                        arg_1 = (*str_0).len as ::core::ffi::c_int;
                    }
                    _ => {}
                }
                loop {
                    let fresh3 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh3 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh4 = v;
                    v = v.offset(1);
                    let mut n: ::core::ffi::c_char = *fresh4;
                    let mut current_block_260: u64;
                    if n as ::core::ffi::c_int >= '0' as i32
                        && n as ::core::ffi::c_int <= '9' as i32
                    {
                        current_block_260 = 2942740671786505091;
                    } else {
                        current_block_260 = 14308887607299961996;
                    }
                    match current_block_260 {
                        14308887607299961996 => {
                            let mut current_block_259: u64;
                            if n as ::core::ffi::c_int >= 'A' as i32
                                && n as ::core::ffi::c_int <= 'F' as i32
                            {
                                current_block_259 = 8709815954996658092;
                            } else {
                                current_block_259 = 1707335883933721018;
                            }
                            match current_block_259 {
                                1707335883933721018 => {
                                    let mut current_block_258: u64;
                                    if n as ::core::ffi::c_int >= 'a' as i32
                                        && n as ::core::ffi::c_int <= 'f' as i32
                                    {
                                        current_block_258 = 3334301343165654039;
                                    } else {
                                        current_block_258 = 2756754640271984560;
                                    }
                                    match current_block_258 {
                                        2756754640271984560 => {
                                            php_error_docref(
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                E_WARNING,
                                                b"Type %c: illegal hex digit %c\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                code_1 as ::core::ffi::c_int,
                                                n as ::core::ffi::c_int,
                                            );
                                            n = 0 as ::core::ffi::c_char;
                                        }
                                        _ => {
                                            n = (n as ::core::ffi::c_int
                                                - ('a' as i32 - 10 as ::core::ffi::c_int))
                                                as ::core::ffi::c_char;
                                        }
                                    }
                                }
                                _ => {
                                    n = (n as ::core::ffi::c_int
                                        - ('A' as i32 - 10 as ::core::ffi::c_int))
                                        as ::core::ffi::c_char;
                                }
                            }
                        }
                        _ => {
                            n = (n as ::core::ffi::c_int - '0' as i32)
                                as ::core::ffi::c_char;
                        }
                    }
                    let mut current_block_265: u64;
                    let fresh5 = first;
                    first = first - 1;
                    if fresh5 != 0 {
                        current_block_265 = 4931126274483841711;
                    } else {
                        current_block_265 = 5790442317025579086;
                    }
                    match current_block_265 {
                        5790442317025579086 => {
                            first = 1 as ::core::ffi::c_int;
                        }
                        _ => {
                            outputpos += 1;
                            *(&raw mut (*output).val as *mut ::core::ffi::c_char)
                                .offset(outputpos as isize) = 0 as ::core::ffi::c_char;
                        }
                    }
                    let ref mut fresh6 = *(&raw mut (*output).val
                        as *mut ::core::ffi::c_char)
                        .offset(outputpos as isize);
                    *fresh6 = (*fresh6 as ::core::ffi::c_int
                        | (n as ::core::ffi::c_int) << nibbleshift)
                        as ::core::ffi::c_char;
                    nibbleshift = nibbleshift + 4 as ::core::ffi::c_int
                        & 7 as ::core::ffi::c_int;
                }
                outputpos += 1;
                zend_tmp_string_release(tmp_str_0);
            }
            8193737063574930042 => {
                let mut arg_cp: size_t = (if code_1 as ::core::ffi::c_int != 'Z' as i32 {
                    arg_1
                } else if 0 as ::core::ffi::c_int > arg_1 - 1 as ::core::ffi::c_int {
                    0 as ::core::ffi::c_int
                } else {
                    arg_1 - 1 as ::core::ffi::c_int
                }) as size_t;
                let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                let fresh1 = currentarg;
                currentarg = currentarg + 1;
                let mut str: *mut zend_string = zval_get_tmp_string(
                    argv.offset(fresh1 as isize) as *mut zval,
                    &raw mut tmp_str,
                );
                memset(
                    (&raw mut (*output).val as *mut ::core::ffi::c_char)
                        .offset(outputpos as isize) as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    if code_1 as ::core::ffi::c_int == 'a' as i32
                        || code_1 as ::core::ffi::c_int == 'Z' as i32
                    {
                        '\0' as i32
                    } else {
                        ' ' as i32
                    },
                    arg_1 as size_t,
                );
                memcpy(
                    (&raw mut (*output).val as *mut ::core::ffi::c_char)
                        .offset(outputpos as isize) as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    &raw mut (*str).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    if (*str).len < arg_cp { (*str).len } else { arg_cp },
                );
                outputpos += arg_1;
                zend_tmp_string_release(tmp_str);
            }
            2271630899287063616 => {
                loop {
                    let fresh7 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh7 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh8 = currentarg;
                    currentarg = currentarg + 1;
                    php_pack(
                        argv.offset(fresh8 as isize) as *mut zval,
                        1 as size_t,
                        PHP_LITTLE_ENDIAN,
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char,
                    );
                    outputpos += 1;
                }
            }
            11339351418577264684 => {
                loop {
                    let fresh11 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh11 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh12 = currentarg;
                    currentarg = currentarg + 1;
                    php_pack(
                        argv.offset(fresh12 as isize) as *mut zval,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        PHP_LITTLE_ENDIAN,
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char,
                    );
                    outputpos = (outputpos as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ::core::mem::size_of::<::core::ffi::c_int>() as usize
                                as ::core::ffi::c_ulong,
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                }
            }
            1951962394199537633 => {
                loop {
                    let fresh17 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh17 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh18 = currentarg;
                    currentarg = currentarg + 1;
                    let mut v_0: ::core::ffi::c_float = zval_get_double(
                        argv.offset(fresh18 as isize) as *mut zval,
                    ) as ::core::ffi::c_float;
                    memcpy(
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        &raw mut v_0 as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                    );
                    outputpos = (outputpos as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ::core::mem::size_of::<::core::ffi::c_float>() as usize
                                as ::core::ffi::c_ulong,
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                }
            }
            8145001134476292673 => {
                loop {
                    let fresh19 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh19 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh20 = currentarg;
                    currentarg = currentarg + 1;
                    let mut v_1: ::core::ffi::c_float = zval_get_double(
                        argv.offset(fresh20 as isize) as *mut zval,
                    ) as ::core::ffi::c_float;
                    php_pack_copy_float(
                        1 as ::core::ffi::c_int,
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        v_1,
                    );
                    outputpos = (outputpos as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ::core::mem::size_of::<::core::ffi::c_float>() as usize
                                as ::core::ffi::c_ulong,
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                }
            }
            5333604943833105405 => {
                loop {
                    let fresh21 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh21 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh22 = currentarg;
                    currentarg = currentarg + 1;
                    let mut v_2: ::core::ffi::c_float = zval_get_double(
                        argv.offset(fresh22 as isize) as *mut zval,
                    ) as ::core::ffi::c_float;
                    php_pack_copy_float(
                        0 as ::core::ffi::c_int,
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        v_2,
                    );
                    outputpos = (outputpos as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ::core::mem::size_of::<::core::ffi::c_float>() as usize
                                as ::core::ffi::c_ulong,
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                }
            }
            11231108819225936288 => {
                loop {
                    let fresh23 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh23 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh24 = currentarg;
                    currentarg = currentarg + 1;
                    let mut v_3: ::core::ffi::c_double = zval_get_double(
                        argv.offset(fresh24 as isize) as *mut zval,
                    );
                    memcpy(
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        &raw mut v_3 as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                    );
                    outputpos = (outputpos as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ::core::mem::size_of::<::core::ffi::c_double>() as usize
                                as ::core::ffi::c_ulong,
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                }
            }
            4347182642961927639 => {
                loop {
                    let fresh25 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh25 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh26 = currentarg;
                    currentarg = currentarg + 1;
                    let mut v_4: ::core::ffi::c_double = zval_get_double(
                        argv.offset(fresh26 as isize) as *mut zval,
                    );
                    php_pack_copy_double(
                        1 as ::core::ffi::c_int,
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        v_4,
                    );
                    outputpos = (outputpos as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ::core::mem::size_of::<::core::ffi::c_double>() as usize
                                as ::core::ffi::c_ulong,
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                }
            }
            14829938724230399649 => {
                loop {
                    let fresh27 = arg_1;
                    arg_1 = arg_1 - 1;
                    if !(fresh27 > 0 as ::core::ffi::c_int) {
                        break;
                    }
                    let fresh28 = currentarg;
                    currentarg = currentarg + 1;
                    let mut v_5: ::core::ffi::c_double = zval_get_double(
                        argv.offset(fresh28 as isize) as *mut zval,
                    );
                    php_pack_copy_double(
                        0 as ::core::ffi::c_int,
                        (&raw mut (*output).val as *mut ::core::ffi::c_char)
                            .offset(outputpos as isize) as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        v_5,
                    );
                    outputpos = (outputpos as ::core::ffi::c_ulong)
                        .wrapping_add(
                            ::core::mem::size_of::<::core::ffi::c_double>() as usize
                                as ::core::ffi::c_ulong,
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                }
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    _efree(formatcodes as *mut ::core::ffi::c_void);
    _efree(formatargs as *mut ::core::ffi::c_void);
    *(&raw mut (*output).val as *mut ::core::ffi::c_char).offset(outputpos as isize) = '\0'
        as i32 as ::core::ffi::c_char;
    (*output).len = outputpos as size_t;
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = output;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_unpack(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut formatarg: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut inputarg: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut formatlen: zend_long = 0;
    let mut inputpos: zend_long = 0;
    let mut inputlen: zend_long = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut offset: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_100 = 1856101646708284338;
    } else {
        current_block_100 = 12039483399334584727;
    }
    match current_block_100 {
        1856101646708284338 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 11050875288958768710;
            } else {
                current_block_8 = 10048703153582371463;
            }
            match current_block_8 {
                11050875288958768710 => {
                    zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
                }
                _ => {}
            }
            _error_code = ZPP_ERROR_FAILURE;
        }
        _ => {
            _real_arg = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i = _i.wrapping_add(1);
            if _optional {
                current_block_100 = 7175849428784450219;
            } else {
                current_block_100 = 5601891728916014340;
            }
            match current_block_100 {
                7175849428784450219 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_100 = 6074735043880891984;
                    } else {
                        current_block_100 = 5601891728916014340;
                    }
                }
                _ => {}
            }
            match current_block_100 {
                6074735043880891984 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    if !zend_parse_arg_str(
                        _arg,
                        &raw mut formatarg,
                        0 as ::core::ffi::c_int != 0,
                        _i,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_100 = 790185930182612747;
                    } else {
                        current_block_100 = 6717214610478484138;
                    }
                    match current_block_100 {
                        790185930182612747 => {
                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                        _ => {
                            _i = _i.wrapping_add(1);
                            if _optional {
                                current_block_100 = 12497913735442871383;
                            } else {
                                current_block_100 = 3689906465960840878;
                            }
                            match current_block_100 {
                                12497913735442871383 => {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_100 = 6074735043880891984;
                                    } else {
                                        current_block_100 = 3689906465960840878;
                                    }
                                }
                                _ => {}
                            }
                            match current_block_100 {
                                6074735043880891984 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_str(
                                        _arg,
                                        &raw mut inputarg,
                                        0 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        current_block_100 = 777662472977924419;
                                    } else {
                                        current_block_100 = 4746626699541760585;
                                    }
                                    match current_block_100 {
                                        4746626699541760585 => {
                                            _optional = 1 as ::core::ffi::c_int != 0;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                current_block_100 = 5658374378798827547;
                                            } else {
                                                current_block_100 = 6033931424626438518;
                                            }
                                            match current_block_100 {
                                                5658374378798827547 => {
                                                    if (_i > _num_args) as ::core::ffi::c_int
                                                        as ::core::ffi::c_long != 0
                                                    {
                                                        current_block_100 = 6074735043880891984;
                                                    } else {
                                                        current_block_100 = 6033931424626438518;
                                                    }
                                                }
                                                _ => {}
                                            }
                                            match current_block_100 {
                                                6074735043880891984 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut offset,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                    {
                                                        current_block_100 = 5700653730392116747;
                                                    } else {
                                                        current_block_100 = 6074735043880891984;
                                                    }
                                                    match current_block_100 {
                                                        6074735043880891984 => {}
                                                        _ => {
                                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                            } else {
                                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                                            }) as zend_expected_type;
                                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        _ => {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    let mut current_block_106: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_106 = 2904036176499606090;
    } else {
        current_block_106 = 4751196792806374320;
    }
    match current_block_106 {
        4751196792806374320 => {}
        _ => {
            let mut current_block_103: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_103 = 14851765859726653900;
            } else {
                current_block_103 = 3812947724376655173;
            }
            match current_block_103 {
                14851765859726653900 => {
                    zend_wrong_parameter_error(
                        _error_code,
                        _i,
                        _error,
                        _expected_type,
                        _arg,
                    );
                }
                _ => {}
            }
            return;
        }
    }
    format = &raw mut (*formatarg).val as *mut ::core::ffi::c_char;
    formatlen = (*formatarg).len as zend_long;
    input = &raw mut (*inputarg).val as *mut ::core::ffi::c_char;
    inputlen = (*inputarg).len as zend_long;
    inputpos = 0 as zend_long;
    let mut current_block_121: u64;
    if offset < 0 as zend_long || offset > inputlen {
        current_block_121 = 12543410360505780601;
    } else {
        current_block_121 = 13253659531982233645;
    }
    match current_block_121 {
        13253659531982233645 => {}
        _ => {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be contained in argument #2 ($data)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    input = input.offset(offset as isize);
    inputlen -= offset;
    let mut __arr_2: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.arr = __arr_2 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    loop {
        let fresh29 = formatlen;
        formatlen = formatlen - 1;
        if fresh29 > 0 as zend_long {
            current_block = 3042404941205427226;
        } else {
            current_block = 10245939215942870705;
        }
        match current_block {
            10245939215942870705 => {
                return;
            }
            _ => {
                let fresh30 = format;
                format = format.offset(1);
                let mut type_0: ::core::ffi::c_char = *fresh30;
                let mut repetitions: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                let mut argb: ::core::ffi::c_int = 0;
                let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut namelen: ::core::ffi::c_int = 0;
                let mut size: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut current_block_152: u64;
                if formatlen > 0 as zend_long {
                    current_block_152 = 7244994750255146185;
                } else {
                    current_block_152 = 2884634553824165030;
                }
                match current_block_152 {
                    7244994750255146185 => {
                        let mut c: ::core::ffi::c_char = *format;
                        let mut current_block_150: u64;
                        if c as ::core::ffi::c_int >= '0' as i32
                            && c as ::core::ffi::c_int <= '9' as i32
                        {
                            current_block_150 = 6988365858197790817;
                        } else {
                            current_block_150 = 2222055338596505704;
                        }
                        match current_block_150 {
                            2222055338596505704 => {
                                let mut current_block_149: u64;
                                if c as ::core::ffi::c_int == '*' as i32 {
                                    current_block_149 = 16974974966130203269;
                                } else {
                                    current_block_149 = 7999014830792590863;
                                }
                                match current_block_149 {
                                    16974974966130203269 => {
                                        repetitions = -(1 as ::core::ffi::c_int);
                                        format = format.offset(1);
                                        formatlen -= 1;
                                    }
                                    _ => {}
                                }
                            }
                            _ => {
                                *__errno_location() = 0 as ::core::ffi::c_int;
                                let mut tmp: ::core::ffi::c_long = strtol(
                                    format,
                                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                    10 as ::core::ffi::c_int,
                                );
                                let mut current_block_138: u64;
                                if *__errno_location() != 0
                                    || tmp < INT_MIN as ::core::ffi::c_long
                                    || tmp > INT_MAX as ::core::ffi::c_long
                                {
                                    current_block_138 = 1966075811433896587;
                                } else {
                                    current_block_138 = 14714495436747744489;
                                }
                                match current_block_138 {
                                    14714495436747744489 => {}
                                    _ => {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"Type %c: integer overflow\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            type_0 as ::core::ffi::c_int,
                                        );
                                        zend_array_destroy(
                                            (*return_value).value.arr as *mut HashTable,
                                        );
                                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                        return;
                                    }
                                }
                                repetitions = tmp as ::core::ffi::c_int;
                                while formatlen > 0 as zend_long
                                    && *format as ::core::ffi::c_int >= '0' as i32
                                    && *format as ::core::ffi::c_int <= '9' as i32
                                {
                                    format = format.offset(1);
                                    formatlen -= 1;
                                }
                            }
                        }
                    }
                    _ => {}
                }
                name = format;
                argb = repetitions;
                while formatlen > 0 as zend_long
                    && *format as ::core::ffi::c_int != '/' as i32
                {
                    formatlen -= 1;
                    format = format.offset(1);
                }
                namelen = format.offset_from(name) as ::core::ffi::c_long
                    as ::core::ffi::c_int;
                let mut current_block_161: u64;
                if namelen > 200 as ::core::ffi::c_int {
                    current_block_161 = 15993708482136914563;
                } else {
                    current_block_161 = 2544535129495155983;
                }
                match current_block_161 {
                    15993708482136914563 => {
                        namelen = 200 as ::core::ffi::c_int;
                    }
                    _ => {}
                }
                let mut current_block_185: u64;
                match type_0 as ::core::ffi::c_int {
                    88 => {
                        current_block_185 = 1090732661102451400;
                    }
                    64 => {
                        current_block_185 = 2754738251920144159;
                    }
                    97 => {
                        current_block_185 = 12898871772486283202;
                    }
                    65 => {
                        current_block_185 = 12898871772486283202;
                    }
                    90 => {
                        current_block_185 = 12898871772486283202;
                    }
                    104 => {
                        current_block_185 = 13101830364343415603;
                    }
                    72 => {
                        current_block_185 = 13101830364343415603;
                    }
                    99 => {
                        current_block_185 = 6494398333693750973;
                    }
                    67 => {
                        current_block_185 = 6494398333693750973;
                    }
                    120 => {
                        current_block_185 = 6494398333693750973;
                    }
                    115 => {
                        current_block_185 = 7542457949501375050;
                    }
                    83 => {
                        current_block_185 = 7542457949501375050;
                    }
                    110 => {
                        current_block_185 = 7542457949501375050;
                    }
                    118 => {
                        current_block_185 = 7542457949501375050;
                    }
                    105 => {
                        current_block_185 = 1486730133821000355;
                    }
                    73 => {
                        current_block_185 = 1486730133821000355;
                    }
                    108 => {
                        current_block_185 = 12042504575190143072;
                    }
                    76 => {
                        current_block_185 = 12042504575190143072;
                    }
                    78 => {
                        current_block_185 = 12042504575190143072;
                    }
                    86 => {
                        current_block_185 = 12042504575190143072;
                    }
                    113 => {
                        current_block_185 = 9852929206700596229;
                    }
                    81 => {
                        current_block_185 = 9852929206700596229;
                    }
                    74 => {
                        current_block_185 = 9852929206700596229;
                    }
                    80 => {
                        current_block_185 = 9852929206700596229;
                    }
                    102 => {
                        current_block_185 = 2026191899525940128;
                    }
                    103 => {
                        current_block_185 = 2026191899525940128;
                    }
                    71 => {
                        current_block_185 = 2026191899525940128;
                    }
                    100 => {
                        current_block_185 = 9733850751125162432;
                    }
                    101 => {
                        current_block_185 = 9733850751125162432;
                    }
                    69 => {
                        current_block_185 = 9733850751125162432;
                    }
                    _ => {
                        current_block_185 = 17307989359427644065;
                    }
                }
                match current_block_185 {
                    9733850751125162432 => {
                        size = ::core::mem::size_of::<::core::ffi::c_double>()
                            as ::core::ffi::c_int;
                    }
                    13101830364343415603 => {
                        size = (if repetitions > 0 as ::core::ffi::c_int {
                            (repetitions as ::core::ffi::c_uint)
                                .wrapping_add(1 as ::core::ffi::c_uint)
                                .wrapping_div(2 as ::core::ffi::c_uint)
                        } else {
                            repetitions as ::core::ffi::c_uint
                        }) as ::core::ffi::c_int;
                        repetitions = 1 as ::core::ffi::c_int;
                    }
                    12898871772486283202 => {
                        size = repetitions;
                        repetitions = 1 as ::core::ffi::c_int;
                    }
                    1090732661102451400 => {
                        size = -(1 as ::core::ffi::c_int);
                        let mut current_block_166: u64;
                        if repetitions < 0 as ::core::ffi::c_int {
                            current_block_166 = 16370256166828671058;
                        } else {
                            current_block_166 = 12129449210080749085;
                        }
                        match current_block_166 {
                            16370256166828671058 => {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Type %c: '*' ignored\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    type_0 as ::core::ffi::c_int,
                                );
                                repetitions = 1 as ::core::ffi::c_int;
                            }
                            _ => {}
                        }
                    }
                    2754738251920144159 => {
                        size = 0 as ::core::ffi::c_int;
                    }
                    6494398333693750973 => {
                        size = 1 as ::core::ffi::c_int;
                    }
                    7542457949501375050 => {
                        size = 2 as ::core::ffi::c_int;
                    }
                    1486730133821000355 => {
                        size = ::core::mem::size_of::<::core::ffi::c_int>()
                            as ::core::ffi::c_int;
                    }
                    12042504575190143072 => {
                        size = 4 as ::core::ffi::c_int;
                    }
                    9852929206700596229 => {
                        size = 8 as ::core::ffi::c_int;
                    }
                    2026191899525940128 => {
                        size = ::core::mem::size_of::<::core::ffi::c_float>()
                            as ::core::ffi::c_int;
                    }
                    _ => {
                        zend_value_error(
                            b"Invalid format type %c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            type_0 as ::core::ffi::c_int,
                        );
                        return;
                    }
                }
                i = 0 as ::core::ffi::c_int;
                loop {
                    if !(i != repetitions) {
                        current_block = 583050819838508811;
                        break;
                    }
                    let mut current_block_193: u64;
                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                            as ::core::ffi::c_uint) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block_193 = 5131379528150656272;
                    } else {
                        current_block_193 = 4367030874028593650;
                    }
                    match current_block_193 {
                        4367030874028593650 => {}
                        _ => return,
                    }
                    let mut current_block_203: u64;
                    if size != 0 as ::core::ffi::c_int
                        && size != -(1 as ::core::ffi::c_int)
                        && ((INT_MAX - size + 1 as ::core::ffi::c_int) as zend_long)
                            < inputpos
                    {
                        current_block_203 = 14244298717249035578;
                    } else {
                        current_block_203 = 8147588656546899898;
                    }
                    match current_block_203 {
                        8147588656546899898 => {}
                        _ => {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Type %c: integer overflow\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                type_0 as ::core::ffi::c_int,
                            );
                            zend_array_destroy(
                                (*return_value).value.arr as *mut HashTable,
                            );
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                    }
                    if inputpos + size as zend_long <= inputlen {
                        current_block = 5638484086777907119;
                    } else {
                        current_block = 3166194604430448652;
                    }
                    match current_block {
                        3166194604430448652 => {
                            if repetitions < 0 as ::core::ffi::c_int {
                                current_block = 583050819838508811;
                                break;
                            } else {
                                current_block = 14746962079989953473;
                                break;
                            }
                        }
                        _ => {
                            let mut real_name: *mut zend_string = ::core::ptr::null_mut::<
                                zend_string,
                            >();
                            let mut long_key: zend_long = 0 as zend_long;
                            let mut val: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            let mut current_block_212: u64;
                            if namelen == 0 as ::core::ffi::c_int {
                                current_block_212 = 10257223768985283691;
                            } else {
                                current_block_212 = 17809788131590720680;
                            }
                            match current_block_212 {
                                17809788131590720680 => {
                                    let mut current_block_211: u64;
                                    if repetitions == 1 as ::core::ffi::c_int {
                                        current_block_211 = 7868909573868156133;
                                    } else {
                                        current_block_211 = 382537808568233274;
                                    }
                                    match current_block_211 {
                                        382537808568233274 => {
                                            let mut buf: [::core::ffi::c_char; 21] = [0; 21];
                                            let mut res: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
                                                (&raw mut buf as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                                            as isize,
                                                    )
                                                    .offset(-(1 as ::core::ffi::c_int as isize)),
                                                (i + 1 as ::core::ffi::c_int) as zend_ulong,
                                            );
                                            let mut digits: size_t = (&raw mut buf
                                                as *mut ::core::ffi::c_char)
                                                .offset(
                                                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                                        as isize,
                                                )
                                                .offset(-(1 as ::core::ffi::c_int as isize))
                                                .offset_from(res) as ::core::ffi::c_long as size_t;
                                            real_name = zend_string_concat2(
                                                name,
                                                namelen as size_t,
                                                res,
                                                digits,
                                            ) as *mut zend_string;
                                        }
                                        _ => {
                                            real_name = zend_string_init_fast(name, namelen as size_t)
                                                as *mut zend_string;
                                        }
                                    }
                                }
                                _ => {
                                    real_name = ::core::ptr::null_mut::<zend_string>();
                                    long_key = (i + 1 as ::core::ffi::c_int) as zend_long;
                                }
                            }
                            match type_0 as ::core::ffi::c_int {
                                97 => {
                                    current_block = 11510301253690344784;
                                }
                                65 => {
                                    current_block = 10376002978872739088;
                                }
                                90 => {
                                    current_block = 1851490986684842406;
                                }
                                104 => {
                                    current_block = 5790442317025579086;
                                }
                                72 => {
                                    current_block = 5790442317025579086;
                                }
                                99 => {
                                    current_block = 2586761515552907063;
                                }
                                67 => {
                                    current_block = 12244237646329523438;
                                }
                                115 => {
                                    current_block = 8532640521427827642;
                                }
                                83 => {
                                    current_block = 17956801532370621909;
                                }
                                110 => {
                                    current_block = 13414698980101651879;
                                }
                                118 => {
                                    current_block = 1081720233073713980;
                                }
                                105 => {
                                    current_block = 16939695527935133926;
                                }
                                73 => {
                                    current_block = 2093145933725580773;
                                }
                                108 => {
                                    current_block = 15546595215314261500;
                                }
                                76 => {
                                    current_block = 2605705369098303135;
                                }
                                78 => {
                                    current_block = 1542171724652100931;
                                }
                                86 => {
                                    current_block = 9515898595149488324;
                                }
                                113 => {
                                    current_block = 13015316781559259937;
                                }
                                81 => {
                                    current_block = 7622715836807480;
                                }
                                74 => {
                                    current_block = 13882881560181513485;
                                }
                                80 => {
                                    current_block = 3842749721932025293;
                                }
                                102 => {
                                    current_block = 4399261114818020013;
                                }
                                103 => {
                                    current_block = 12129132212789297774;
                                }
                                71 => {
                                    current_block = 12206623960750259486;
                                }
                                100 => {
                                    current_block = 8789707514821117824;
                                }
                                101 => {
                                    current_block = 5893336221169207599;
                                }
                                69 => {
                                    current_block = 10066646996736658063;
                                }
                                120 => {
                                    current_block = 88184663573335329;
                                }
                                88 => {
                                    current_block = 18429263214360582399;
                                }
                                64 => {
                                    current_block = 10165599912075638647;
                                }
                                _ => {
                                    current_block = 4660169784392089448;
                                }
                            }
                            match current_block {
                                5790442317025579086 => {
                                    let mut len_2: zend_long = (inputlen - inputpos)
                                        * 2 as zend_long;
                                    let mut nibbleshift: ::core::ffi::c_int = if type_0
                                        as ::core::ffi::c_int == 'h' as i32
                                    {
                                        0 as ::core::ffi::c_int
                                    } else {
                                        4 as ::core::ffi::c_int
                                    };
                                    let mut first: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                                    let mut buf_0: *mut zend_string = ::core::ptr::null_mut::<
                                        zend_string,
                                    >();
                                    let mut ipos: zend_long = 0;
                                    let mut opos: zend_long = 0;
                                    let mut current_block_257: u64;
                                    if size > INT_MAX / 2 as ::core::ffi::c_int {
                                        current_block_257 = 651423095317721733;
                                    } else {
                                        current_block_257 = 5790857258831596080;
                                    }
                                    match current_block_257 {
                                        5790857258831596080 => {}
                                        _ => {
                                            let mut current_block_249: u64;
                                            if !real_name.is_null() {
                                                current_block_249 = 11573789974424595537;
                                            } else {
                                                current_block_249 = 6936584767197543976;
                                            }
                                            match current_block_249 {
                                                11573789974424595537 => {
                                                    zend_string_release_ex(
                                                        real_name as *mut zend_string,
                                                        false_0 != 0,
                                                    );
                                                }
                                                _ => {}
                                            }
                                            zend_argument_value_error(
                                                1 as uint32_t,
                                                b"repeater must be less than or equal to %d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                INT_MAX / 2 as ::core::ffi::c_int,
                                            );
                                            return;
                                        }
                                    }
                                    let mut current_block_260: u64;
                                    if size >= 0 as ::core::ffi::c_int
                                        && len_2 > (size * 2 as ::core::ffi::c_int) as zend_long
                                    {
                                        current_block_260 = 10632679619850208969;
                                    } else {
                                        current_block_260 = 11475295656646479480;
                                    }
                                    match current_block_260 {
                                        10632679619850208969 => {
                                            len_2 = (size * 2 as ::core::ffi::c_int) as zend_long;
                                        }
                                        _ => {}
                                    }
                                    let mut current_block_263: u64;
                                    if len_2 > 0 as zend_long && argb > 0 as ::core::ffi::c_int
                                    {
                                        current_block_263 = 5570191647560941737;
                                    } else {
                                        current_block_263 = 13493279574219925475;
                                    }
                                    match current_block_263 {
                                        5570191647560941737 => {
                                            len_2 -= (argb % 2 as ::core::ffi::c_int) as zend_long;
                                        }
                                        _ => {}
                                    }
                                    buf_0 = zend_string_alloc(
                                        len_2 as size_t,
                                        0 as ::core::ffi::c_int != 0,
                                    ) as *mut zend_string;
                                    opos = 0 as zend_long;
                                    ipos = opos;
                                    while opos < len_2 {
                                        let mut cc: ::core::ffi::c_char = (*input
                                            .offset((inputpos + ipos) as isize) as ::core::ffi::c_int
                                            >> nibbleshift & 0xf as ::core::ffi::c_int)
                                            as ::core::ffi::c_char;
                                        let mut current_block_270: u64;
                                        if (cc as ::core::ffi::c_int) < 10 as ::core::ffi::c_int {
                                            current_block_270 = 6531417090144833949;
                                        } else {
                                            current_block_270 = 13402219065571537302;
                                        }
                                        match current_block_270 {
                                            13402219065571537302 => {
                                                cc = (cc as ::core::ffi::c_int
                                                    + ('a' as i32 - 10 as ::core::ffi::c_int))
                                                    as ::core::ffi::c_char;
                                            }
                                            _ => {
                                                cc = (cc as ::core::ffi::c_int + '0' as i32)
                                                    as ::core::ffi::c_char;
                                            }
                                        }
                                        *(&raw mut (*buf_0).val as *mut ::core::ffi::c_char)
                                            .offset(opos as isize) = cc;
                                        nibbleshift = nibbleshift + 4 as ::core::ffi::c_int
                                            & 7 as ::core::ffi::c_int;
                                        let mut current_block_276: u64;
                                        let fresh31 = first;
                                        first = first - 1;
                                        if fresh31 == 0 as ::core::ffi::c_int {
                                            current_block_276 = 15712984148872257586;
                                        } else {
                                            current_block_276 = 3032802682590045922;
                                        }
                                        match current_block_276 {
                                            15712984148872257586 => {
                                                ipos += 1;
                                                first = 1 as ::core::ffi::c_int;
                                            }
                                            _ => {}
                                        }
                                        opos += 1;
                                    }
                                    *(&raw mut (*buf_0).val as *mut ::core::ffi::c_char)
                                        .offset(len_2 as isize) = '\0' as i32
                                        as ::core::ffi::c_char;
                                    let mut __z_6: *mut zval = &raw mut val;
                                    let mut __s_2: *mut zend_string = buf_0;
                                    (*__z_6).value.str_0 = __s_2 as *mut zend_string;
                                    (*__z_6).u1.type_info = (if zval_gc_flags(
                                        (*__s_2).gc.u.type_info,
                                    ) & IS_STR_INTERNED as uint32_t != 0
                                    {
                                        IS_INTERNED_STRING_EX
                                    } else {
                                        IS_STRING_EX
                                    }) as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                1851490986684842406 => {
                                    let mut s: zend_long = 0;
                                    let mut len_1: zend_long = inputlen - inputpos;
                                    let mut current_block_236: u64;
                                    if size >= 0 as ::core::ffi::c_int
                                        && len_1 > size as zend_long
                                    {
                                        current_block_236 = 3304481414499905106;
                                    } else {
                                        current_block_236 = 8290903746318812978;
                                    }
                                    match current_block_236 {
                                        3304481414499905106 => {
                                            len_1 = size as zend_long;
                                        }
                                        _ => {}
                                    }
                                    size = len_1 as ::core::ffi::c_int;
                                    s = 0 as zend_long;
                                    while s < len_1 {
                                        if *input.offset((inputpos + s) as isize)
                                            as ::core::ffi::c_int == '\0' as i32
                                        {
                                            break;
                                        }
                                        s += 1;
                                    }
                                    len_1 = s;
                                    let mut __z_5: *mut zval = &raw mut val;
                                    let mut __s_1: *mut zend_string = zend_string_init(
                                        input.offset(inputpos as isize) as *mut ::core::ffi::c_char,
                                        len_1 as size_t,
                                        0 as ::core::ffi::c_int != 0,
                                    ) as *mut zend_string;
                                    (*__z_5).value.str_0 = __s_1 as *mut zend_string;
                                    (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                10376002978872739088 => {
                                    let mut len_0: zend_long = inputlen - inputpos;
                                    let mut current_block_225: u64;
                                    if size >= 0 as ::core::ffi::c_int
                                        && len_0 > size as zend_long
                                    {
                                        current_block_225 = 12691661418490471423;
                                    } else {
                                        current_block_225 = 16221891950104054966;
                                    }
                                    match current_block_225 {
                                        12691661418490471423 => {
                                            len_0 = size as zend_long;
                                        }
                                        _ => {}
                                    }
                                    size = len_0 as ::core::ffi::c_int;
                                    loop {
                                        len_0 -= 1;
                                        if !(len_0 >= 0 as zend_long) {
                                            break;
                                        }
                                        if *input.offset((inputpos + len_0) as isize)
                                            as ::core::ffi::c_int != '\0' as i32
                                            && *input.offset((inputpos + len_0) as isize)
                                                as ::core::ffi::c_int != ' ' as i32
                                            && *input.offset((inputpos + len_0) as isize)
                                                as ::core::ffi::c_int != '\t' as i32
                                            && *input.offset((inputpos + len_0) as isize)
                                                as ::core::ffi::c_int != '\r' as i32
                                            && *input.offset((inputpos + len_0) as isize)
                                                as ::core::ffi::c_int != '\n' as i32
                                        {
                                            break;
                                        }
                                    }
                                    let mut __z_4: *mut zval = &raw mut val;
                                    let mut __s_0: *mut zend_string = zend_string_init(
                                        input.offset(inputpos as isize) as *mut ::core::ffi::c_char,
                                        (len_0 + 1 as zend_long) as size_t,
                                        0 as ::core::ffi::c_int != 0,
                                    ) as *mut zend_string;
                                    (*__z_4).value.str_0 = __s_0 as *mut zend_string;
                                    (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                11510301253690344784 => {
                                    let mut len: zend_long = inputlen - inputpos;
                                    let mut current_block_215: u64;
                                    if size >= 0 as ::core::ffi::c_int
                                        && len > size as zend_long
                                    {
                                        current_block_215 = 3173376877683785480;
                                    } else {
                                        current_block_215 = 5331008529648877144;
                                    }
                                    match current_block_215 {
                                        3173376877683785480 => {
                                            len = size as zend_long;
                                        }
                                        _ => {}
                                    }
                                    size = len as ::core::ffi::c_int;
                                    let mut __z_3: *mut zval = &raw mut val;
                                    let mut __s: *mut zend_string = zend_string_init(
                                        input.offset(inputpos as isize) as *mut ::core::ffi::c_char,
                                        len as size_t,
                                        0 as ::core::ffi::c_int != 0,
                                    ) as *mut zend_string;
                                    (*__z_3).value.str_0 = __s as *mut zend_string;
                                    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                10165599912075638647 => {
                                    let mut current_block_368: u64;
                                    if repetitions as zend_long <= inputlen {
                                        current_block_368 = 18235805397382255183;
                                    } else {
                                        current_block_368 = 14590436189056541866;
                                    }
                                    match current_block_368 {
                                        14590436189056541866 => {
                                            php_error_docref(
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                E_WARNING,
                                                b"Type %c: outside of string\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                type_0 as ::core::ffi::c_int,
                                            );
                                        }
                                        _ => {
                                            inputpos = repetitions as zend_long;
                                        }
                                    }
                                    i = repetitions - 1 as ::core::ffi::c_int;
                                    current_block = 88184663573335329;
                                }
                                2586761515552907063 => {
                                    current_block = 12244237646329523438;
                                }
                                8532640521427827642 => {
                                    current_block = 17956801532370621909;
                                }
                                16939695527935133926 => {
                                    current_block = 2093145933725580773;
                                }
                                15546595215314261500 => {
                                    current_block = 2605705369098303135;
                                }
                                13015316781559259937 => {
                                    current_block = 7622715836807480;
                                }
                                4399261114818020013 => {
                                    current_block = 12129132212789297774;
                                }
                                8789707514821117824 => {
                                    current_block = 5893336221169207599;
                                }
                                18429263214360582399 => {
                                    let mut current_block_363: u64;
                                    if inputpos < size as zend_long {
                                        current_block_363 = 2589719962955437281;
                                    } else {
                                        current_block_363 = 11680472455783059333;
                                    }
                                    match current_block_363 {
                                        2589719962955437281 => {
                                            inputpos = -size as zend_long;
                                            i = repetitions - 1 as ::core::ffi::c_int;
                                            let mut current_block_361: u64;
                                            if repetitions >= 0 as ::core::ffi::c_int {
                                                current_block_361 = 4492410755057838308;
                                            } else {
                                                current_block_361 = 17974453745576340751;
                                            }
                                            match current_block_361 {
                                                4492410755057838308 => {
                                                    php_error_docref(
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                        E_WARNING,
                                                        b"Type %c: outside of string\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        type_0 as ::core::ffi::c_int,
                                                    );
                                                }
                                                _ => {}
                                            }
                                        }
                                        _ => {}
                                    }
                                    current_block = 88184663573335329;
                                }
                                _ => {}
                            }
                            match current_block {
                                2093145933725580773 => {
                                    let mut v_1: zend_long = 0;
                                    let mut current_block_304: u64;
                                    if type_0 as ::core::ffi::c_int == 'i' as i32 {
                                        current_block_304 = 15932507887445511105;
                                    } else {
                                        current_block_304 = 17854146808697783763;
                                    }
                                    match current_block_304 {
                                        17854146808697783763 => {
                                            let mut x_2: ::core::ffi::c_uint = *(input
                                                .offset(inputpos as isize) as *mut ::core::ffi::c_char
                                                as *mut unaligned_uint);
                                            v_1 = x_2 as zend_long;
                                        }
                                        _ => {
                                            let mut x_1: ::core::ffi::c_int = *(input
                                                .offset(inputpos as isize) as *mut ::core::ffi::c_char
                                                as *mut unaligned_int);
                                            v_1 = x_1 as zend_long;
                                        }
                                    }
                                    let mut __z_9: *mut zval = &raw mut val;
                                    (*__z_9).value.lval = v_1;
                                    (*__z_9).u1.type_info = IS_LONG as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                12244237646329523438 => {
                                    let mut x: uint8_t = *input.offset(inputpos as isize)
                                        as uint8_t;
                                    let mut v: zend_long = (if type_0 as ::core::ffi::c_int
                                        == 'c' as i32
                                    {
                                        x as int8_t as ::core::ffi::c_int
                                    } else {
                                        x as ::core::ffi::c_int
                                    }) as zend_long;
                                    let mut __z_7: *mut zval = &raw mut val;
                                    (*__z_7).value.lval = v;
                                    (*__z_7).u1.type_info = IS_LONG as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                17956801532370621909 => {
                                    current_block = 13414698980101651879;
                                }
                                2605705369098303135 => {
                                    current_block = 1542171724652100931;
                                }
                                7622715836807480 => {
                                    current_block = 13882881560181513485;
                                }
                                12129132212789297774 => {
                                    current_block = 12206623960750259486;
                                }
                                5893336221169207599 => {
                                    current_block = 10066646996736658063;
                                }
                                _ => {}
                            }
                            match current_block {
                                12206623960750259486 => {
                                    let mut v_4: ::core::ffi::c_float = 0.;
                                    let mut current_block_340: u64;
                                    if type_0 as ::core::ffi::c_int == 'g' as i32 {
                                        current_block_340 = 18756706017703369;
                                    } else {
                                        current_block_340 = 14785121481331406365;
                                    }
                                    match current_block_340 {
                                        14785121481331406365 => {
                                            let mut current_block_339: u64;
                                            if type_0 as ::core::ffi::c_int == 'G' as i32 {
                                                current_block_339 = 6242410460559147859;
                                            } else {
                                                current_block_339 = 16523110432356427750;
                                            }
                                            match current_block_339 {
                                                16523110432356427750 => {
                                                    memcpy(
                                                        &raw mut v_4 as *mut ::core::ffi::c_void,
                                                        input.offset(inputpos as isize) as *mut ::core::ffi::c_char
                                                            as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                                                    );
                                                }
                                                _ => {
                                                    v_4 = php_pack_parse_float(
                                                        0 as ::core::ffi::c_int,
                                                        input.offset(inputpos as isize) as *mut ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                            }
                                        }
                                        _ => {
                                            v_4 = php_pack_parse_float(
                                                1 as ::core::ffi::c_int,
                                                input.offset(inputpos as isize) as *mut ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                    }
                                    let mut __z_12: *mut zval = &raw mut val;
                                    (*__z_12).value.dval = v_4 as ::core::ffi::c_double;
                                    (*__z_12).u1.type_info = IS_DOUBLE as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                10066646996736658063 => {
                                    let mut v_5: ::core::ffi::c_double = 0.;
                                    let mut current_block_352: u64;
                                    if type_0 as ::core::ffi::c_int == 'e' as i32 {
                                        current_block_352 = 3114942136873673699;
                                    } else {
                                        current_block_352 = 6933632730686445085;
                                    }
                                    match current_block_352 {
                                        6933632730686445085 => {
                                            let mut current_block_351: u64;
                                            if type_0 as ::core::ffi::c_int == 'E' as i32 {
                                                current_block_351 = 5537925605363743233;
                                            } else {
                                                current_block_351 = 7621687701095090519;
                                            }
                                            match current_block_351 {
                                                7621687701095090519 => {
                                                    memcpy(
                                                        &raw mut v_5 as *mut ::core::ffi::c_void,
                                                        input.offset(inputpos as isize) as *mut ::core::ffi::c_char
                                                            as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                    );
                                                }
                                                _ => {
                                                    v_5 = php_pack_parse_double(
                                                        0 as ::core::ffi::c_int,
                                                        input.offset(inputpos as isize) as *mut ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                            }
                                        }
                                        _ => {
                                            v_5 = php_pack_parse_double(
                                                1 as ::core::ffi::c_int,
                                                input.offset(inputpos as isize) as *mut ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                    }
                                    let mut __z_13: *mut zval = &raw mut val;
                                    (*__z_13).value.dval = v_5;
                                    (*__z_13).u1.type_info = IS_DOUBLE as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                13414698980101651879 => {
                                    current_block = 1081720233073713980;
                                }
                                1542171724652100931 => {
                                    current_block = 9515898595149488324;
                                }
                                13882881560181513485 => {
                                    current_block = 3842749721932025293;
                                }
                                _ => {}
                            }
                            match current_block {
                                1081720233073713980 => {
                                    let mut v_0: zend_long = 0 as zend_long;
                                    let mut x_0: uint16_t = *(input.offset(inputpos as isize)
                                        as *mut ::core::ffi::c_char as *mut unaligned_uint16_t);
                                    let mut current_block_295: u64;
                                    if type_0 as ::core::ffi::c_int == 's' as i32 {
                                        current_block_295 = 8084098569347008842;
                                    } else {
                                        current_block_295 = 12092145755723610434;
                                    }
                                    match current_block_295 {
                                        12092145755723610434 => {
                                            let mut current_block_294: u64;
                                            if type_0 as ::core::ffi::c_int == 'n' as i32
                                                && MACHINE_LITTLE_ENDIAN != 0
                                                || type_0 as ::core::ffi::c_int == 'v' as i32
                                                    && MACHINE_LITTLE_ENDIAN == 0
                                            {
                                                current_block_294 = 3536664247912028633;
                                            } else {
                                                current_block_294 = 1435546461801644322;
                                            }
                                            match current_block_294 {
                                                1435546461801644322 => {
                                                    v_0 = x_0 as zend_long;
                                                }
                                                _ => {
                                                    v_0 = php_pack_reverse_int16(x_0) as zend_long;
                                                }
                                            }
                                        }
                                        _ => {
                                            v_0 = x_0 as int16_t as zend_long;
                                        }
                                    }
                                    let mut __z_8: *mut zval = &raw mut val;
                                    (*__z_8).value.lval = v_0;
                                    (*__z_8).u1.type_info = IS_LONG as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                9515898595149488324 => {
                                    let mut v_2: zend_long = 0 as zend_long;
                                    let mut x_3: uint32_t = *(input.offset(inputpos as isize)
                                        as *mut ::core::ffi::c_char as *mut unaligned_uint32_t);
                                    let mut current_block_316: u64;
                                    if type_0 as ::core::ffi::c_int == 'l' as i32 {
                                        current_block_316 = 335333200949739881;
                                    } else {
                                        current_block_316 = 15462824429697920828;
                                    }
                                    match current_block_316 {
                                        15462824429697920828 => {
                                            let mut current_block_315: u64;
                                            if type_0 as ::core::ffi::c_int == 'N' as i32
                                                && MACHINE_LITTLE_ENDIAN != 0
                                                || type_0 as ::core::ffi::c_int == 'V' as i32
                                                    && MACHINE_LITTLE_ENDIAN == 0
                                            {
                                                current_block_315 = 6864193049208701015;
                                            } else {
                                                current_block_315 = 1297461190301222800;
                                            }
                                            match current_block_315 {
                                                1297461190301222800 => {
                                                    v_2 = x_3 as zend_long;
                                                }
                                                _ => {
                                                    v_2 = php_pack_reverse_int32(x_3) as zend_long;
                                                }
                                            }
                                        }
                                        _ => {
                                            v_2 = x_3 as int32_t as zend_long;
                                        }
                                    }
                                    let mut __z_10: *mut zval = &raw mut val;
                                    (*__z_10).value.lval = v_2;
                                    (*__z_10).u1.type_info = IS_LONG as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                3842749721932025293 => {
                                    let mut v_3: zend_long = 0 as zend_long;
                                    let mut x_4: uint64_t = *(input.offset(inputpos as isize)
                                        as *mut ::core::ffi::c_char as *mut unaligned_uint64_t);
                                    let mut current_block_328: u64;
                                    if type_0 as ::core::ffi::c_int == 'q' as i32 {
                                        current_block_328 = 14898553815918780345;
                                    } else {
                                        current_block_328 = 546940871662744802;
                                    }
                                    match current_block_328 {
                                        546940871662744802 => {
                                            let mut current_block_327: u64;
                                            if type_0 as ::core::ffi::c_int == 'J' as i32
                                                && MACHINE_LITTLE_ENDIAN != 0
                                                || type_0 as ::core::ffi::c_int == 'P' as i32
                                                    && MACHINE_LITTLE_ENDIAN == 0
                                            {
                                                current_block_327 = 778403239630769426;
                                            } else {
                                                current_block_327 = 1510140456329041497;
                                            }
                                            match current_block_327 {
                                                1510140456329041497 => {
                                                    v_3 = x_4 as zend_long;
                                                }
                                                _ => {
                                                    v_3 = php_pack_reverse_int64(x_4) as zend_long;
                                                }
                                            }
                                        }
                                        _ => {
                                            v_3 = x_4 as int64_t as zend_long;
                                        }
                                    }
                                    let mut __z_11: *mut zval = &raw mut val;
                                    (*__z_11).value.lval = v_3;
                                    (*__z_11).u1.type_info = IS_LONG as uint32_t;
                                    current_block = 4660169784392089448;
                                }
                                _ => {}
                            }
                            match current_block {
                                4660169784392089448 => {
                                    let mut current_block_374: u64;
                                    if !real_name.is_null() {
                                        current_block_374 = 11924925386998228636;
                                    } else {
                                        current_block_374 = 1771714053403391377;
                                    }
                                    match current_block_374 {
                                        1771714053403391377 => {
                                            zend_hash_index_update(
                                                (*return_value).value.arr as *mut HashTable,
                                                long_key as zend_ulong,
                                                &raw mut val,
                                            );
                                        }
                                        _ => {
                                            zend_symtable_update(
                                                (*return_value).value.arr as *mut HashTable,
                                                real_name as *mut zend_string,
                                                &raw mut val,
                                            );
                                        }
                                    }
                                }
                                _ => {}
                            }
                            let mut current_block_377: u64;
                            if !real_name.is_null() {
                                current_block_377 = 2757691970708669645;
                            } else {
                                current_block_377 = 8478868103403534984;
                            }
                            match current_block_377 {
                                2757691970708669645 => {
                                    zend_string_release_ex(
                                        real_name as *mut zend_string,
                                        false_0 != 0,
                                    );
                                }
                                _ => {}
                            }
                            inputpos += size as zend_long;
                            let mut current_block_384: u64;
                            if inputpos < 0 as zend_long {
                                current_block_384 = 13627136301151064941;
                            } else {
                                current_block_384 = 13501381506521612307;
                            }
                            match current_block_384 {
                                13627136301151064941 => {
                                    let mut current_block_381: u64;
                                    if size != -(1 as ::core::ffi::c_int) {
                                        current_block_381 = 1396549568163370148;
                                    } else {
                                        current_block_381 = 17847220481164753212;
                                    }
                                    match current_block_381 {
                                        1396549568163370148 => {
                                            php_error_docref(
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                E_WARNING,
                                                b"Type %c: outside of string\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                type_0 as ::core::ffi::c_int,
                                            );
                                        }
                                        _ => {}
                                    }
                                    inputpos = 0 as zend_long;
                                }
                                _ => {}
                            }
                            i += 1;
                        }
                    }
                }
                match current_block {
                    14746962079989953473 => {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Type %c: not enough input values, need %d values but only %ld %s provided\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            type_0 as ::core::ffi::c_int,
                            size,
                            inputlen - inputpos,
                            if inputlen - inputpos == 1 as zend_long {
                                b"was\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"were\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                        zend_array_destroy((*return_value).value.arr as *mut HashTable);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    _ => {
                        let mut current_block_397: u64;
                        if formatlen > 0 as zend_long {
                            current_block_397 = 1612856697791180553;
                        } else {
                            current_block_397 = 14645616717571567077;
                        }
                        match current_block_397 {
                            1612856697791180553 => {
                                formatlen -= 1;
                                format = format.offset(1);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
