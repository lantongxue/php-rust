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
pub struct _zend_encoding {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_ini_parser_param {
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

extern "C" {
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_get_method(
        obj_ptr: *mut *mut zend_object,
        method_name: *mut zend_string,
        key: *const zval,
    ) -> *mut zend_function;
    fn zend_std_compare_objects(o1: *mut zval, o2: *mut zval) -> ::core::ffi::c_int;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_destroy_static_vars(op_array: *mut zend_op_array);
    fn zend_copy_parameters_array(param_count: uint32_t, argument_array: *mut zval) -> zend_result;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_is_callable_ex(
        callable: *mut zval,
        object: *mut zend_object,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
        fcc: *mut zend_fcall_info_cache,
        error: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_string_concat3(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
        str3: *const ::core::ffi::c_char,
        str3_len: size_t,
    ) -> *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    static zend_empty_array: HashTable;
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_get_called_scope(ex: *mut zend_execute_data) -> *mut zend_class_entry;
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
pub type intptr_t = isize;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info {
    pub size: size_t,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut zend_object,
    pub param_count: uint32_t,
    pub named_params: *mut HashTable,
}
pub type zend_fcall_info = _zend_fcall_info;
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
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_declarables = _zend_declarables;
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
pub type zend_file_context = _zend_file_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_brk_cont_element = _zend_brk_cont_element;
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
pub type zend_oparray_context = _zend_oparray_context;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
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
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
pub type zend_function_entry = _zend_function_entry;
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
pub type zend_closure = _zend_closure;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_closure {
    pub std: zend_object,
    pub func: zend_function,
    pub this_ptr: zval,
    pub called_scope: *mut zend_class_entry,
    pub orig_internal_handler: zif_handler,
}
pub const _ZEND_TYPE_EXTRA_FLAGS_SHIFT: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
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
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_NULL: ::core::ffi::c_int = IS_NULL | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if crate::zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_refcount_p(mut pz: *const zval) -> uint32_t {
    return zend_gc_refcount(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_STATIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_IMMUTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_NO_DYNAMIC_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_RETURN_TYPE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_USES_THIS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_ACC_CALL_VIA_TRAMPOLINE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_FAKE_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const ZEND_ACC_GENERATOR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_ACC_HEAP_RT_CACHE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int;
pub const ZEND_ACC_USER_ARG_INFO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int;
pub const ZEND_ACC_CALL_VIA_HANDLER: ::core::ffi::c_int = ZEND_ACC_CALL_VIA_TRAMPOLINE;
pub const ZEND_CALL_HAS_THIS: ::core::ffi::c_int = IS_OBJECT_EX;
pub const ZEND_CALL_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_EXTRA_NAMED_PARAMS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const _ZEND_SEND_MODE_SHIFT: ::core::ffi::c_int = _ZEND_TYPE_EXTRA_FLAGS_SHIFT;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_call_known_fcc(
    mut fcc: *const zend_fcall_info_cache,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
    mut named_params: *mut HashTable,
) {
    let mut func: *mut zend_function = (*fcc).function_handler;
    if ((*func).common.fn_flags
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        func = (if 0 != 0 {
            if ::core::mem::size_of::<zend_function>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_function>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<zend_function>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_function>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_function>() as size_t)
        }) as *mut zend_function;
        memcpy(
            func as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>() as size_t,
        );
        zend_string_addref((*func).op_array.function_name as *mut zend_string);
    }
    zend_call_known_function(
        func,
        (*fcc).object,
        (*fcc).called_scope,
        retval_ptr,
        param_count,
        params,
        named_params,
    );
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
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
    } else if crate::zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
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
unsafe extern "C" fn zend_parse_arg_object(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        && (crate::zend_type_core::ptr_is_absent(ce.is_null())
            || (instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0)
    {
        *dest = arg;
    } else if crate::zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (crate::zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if crate::zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (crate::zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_obj_or_str(
    mut arg: *mut zval,
    mut destination_object: *mut *mut zend_object,
    mut base_ce: *mut zend_class_entry,
    mut destination_string: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        if crate::zend_type_core::ptr_is_absent(base_ce.is_null())
            || instanceof_function((*(*arg).value.obj).ce, base_ce) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
        {
            *destination_object = (*arg).value.obj as *mut zend_object;
            *destination_string = ::core::ptr::null_mut::<zend_string>();
            return 1 as ::core::ffi::c_int != 0;
        }
    }
    *destination_object = ::core::ptr::null_mut::<zend_object>();
    return zend_parse_arg_str(arg, destination_string, allow_null, arg_num);
}
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len && crate::zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || crate::zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || crate::zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
pub const ZEND_UNCOMPARABLE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_unwrap_reference(mut op: *mut zval) {
    if zval_refcount_p(op) == 1 as uint32_t {
        let mut _z: *mut zval = op;
        let mut ref_0: *mut zend_reference = ::core::ptr::null_mut::<zend_reference>();
        ref_0 = (*_z).value.ref_0;
        let mut _z1: *mut zval = _z;
        let mut _z2: *const zval = &raw mut (*ref_0).val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if 0 != 0 {
            if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                _efree_8(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                _efree_16(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                _efree_24(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                _efree_32(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                _efree_40(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                _efree_48(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                _efree_56(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                _efree_64(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                _efree_80(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                _efree_96(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                _efree_112(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                _efree_128(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                _efree_160(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                _efree_192(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                _efree_224(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                _efree_256(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                _efree_320(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                _efree_384(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                _efree_448(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                _efree_512(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                _efree_640(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                _efree_768(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                _efree_896(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
                _efree_1024(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
                _efree_1280(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
                _efree_1536(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
                _efree_1792(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
                _efree_2048(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
                _efree_2560(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
                _efree_3072(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    ref_0 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_reference>() as size_t,
                );
            } else {
                _efree_huge(
                    ref_0 as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_reference>() as size_t,
                );
            }
        } else {
            _efree(ref_0 as *mut ::core::ffi::c_void);
        }
    } else {
        zval_delref_p(op as *mut zval);
        let mut _z1_0: *mut zval = op;
        let mut _z2_0: *const zval = &raw mut (*(*op).value.ref_0).val;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    };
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
#[no_mangle]
pub static mut zend_ce_closure: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
static mut closure_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
#[no_mangle]
pub unsafe extern "C" fn zim_Closure___invoke(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut func: *mut zend_function = (*execute_data).func;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut num_args: uint32_t = 0;
    let mut named_args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        let mut _num_varargs: uint32_t = _num_args.wrapping_sub(_i);
        if (crate::zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            num_args = _num_varargs;
        } else {
            args = ::core::ptr::null_mut::<zval>();
            num_args = 0 as uint32_t;
        }
        if crate::zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t) {
            named_args = (*execute_data).extra_named_params as *mut HashTable;
        } else {
            named_args = ::core::ptr::null_mut::<HashTable>();
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: (*execute_data).This.value.obj as *mut zend_object,
    };
    zend_closure_get_closure(
        (*execute_data).This.value.obj as *mut zend_object,
        &raw mut fcc.calling_scope,
        &raw mut fcc.function_handler,
        &raw mut fcc.object,
        false_0 != 0,
    );
    fcc.called_scope = fcc.calling_scope;
    zend_call_known_fcc(&raw mut fcc, return_value, num_args, args, named_args);
    zend_string_release_ex(
        (*func).internal_function.function_name as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
    );
    _efree(func as *mut ::core::ffi::c_void);
    (*execute_data).func = ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn zend_valid_closure_binding(
    mut closure: *mut zend_closure,
    mut newthis: *mut zval,
    mut scope: *mut zend_class_entry,
) -> bool {
    let mut func: *mut zend_function = &raw mut (*closure).func;
    let mut is_fake_closure: bool =
        crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_FAKE_CLOSURE as uint32_t);
    if crate::zend_type_core::ptr_is_present(newthis.is_null()) {
        if crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_STATIC as uint32_t) {
            zend_error(
                E_WARNING,
                b"Cannot bind an instance to a static closure, this will be an error in PHP 9\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int != 0;
        }
        if crate::zend_type_core::value_is_nonzero(is_fake_closure as ::core::ffi::c_int)
            && crate::zend_type_core::ptr_is_present((*func).common.scope.is_null())
            && !instanceof_function((*(*newthis).value.obj).ce, (*func).common.scope)
        {
            zend_error(
                E_WARNING,
                b"Cannot bind method %s::%s() to object of class %s, this will be an error in PHP 9\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*func).common.scope).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*func).common.function_name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*(*(*newthis).value.obj).ce).name).val
                    as *mut ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int != 0;
        }
    } else if crate::zend_type_core::value_is_nonzero(is_fake_closure as ::core::ffi::c_int)
        && crate::zend_type_core::ptr_is_present((*func).common.scope.is_null())
        && crate::zend_type_core::flags_are_clear((*func).common.fn_flags, ZEND_ACC_STATIC as uint32_t)
    {
        zend_error(
            E_WARNING,
            b"Cannot unbind $this of method, this will be an error in PHP 9\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int != 0;
    } else if !is_fake_closure
        && !(zval_get_type(&raw mut (*closure).this_ptr) as ::core::ffi::c_int == IS_UNDEF)
        && crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_USES_THIS as uint32_t)
    {
        zend_error(
            E_WARNING,
            b"Cannot unbind $this of closure using $this, this will be an error in PHP 9\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::ptr_is_present(scope.is_null())
        && scope != (*func).common.scope
        && (*scope).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
    {
        zend_error(
            E_WARNING,
            b"Cannot bind closure to scope of internal class %s, this will be an error in PHP 9\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::value_is_nonzero(is_fake_closure as ::core::ffi::c_int) && scope != (*func).common.scope {
        if crate::zend_type_core::ptr_is_absent((*func).common.scope.is_null()) {
            zend_error(
                E_WARNING,
                b"Cannot rebind scope of closure created from function, this will be an error in PHP 9\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            zend_error(
                E_WARNING,
                b"Cannot rebind scope of closure created from method, this will be an error in PHP 9\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Closure_call(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut newthis: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut closure_result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut closure: *mut zend_closure = ::core::ptr::null_mut::<zend_closure>();
    let mut fci: zend_fcall_info = _zend_fcall_info {
        size: 0,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fci_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut newobj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut newclass: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    fci.param_count = 0 as uint32_t;
    fci.params = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_57: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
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
                current_block_57 = 9512719473022792396;
            } else {
                current_block_57 = 1109700713171191020;
            }
        } else {
            current_block_57 = 1109700713171191020;
        }
        match current_block_57 {
            9512719473022792396 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut newthis,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    let mut _num_varargs: uint32_t = _num_args.wrapping_sub(_i);
                    if (crate::zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        fci.params = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                        fci.param_count = _num_varargs;
                    } else {
                        fci.params = ::core::ptr::null_mut::<zval>();
                        fci.param_count = 0 as uint32_t;
                    }
                    if crate::zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t)
                    {
                        fci.named_params = (*execute_data).extra_named_params as *mut HashTable;
                    } else {
                        fci.named_params = ::core::ptr::null_mut::<HashTable>();
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    closure = (*execute_data).This.value.obj as *mut zend_closure;
    newobj = (*newthis).value.obj as *mut zend_object;
    newclass = (*newobj).ce as *mut zend_class_entry;
    if !zend_valid_closure_binding(closure, newthis, newclass) {
        return;
    }
    fci_cache.called_scope = newclass;
    fci.object = newobj;
    fci_cache.object = fci.object;
    fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    let mut __z_0: *mut zval = &raw mut fci.function_name;
    (*__z_0).value.obj = &raw mut (*closure).std as *mut zend_object;
    (*__z_0).u1.type_info = IS_OBJECT_EX as uint32_t;
    closure_result.u1.type_info = IS_UNDEF as uint32_t;
    fci.retval = &raw mut closure_result;
    if crate::zend_type_core::flags_any_set((*closure).func.common.fn_flags, ZEND_ACC_GENERATOR as uint32_t) {
        let mut new_closure: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        zend_create_closure(
            &raw mut new_closure,
            &raw mut (*closure).func,
            newclass,
            (*closure).called_scope,
            newthis,
        );
        closure = new_closure.value.obj as *mut zend_closure;
        fci_cache.function_handler = &raw mut (*closure).func;
        zend_call_function(&raw mut fci, &raw mut fci_cache);
        zend_gc_delref(&raw mut (*closure).std.gc);
    } else {
        let mut fake_closure: *mut zend_closure = ::core::ptr::null_mut::<zend_closure>();
        let mut my_function: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
        fake_closure = (if 0 != 0 {
            if ::core::mem::size_of::<zend_closure>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_closure>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<zend_closure>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_closure>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_closure>() as size_t)
        }) as *mut zend_closure;
        memset(
            &raw mut (*fake_closure).std as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_object>() as size_t,
        );
        (*fake_closure).std.gc.refcount = 1 as uint32_t;
        (*fake_closure).std.gc.u.type_info = GC_NULL as uint32_t;
        (*fake_closure).this_ptr.u1.type_info = IS_UNDEF as uint32_t;
        (*fake_closure).called_scope = ::core::ptr::null_mut::<zend_class_entry>();
        my_function = &raw mut (*fake_closure).func;
        if (*closure).func.type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
            memcpy(
                my_function as *mut ::core::ffi::c_void,
                &raw mut (*closure).func as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_op_array>() as size_t,
            );
        } else {
            memcpy(
                my_function as *mut ::core::ffi::c_void,
                &raw mut (*closure).func as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_internal_function>() as size_t,
            );
        }
        (*my_function).common.scope = newclass;
        if (*closure).func.type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
            (*my_function).internal_function.handler = (*closure).orig_internal_handler;
        }
        fci_cache.function_handler = my_function;
        if (*my_function).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
            && ((*closure).func.common.scope != newclass
                || crate::zend_type_core::flags_any_set((*closure).func.common.fn_flags, ZEND_ACC_HEAP_RT_CACHE as uint32_t))
        {
            let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
            (*my_function).op_array.fn_flags |= ZEND_ACC_HEAP_RT_CACHE as uint32_t;
            ptr = if 0 != 0 {
                if (*my_function).op_array.cache_size <= 8 as ::core::ffi::c_int {
                    _emalloc_8()
                } else if (*my_function).op_array.cache_size <= 16 as ::core::ffi::c_int {
                    _emalloc_16()
                } else if (*my_function).op_array.cache_size <= 24 as ::core::ffi::c_int {
                    _emalloc_24()
                } else if (*my_function).op_array.cache_size <= 32 as ::core::ffi::c_int {
                    _emalloc_32()
                } else if (*my_function).op_array.cache_size <= 40 as ::core::ffi::c_int {
                    _emalloc_40()
                } else if (*my_function).op_array.cache_size <= 48 as ::core::ffi::c_int {
                    _emalloc_48()
                } else if (*my_function).op_array.cache_size <= 56 as ::core::ffi::c_int {
                    _emalloc_56()
                } else if (*my_function).op_array.cache_size <= 64 as ::core::ffi::c_int {
                    _emalloc_64()
                } else if (*my_function).op_array.cache_size <= 80 as ::core::ffi::c_int {
                    _emalloc_80()
                } else if (*my_function).op_array.cache_size <= 96 as ::core::ffi::c_int {
                    _emalloc_96()
                } else if (*my_function).op_array.cache_size <= 112 as ::core::ffi::c_int {
                    _emalloc_112()
                } else if (*my_function).op_array.cache_size <= 128 as ::core::ffi::c_int {
                    _emalloc_128()
                } else if (*my_function).op_array.cache_size <= 160 as ::core::ffi::c_int {
                    _emalloc_160()
                } else if (*my_function).op_array.cache_size <= 192 as ::core::ffi::c_int {
                    _emalloc_192()
                } else if (*my_function).op_array.cache_size <= 224 as ::core::ffi::c_int {
                    _emalloc_224()
                } else if (*my_function).op_array.cache_size <= 256 as ::core::ffi::c_int {
                    _emalloc_256()
                } else if (*my_function).op_array.cache_size <= 320 as ::core::ffi::c_int {
                    _emalloc_320()
                } else if (*my_function).op_array.cache_size <= 384 as ::core::ffi::c_int {
                    _emalloc_384()
                } else if (*my_function).op_array.cache_size <= 448 as ::core::ffi::c_int {
                    _emalloc_448()
                } else if (*my_function).op_array.cache_size <= 512 as ::core::ffi::c_int {
                    _emalloc_512()
                } else if (*my_function).op_array.cache_size <= 640 as ::core::ffi::c_int {
                    _emalloc_640()
                } else if (*my_function).op_array.cache_size <= 768 as ::core::ffi::c_int {
                    _emalloc_768()
                } else if (*my_function).op_array.cache_size <= 896 as ::core::ffi::c_int {
                    _emalloc_896()
                } else if (*my_function).op_array.cache_size <= 1024 as ::core::ffi::c_int {
                    _emalloc_1024()
                } else if (*my_function).op_array.cache_size <= 1280 as ::core::ffi::c_int {
                    _emalloc_1280()
                } else if (*my_function).op_array.cache_size <= 1536 as ::core::ffi::c_int {
                    _emalloc_1536()
                } else if (*my_function).op_array.cache_size <= 1792 as ::core::ffi::c_int {
                    _emalloc_1792()
                } else if (*my_function).op_array.cache_size <= 2048 as ::core::ffi::c_int {
                    _emalloc_2048()
                } else if (*my_function).op_array.cache_size <= 2560 as ::core::ffi::c_int {
                    _emalloc_2560()
                } else if (*my_function).op_array.cache_size <= 3072 as ::core::ffi::c_int {
                    _emalloc_3072()
                } else if (*my_function).op_array.cache_size as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large((*my_function).op_array.cache_size as size_t)
                } else {
                    _emalloc_huge((*my_function).op_array.cache_size as size_t)
                }
            } else {
                _emalloc((*my_function).op_array.cache_size as size_t)
            };
            (*my_function).op_array.run_time_cache__ptr = ptr as *mut *mut ::core::ffi::c_void;
            memset(
                ptr,
                0 as ::core::ffi::c_int,
                (*my_function).op_array.cache_size as size_t,
            );
        }
        zend_call_function(&raw mut fci, &raw mut fci_cache);
        if (*my_function).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
            if crate::zend_type_core::flags_any_set((*fci_cache.function_handler).common.fn_flags, ZEND_ACC_HEAP_RT_CACHE as uint32_t)
            {
                _efree((*my_function).op_array.run_time_cache__ptr as *mut ::core::ffi::c_void);
            }
        }
        if 0 != 0 {
            if ::core::mem::size_of::<zend_closure>() as usize <= 8 as usize {
                _efree_8(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 16 as usize {
                _efree_16(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 24 as usize {
                _efree_24(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 32 as usize {
                _efree_32(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 40 as usize {
                _efree_40(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 48 as usize {
                _efree_48(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 56 as usize {
                _efree_56(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 64 as usize {
                _efree_64(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 80 as usize {
                _efree_80(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 96 as usize {
                _efree_96(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 112 as usize {
                _efree_112(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 128 as usize {
                _efree_128(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 160 as usize {
                _efree_160(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 192 as usize {
                _efree_192(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 224 as usize {
                _efree_224(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 256 as usize {
                _efree_256(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 320 as usize {
                _efree_320(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 384 as usize {
                _efree_384(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 448 as usize {
                _efree_448(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 512 as usize {
                _efree_512(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 640 as usize {
                _efree_640(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 768 as usize {
                _efree_768(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 896 as usize {
                _efree_896(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 1024 as usize {
                _efree_1024(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 1280 as usize {
                _efree_1280(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 1536 as usize {
                _efree_1536(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 1792 as usize {
                _efree_1792(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 2048 as usize {
                _efree_2048(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 2560 as usize {
                _efree_2560(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= 3072 as usize {
                _efree_3072(fake_closure as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_closure>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    fake_closure as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_closure>() as size_t,
                );
            } else {
                _efree_huge(
                    fake_closure as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_closure>() as size_t,
                );
            }
        } else {
            _efree(fake_closure as *mut ::core::ffi::c_void);
        }
    }
    if zval_get_type(&raw mut closure_result) as ::core::ffi::c_int != IS_UNDEF {
        if zval_get_type(&raw mut closure_result) as ::core::ffi::c_int == IS_REFERENCE {
            zend_unwrap_reference(&raw mut closure_result);
        }
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut closure_result;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    }
}
unsafe extern "C" fn do_closure_bind(
    mut return_value: *mut zval,
    mut zclosure: *mut zval,
    mut newthis: *mut zval,
    mut scope_obj: *mut zend_object,
    mut scope_str: *mut zend_string,
) {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut called_scope: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut closure: *mut zend_closure = (*zclosure).value.obj as *mut zend_closure;
    if crate::zend_type_core::ptr_is_present(scope_obj.is_null()) {
        ce = (*scope_obj).ce as *mut zend_class_entry;
    } else if crate::zend_type_core::ptr_is_present(scope_str.is_null()) {
        if zend_string_equals(
            scope_str,
            *zend_known_strings.offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize),
        ) {
            ce = (*closure).func.common.scope;
        } else {
            ce = zend_lookup_class(scope_str);
            if crate::zend_type_core::ptr_is_absent(ce.is_null()) {
                zend_error(
                    E_WARNING,
                    b"Class \"%s\" not found\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*scope_str).val as *mut ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_NULL as uint32_t;
                return;
            }
        }
    } else {
        ce = ::core::ptr::null_mut::<zend_class_entry>();
    }
    if !zend_valid_closure_binding(closure, newthis, ce) {
        return;
    }
    if crate::zend_type_core::ptr_is_present(newthis.is_null()) {
        called_scope = (*(*newthis).value.obj).ce as *mut zend_class_entry;
    } else {
        called_scope = ce;
    }
    zend_create_closure(
        return_value,
        &raw mut (*closure).func,
        ce,
        called_scope,
        newthis,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Closure_bindTo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut newthis: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut scope_obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut scope_str: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize)
        as *mut zend_string;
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
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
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
                current_block_72 = 919954187481050311;
            } else {
                current_block_72 = 26972500619410423;
            }
        } else {
            current_block_72 = 26972500619410423;
        }
        match current_block_72 {
            919954187481050311 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut newthis,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_72 = 919954187481050311;
                        } else {
                            current_block_72 = 13619784596304402172;
                        }
                    } else {
                        current_block_72 = 13619784596304402172;
                    }
                    match current_block_72 {
                        919954187481050311 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_obj_or_str(
                                _arg,
                                &raw mut scope_obj,
                                ::core::ptr::null_mut::<zend_class_entry>(),
                                &raw mut scope_str,
                                1 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_OBJECT_OR_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_OBJECT_OR_STRING as ::core::ffi::c_int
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
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    do_closure_bind(
        return_value,
        &raw mut (*execute_data).This,
        newthis,
        scope_obj,
        scope_str,
    );
}
unsafe extern "C" fn zend_closure_call_magic(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fci: zend_fcall_info = _zend_fcall_info {
        size: 0,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut params: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    memset(
        &raw mut fci as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_fcall_info>() as size_t,
    );
    memset(
        &raw mut fcc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
    );
    fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    fci.retval = return_value;
    fcc.function_handler =
        (if crate::zend_type_core::flags_any_set((*(*execute_data).func).internal_function.fn_flags, ZEND_ACC_STATIC as uint32_t) {
            (*(*(*execute_data).func).internal_function.scope).__callstatic
        } else {
            (*(*(*execute_data).func).internal_function.scope).__call
        }) as *mut zend_function;
    fci.named_params = ::core::ptr::null_mut::<HashTable>();
    fci.params = &raw mut params as *mut zval;
    fci.param_count = 2 as uint32_t;
    let mut __z: *mut zval = fci.params.offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = (*(*execute_data).func).common.function_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    if crate::zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t) {
        let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut named_param_zval: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __arr: *mut zend_array = if 0 != 0 {
            if (*execute_data)
                .This
                .u2
                .num_args
                .wrapping_add(zend_hash_num_elements((*execute_data).extra_named_params))
                <= 8 as uint32_t
            {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(
                    (*execute_data)
                        .This
                        .u2
                        .num_args
                        .wrapping_add(zend_hash_num_elements((*execute_data).extra_named_params)),
                ) as *mut zend_array
            }
        } else {
            _zend_new_array(
                (*execute_data)
                    .This
                    .u2
                    .num_args
                    .wrapping_add(zend_hash_num_elements((*execute_data).extra_named_params)),
            ) as *mut zend_array
        };
        let mut __z_0: *mut zval = fci.params.offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_0).value.arr = __arr as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_hash_real_init_mixed(
            (*fci.params.offset(1 as ::core::ffi::c_int as isize))
                .value
                .arr as *mut HashTable,
        );
        zend_copy_parameters_array(
            (*execute_data).This.u2.num_args,
            fci.params.offset(1 as ::core::ffi::c_int as isize) as *mut zval,
        );
        let mut __ht: *const HashTable = (*execute_data).extra_named_params;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                name = (*_p).key as *mut zend_string;
                named_param_zval = _z;
                let mut _pz: *mut zval = named_param_zval;
                if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz as *mut zval);
                }
                zend_hash_add_new(
                    (*fci.params.offset(1 as ::core::ffi::c_int as isize))
                        .value
                        .arr as *mut HashTable,
                    name as *mut zend_string,
                    named_param_zval as *mut zval,
                );
            }
            _p = _p.offset(1);
        }
    } else if crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args) {
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if (*execute_data).This.u2.num_args <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array((*execute_data).This.u2.num_args) as *mut zend_array
            }
        } else {
            _zend_new_array((*execute_data).This.u2.num_args) as *mut zend_array
        };
        let mut __z_1: *mut zval = fci.params.offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_1).value.arr = __arr_0 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_copy_parameters_array(
            (*execute_data).This.u2.num_args,
            fci.params.offset(1 as ::core::ffi::c_int as isize) as *mut zval,
        );
    } else {
        let mut __z_2: *mut zval = fci.params.offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_2).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
        (*__z_2).u1.type_info = IS_ARRAY as uint32_t;
    }
    fci.object = (*execute_data).This.value.obj as *mut zend_object;
    fcc.object = fci.object;
    fcc.called_scope =
        zend_get_called_scope(executor_globals.current_execute_data as *mut zend_execute_data);
    zend_call_function(&raw mut fci, &raw mut fcc);
    zval_ptr_dtor(fci.params.offset(1 as ::core::ffi::c_int as isize) as *mut zval);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Closure_getCurrent(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut prev_ex: *mut zend_execute_data = (*execute_data).prev_execute_data;
    if crate::zend_type_core::ptr_is_absent(prev_ex.is_null())
        || crate::zend_type_core::ptr_is_absent((*prev_ex).func.is_null())
        || (*(*prev_ex).func).common.fn_flags
            & (ZEND_ACC_CLOSURE | ZEND_ACC_FAKE_CLOSURE) as uint32_t
            != ZEND_ACC_CLOSURE as uint32_t
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Current function is not a closure\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut obj: *mut zend_object = ((*prev_ex).func as *mut ::core::ffi::c_char)
        .offset(-(::core::mem::size_of::<zend_object>() as usize as isize))
        as *mut zend_object;
    let mut __z: *mut zval = return_value;
    let mut __o: *mut zend_object = obj;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
unsafe extern "C" fn zend_closure_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Instantiation of class Closure is not allowed\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn zend_closure_compare(
    mut o1: *mut zval,
    mut o2: *mut zval,
) -> ::core::ffi::c_int {
    if zval_get_type(o1) as ::core::ffi::c_int != IS_OBJECT
        || zval_get_type(o2) as ::core::ffi::c_int != IS_OBJECT
        || (*(*(*o1).value.obj).handlers).compare != (*(*(*o2).value.obj).handlers).compare
    {
        return zend_std_compare_objects(o1 as *mut zval, o2 as *mut zval);
    }
    let mut lhs: *mut zend_closure = (*o1).value.obj as *mut zend_closure;
    let mut rhs: *mut zend_closure = (*o2).value.obj as *mut zend_closure;
    if !(crate::zend_type_core::flags_any_set((*lhs).func.common.fn_flags, ZEND_ACC_FAKE_CLOSURE as uint32_t)
        && crate::zend_type_core::flags_any_set((*rhs).func.common.fn_flags, ZEND_ACC_FAKE_CLOSURE as uint32_t))
    {
        return ZEND_UNCOMPARABLE;
    }
    if zval_get_type(&raw mut (*lhs).this_ptr) as ::core::ffi::c_int
        != zval_get_type(&raw mut (*rhs).this_ptr) as ::core::ffi::c_int
    {
        return ZEND_UNCOMPARABLE;
    }
    if zval_get_type(&raw mut (*lhs).this_ptr) as ::core::ffi::c_int == IS_OBJECT
        && (*lhs).this_ptr.value.obj != (*rhs).this_ptr.value.obj
    {
        return ZEND_UNCOMPARABLE;
    }
    if (*lhs).called_scope != (*rhs).called_scope {
        return ZEND_UNCOMPARABLE;
    }
    if (*lhs).func.type_0 as ::core::ffi::c_int != (*rhs).func.type_0 as ::core::ffi::c_int {
        return ZEND_UNCOMPARABLE;
    }
    if (*lhs).func.common.scope != (*rhs).func.common.scope {
        return ZEND_UNCOMPARABLE;
    }
    if !zend_string_equals(
        (*lhs).func.common.function_name,
        (*rhs).func.common.function_name,
    ) {
        return ZEND_UNCOMPARABLE;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_closure_method_def(
    mut obj: *mut zend_object,
) -> *const zend_function {
    let mut closure: *mut zend_closure = obj as *mut zend_closure;
    return &raw mut (*closure).func;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_closure_this_ptr(mut obj: *mut zval) -> *mut zval {
    let mut closure: *mut zend_closure = (*obj).value.obj as *mut zend_closure;
    return &raw mut (*closure).this_ptr;
}
unsafe extern "C" fn zend_closure_get_method(
    mut object: *mut *mut zend_object,
    mut method: *mut zend_string,
    mut key: *const zval,
) -> *mut zend_function {
    if (*method).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize).wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*method).val as *mut ::core::ffi::c_char,
            (*method).len,
            b"__invoke\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        return zend_get_closure_invoke_method(*object);
    }
    return zend_std_get_method(object, method, key as *const zval) as *mut zend_function;
}
unsafe extern "C" fn zend_closure_free_storage(mut object: *mut zend_object) {
    let mut closure: *mut zend_closure = object as *mut zend_closure;
    zend_object_std_dtor(&raw mut (*closure).std);
    if (*closure).func.type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        if crate::zend_type_core::flags_are_clear((*closure).func.op_array.fn_flags, ZEND_ACC_FAKE_CLOSURE as uint32_t) {
            zend_destroy_static_vars(&raw mut (*closure).func.op_array);
        }
        destroy_op_array(&raw mut (*closure).func.op_array);
    } else if (*closure).func.type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
        zend_string_release((*closure).func.common.function_name as *mut zend_string);
    }
    if zval_get_type(&raw mut (*closure).this_ptr) as ::core::ffi::c_int != IS_UNDEF {
        zval_ptr_dtor(&raw mut (*closure).this_ptr);
    }
}
unsafe extern "C" fn zend_closure_new(mut class_type: *mut zend_class_entry) -> *mut zend_object {
    let mut closure: *mut zend_closure = ::core::ptr::null_mut::<zend_closure>();
    closure = (if 0 != 0 {
        if ::core::mem::size_of::<zend_closure>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_closure>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<zend_closure>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_closure>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_closure>() as size_t)
    }) as *mut zend_closure;
    memset(
        closure as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_closure>() as size_t,
    );
    zend_object_std_init(&raw mut (*closure).std, class_type);
    return closure as *mut zend_object;
}
unsafe extern "C" fn zend_closure_clone(mut zobject: *mut zend_object) -> *mut zend_object {
    let mut closure: *mut zend_closure = zobject as *mut zend_closure;
    let mut result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    zend_create_closure(
        &raw mut result,
        &raw mut (*closure).func,
        (*closure).func.common.scope,
        (*closure).called_scope,
        &raw mut (*closure).this_ptr,
    );
    return result.value.obj as *mut zend_object;
}
unsafe extern "C" fn zend_closure_get_closure(
    mut obj: *mut zend_object,
    mut ce_ptr: *mut *mut zend_class_entry,
    mut fptr_ptr: *mut *mut zend_function,
    mut obj_ptr: *mut *mut zend_object,
    mut check_only: bool,
) -> zend_result {
    let mut closure: *mut zend_closure = obj as *mut zend_closure;
    *fptr_ptr = &raw mut (*closure).func;
    *ce_ptr = (*closure).called_scope;
    if zval_get_type(&raw mut (*closure).this_ptr) as ::core::ffi::c_int != IS_UNDEF {
        *obj_ptr = (*closure).this_ptr.value.obj as *mut zend_object;
    } else {
        *obj_ptr = ::core::ptr::null_mut::<zend_object>();
    }
    return SUCCESS;
}
unsafe extern "C" fn zend_closure_get_debug_info(
    mut object: *mut zend_object,
    mut is_temp: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut closure: *mut zend_closure = object as *mut zend_closure;
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut arg_info: *mut _zend_arg_info = (*closure).func.common.arg_info as *mut _zend_arg_info;
    let mut debug_info: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut zstr_args: bool = (*closure).func.type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        || crate::zend_type_core::flags_any_set((*closure).func.common.fn_flags, ZEND_ACC_USER_ARG_INFO as uint32_t);
    *is_temp = 1 as ::core::ffi::c_int;
    debug_info = if 0 != 0 {
        if 8 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0()
        } else {
            _zend_new_array(8 as uint32_t)
        }
    } else {
        _zend_new_array(8 as uint32_t)
    };
    if crate::zend_type_core::flags_any_set((*closure).func.op_array.fn_flags, ZEND_ACC_FAKE_CLOSURE as uint32_t) {
        if crate::zend_type_core::ptr_is_present((*closure).func.common.scope.is_null()) {
            let mut class_name: *mut zend_string = (*(*closure).func.common.scope).name;
            let mut func_name: *mut zend_string = (*closure).func.common.function_name;
            let mut combined: *mut zend_string = zend_string_concat3(
                &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                (*class_name).len,
                b"::\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"::\0" as *const u8 as *const ::core::ffi::c_char),
                &raw mut (*func_name).val as *mut ::core::ffi::c_char,
                (*func_name).len,
            ) as *mut zend_string;
            let mut __z: *mut zval = &raw mut val;
            let mut __s: *mut zend_string = combined;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info =
                (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
        } else {
            let mut __z_0: *mut zval = &raw mut val;
            let mut __s_0: *mut zend_string = (*closure).func.common.function_name;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&raw mut (*__s_0).gc);
                (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            }
        }
        zend_hash_update(
            debug_info,
            *zend_known_strings.offset(ZEND_STR_FUNCTION as ::core::ffi::c_int as isize),
            &raw mut val,
        );
    } else {
        let mut __z_1: *mut zval = &raw mut val;
        let mut __s_1: *mut zend_string = (*closure).func.common.function_name;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_1).gc);
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_hash_update(
            debug_info,
            *zend_known_strings.offset(ZEND_STR_NAME as ::core::ffi::c_int as isize),
            &raw mut val,
        );
        let mut __z_2: *mut zval = &raw mut val;
        let mut __s_2: *mut zend_string = (*closure).func.op_array.filename;
        (*__z_2).value.str_0 = __s_2 as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_2).gc);
            (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_hash_update(
            debug_info,
            *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize),
            &raw mut val,
        );
        let mut __z_3: *mut zval = &raw mut val;
        (*__z_3).value.lval = (*closure).func.op_array.line_start as zend_long;
        (*__z_3).u1.type_info = IS_LONG as uint32_t;
        zend_hash_update(
            debug_info,
            *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize),
            &raw mut val,
        );
    }
    if (*closure).func.type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        && crate::zend_type_core::ptr_is_present((*closure).func.op_array.static_variables.is_null())
    {
        let mut var: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut static_variables: *mut HashTable =
            (if (*closure).func.op_array.static_variables_ptr__ptr as uintptr_t
                & 1 as ::core::ffi::c_long as uintptr_t
                != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset((*closure).func.op_array.static_variables_ptr__ptr as intptr_t as isize)
                    as *mut *mut ::core::ffi::c_void)
            } else {
                (*closure).func.op_array.static_variables_ptr__ptr as *mut ::core::ffi::c_void
            }) as *mut HashTable;
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_4: *mut zval = &raw mut val;
        (*__z_4).value.arr = __arr as *mut zend_array;
        (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
        let mut __ht: *const HashTable = static_variables;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = (*_p).key as *mut zend_string;
                var = _z;
                let mut copy: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if zval_get_type(var) as ::core::ffi::c_int == IS_REFERENCE
                    && zval_refcount_p(var) == 1 as uint32_t
                {
                    var = &raw mut (*(*var).value.ref_0).val as *mut zval;
                }
                let mut _z1: *mut zval = &raw mut copy;
                let mut _z2: *const zval = var;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                zend_hash_add_new(
                    val.value.arr as *mut HashTable,
                    key as *mut zend_string,
                    &raw mut copy,
                );
            }
            _p = _p.offset(1);
        }
        if zend_hash_num_elements(val.value.arr) != 0 {
            zend_hash_update(
                debug_info,
                *zend_known_strings.offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize),
                &raw mut val,
            );
        } else {
            zval_ptr_dtor(&raw mut val);
        }
    }
    if zval_get_type(&raw mut (*closure).this_ptr) as ::core::ffi::c_int != IS_UNDEF {
        zval_addref_p(&raw mut (*closure).this_ptr);
        zend_hash_update(
            debug_info,
            *zend_known_strings.offset(ZEND_STR_THIS as ::core::ffi::c_int as isize),
            &raw mut (*closure).this_ptr,
        );
    }
    if crate::zend_type_core::ptr_is_present(arg_info.is_null())
        && (crate::zend_type_core::value_is_nonzero((*closure).func.common.num_args)
            || crate::zend_type_core::flags_any_set((*closure).func.common.fn_flags, ZEND_ACC_VARIADIC as uint32_t))
    {
        let mut i: uint32_t = 0;
        let mut num_args: uint32_t = 0;
        let mut required: uint32_t = (*closure).func.common.required_num_args;
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_5: *mut zval = &raw mut val;
        (*__z_5).value.arr = __arr_0 as *mut zend_array;
        (*__z_5).u1.type_info = IS_ARRAY_EX as uint32_t;
        num_args = (*closure).func.common.num_args;
        if crate::zend_type_core::flags_any_set((*closure).func.common.fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
            num_args = num_args.wrapping_add(1);
        }
        i = 0 as uint32_t;
        while i < num_args {
            let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut info: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            if zstr_args {
                name = zend_strpprintf(
                    0 as size_t,
                    b"%s$%s\0" as *const u8 as *const ::core::ffi::c_char,
                    if (*arg_info).type_0.type_mask >> _ZEND_SEND_MODE_SHIFT & 3 as uint32_t != 0 {
                        b"&\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    &raw mut (*(*arg_info).name).val as *mut ::core::ffi::c_char,
                );
            } else {
                name = zend_strpprintf(
                    0 as size_t,
                    b"%s$%s\0" as *const u8 as *const ::core::ffi::c_char,
                    if (*arg_info).type_0.type_mask >> _ZEND_SEND_MODE_SHIFT & 3 as uint32_t != 0 {
                        b"&\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*(arg_info as *mut zend_internal_arg_info)).name,
                );
            }
            let mut __z_6: *mut zval = &raw mut info;
            let mut __s_3: *mut zend_string = zend_strpprintf(
                0 as size_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                if i >= required {
                    b"<optional>\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"<required>\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            (*__z_6).value.str_0 = __s_3 as *mut zend_string;
            (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
            zend_hash_update(
                val.value.arr as *mut HashTable,
                name as *mut zend_string,
                &raw mut info,
            );
            zend_string_release_ex(name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            arg_info = arg_info.offset(1);
            i = i.wrapping_add(1);
        }
        zend_hash_str_update(
            debug_info,
            b"parameter\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut val,
        );
    }
    return debug_info;
}
unsafe extern "C" fn zend_closure_get_gc(
    mut obj: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut closure: *mut zend_closure = obj as *mut zend_closure;
    *table = if zval_get_type(&raw mut (*closure).this_ptr) as ::core::ffi::c_int != IS_NULL {
        &raw mut (*closure).this_ptr
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    *n = if zval_get_type(&raw mut (*closure).this_ptr) as ::core::ffi::c_int != IS_NULL {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    return (if (*closure).func.type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
        && crate::zend_type_core::flags_are_clear((*closure).func.op_array.fn_flags, ZEND_ACC_FAKE_CLOSURE as uint32_t)
    {
        if (*closure).func.op_array.static_variables_ptr__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*closure).func.op_array.static_variables_ptr__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*closure).func.op_array.static_variables_ptr__ptr as *mut ::core::ffi::c_void
        }
    } else {
        NULL
    }) as *mut HashTable;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Closure___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Instantiation of class Closure is not allowed\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn zend_closure_internal_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut closure: *mut zend_closure = ((*execute_data).func as *mut ::core::ffi::c_char)
        .offset(-(::core::mem::size_of::<zend_object>() as usize as isize))
        as *mut zend_object as *mut zend_closure;
    (*closure)
        .orig_internal_handler
        .expect("non-null function pointer")(execute_data, return_value);
    (*execute_data).This.u1.type_info |=
        ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int) as uint32_t;
    (*execute_data).This.value.obj = &raw mut (*closure).std as *mut zend_object;
}
#[no_mangle]
pub unsafe extern "C" fn zend_create_closure(
    mut res: *mut zval,
    mut func: *mut zend_function,
    mut scope: *mut zend_class_entry,
    mut called_scope: *mut zend_class_entry,
    mut this_ptr: *mut zval,
) {
    zend_create_closure_ex(
        res,
        func,
        scope,
        called_scope,
        this_ptr,
        crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_FAKE_CLOSURE as uint32_t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_create_fake_closure(
    mut res: *mut zval,
    mut func: *mut zend_function,
    mut scope: *mut zend_class_entry,
    mut called_scope: *mut zend_class_entry,
    mut this_ptr: *mut zval,
) {
    let mut closure: *mut zend_closure = ::core::ptr::null_mut::<zend_closure>();
    zend_create_closure_ex(res, func, scope, called_scope, this_ptr, true_0 != 0);
    closure = (*res).value.obj as *mut zend_closure;
    (*closure).func.common.fn_flags |= ZEND_ACC_FAKE_CLOSURE as uint32_t;
    if zval_get_type(&raw mut (*closure).this_ptr) as ::core::ffi::c_int != IS_OBJECT {
        (*closure).std.gc.u.type_info |=
            (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
    }
}
static mut trampoline_arg_info: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
#[no_mangle]
pub unsafe extern "C" fn zend_closure_bind_var(
    mut closure_zv: *mut zval,
    mut var_name: *mut zend_string,
    mut var: *mut zval,
) {
    let mut closure: *mut zend_closure = (*closure_zv).value.obj as *mut zend_closure;
    let mut static_variables: *mut HashTable =
        (if (*closure).func.op_array.static_variables_ptr__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*closure).func.op_array.static_variables_ptr__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*closure).func.op_array.static_variables_ptr__ptr as *mut ::core::ffi::c_void
        }) as *mut HashTable;
    zend_hash_update(
        static_variables,
        var_name as *mut zend_string,
        var as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_closure_bind_var_ex(
    mut closure_zv: *mut zval,
    mut offset: uint32_t,
    mut val: *mut zval,
) {
    let mut closure: *mut zend_closure = (*closure_zv).value.obj as *mut zend_closure;
    let mut static_variables: *mut HashTable =
        (if (*closure).func.op_array.static_variables_ptr__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*closure).func.op_array.static_variables_ptr__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*closure).func.op_array.static_variables_ptr__ptr as *mut ::core::ffi::c_void
        }) as *mut HashTable;
    let mut var: *mut zval = ((*static_variables).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
        .offset(offset as isize) as *mut zval;
    zval_ptr_dtor(var as *mut zval);
    let mut _z1: *mut zval = var;
    let mut _z2: *const zval = val;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
}
static mut arginfo_class_Closure___construct: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_Closure_bind: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_Closure_bindTo: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_Closure_call: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_Closure_fromCallable: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_Closure_getCurrent: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut class_Closure_methods: [zend_function_entry; 7] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
unsafe extern "C" fn register_class_Closure() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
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
        },
        properties_info: _zend_array {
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
        },
        constants_table: _zend_array {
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
        },
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"Closure\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Closure\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_Closure_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE) as uint32_t,
    );
    return class_entry;
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    class_Closure_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Closure___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Closure___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"bind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Closure_bind as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Closure_bind as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"bindTo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Closure_bindTo as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Closure_bindTo as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"call\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Closure_call as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Closure_call as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"fromCallable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Closure_fromCallable
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Closure_fromCallable
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getCurrent\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Closure_getCurrent
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Closure_getCurrent as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_Closure_getCurrent = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: b"Closure\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    _ZEND_TYPE_NULLABLE_BIT as uint32_t
                } else {
                    0 as uint32_t
                })
                | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Closure_fromCallable = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Closure\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"callback\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_Closure_call = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"newThis\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 8 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 8 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 8 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"args\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_Closure_bindTo = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Closure\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"newThis\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 8 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 8 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 8 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 1 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"newScope\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: b"\"static\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_Closure_bind = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Closure\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"closure\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Closure\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"newThis\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 8 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 8 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 8 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 1 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"newScope\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: b"\"static\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_Closure___construct = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    trampoline_arg_info = [_zend_internal_arg_info {
        name: b"arguments\0" as *const u8 as *const ::core::ffi::c_char,
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                        (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    } else {
                        (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

// Hand-written (round 6): seven functions failed to translate in
// c2rust, all with "name not declared: 'zend_ce_closure'" — the
// importer quirk from rounds 4-5 (see fixup-zend_closures.py).
// Faithful manual translations of Zend/zend_closures.c, following
// this TU's own translated idioms.

#[no_mangle]
pub unsafe extern "C" fn zend_register_closure_ce() {
    zend_ce_closure = register_class_Closure();
    (*zend_ce_closure).c2rust_unnamed_0.create_object = Some(zend_closure_new);
    (*zend_ce_closure).default_object_handlers = &raw const closure_handlers;

    memcpy(
        &raw mut closure_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    closure_handlers.free_obj = Some(zend_closure_free_storage);
    closure_handlers.get_constructor = Some(zend_closure_get_constructor);
    closure_handlers.get_method = Some(zend_closure_get_method);
    closure_handlers.compare = Some(zend_closure_compare);
    closure_handlers.clone_obj = Some(zend_closure_clone);
    closure_handlers.get_debug_info = Some(zend_closure_get_debug_info);
    closure_handlers.get_closure = Some(zend_closure_get_closure);
    closure_handlers.get_gc = Some(zend_closure_get_gc);
}

unsafe extern "C" fn zend_create_closure_ex(
    mut res: *mut zval,
    mut func: *mut zend_function,
    mut scope: *mut zend_class_entry,
    mut called_scope: *mut zend_class_entry,
    mut this_ptr: *mut zval,
    mut is_fake: bool,
) {
    let mut closure: *mut zend_closure;
    let mut ptr: *mut ::core::ffi::c_void;

    object_init_ex(res, zend_ce_closure);

    closure = (*res).value.obj as *mut zend_closure;

    if crate::zend_type_core::ptr_is_absent(scope.is_null())
        && crate::zend_type_core::ptr_is_present(this_ptr.is_null())
        && zval_get_type(this_ptr) as ::core::ffi::c_int != IS_UNDEF
    {
        /* use dummy scope if we're binding an object without specifying a scope */
        /* maybe it would be better to create one for this purpose */
        scope = zend_ce_closure;
    }

    if (*func).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        memcpy(
            &raw mut (*closure).func as *mut ::core::ffi::c_void,
            func as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_op_array>() as size_t,
        );
        (*closure).func.common.fn_flags |= ZEND_ACC_CLOSURE as uint32_t;
        (*closure).func.common.fn_flags &= !ZEND_ACC_IMMUTABLE as uint32_t;

        zend_string_addref((*closure).func.op_array.function_name);
        if crate::zend_type_core::ptr_is_present((*closure).func.op_array.refcount.is_null()) {
            *(*closure).func.op_array.refcount += 1;
        }

        /* For fake closures, we want to reuse the static variables of the original function. */
        // ZEND_MAP_PTR_GET(func->op_array.static_variables_ptr)
        let mut ht: *mut HashTable =
            (if (*func).op_array.static_variables_ptr__ptr as uintptr_t
                & 1 as ::core::ffi::c_long as uintptr_t
                != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset((*func).op_array.static_variables_ptr__ptr as intptr_t as isize)
                    as *mut *mut ::core::ffi::c_void)
            } else {
                (*func).op_array.static_variables_ptr__ptr as *mut ::core::ffi::c_void
            }) as *mut HashTable;
        if !is_fake {
            if crate::zend_type_core::ptr_is_absent(ht.is_null()) {
                ht = (*closure).func.op_array.static_variables;
            }
            // ZEND_MAP_PTR_INIT(closure->func.op_array.static_variables_ptr,
            //     ht ? zend_array_dup(ht) : NULL)
            (*closure).func.op_array.static_variables_ptr__ptr = if crate::zend_type_core::ptr_is_absent(ht.is_null()) {
                ::core::ptr::null_mut::<HashTable>()
            } else {
                zend_array_dup(ht)
            };
        } else if crate::zend_type_core::ptr_is_present((*func).op_array.static_variables.is_null()) {
            if crate::zend_type_core::ptr_is_absent(ht.is_null()) {
                ht = zend_array_dup((*func).op_array.static_variables);
                // ZEND_MAP_PTR_SET(func->op_array.static_variables_ptr, ht)
                if (*func).op_array.static_variables_ptr__ptr as uintptr_t
                    & 1 as ::core::ffi::c_long as uintptr_t
                    != 0
                {
                    let mut __p: *mut *mut ::core::ffi::c_void =
                        (compiler_globals.map_ptr_base as *mut ::core::ffi::c_char).offset(
                            (*func).op_array.static_variables_ptr__ptr as intptr_t as isize,
                        ) as *mut *mut ::core::ffi::c_void;
                    *__p = ht as *mut ::core::ffi::c_void;
                } else {
                    (*func).op_array.static_variables_ptr__ptr = ht;
                }
            }
            // ZEND_MAP_PTR_INIT(closure->func.op_array.static_variables_ptr, ht)
            (*closure).func.op_array.static_variables_ptr__ptr = ht;
        }

        /* Runtime cache is scope-dependent, so we cannot reuse it if the scope changed */
        // ZEND_MAP_PTR_GET(func->op_array.run_time_cache)
        ptr = (if (*func).op_array.run_time_cache__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*func).op_array.run_time_cache__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*func).op_array.run_time_cache__ptr as *mut ::core::ffi::c_void
        }) as *mut ::core::ffi::c_void;
        if crate::zend_type_core::ptr_is_absent(ptr.is_null())
            || (*func).common.scope != scope
            || crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_HEAP_RT_CACHE as uint32_t)
        {
            if crate::zend_type_core::ptr_is_absent(ptr.is_null())
                && crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_CLOSURE as uint32_t)
                && ((*func).common.scope == scope
                    || crate::zend_type_core::flags_are_clear((*func).common.fn_flags, ZEND_ACC_IMMUTABLE as uint32_t))
            {
                /* If a real closure is used for the first time, we create a shared runtime cache
                 * and remember which scope it is for. */
                if (*func).common.scope != scope {
                    (*func).common.scope = scope;
                }
                ptr = zend_arena_alloc(
                    &raw mut compiler_globals.arena,
                    (*func).op_array.cache_size as size_t,
                );
                // ZEND_MAP_PTR_SET(func->op_array.run_time_cache, ptr)
                if (*func).op_array.run_time_cache__ptr as uintptr_t
                    & 1 as ::core::ffi::c_long as uintptr_t
                    != 0
                {
                    let mut __p: *mut *mut ::core::ffi::c_void =
                        (compiler_globals.map_ptr_base as *mut ::core::ffi::c_char).offset(
                            (*func).op_array.run_time_cache__ptr as intptr_t as isize,
                        ) as *mut *mut ::core::ffi::c_void;
                    *__p = ptr;
                } else {
                    (*func).op_array.run_time_cache__ptr = ptr as *mut *mut ::core::ffi::c_void;
                }
                (*closure).func.op_array.fn_flags &= !ZEND_ACC_HEAP_RT_CACHE as uint32_t;
            } else {
                /* Otherwise, we use a non-shared runtime cache */
                ptr = _emalloc((*func).op_array.cache_size as size_t);
                (*closure).func.op_array.fn_flags |= ZEND_ACC_HEAP_RT_CACHE as uint32_t;
            }
            memset(ptr, 0 as ::core::ffi::c_int, (*func).op_array.cache_size as size_t);
        }
        // ZEND_MAP_PTR_INIT(closure->func.op_array.run_time_cache, ptr)
        (*closure).func.op_array.run_time_cache__ptr = ptr as *mut *mut ::core::ffi::c_void;
    } else {
        memcpy(
            &raw mut (*closure).func as *mut ::core::ffi::c_void,
            func as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        (*closure).func.common.fn_flags |= ZEND_ACC_CLOSURE as uint32_t;
        /* wrap internal function handler to avoid memory leak */
        if (*closure).func.internal_function.handler == Some(zend_closure_internal_handler) {
            /* avoid infinity recursion, by taking handler from nested closure */
            let mut nested: *mut zend_closure = (func as *mut ::core::ffi::c_char)
                .offset(-(::core::mem::size_of::<zend_object>() as usize as isize))
                as *mut zend_closure;
            // ZEND_ASSERT(nested->std.ce == zend_ce_closure) — compiled out (crate::zend_type_core::value_is_zero(ZEND_DEBUG)).
            (*closure).orig_internal_handler = (*nested).orig_internal_handler;
        } else {
            (*closure).orig_internal_handler = (*closure).func.internal_function.handler;
        }
        (*closure).func.internal_function.handler = Some(zend_closure_internal_handler);
        zend_string_addref((*closure).func.op_array.function_name);
        if crate::zend_type_core::ptr_is_absent((*func).common.scope.is_null()) {
            /* if it's a free function, we won't set scope & this since they're meaningless */
            this_ptr = ::core::ptr::null_mut::<zval>();
            scope = ::core::ptr::null_mut::<zend_class_entry>();
        }
    }

    (*closure).this_ptr.u1.type_info = IS_UNDEF as uint32_t;
    /* Invariant:
     * If the closure is unscoped or static, it has no bound object. */
    (*closure).func.common.scope = scope;
    (*closure).called_scope = called_scope;
    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
        (*closure).func.common.fn_flags |= ZEND_ACC_PUBLIC as uint32_t;
        if crate::zend_type_core::ptr_is_present(this_ptr.is_null())
            && zval_get_type(this_ptr) as ::core::ffi::c_int == IS_OBJECT
            && crate::zend_type_core::flags_are_clear((*closure).func.common.fn_flags, ZEND_ACC_STATIC as uint32_t)
        {
            // ZVAL_OBJ_COPY(&closure->this_ptr, Z_OBJ_P(this_ptr))
            let mut __z: *mut zval = &raw mut (*closure).this_ptr;
            let mut __o: *mut zend_object = (*this_ptr).value.obj;
            zend_gc_addref(&raw mut (*__o).gc);
            (*__z).value.obj = __o;
            (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn zend_get_closure_invoke_method(
    mut object: *mut zend_object,
) -> *mut zend_function {
    let mut closure: *mut zend_closure = object as *mut zend_closure;
    let mut invoke: *mut zend_function =
        _emalloc(::core::mem::size_of::<zend_function>() as size_t) as *mut zend_function;
    let keep_flags: uint32_t = (ZEND_ACC_RETURN_REFERENCE
        | ZEND_ACC_VARIADIC
        | ZEND_ACC_HAS_RETURN_TYPE
        | ZEND_ACC_DEPRECATED) as uint32_t;

    (*invoke).common = (*closure).func.common;
    /* We return ZEND_INTERNAL_FUNCTION, but arg_info representation is the
     * same as for ZEND_USER_FUNCTION (uses zend_string* instead of char*).
     * This is not a problem, because ZEND_ACC_HAS_TYPE_HINTS is never set,
     * and we won't check arguments on internal function. We also set
     * ZEND_ACC_USER_ARG_INFO flag to prevent invalid usage by Reflection */
    (*invoke).type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
    (*invoke).internal_function.fn_flags = (ZEND_ACC_PUBLIC | ZEND_ACC_CALL_VIA_HANDLER)
        as uint32_t
        | ((*closure).func.common.fn_flags & keep_flags);
    if (*closure).func.type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
        || crate::zend_type_core::flags_any_set((*closure).func.common.fn_flags, ZEND_ACC_USER_ARG_INFO as uint32_t)
    {
        (*invoke).internal_function.fn_flags |= ZEND_ACC_USER_ARG_INFO as uint32_t;
    }
    (*invoke).internal_function.handler = Some(zim_Closure___invoke);
    (*invoke).internal_function.doc_comment = ::core::ptr::null_mut::<zend_string>();
    (*invoke).internal_function.module = ::core::ptr::null_mut::<_zend_module_entry>();
    (*invoke).internal_function.scope = zend_ce_closure;
    (*invoke).internal_function.function_name =
        *zend_known_strings.offset(ZEND_STR_MAGIC_INVOKE as ::core::ffi::c_int as isize);
    return invoke;
}

unsafe extern "C" fn zend_create_closure_from_callable(
    mut return_value: *mut zval,
    mut callable: *mut zval,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut mptr: *mut zend_function;
    let mut instance: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut call: zend_internal_function = ::core::mem::zeroed();

    if !zend_is_callable_ex(
        callable,
        ::core::ptr::null_mut::<zend_object>(),
        0 as uint32_t,
        ::core::ptr::null_mut::<*mut zend_string>(),
        &raw mut fcc,
        error,
    ) {
        return FAILURE;
    }

    mptr = fcc.function_handler;
    if crate::zend_type_core::flags_any_set((*mptr).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t) {
        /* For Closure::fromCallable([$closure, "__invoke"]) return $closure. */
        if crate::zend_type_core::ptr_is_present(fcc.object.is_null())
            && (*fcc.object).ce == zend_ce_closure
            && zend_string_equals(
                (*mptr).common.function_name,
                *zend_known_strings.offset(ZEND_STR_MAGIC_INVOKE as ::core::ffi::c_int as isize),
            )
        {
            // RETVAL_OBJ_COPY(fcc.object)
            let mut __z: *mut zval = return_value;
            let mut __o: *mut zend_object = fcc.object;
            zend_gc_addref(&raw mut (*__o).gc);
            (*__z).value.obj = __o;
            (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
            // zend_free_trampoline(mptr), inlined from Zend/zend_object_handlers.h:345
            // (same form as round 5's zif_method_exists).
            if mptr == &raw mut executor_globals.trampoline as *mut zend_function {
                executor_globals.trampoline.common.attributes =
                    ::core::ptr::null_mut::<HashTable>();
                executor_globals.trampoline.common.function_name =
                    ::core::ptr::null_mut::<zend_string>();
            } else {
                _efree(mptr as *mut ::core::ffi::c_void);
            }
            return SUCCESS;
        }

        if crate::zend_type_core::ptr_is_absent((*mptr).common.scope.is_null()) {
            return FAILURE;
        }
        if crate::zend_type_core::flags_any_set((*mptr).common.fn_flags, ZEND_ACC_STATIC as uint32_t) {
            if (*(*mptr).common.scope).__callstatic.is_null() {
                return FAILURE;
            }
        } else {
            if (*(*mptr).common.scope).__call.is_null() {
                return FAILURE;
            }
        }

        memset(
            &raw mut call as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        call.type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
        call.fn_flags =
            (*mptr).common.fn_flags & (ZEND_ACC_STATIC | ZEND_ACC_DEPRECATED) as uint32_t;
        call.handler = Some(zend_closure_call_magic);
        call.function_name = (*mptr).common.function_name;
        call.scope = (*mptr).common.scope;
        call.doc_comment = ::core::ptr::null_mut::<zend_string>();
        call.attributes = (*mptr).common.attributes;

        // zend_free_trampoline(mptr), inlined (see above).
        if mptr == &raw mut executor_globals.trampoline as *mut zend_function {
            executor_globals.trampoline.common.attributes =
                ::core::ptr::null_mut::<HashTable>();
            executor_globals.trampoline.common.function_name =
                ::core::ptr::null_mut::<zend_string>();
        } else {
            _efree(mptr as *mut ::core::ffi::c_void);
        }
        mptr = &raw mut call as *mut zend_internal_function as *mut zend_function;
    }

    if crate::zend_type_core::ptr_is_present(fcc.object.is_null()) {
        // ZVAL_OBJ(&instance, fcc.object)
        instance.value.obj = fcc.object;
        instance.u1.type_info = IS_OBJECT_EX as uint32_t;
        zend_create_fake_closure(
            return_value,
            mptr,
            (*mptr).common.scope,
            fcc.called_scope,
            &raw mut instance,
        );
    } else {
        zend_create_fake_closure(
            return_value,
            mptr,
            (*mptr).common.scope,
            fcc.called_scope,
            ::core::ptr::null_mut::<zval>(),
        );
    }

    if mptr as *mut ::core::ffi::c_void == &raw mut call as *mut ::core::ffi::c_void {
        zend_string_release((*mptr).common.function_name);
    }

    return SUCCESS;
}

#[no_mangle]
pub unsafe extern "C" fn zim_Closure_fromCallable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut callable: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        _real_arg = _real_arg.offset(1);
        _arg = _real_arg;
        // Z_PARAM_ZVAL(callable)
        zend_parse_arg_zval_deref(_arg, &raw mut callable, 0 as ::core::ffi::c_int != 0);
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }

    if zval_get_type(callable) as ::core::ffi::c_int == IS_OBJECT
        && instanceof_function((*(*callable).value.obj).ce, zend_ce_closure) as ::core::ffi::c_int
            != 0
    {
        /* It's already a closure */
        // RETURN_COPY(callable): ZVAL_COPY is copy + GC_ADDREF when refcounted.
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = callable;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        return;
    }

    if zend_create_closure_from_callable(return_value, callable, &raw mut error) == FAILURE {
        if crate::zend_type_core::ptr_is_present(error.is_null()) {
            zend_type_error(
                b"Failed to create closure from callable: %s " as *const u8
                    as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            zend_type_error(
                b"Failed to create closure from callable " as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn zim_Closure_bind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zclosure: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newthis: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut scope_obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut scope_str: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        // arg 1: Z_PARAM_OBJECT_OF_CLASS(zclosure, zend_ce_closure)
        _i = _i.wrapping_add(1);
        _real_arg = _real_arg.offset(1);
        _arg = _real_arg;
        if !zend_parse_arg_object(
            _arg,
            &raw mut zclosure,
            zend_ce_closure,
            0 as ::core::ffi::c_int != 0,
        ) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            // Z_PARAM_OBJECT_OF_CLASS_EX: _ce is non-null, so the
            // error is ZPP_ERROR_WRONG_CLASS with the class name.
            _error = &raw mut (*(*zend_ce_closure).name).val as *mut ::core::ffi::c_char;
            _error_code = ZPP_ERROR_WRONG_CLASS;
        } else {
            // arg 2: Z_PARAM_OBJECT_OR_NULL(newthis)
            _optional = 1 as ::core::ffi::c_int != 0;
            _i = _i.wrapping_add(1);
            if !_optional || _i <= _num_args {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut newthis,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = Z_EXPECTED_OBJECT_OR_NULL as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    // arg 3 (optional): Z_PARAM_OBJ_OR_STR_OR_NULL(scope_obj, scope_str)
                    _i = _i.wrapping_add(1);
                    if _i <= _num_args {
                        _real_arg = _real_arg.offset(1);
                        _arg = _real_arg;
                        if !zend_parse_arg_obj_or_str(
                            _arg,
                            &raw mut scope_obj,
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            &raw mut scope_str,
                            1 as ::core::ffi::c_int != 0,
                            _i,
                        ) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            _expected_type =
                                Z_EXPECTED_OBJECT_OR_STRING_OR_NULL as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    do_closure_bind(return_value, zclosure, newthis, scope_obj, scope_str);
}

#[no_mangle]
pub unsafe extern "C" fn zend_closure_from_frame(
    mut return_value: *mut zval,
    mut call: *mut zend_execute_data,
) {
    let mut instance: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut trampoline: zend_internal_function = ::core::mem::zeroed();
    let mut mptr: *mut zend_function = (*call).func;

    if crate::zend_type_core::flags_any_set((*call).This.u1.type_info, ZEND_CALL_CLOSURE as uint32_t) {
        // RETURN_OBJ(ZEND_CLOSURE_OBJECT(mptr))
        let mut __z: *mut zval = return_value;
        let mut __o: *mut zend_object = (mptr as *mut ::core::ffi::c_char)
            .offset(-(::core::mem::size_of::<zend_object>() as usize as isize))
            as *mut zend_object;
        (*__z).value.obj = __o;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    }

    if crate::zend_type_core::flags_any_set((*mptr).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t) {
        if crate::zend_type_core::flags_any_set((*call).This.u1.type_info, ZEND_CALL_HAS_THIS as uint32_t)
            && (*(*call).This.value.obj).ce == zend_ce_closure
            && zend_string_equals(
                (*mptr).common.function_name,
                *zend_known_strings.offset(ZEND_STR_MAGIC_INVOKE as ::core::ffi::c_int as isize),
            )
        {
            // zend_free_trampoline(mptr), inlined from Zend/zend_object_handlers.h:345
            // (same form as round 5's zif_method_exists).
            if mptr == &raw mut executor_globals.trampoline as *mut zend_function {
                executor_globals.trampoline.common.attributes =
                    ::core::ptr::null_mut::<HashTable>();
                executor_globals.trampoline.common.function_name =
                    ::core::ptr::null_mut::<zend_string>();
            } else {
                _efree(mptr as *mut ::core::ffi::c_void);
            }
            // RETURN_OBJ_COPY(Z_OBJ(call->This))
            let mut __z: *mut zval = return_value;
            let mut __o: *mut zend_object = (*call).This.value.obj;
            zend_gc_addref(&raw mut (*__o).gc);
            (*__z).value.obj = __o;
            (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
            return;
        }

        memset(
            &raw mut trampoline as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        trampoline.type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
        trampoline.fn_flags = (*mptr).common.fn_flags
            & (ZEND_ACC_STATIC
                | ZEND_ACC_VARIADIC
                | ZEND_ACC_RETURN_REFERENCE
                | ZEND_ACC_DEPRECATED) as uint32_t;
        trampoline.handler = Some(zend_closure_call_magic);
        trampoline.function_name = (*mptr).common.function_name;
        trampoline.scope = (*mptr).common.scope;
        trampoline.doc_comment = ::core::ptr::null_mut::<zend_string>();
        if crate::zend_type_core::flags_any_set(trampoline.fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
            trampoline.arg_info = &raw mut trampoline_arg_info
                as *mut [zend_internal_arg_info; 1]
                as *mut zend_internal_arg_info;
        }
        trampoline.attributes = (*mptr).common.attributes;

        // zend_free_trampoline(mptr), inlined (see above).
        if mptr == &raw mut executor_globals.trampoline as *mut zend_function {
            executor_globals.trampoline.common.attributes =
                ::core::ptr::null_mut::<HashTable>();
            executor_globals.trampoline.common.function_name =
                ::core::ptr::null_mut::<zend_string>();
        } else {
            _efree(mptr as *mut ::core::ffi::c_void);
        }
        mptr = &raw mut trampoline as *mut zend_internal_function as *mut zend_function;
    }

    if crate::zend_type_core::flags_any_set((*call).This.u1.type_info, ZEND_CALL_HAS_THIS as uint32_t) {
        // ZVAL_OBJ(&instance, Z_OBJ(call->This))
        instance.value.obj = (*call).This.value.obj;
        instance.u1.type_info = IS_OBJECT_EX as uint32_t;

        zend_create_fake_closure(
            return_value,
            mptr,
            (*mptr).common.scope,
            (*(*call).This.value.obj).ce,
            &raw mut instance,
        );
    } else {
        zend_create_fake_closure(
            return_value,
            mptr,
            (*mptr).common.scope,
            (*call).This.value.ce,
            ::core::ptr::null_mut::<zval>(),
        );
    }

    if mptr as *mut ::core::ffi::c_void == &raw mut trampoline as *mut ::core::ffi::c_void {
        zend_string_release((*mptr).common.function_name);
    }
}
