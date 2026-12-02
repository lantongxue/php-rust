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
pub struct _zend_unserialize_data {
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_zval_get_legacy_type(arg: *const zval) -> *mut zend_string;
    fn zend_is_callable_ex(
        callable: *mut zval,
        object: *mut zend_object,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
        fcc: *mut zend_fcall_info_cache,
        error: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn zend_is_iterable(iterable: *const zval) -> bool;
    fn zend_is_countable(countable: *const zval) -> bool;
    fn zend_try_assign_typed_ref(
        ref_0: *mut zend_reference,
        zv: *mut zval,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_str(
        ref_0: *mut zend_reference,
        str: *mut zend_string,
    ) -> zend_result;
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
    fn zend_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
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
    fn zend_flf_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    fn _convert_to_string(op: *mut zval);
    fn convert_to_long(op: *mut zval);
    fn convert_to_double(op: *mut zval);
    fn convert_to_null(op: *mut zval);
    fn convert_to_boolean(op: *mut zval);
    fn convert_to_array(op: *mut zval);
    fn convert_to_object(op: *mut zval);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_rsrc_list_get_rsrc_type(
        res: *mut zend_resource,
    ) -> *const ::core::ffi::c_char;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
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
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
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
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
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
pub const ZEND_ACC_ANON_CLASS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_CALLABLE_CHECK_SYNTAX_ONLY: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool_ex(
    mut arg: *const zval,
    mut dest: *mut bool,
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
    let mut current_block_17: u64;
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_17 = 14916268686031723178;
    } else {
        current_block_17 = 14155750587950065367;
    }
    match current_block_17 {
        14155750587950065367 => {
            let mut current_block_16: u64;
            if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                current_block_16 = 735147466149431745;
            } else {
                current_block_16 = 7502529970979898288;
            }
            match current_block_16 {
                7502529970979898288 => {
                    let mut current_block_15: u64;
                    if check_null as ::core::ffi::c_int != 0
                        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
                    {
                        current_block_15 = 2473556513754201174;
                    } else {
                        current_block_15 = 4906268039856690917;
                    }
                    match current_block_15 {
                        4906268039856690917 => {
                            let mut current_block_13: u64;
                            if frameless {
                                current_block_13 = 13183875560443969876;
                            } else {
                                current_block_13 = 1394248824506584008;
                            }
                            match current_block_13 {
                                1394248824506584008 => {
                                    return zend_parse_arg_bool_slow(arg, dest, arg_num);
                                }
                                _ => return zend_flf_parse_arg_bool_slow(arg, dest, arg_num),
                            }
                        }
                        _ => {
                            *is_null = 1 as ::core::ffi::c_int != 0;
                            *dest = 0 as ::core::ffi::c_int != 0;
                        }
                    }
                }
                _ => {
                    *dest = 0 as ::core::ffi::c_int != 0;
                }
            }
        }
        _ => {
            *dest = 1 as ::core::ffi::c_int != 0;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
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
unsafe extern "C" fn zend_parse_arg_array_ht(
    mut arg: *const zval,
    mut dest: *mut *mut HashTable,
    mut check_null: bool,
    mut or_object: bool,
    mut separate: bool,
) -> bool {
    let mut current_block_15: u64;
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_15 = 18088007599891946824;
    } else {
        current_block_15 = 9188997750422900590;
    }
    match current_block_15 {
        9188997750422900590 => {
            let mut current_block_14: u64;
            if or_object as ::core::ffi::c_int != 0
                && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                current_block_14 = 8258075665625361029;
            } else {
                current_block_14 = 4988723283678924448;
            }
            match current_block_14 {
                4988723283678924448 => {
                    let mut current_block_13: u64;
                    if check_null as ::core::ffi::c_int != 0
                        && (zval_get_type(arg) as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                    {
                        current_block_13 = 13183875560443969876;
                    } else {
                        current_block_13 = 1394248824506584008;
                    }
                    match current_block_13 {
                        1394248824506584008 => return 0 as ::core::ffi::c_int != 0,
                        _ => {
                            *dest = ::core::ptr::null_mut::<HashTable>();
                        }
                    }
                }
                _ => {
                    let mut zobj: *mut zend_object = (*arg).value.obj
                        as *mut zend_object;
                    let mut current_block_6: u64;
                    if separate as ::core::ffi::c_int != 0
                        && !(*zobj).properties.is_null()
                        && (zend_gc_refcount(&raw mut (*(*zobj).properties).gc)
                            > 1 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                    {
                        current_block_6 = 16658872821858055392;
                    } else {
                        current_block_6 = 7351195479953500246;
                    }
                    match current_block_6 {
                        16658872821858055392 => {
                            let mut current_block_3: u64;
                            if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                    as uint32_t == 0) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_3 = 17778012151635330486;
                            } else {
                                current_block_3 = 15427931788582360902;
                            }
                            match current_block_3 {
                                17778012151635330486 => {
                                    zend_gc_delref(&raw mut (*(*zobj).properties).gc);
                                }
                                _ => {}
                            }
                            (*zobj).properties = zend_array_dup((*zobj).properties);
                        }
                        _ => {}
                    }
                    *dest = (*(*zobj).handlers)
                        .get_properties
                        .expect("non-null function pointer")(zobj);
                }
            }
        }
        _ => {
            *dest = (*arg).value.arr as *mut HashTable;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if check_null as ::core::ffi::c_int != 0
        && (zval_get_type(arg) as ::core::ffi::c_int == 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    let mut current_block_1: u64;
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        18088007599891946824 => {
            zend_gc_addref(&raw mut (*s).gc);
        }
        _ => {}
    }
    return s;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_is_list(mut array: *const zend_array) -> bool {
    let mut expected_idx: zend_ulong = 0 as zend_ulong;
    let mut num_idx: zend_ulong = 0;
    let mut str_idx: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut current_block_1: u64;
    if zend_hash_num_elements(array as *const HashTable) == 0 as uint32_t {
        current_block_1 = 16668937799742929182;
    } else {
        current_block_1 = 14916268686031723178;
    }
    match current_block_1 {
        14916268686031723178 => {}
        _ => return 1 as ::core::ffi::c_int != 0,
    }
    let mut current_block_32: u64;
    if (*array).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
        current_block_32 = 16658872821858055392;
    } else {
        current_block_32 = 10680521327981672866;
    }
    match current_block_32 {
        10680521327981672866 => {
            let mut __ht_0: *const HashTable = array as *const HashTable;
            let mut _p: *mut Bucket = (*__ht_0)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_0: *const Bucket = (*__ht_0)
                .c2rust_unnamed
                .arData
                .offset((*__ht_0).nNumUsed as isize);
            let mut current_block_28: u64;
            while _p != _end_0 as *mut Bucket {
                let mut _z_0: *mut zval = &raw mut (*_p).val;
                let mut current_block_20: u64;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    current_block_20 = 5634871135123216486;
                } else {
                    current_block_20 = 2719512138335094285;
                }
                match current_block_20 {
                    5634871135123216486 => {
                        _z_0 = (*_z_0).value.zv;
                    }
                    _ => {}
                }
                if (zval_get_type(_z_0) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    current_block_28 = 2668756484064249700;
                } else {
                    current_block_28 = 11057878835866523405;
                }
                match current_block_28 {
                    11057878835866523405 => {
                        num_idx = (*_p).h;
                        str_idx = (*_p).key as *mut zend_string;
                        let mut current_block_26: u64;
                        if !str_idx.is_null()
                            || {
                                let fresh1 = expected_idx;
                                expected_idx = expected_idx.wrapping_add(1);
                                num_idx != fresh1
                            }
                        {
                            current_block_26 = 1608152415753874203;
                        } else {
                            current_block_26 = 5689316957504528238;
                        }
                        match current_block_26 {
                            5689316957504528238 => {}
                            _ => return 0 as ::core::ffi::c_int != 0,
                        }
                    }
                    _ => {}
                }
                _p = _p.offset(1);
            }
        }
        _ => {
            let mut current_block_4: u64;
            if (*array).nNumUsed == (*array).nNumOfElements {
                current_block_4 = 17179679302217393232;
            } else {
                current_block_4 = 15240798224410183470;
            }
            match current_block_4 {
                15240798224410183470 => {}
                _ => return 1 as ::core::ffi::c_int != 0,
            }
            let mut __ht: *const HashTable = array as *const HashTable;
            let mut _idx: zend_ulong = 0 as zend_ulong;
            let mut _z: *mut zval = (*__ht)
                .c2rust_unnamed
                .arPacked
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end: *mut zval = (*__ht)
                .c2rust_unnamed
                .arPacked
                .offset((*__ht).nNumUsed as isize);
            let mut current_block_13: u64;
            while _z != _end {
                if (zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    current_block_13 = 1394248824506584008;
                } else {
                    current_block_13 = 5399440093318478209;
                }
                match current_block_13 {
                    5399440093318478209 => {
                        num_idx = _idx;
                        let mut current_block_11: u64;
                        let fresh0 = expected_idx;
                        expected_idx = expected_idx.wrapping_add(1);
                        if num_idx != fresh0 {
                            current_block_11 = 12800627514080957624;
                        } else {
                            current_block_11 = 10048703153582371463;
                        }
                        match current_block_11 {
                            10048703153582371463 => {}
                            _ => return 0 as ::core::ffi::c_int != 0,
                        }
                    }
                    _ => {}
                }
                _z = _z.offset(1);
                _idx = _idx.wrapping_add(1);
            }
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
    mut oflow_info: *mut ::core::ffi::c_int,
    mut trailing_data: *mut bool,
) -> uint8_t {
    let mut current_block_1: u64;
    if *str as ::core::ffi::c_int > '9' as i32 {
        current_block_1 = 18088007599891946824;
    } else {
        current_block_1 = 16668937799742929182;
    }
    match current_block_1 {
        16668937799742929182 => {}
        _ => return 0 as uint8_t,
    }
    return _is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    );
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
) -> uint8_t {
    return is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<bool>(),
    );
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
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_gettype(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut type_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 7746791466490516765;
    } else {
        current_block_40 = 7976072742316086414;
    }
    match current_block_40 {
        7746791466490516765 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 12209867499936983673;
            } else {
                current_block_8 = 12800627514080957624;
            }
            match current_block_8 {
                12209867499936983673 => {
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
                current_block_40 = 5689001924483802034;
            } else {
                current_block_40 = 13797916685926291137;
            }
            match current_block_40 {
                5689001924483802034 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 790185930182612747;
                    } else {
                        current_block_40 = 13797916685926291137;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                790185930182612747 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut arg,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1356832168064818221;
    } else {
        current_block_46 = 12497913735442871383;
    }
    match current_block_46 {
        12497913735442871383 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 9441801433784995173;
            } else {
                current_block_43 = 1345366029464561491;
            }
            match current_block_43 {
                9441801433784995173 => {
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
    type_0 = zend_zval_get_legacy_type(arg);
    let mut current_block_70: u64;
    if !type_0.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_70 = 5891011138178424807;
    } else {
        current_block_70 = 11793792312832361944;
    }
    match current_block_70 {
        11793792312832361944 => {
            let mut _s: *const ::core::ffi::c_char = b"unknown type\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut __z_1: *mut zval = return_value;
            let mut __s_0: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s_0 as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            return;
        }
        _ => {
            let mut __z_0: *mut zval = return_value;
            let mut __s: *mut zend_string = type_0;
            (*__z_0).value.str_0 = __s as *mut zend_string;
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_get_debug_type(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 7746791466490516765;
    } else {
        current_block_40 = 7976072742316086414;
    }
    match current_block_40 {
        7746791466490516765 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 12209867499936983673;
            } else {
                current_block_8 = 12800627514080957624;
            }
            match current_block_8 {
                12209867499936983673 => {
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
                current_block_40 = 5689001924483802034;
            } else {
                current_block_40 = 13797916685926291137;
            }
            match current_block_40 {
                5689001924483802034 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 790185930182612747;
                    } else {
                        current_block_40 = 13797916685926291137;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                790185930182612747 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut arg,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1356832168064818221;
    } else {
        current_block_46 = 12497913735442871383;
    }
    match current_block_46 {
        12497913735442871383 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 9441801433784995173;
            } else {
                current_block_43 = 1345366029464561491;
            }
            match current_block_43 {
                9441801433784995173 => {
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
    let mut current_block_139: u64;
    match zval_get_type(arg) as ::core::ffi::c_int {
        IS_NULL => {
            current_block_139 = 10145224805622778301;
        }
        IS_FALSE => {
            current_block_139 = 2271630899287063616;
        }
        IS_TRUE => {
            current_block_139 = 2271630899287063616;
        }
        IS_LONG => {
            current_block_139 = 5797802864119861872;
        }
        IS_DOUBLE => {
            current_block_139 = 4397402611402296748;
        }
        IS_STRING => {
            current_block_139 = 698770982361775276;
        }
        IS_ARRAY => {
            current_block_139 = 4704174108053076319;
        }
        IS_OBJECT => {
            current_block_139 = 15138602300822412080;
        }
        IS_RESOURCE => {
            current_block_139 = 12342977673874274104;
        }
        _ => {
            current_block_139 = 730695342669786740;
        }
    }
    match current_block_139 {
        730695342669786740 => {
            let mut __z_10: *mut zval = return_value;
            let mut __s_9: *mut zend_string = *zend_known_strings
                .offset(ZEND_STR_UNKNOWN as ::core::ffi::c_int as isize)
                as *mut zend_string;
            (*__z_10).value.str_0 = __s_9 as *mut zend_string;
            (*__z_10).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
        10145224805622778301 => {
            let mut __z_0: *mut zval = return_value;
            let mut __s: *mut zend_string = *zend_known_strings
                .offset(ZEND_STR_NULL_LOWERCASE as ::core::ffi::c_int as isize)
                as *mut zend_string;
            (*__z_0).value.str_0 = __s as *mut zend_string;
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
        2271630899287063616 => {
            let mut __z_1: *mut zval = return_value;
            let mut __s_0: *mut zend_string = *zend_known_strings
                .offset(ZEND_STR_BOOL as ::core::ffi::c_int as isize)
                as *mut zend_string;
            (*__z_1).value.str_0 = __s_0 as *mut zend_string;
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
        5797802864119861872 => {
            let mut __z_2: *mut zval = return_value;
            let mut __s_1: *mut zend_string = *zend_known_strings
                .offset(ZEND_STR_INT as ::core::ffi::c_int as isize) as *mut zend_string;
            (*__z_2).value.str_0 = __s_1 as *mut zend_string;
            (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
        4397402611402296748 => {
            let mut __z_3: *mut zval = return_value;
            let mut __s_2: *mut zend_string = *zend_known_strings
                .offset(ZEND_STR_FLOAT as ::core::ffi::c_int as isize)
                as *mut zend_string;
            (*__z_3).value.str_0 = __s_2 as *mut zend_string;
            (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
        698770982361775276 => {
            let mut __z_4: *mut zval = return_value;
            let mut __s_3: *mut zend_string = *zend_known_strings
                .offset(ZEND_STR_STRING as ::core::ffi::c_int as isize)
                as *mut zend_string;
            (*__z_4).value.str_0 = __s_3 as *mut zend_string;
            (*__z_4).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
        4704174108053076319 => {
            let mut __z_5: *mut zval = return_value;
            let mut __s_4: *mut zend_string = *zend_known_strings
                .offset(ZEND_STR_ARRAY as ::core::ffi::c_int as isize)
                as *mut zend_string;
            (*__z_5).value.str_0 = __s_4 as *mut zend_string;
            (*__z_5).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
        15138602300822412080 => {
            let mut current_block_113: u64;
            if (*(*(*arg).value.obj).ce).ce_flags & ZEND_ACC_ANON_CLASS as uint32_t != 0
            {
                current_block_113 = 2750570471926810434;
            } else {
                current_block_113 = 10261677128829721533;
            }
            match current_block_113 {
                10261677128829721533 => {
                    let mut __z_7: *mut zval = return_value;
                    let mut __s_6: *mut zend_string = (*(*(*arg).value.obj).ce).name;
                    (*__z_7).value.str_0 = __s_6 as *mut zend_string;
                    let mut current_block_106: u64;
                    if zval_gc_flags((*__s_6).gc.u.type_info)
                        & IS_STR_INTERNED as uint32_t != 0
                    {
                        current_block_106 = 1765866445182206997;
                    } else {
                        current_block_106 = 7297078374430259003;
                    }
                    match current_block_106 {
                        7297078374430259003 => {
                            zend_gc_addref(&raw mut (*__s_6).gc);
                            (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
                        }
                        _ => {
                            (*__z_7).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                        }
                    }
                    return;
                }
                _ => {
                    name = &raw mut (*(*(*(*arg).value.obj).ce).name).val
                        as *mut ::core::ffi::c_char;
                    let mut __z_6: *mut zval = return_value;
                    let mut __s_5: *mut zend_string = zend_string_init(
                        name,
                        strlen(name),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_6).value.str_0 = __s_5 as *mut zend_string;
                    (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
            }
        }
        _ => {
            name = zend_rsrc_list_get_rsrc_type((*arg).value.res);
            let mut current_block_131: u64;
            if !name.is_null() {
                current_block_131 = 12065775993741208975;
            } else {
                current_block_131 = 7639320476250304355;
            }
            match current_block_131 {
                7639320476250304355 => {
                    let mut __z_9: *mut zval = return_value;
                    let mut __s_8: *mut zend_string = *zend_known_strings
                        .offset(ZEND_STR_CLOSED_RESOURCE as ::core::ffi::c_int as isize)
                        as *mut zend_string;
                    (*__z_9).value.str_0 = __s_8 as *mut zend_string;
                    (*__z_9).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                    return;
                }
                _ => {
                    let mut __z_8: *mut zval = return_value;
                    let mut __s_7: *mut zend_string = zend_strpprintf(
                        0 as size_t,
                        b"resource (%s)\0" as *const u8 as *const ::core::ffi::c_char,
                        name,
                    );
                    (*__z_8).value.str_0 = __s_7 as *mut zend_string;
                    (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_settype(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut var: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut type_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ptr: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_69: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_69 = 12209867499936983673;
    } else {
        current_block_69 = 17407779659766490442;
    }
    match current_block_69 {
        12209867499936983673 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 5399440093318478209;
            } else {
                current_block_8 = 4166486009154926805;
            }
            match current_block_8 {
                5399440093318478209 => {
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
                current_block_69 = 15904375183555213903;
            } else {
                current_block_69 = 26972500619410423;
            }
            match current_block_69 {
                15904375183555213903 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_69 = 13910774313357589740;
                    } else {
                        current_block_69 = 26972500619410423;
                    }
                }
                _ => {}
            }
            match current_block_69 {
                13910774313357589740 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut var,
                        0 as ::core::ffi::c_int != 0,
                    );
                    _i = _i.wrapping_add(1);
                    if _optional {
                        current_block_69 = 14447253356787937536;
                    } else {
                        current_block_69 = 6174974146017752131;
                    }
                    match current_block_69 {
                        14447253356787937536 => {
                            if (_i > _num_args) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_69 = 13910774313357589740;
                            } else {
                                current_block_69 = 6174974146017752131;
                            }
                        }
                        _ => {}
                    }
                    match current_block_69 {
                        13910774313357589740 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str(
                                _arg,
                                &raw mut type_0,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                current_block_69 = 7189308829251266000;
                            } else {
                                current_block_69 = 13910774313357589740;
                            }
                            match current_block_69 {
                                13910774313357589740 => {}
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
    let mut current_block_75: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_75 = 2723324002591448311;
    } else {
        current_block_75 = 11052029508375673978;
    }
    match current_block_75 {
        11052029508375673978 => {}
        _ => {
            let mut current_block_72: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_72 = 3229571381435211107;
            } else {
                current_block_72 = 17020603795727957434;
            }
            match current_block_72 {
                3229571381435211107 => {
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
    let mut current_block_92: u64;
    if !(*(*var).value.ref_0).sources.ptr.is_null() as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_92 = 16108440464692313034;
    } else {
        current_block_92 = 10007731352114176167;
    }
    match current_block_92 {
        10007731352114176167 => {
            ptr = &raw mut (*(*var).value.ref_0).val as *mut zval;
        }
        _ => {
            let mut _z1: *mut zval = &raw mut tmp;
            let mut _z2: *const zval = &raw mut (*(*var).value.ref_0).val;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            let mut current_block_85: u64;
            if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                current_block_85 = 14329534724295951598;
            } else {
                current_block_85 = 5005389895767293342;
            }
            match current_block_85 {
                14329534724295951598 => {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                _ => {}
            }
            ptr = &raw mut tmp;
        }
    }
    let mut current_block_139: u64;
    if (*type_0).len
        == (**zend_known_strings.offset(ZEND_STR_INTEGER as ::core::ffi::c_int as isize))
            .len
        && zend_binary_strcasecmp(
            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
            (*type_0).len,
            &raw mut (**zend_known_strings
                .offset(ZEND_STR_INTEGER as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
            (**zend_known_strings
                .offset(ZEND_STR_INTEGER as ::core::ffi::c_int as isize))
                .len,
        ) == 0
    {
        current_block_139 = 17769492591016358583;
    } else {
        current_block_139 = 11071260907632769126;
    }
    match current_block_139 {
        11071260907632769126 => {
            let mut current_block_138: u64;
            if (*type_0).len
                == (**zend_known_strings
                    .offset(ZEND_STR_INT as ::core::ffi::c_int as isize))
                    .len
                && zend_binary_strcasecmp(
                    &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                    (*type_0).len,
                    &raw mut (**zend_known_strings
                        .offset(ZEND_STR_INT as ::core::ffi::c_int as isize))
                        .val as *mut ::core::ffi::c_char,
                    (**zend_known_strings
                        .offset(ZEND_STR_INT as ::core::ffi::c_int as isize))
                        .len,
                ) == 0
            {
                current_block_138 = 6014157347423944569;
            } else {
                current_block_138 = 6540614962658479183;
            }
            match current_block_138 {
                6540614962658479183 => {
                    let mut current_block_137: u64;
                    if (*type_0).len
                        == (**zend_known_strings
                            .offset(ZEND_STR_FLOAT as ::core::ffi::c_int as isize))
                            .len
                        && zend_binary_strcasecmp(
                            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                            (*type_0).len,
                            &raw mut (**zend_known_strings
                                .offset(ZEND_STR_FLOAT as ::core::ffi::c_int as isize))
                                .val as *mut ::core::ffi::c_char,
                            (**zend_known_strings
                                .offset(ZEND_STR_FLOAT as ::core::ffi::c_int as isize))
                                .len,
                        ) == 0
                    {
                        current_block_137 = 16463303006880176998;
                    } else {
                        current_block_137 = 2362946907345824597;
                    }
                    match current_block_137 {
                        2362946907345824597 => {
                            let mut current_block_136: u64;
                            if (*type_0).len
                                == (**zend_known_strings
                                    .offset(ZEND_STR_DOUBLE as ::core::ffi::c_int as isize))
                                    .len
                                && zend_binary_strcasecmp(
                                    &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                                    (*type_0).len,
                                    &raw mut (**zend_known_strings
                                        .offset(ZEND_STR_DOUBLE as ::core::ffi::c_int as isize))
                                        .val as *mut ::core::ffi::c_char,
                                    (**zend_known_strings
                                        .offset(ZEND_STR_DOUBLE as ::core::ffi::c_int as isize))
                                        .len,
                                ) == 0
                            {
                                current_block_136 = 4488496028633655612;
                            } else {
                                current_block_136 = 13824533195664196414;
                            }
                            match current_block_136 {
                                13824533195664196414 => {
                                    let mut current_block_135: u64;
                                    if (*type_0).len
                                        == (**zend_known_strings
                                            .offset(ZEND_STR_STRING as ::core::ffi::c_int as isize))
                                            .len
                                        && zend_binary_strcasecmp(
                                            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                                            (*type_0).len,
                                            &raw mut (**zend_known_strings
                                                .offset(ZEND_STR_STRING as ::core::ffi::c_int as isize))
                                                .val as *mut ::core::ffi::c_char,
                                            (**zend_known_strings
                                                .offset(ZEND_STR_STRING as ::core::ffi::c_int as isize))
                                                .len,
                                        ) == 0
                                    {
                                        current_block_135 = 10153752038087260855;
                                    } else {
                                        current_block_135 = 10301740260014665685;
                                    }
                                    match current_block_135 {
                                        10301740260014665685 => {
                                            let mut current_block_134: u64;
                                            if (*type_0).len
                                                == (**zend_known_strings
                                                    .offset(ZEND_STR_ARRAY as ::core::ffi::c_int as isize))
                                                    .len
                                                && zend_binary_strcasecmp(
                                                    &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                                                    (*type_0).len,
                                                    &raw mut (**zend_known_strings
                                                        .offset(ZEND_STR_ARRAY as ::core::ffi::c_int as isize))
                                                        .val as *mut ::core::ffi::c_char,
                                                    (**zend_known_strings
                                                        .offset(ZEND_STR_ARRAY as ::core::ffi::c_int as isize))
                                                        .len,
                                                ) == 0
                                            {
                                                current_block_134 = 7739940392431776979;
                                            } else {
                                                current_block_134 = 2904036176499606090;
                                            }
                                            match current_block_134 {
                                                2904036176499606090 => {
                                                    let mut current_block_133: u64;
                                                    if (*type_0).len
                                                        == (**zend_known_strings
                                                            .offset(ZEND_STR_OBJECT as ::core::ffi::c_int as isize))
                                                            .len
                                                        && zend_binary_strcasecmp(
                                                            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                                                            (*type_0).len,
                                                            &raw mut (**zend_known_strings
                                                                .offset(ZEND_STR_OBJECT as ::core::ffi::c_int as isize))
                                                                .val as *mut ::core::ffi::c_char,
                                                            (**zend_known_strings
                                                                .offset(ZEND_STR_OBJECT as ::core::ffi::c_int as isize))
                                                                .len,
                                                        ) == 0
                                                    {
                                                        current_block_133 = 5846959088466685742;
                                                    } else {
                                                        current_block_133 = 11064061988481400464;
                                                    }
                                                    match current_block_133 {
                                                        11064061988481400464 => {
                                                            let mut current_block_132: u64;
                                                            if (*type_0).len
                                                                == (**zend_known_strings
                                                                    .offset(ZEND_STR_BOOL as ::core::ffi::c_int as isize))
                                                                    .len
                                                                && zend_binary_strcasecmp(
                                                                    &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                                                                    (*type_0).len,
                                                                    &raw mut (**zend_known_strings
                                                                        .offset(ZEND_STR_BOOL as ::core::ffi::c_int as isize))
                                                                        .val as *mut ::core::ffi::c_char,
                                                                    (**zend_known_strings
                                                                        .offset(ZEND_STR_BOOL as ::core::ffi::c_int as isize))
                                                                        .len,
                                                                ) == 0
                                                            {
                                                                current_block_132 = 3575278370434307847;
                                                            } else {
                                                                current_block_132 = 12065775993741208975;
                                                            }
                                                            match current_block_132 {
                                                                12065775993741208975 => {
                                                                    let mut current_block_131: u64;
                                                                    if (*type_0).len
                                                                        == (**zend_known_strings
                                                                            .offset(ZEND_STR_BOOLEAN as ::core::ffi::c_int as isize))
                                                                            .len
                                                                        && zend_binary_strcasecmp(
                                                                            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                                                                            (*type_0).len,
                                                                            &raw mut (**zend_known_strings
                                                                                .offset(ZEND_STR_BOOLEAN as ::core::ffi::c_int as isize))
                                                                                .val as *mut ::core::ffi::c_char,
                                                                            (**zend_known_strings
                                                                                .offset(ZEND_STR_BOOLEAN as ::core::ffi::c_int as isize))
                                                                                .len,
                                                                        ) == 0
                                                                    {
                                                                        current_block_131 = 11674240781755647963;
                                                                    } else {
                                                                        current_block_131 = 6528931666172833996;
                                                                    }
                                                                    match current_block_131 {
                                                                        6528931666172833996 => {
                                                                            let mut current_block_130: u64;
                                                                            if (*type_0).len
                                                                                == (**zend_known_strings
                                                                                    .offset(
                                                                                        ZEND_STR_NULL_LOWERCASE as ::core::ffi::c_int as isize,
                                                                                    ))
                                                                                    .len
                                                                                && zend_binary_strcasecmp(
                                                                                    &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                                                                                    (*type_0).len,
                                                                                    &raw mut (**zend_known_strings
                                                                                        .offset(
                                                                                            ZEND_STR_NULL_LOWERCASE as ::core::ffi::c_int as isize,
                                                                                        ))
                                                                                        .val as *mut ::core::ffi::c_char,
                                                                                    (**zend_known_strings
                                                                                        .offset(
                                                                                            ZEND_STR_NULL_LOWERCASE as ::core::ffi::c_int as isize,
                                                                                        ))
                                                                                        .len,
                                                                                ) == 0
                                                                            {
                                                                                current_block_130 = 2522825242109451841;
                                                                            } else {
                                                                                current_block_130 = 16972322153429435017;
                                                                            }
                                                                            match current_block_130 {
                                                                                16972322153429435017 => {
                                                                                    let mut current_block_118: u64;
                                                                                    if ptr == &raw mut tmp {
                                                                                        current_block_118 = 8602574157404971894;
                                                                                    } else {
                                                                                        current_block_118 = 11718254377427810743;
                                                                                    }
                                                                                    match current_block_118 {
                                                                                        8602574157404971894 => {
                                                                                            zval_ptr_dtor(&raw mut tmp);
                                                                                        }
                                                                                        _ => {}
                                                                                    }
                                                                                    let mut current_block_123: u64;
                                                                                    if (*type_0).len
                                                                                        == (**zend_known_strings
                                                                                            .offset(ZEND_STR_RESOURCE as ::core::ffi::c_int as isize))
                                                                                            .len
                                                                                        && zend_binary_strcasecmp(
                                                                                            &raw mut (*type_0).val as *mut ::core::ffi::c_char,
                                                                                            (*type_0).len,
                                                                                            &raw mut (**zend_known_strings
                                                                                                .offset(ZEND_STR_RESOURCE as ::core::ffi::c_int as isize))
                                                                                                .val as *mut ::core::ffi::c_char,
                                                                                            (**zend_known_strings
                                                                                                .offset(ZEND_STR_RESOURCE as ::core::ffi::c_int as isize))
                                                                                                .len,
                                                                                        ) == 0
                                                                                    {
                                                                                        current_block_123 = 8225018548522317130;
                                                                                    } else {
                                                                                        current_block_123 = 3951782611973701285;
                                                                                    }
                                                                                    match current_block_123 {
                                                                                        3951782611973701285 => {
                                                                                            zend_argument_value_error(
                                                                                                2 as uint32_t,
                                                                                                b"must be a valid type\0" as *const u8
                                                                                                    as *const ::core::ffi::c_char,
                                                                                            );
                                                                                        }
                                                                                        _ => {
                                                                                            zend_value_error(
                                                                                                b"Cannot convert to resource type\0" as *const u8
                                                                                                    as *const ::core::ffi::c_char,
                                                                                            );
                                                                                        }
                                                                                    }
                                                                                    return;
                                                                                }
                                                                                _ => {
                                                                                    convert_to_null(ptr as *mut zval);
                                                                                }
                                                                            }
                                                                        }
                                                                        _ => {
                                                                            convert_to_boolean(ptr as *mut zval);
                                                                        }
                                                                    }
                                                                }
                                                                _ => {
                                                                    convert_to_boolean(ptr as *mut zval);
                                                                }
                                                            }
                                                        }
                                                        _ => {
                                                            convert_to_object(ptr as *mut zval);
                                                        }
                                                    }
                                                }
                                                _ => {
                                                    convert_to_array(ptr as *mut zval);
                                                }
                                            }
                                        }
                                        _ => {
                                            let mut current_block_103: u64;
                                            if zval_get_type(ptr) as ::core::ffi::c_int != IS_STRING {
                                                current_block_103 = 13003737910779602957;
                                            } else {
                                                current_block_103 = 15447629348493591490;
                                            }
                                            match current_block_103 {
                                                13003737910779602957 => {
                                                    _convert_to_string(ptr as *mut zval);
                                                }
                                                _ => {}
                                            }
                                        }
                                    }
                                }
                                _ => {
                                    convert_to_double(ptr as *mut zval);
                                }
                            }
                        }
                        _ => {
                            convert_to_double(ptr as *mut zval);
                        }
                    }
                }
                _ => {
                    convert_to_long(ptr as *mut zval);
                }
            }
        }
        _ => {
            convert_to_long(ptr as *mut zval);
        }
    }
    let mut current_block_142: u64;
    if ptr == &raw mut tmp {
        current_block_142 = 17392506108461345148;
    } else {
        current_block_142 = 12267375779178892496;
    }
    match current_block_142 {
        17392506108461345148 => {
            zend_try_assign_typed_ref((*var).value.ref_0, &raw mut tmp);
        }
        _ => {}
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_intval(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut num: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut base: zend_long = 10 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_70 = 7746791466490516765;
    } else {
        current_block_70 = 7976072742316086414;
    }
    match current_block_70 {
        7746791466490516765 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 12209867499936983673;
            } else {
                current_block_8 = 12800627514080957624;
            }
            match current_block_8 {
                12209867499936983673 => {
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
                current_block_70 = 5689001924483802034;
            } else {
                current_block_70 = 13797916685926291137;
            }
            match current_block_70 {
                5689001924483802034 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_70 = 16029476503615101993;
                    } else {
                        current_block_70 = 13797916685926291137;
                    }
                }
                _ => {}
            }
            match current_block_70 {
                16029476503615101993 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut num,
                        0 as ::core::ffi::c_int != 0,
                    );
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        current_block_70 = 16799951812150840583;
                    } else {
                        current_block_70 = 10399321362245223758;
                    }
                    match current_block_70 {
                        16799951812150840583 => {
                            if (_i > _num_args) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_70 = 16029476503615101993;
                            } else {
                                current_block_70 = 10399321362245223758;
                            }
                        }
                        _ => {}
                    }
                    match current_block_70 {
                        16029476503615101993 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut base,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                current_block_70 = 2606304779496145856;
                            } else {
                                current_block_70 = 16029476503615101993;
                            }
                            match current_block_70 {
                                16029476503615101993 => {}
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
            }
        }
    }
    let mut current_block_76: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_76 = 7385833325316299293;
    } else {
        current_block_76 = 5658374378798827547;
    }
    match current_block_76 {
        5658374378798827547 => {}
        _ => {
            let mut current_block_73: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_73 = 4746626699541760585;
            } else {
                current_block_73 = 919954187481050311;
            }
            match current_block_73 {
                4746626699541760585 => {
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
    let mut current_block_85: u64;
    if zval_get_type(num) as ::core::ffi::c_int != IS_STRING || base == 10 as zend_long {
        current_block_85 = 726525485109251713;
    } else {
        current_block_85 = 9879896046554623444;
    }
    match current_block_85 {
        9879896046554623444 => {}
        _ => {
            let mut __z_1: *mut zval = return_value;
            (*__z_1).value.lval = zval_get_long(num);
            (*__z_1).u1.type_info = IS_LONG as uint32_t;
            return;
        }
    }
    let mut current_block_111: u64;
    if base == 0 as zend_long || base == 2 as zend_long {
        current_block_111 = 15855550149339537395;
    } else {
        current_block_111 = 8140372313878014523;
    }
    match current_block_111 {
        15855550149339537395 => {
            let mut strval: *mut ::core::ffi::c_char = &raw mut (*(*num).value.str_0).val
                as *mut ::core::ffi::c_char;
            let mut strlen_0: size_t = (*(*num).value.str_0).len;
            while *(*__ctype_b_loc())
                .offset(*strval as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0 && strlen_0 != 0
            {
                strval = strval.offset(1);
                strlen_0 = strlen_0.wrapping_sub(1);
            }
            let mut current_block_109: u64;
            if strlen_0 > 2 as size_t {
                current_block_109 = 10261677128829721533;
            } else {
                current_block_109 = 6074735043880891984;
            }
            match current_block_109 {
                10261677128829721533 => {
                    let mut offset: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    let mut current_block_92: u64;
                    if *strval.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '-' as i32
                        || *strval.offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == '+' as i32
                    {
                        current_block_92 = 14541395414537699361;
                    } else {
                        current_block_92 = 10369920510435091891;
                    }
                    match current_block_92 {
                        14541395414537699361 => {
                            offset = 1 as ::core::ffi::c_int;
                        }
                        _ => {}
                    }
                    let mut current_block_107: u64;
                    if *strval.offset(offset as isize) as ::core::ffi::c_int
                        == '0' as i32
                        && (*strval.offset((offset + 1 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_int == 'b' as i32
                            || *strval
                                .offset((offset + 1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_int == 'B' as i32)
                    {
                        current_block_107 = 17769492591016358583;
                    } else {
                        current_block_107 = 14116432890150942211;
                    }
                    match current_block_107 {
                        14116432890150942211 => {}
                        _ => {
                            let mut tmpval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            strlen_0 = strlen_0.wrapping_sub(2 as size_t);
                            tmpval = (if 0 != 0 {
                                if strlen_0.wrapping_add(1 as size_t) <= 8 as size_t {
                                    _emalloc_8()
                                } else if strlen_0.wrapping_add(1 as size_t) <= 16 as size_t
                                {
                                    _emalloc_16()
                                } else if strlen_0.wrapping_add(1 as size_t) <= 24 as size_t
                                {
                                    _emalloc_24()
                                } else if strlen_0.wrapping_add(1 as size_t) <= 32 as size_t
                                {
                                    _emalloc_32()
                                } else if strlen_0.wrapping_add(1 as size_t) <= 40 as size_t
                                {
                                    _emalloc_40()
                                } else if strlen_0.wrapping_add(1 as size_t) <= 48 as size_t
                                {
                                    _emalloc_48()
                                } else if strlen_0.wrapping_add(1 as size_t) <= 56 as size_t
                                {
                                    _emalloc_56()
                                } else if strlen_0.wrapping_add(1 as size_t) <= 64 as size_t
                                {
                                    _emalloc_64()
                                } else if strlen_0.wrapping_add(1 as size_t) <= 80 as size_t
                                {
                                    _emalloc_80()
                                } else if strlen_0.wrapping_add(1 as size_t) <= 96 as size_t
                                {
                                    _emalloc_96()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 112 as size_t
                                {
                                    _emalloc_112()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 128 as size_t
                                {
                                    _emalloc_128()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 160 as size_t
                                {
                                    _emalloc_160()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 192 as size_t
                                {
                                    _emalloc_192()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 224 as size_t
                                {
                                    _emalloc_224()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 256 as size_t
                                {
                                    _emalloc_256()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 320 as size_t
                                {
                                    _emalloc_320()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 384 as size_t
                                {
                                    _emalloc_384()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 448 as size_t
                                {
                                    _emalloc_448()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 512 as size_t
                                {
                                    _emalloc_512()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 640 as size_t
                                {
                                    _emalloc_640()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 768 as size_t
                                {
                                    _emalloc_768()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 896 as size_t
                                {
                                    _emalloc_896()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 1024 as size_t
                                {
                                    _emalloc_1024()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 1280 as size_t
                                {
                                    _emalloc_1280()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 1536 as size_t
                                {
                                    _emalloc_1536()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 1792 as size_t
                                {
                                    _emalloc_1792()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 2048 as size_t
                                {
                                    _emalloc_2048()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 2560 as size_t
                                {
                                    _emalloc_2560()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= 3072 as size_t
                                {
                                    _emalloc_3072()
                                } else if strlen_0.wrapping_add(1 as size_t)
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(strlen_0.wrapping_add(1 as size_t))
                                } else {
                                    _emalloc_huge(strlen_0.wrapping_add(1 as size_t))
                                }
                            } else {
                                _emalloc(strlen_0.wrapping_add(1 as size_t))
                            }) as *mut ::core::ffi::c_char;
                            let mut current_block_97: u64;
                            if offset != 0 {
                                current_block_97 = 6540614962658479183;
                            } else {
                                current_block_97 = 17958840340921835115;
                            }
                            match current_block_97 {
                                6540614962658479183 => {
                                    *tmpval.offset(0 as ::core::ffi::c_int as isize) = *strval
                                        .offset(0 as ::core::ffi::c_int as isize);
                                }
                                _ => {}
                            }
                            memcpy(
                                tmpval.offset(offset as isize) as *mut ::core::ffi::c_void,
                                strval
                                    .offset(offset as isize)
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    as *const ::core::ffi::c_void,
                                strlen_0.wrapping_sub(offset as size_t),
                            );
                            *tmpval.offset(strlen_0 as isize) = 0 as ::core::ffi::c_char;
                            let mut __z_2: *mut zval = return_value;
                            (*__z_2).value.lval = strtoll(
                                tmpval,
                                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                2 as ::core::ffi::c_int,
                            ) as zend_long;
                            (*__z_2).u1.type_info = IS_LONG as uint32_t;
                            _efree(tmpval as *mut ::core::ffi::c_void);
                            return;
                        }
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    let mut __z_3: *mut zval = return_value;
    (*__z_3).value.lval = strtoll(
        &raw mut (*(*num).value.str_0).val as *mut ::core::ffi::c_char,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        base as ::core::ffi::c_int,
    ) as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_floatval(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut num: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 13536709405535804910;
    } else {
        current_block_40 = 8236137900636309791;
    }
    match current_block_40 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_40 = 8457315219000651999;
            } else {
                current_block_40 = 12124785117276362961;
            }
            match current_block_40 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 2543120759711851213;
                    } else {
                        current_block_40 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                2543120759711851213 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut num,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1847472278776910194;
    } else {
        current_block_46 = 10150597327160359210;
    }
    match current_block_46 {
        10150597327160359210 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 1622411330066726685;
            } else {
                current_block_43 = 2122094917359643297;
            }
            match current_block_43 {
                1622411330066726685 => {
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
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.dval = zval_get_double(num);
    (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_boolval(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 13536709405535804910;
    } else {
        current_block_40 = 8236137900636309791;
    }
    match current_block_40 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_40 = 8457315219000651999;
            } else {
                current_block_40 = 12124785117276362961;
            }
            match current_block_40 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 2543120759711851213;
                    } else {
                        current_block_40 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                2543120759711851213 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut value,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1847472278776910194;
    } else {
        current_block_46 = 10150597327160359210;
    }
    match current_block_46 {
        10150597327160359210 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 1622411330066726685;
            } else {
                current_block_43 = 2122094917359643297;
            }
            match current_block_43 {
                1622411330066726685 => {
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
    (*return_value).u1.type_info = (if zend_is_true(value) as ::core::ffi::c_int != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_strval(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 13536709405535804910;
    } else {
        current_block_40 = 8236137900636309791;
    }
    match current_block_40 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_40 = 8457315219000651999;
            } else {
                current_block_40 = 12124785117276362961;
            }
            match current_block_40 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 2543120759711851213;
                    } else {
                        current_block_40 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                2543120759711851213 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut value,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1847472278776910194;
    } else {
        current_block_46 = 10150597327160359210;
    }
    match current_block_46 {
        10150597327160359210 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 1622411330066726685;
            } else {
                current_block_43 = 2122094917359643297;
            }
            match current_block_43 {
                1622411330066726685 => {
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
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = zval_get_string(value as *mut zval);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
        & IS_STR_INTERNED as uint32_t != 0
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
#[inline]
unsafe extern "C" fn php_is_type(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut type_0: ::core::ffi::c_int,
) {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 13536709405535804910;
    } else {
        current_block_40 = 8236137900636309791;
    }
    match current_block_40 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_40 = 8457315219000651999;
            } else {
                current_block_40 = 12124785117276362961;
            }
            match current_block_40 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 2543120759711851213;
                    } else {
                        current_block_40 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                2543120759711851213 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut arg,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1847472278776910194;
    } else {
        current_block_46 = 10150597327160359210;
    }
    match current_block_46 {
        10150597327160359210 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 1622411330066726685;
            } else {
                current_block_43 = 2122094917359643297;
            }
            match current_block_43 {
                1622411330066726685 => {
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
    let mut current_block_73: u64;
    if zval_get_type(arg) as ::core::ffi::c_int == type_0 {
        current_block_73 = 13619784596304402172;
    } else {
        current_block_73 = 3689906465960840878;
    }
    match current_block_73 {
        3689906465960840878 => {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        _ => {
            let mut current_block_58: u64;
            if type_0 == IS_RESOURCE {
                current_block_58 = 14945149239039849694;
            } else {
                current_block_58 = 5159818223158340697;
            }
            match current_block_58 {
                14945149239039849694 => {
                    let mut type_name: *const ::core::ffi::c_char = zend_rsrc_list_get_rsrc_type(
                        (*arg).value.res,
                    );
                    let mut current_block_56: u64;
                    if type_name.is_null() {
                        current_block_56 = 7990025728955927862;
                    } else {
                        current_block_56 = 16415152177862271243;
                    }
                    match current_block_56 {
                        16415152177862271243 => {}
                        _ => {
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                    }
                }
                _ => {}
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_null(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_is_type(execute_data, return_value, IS_NULL);
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_resource(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_is_type(execute_data, return_value, IS_RESOURCE);
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_bool(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 13536709405535804910;
    } else {
        current_block_40 = 8236137900636309791;
    }
    match current_block_40 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_40 = 8457315219000651999;
            } else {
                current_block_40 = 12124785117276362961;
            }
            match current_block_40 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 2543120759711851213;
                    } else {
                        current_block_40 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                2543120759711851213 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut arg,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1847472278776910194;
    } else {
        current_block_46 = 10150597327160359210;
    }
    match current_block_46 {
        10150597327160359210 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 1622411330066726685;
            } else {
                current_block_43 = 2122094917359643297;
            }
            match current_block_43 {
                1622411330066726685 => {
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
    (*return_value).u1.type_info = (if zval_get_type(arg) as ::core::ffi::c_int
        == 2 as ::core::ffi::c_int
        || zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_int(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_is_type(execute_data, return_value, IS_LONG);
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_float(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_is_type(execute_data, return_value, IS_DOUBLE);
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_string(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_is_type(execute_data, return_value, IS_STRING);
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_array(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_is_type(execute_data, return_value, IS_ARRAY);
}
#[no_mangle]
pub unsafe extern "C" fn zif_array_is_list(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut array: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_41 = 13536709405535804910;
    } else {
        current_block_41 = 8236137900636309791;
    }
    match current_block_41 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_41 = 8457315219000651999;
            } else {
                current_block_41 = 12124785117276362961;
            }
            match current_block_41 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_41 = 14447253356787937536;
                    } else {
                        current_block_41 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_41 {
                14447253356787937536 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    if !zend_parse_arg_array_ht(
                        _arg,
                        &raw mut array,
                        0 as ::core::ffi::c_int != 0,
                        0 as ::core::ffi::c_int != 0,
                        0 as ::core::ffi::c_int != 0,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_41 = 4567019141635105728;
                    } else {
                        current_block_41 = 14447253356787937536;
                    }
                    match current_block_41 {
                        14447253356787937536 => {}
                        _ => {
                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_ARRAY as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                    }
                }
            }
        }
    }
    let mut current_block_47: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_47 = 12381812505308290051;
    } else {
        current_block_47 = 13619784596304402172;
    }
    match current_block_47 {
        13619784596304402172 => {}
        _ => {
            let mut current_block_44: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_44 = 1345366029464561491;
            } else {
                current_block_44 = 11763295167351361500;
            }
            match current_block_44 {
                1345366029464561491 => {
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
    (*return_value).u1.type_info = (if zend_array_is_list(array) as ::core::ffi::c_int
        != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_object(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_is_type(execute_data, return_value, IS_OBJECT);
}
#[inline]
unsafe extern "C" fn _zend_is_numeric(mut return_value: *mut zval, mut arg: *mut zval) {
    let mut current_block_26: u64;
    match zval_get_type(arg) as ::core::ffi::c_int {
        IS_LONG => {
            current_block_26 = 16504919365053194370;
        }
        IS_DOUBLE => {
            current_block_26 = 16504919365053194370;
        }
        IS_STRING => {
            current_block_26 = 4209178630980323311;
        }
        _ => {
            current_block_26 = 8969008081862056340;
        }
    }
    match current_block_26 {
        8969008081862056340 => {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        4209178630980323311 => {
            let mut current_block_19: u64;
            if is_numeric_string(
                &raw mut (*(*arg).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*arg).value.str_0).len,
                ::core::ptr::null_mut::<zend_long>(),
                ::core::ptr::null_mut::<::core::ffi::c_double>(),
                0 as ::core::ffi::c_int != 0,
            ) != 0
            {
                current_block_19 = 6483416627284290920;
            } else {
                current_block_19 = 2473556513754201174;
            }
            match current_block_19 {
                2473556513754201174 => {
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                _ => {
                    (*return_value).u1.type_info = IS_TRUE as uint32_t;
                    return;
                }
            }
        }
        _ => {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_numeric(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 13536709405535804910;
    } else {
        current_block_40 = 8236137900636309791;
    }
    match current_block_40 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_40 = 8457315219000651999;
            } else {
                current_block_40 = 12124785117276362961;
            }
            match current_block_40 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 2543120759711851213;
                    } else {
                        current_block_40 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                2543120759711851213 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut arg,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1847472278776910194;
    } else {
        current_block_46 = 10150597327160359210;
    }
    match current_block_46 {
        10150597327160359210 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 1622411330066726685;
            } else {
                current_block_43 = 2122094917359643297;
            }
            match current_block_43 {
                1622411330066726685 => {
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
    _zend_is_numeric(return_value, arg);
}
#[no_mangle]
pub unsafe extern "C" fn zflf_is_numeric_1(
    mut return_value: *mut zval,
    mut arg1: *mut zval,
) {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    arg = arg1;
    _zend_is_numeric(return_value, arg);
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_scalar(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 13536709405535804910;
    } else {
        current_block_40 = 8236137900636309791;
    }
    match current_block_40 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_40 = 8457315219000651999;
            } else {
                current_block_40 = 12124785117276362961;
            }
            match current_block_40 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 2543120759711851213;
                    } else {
                        current_block_40 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                2543120759711851213 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut arg,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1847472278776910194;
    } else {
        current_block_46 = 10150597327160359210;
    }
    match current_block_46 {
        10150597327160359210 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 1622411330066726685;
            } else {
                current_block_43 = 2122094917359643297;
            }
            match current_block_43 {
                1622411330066726685 => {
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
    let mut current_block_61: u64;
    match zval_get_type(arg) as ::core::ffi::c_int {
        IS_FALSE => {
            current_block_61 = 7892345455463939847;
        }
        IS_TRUE => {
            current_block_61 = 7892345455463939847;
        }
        IS_DOUBLE => {
            current_block_61 = 7892345455463939847;
        }
        IS_LONG => {
            current_block_61 = 7892345455463939847;
        }
        IS_STRING => {
            current_block_61 = 7892345455463939847;
        }
        _ => {
            current_block_61 = 13487391832070355799;
        }
    }
    match current_block_61 {
        13487391832070355799 => {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        _ => {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_callable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut var: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut callable_name: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: bool = false;
    let mut syntax_only: bool = 0 as ::core::ffi::c_int != 0;
    let mut check_flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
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
    let mut current_block_98: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_98 = 1856101646708284338;
    } else {
        current_block_98 = 12039483399334584727;
    }
    match current_block_98 {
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
                current_block_98 = 7175849428784450219;
            } else {
                current_block_98 = 5601891728916014340;
            }
            match current_block_98 {
                7175849428784450219 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_98 = 796174441944384681;
                    } else {
                        current_block_98 = 5601891728916014340;
                    }
                }
                _ => {}
            }
            match current_block_98 {
                796174441944384681 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut var,
                        0 as ::core::ffi::c_int != 0,
                    );
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        current_block_98 = 1345366029464561491;
                    } else {
                        current_block_98 = 2989495919056355252;
                    }
                    match current_block_98 {
                        1345366029464561491 => {
                            if (_i > _num_args) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block_98 = 796174441944384681;
                            } else {
                                current_block_98 = 2989495919056355252;
                            }
                        }
                        _ => {}
                    }
                    match current_block_98 {
                        796174441944384681 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut syntax_only,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                current_block_98 = 10512632378975961025;
                            } else {
                                current_block_98 = 16029476503615101993;
                            }
                            match current_block_98 {
                                16029476503615101993 => {
                                    _i = _i.wrapping_add(1);
                                    if _optional {
                                        current_block_98 = 2168227384378665163;
                                    } else {
                                        current_block_98 = 11052029508375673978;
                                    }
                                    match current_block_98 {
                                        2168227384378665163 => {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_98 = 796174441944384681;
                                            } else {
                                                current_block_98 = 11052029508375673978;
                                            }
                                        }
                                        _ => {}
                                    }
                                    match current_block_98 {
                                        796174441944384681 => {}
                                        _ => {
                                            _real_arg = _real_arg.offset(1);
                                            _arg = _real_arg;
                                            zend_parse_arg_zval_deref(
                                                _arg,
                                                &raw mut callable_name,
                                                0 as ::core::ffi::c_int != 0,
                                            );
                                        }
                                    }
                                }
                                _ => {
                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                        Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                    } else {
                                        Z_EXPECTED_BOOL as ::core::ffi::c_int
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
    let mut current_block_104: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_104 = 5700653730392116747;
    } else {
        current_block_104 = 9521147444787763968;
    }
    match current_block_104 {
        9521147444787763968 => {}
        _ => {
            let mut current_block_101: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_101 = 4691324637564808323;
            } else {
                current_block_101 = 562309032768341766;
            }
            match current_block_101 {
                4691324637564808323 => {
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
    let mut current_block_109: u64;
    if syntax_only {
        current_block_109 = 11865390570819897086;
    } else {
        current_block_109 = 16593409533420678784;
    }
    match current_block_109 {
        11865390570819897086 => {
            check_flags |= IS_CALLABLE_CHECK_SYNTAX_ONLY;
        }
        _ => {}
    }
    let mut current_block_125: u64;
    if (*execute_data).This.u2.num_args > 2 as uint32_t {
        current_block_125 = 12065775993741208975;
    } else {
        current_block_125 = 7639320476250304355;
    }
    match current_block_125 {
        7639320476250304355 => {
            retval = zend_is_callable_ex(
                var,
                ::core::ptr::null_mut::<zend_object>(),
                check_flags as uint32_t,
                ::core::ptr::null_mut::<*mut zend_string>(),
                ::core::ptr::null_mut::<zend_fcall_info_cache>(),
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            );
        }
        _ => {
            retval = zend_is_callable_ex(
                var,
                ::core::ptr::null_mut::<zend_object>(),
                check_flags as uint32_t,
                &raw mut name,
                ::core::ptr::null_mut::<zend_fcall_info_cache>(),
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            );
            let mut current_block_119: u64;
            let mut _zv_2: *mut zval = callable_name;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_2) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                current_block_119 = 17702298541784679949;
            } else {
                current_block_119 = 5248622017361056354;
            }
            match current_block_119 {
                17702298541784679949 => {
                    let mut ref_0: *mut zend_reference = (*_zv_2).value.ref_0;
                    if !(*ref_0).sources.ptr.is_null() as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block_119 = 16375338222180917333;
                    } else {
                        current_block_119 = 18002345992382212654;
                    }
                    match current_block_119 {
                        18002345992382212654 => {
                            _zv_2 = &raw mut (*ref_0).val as *mut zval;
                            current_block_119 = 5248622017361056354;
                        }
                        _ => {
                            zend_try_assign_typed_ref_str(ref_0, name);
                            current_block_119 = 1604201581803946138;
                        }
                    }
                }
                _ => {}
            }
            match current_block_119 {
                5248622017361056354 => {
                    zval_ptr_safe_dtor(_zv_2 as *mut zval);
                    let mut __z_2: *mut zval = _zv_2;
                    let mut __s: *mut zend_string = name;
                    (*__z_2).value.str_0 = __s as *mut zend_string;
                    (*__z_2).u1.type_info = (if zval_gc_flags((*__s).gc.u.type_info)
                        & IS_STR_INTERNED as uint32_t != 0
                    {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                }
                _ => {}
            }
        }
    }
    (*return_value).u1.type_info = (if retval as ::core::ffi::c_int != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_iterable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut var: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 13536709405535804910;
    } else {
        current_block_40 = 8236137900636309791;
    }
    match current_block_40 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_40 = 8457315219000651999;
            } else {
                current_block_40 = 12124785117276362961;
            }
            match current_block_40 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 2543120759711851213;
                    } else {
                        current_block_40 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                2543120759711851213 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut var,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1847472278776910194;
    } else {
        current_block_46 = 10150597327160359210;
    }
    match current_block_46 {
        10150597327160359210 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 1622411330066726685;
            } else {
                current_block_43 = 2122094917359643297;
            }
            match current_block_43 {
                1622411330066726685 => {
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
    (*return_value).u1.type_info = (if zend_is_iterable(var) as ::core::ffi::c_int != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_is_countable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut var: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_40: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_40 = 13536709405535804910;
    } else {
        current_block_40 = 8236137900636309791;
    }
    match current_block_40 {
        13536709405535804910 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 7746791466490516765;
            } else {
                current_block_8 = 11050875288958768710;
            }
            match current_block_8 {
                7746791466490516765 => {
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
                current_block_40 = 8457315219000651999;
            } else {
                current_block_40 = 12124785117276362961;
            }
            match current_block_40 {
                8457315219000651999 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_40 = 2543120759711851213;
                    } else {
                        current_block_40 = 12124785117276362961;
                    }
                }
                _ => {}
            }
            match current_block_40 {
                2543120759711851213 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    zend_parse_arg_zval_deref(
                        _arg,
                        &raw mut var,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
        }
    }
    let mut current_block_46: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_46 = 1847472278776910194;
    } else {
        current_block_46 = 10150597327160359210;
    }
    match current_block_46 {
        10150597327160359210 => {}
        _ => {
            let mut current_block_43: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_43 = 1622411330066726685;
            } else {
                current_block_43 = 2122094917359643297;
            }
            match current_block_43 {
                1622411330066726685 => {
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
    (*return_value).u1.type_info = (if zend_is_countable(var) as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
