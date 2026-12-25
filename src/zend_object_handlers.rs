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
pub struct _zend_fiber_stack {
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

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_visibility_string(fn_flags: uint32_t) -> *mut ::core::ffi::c_char;
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_lazy_object_init(obj: *mut zend_object) -> *mut zend_object;
    fn zend_lazy_object_get_instance(obj: *mut zend_object) -> *mut zend_object;
    fn zend_lazy_object_get_flags(obj: *const zend_object) -> zend_lazy_object_flags_t;
    fn zend_lazy_object_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_lazy_object_debug_info(
        object: *mut zend_object,
        is_temp: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn zend_lazy_object_get_gc(
        zobj: *mut zend_object,
        table: *mut *mut zval,
        n: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn zend_update_class_constants(class_type: *mut zend_class_entry) -> zend_result;
    fn zend_get_type_by_const(type_0: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn zend_call_known_instance_method_with_2_params(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        retval_ptr: *mut zval,
        param1: *mut zval,
        param2: *mut zval,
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn zend_string_concat3(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
        str3: *const ::core::ffi::c_char,
        str3_len: size_t,
    ) -> *mut zend_string;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_copy_ctor_func(zvalue: *mut zval);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_hooked_object_build_properties(zobj: *mut zend_object) -> *mut zend_array;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_nan_coerced_to_type_warning(type_0: uint8_t);
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_object_is_true(op: *const zval) -> bool;
    fn zend_compare(op1: *mut zval, op2: *mut zval) -> ::core::ffi::c_int;
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_compare_symbol_tables(ht1: *mut HashTable, ht2: *mut HashTable) -> ::core::ffi::c_int;
    static mut zend_execute_ex: Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
    fn execute_ex(execute_data: *mut zend_execute_data);
    fn zend_get_this_object(ex: *mut zend_execute_data) -> *mut zend_object;
    fn zend_verify_prop_assignable_by_ref_ex(
        prop_info: *const zend_property_info,
        orig_val: *mut zval,
        strict: bool,
        context: zend_verify_prop_assignable_by_ref_context,
    ) -> bool;
    fn zend_readonly_property_modification_error(info: *const zend_property_info);
    fn zend_readonly_property_indirect_modification_error(info: *const zend_property_info);
    fn zend_object_released_while_assigning_to_property_error(info: *const zend_property_info);
    fn zend_asymmetric_visibility_property_modification_error(
        prop_info: *const zend_property_info,
        operation: *const ::core::ffi::c_char,
    );
    fn zend_ref_del_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *const zend_property_info,
    );
    fn zend_assign_to_typed_ref_ex(
        variable_ptr: *mut zval,
        value: *mut zval,
        value_type: uint8_t,
        strict: bool,
        garbage_ptr: *mut *mut zend_refcounted,
    ) -> *mut zval;
    fn zend_get_executed_scope() -> *mut zend_class_entry;
    fn zend_verify_property_type(
        info: *const zend_property_info,
        property: *mut zval,
        strict: bool,
    ) -> bool;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_objects_destroy_object(object: *mut zend_object);
    fn zend_objects_clone_obj(object: *mut zend_object) -> *mut zend_object;
    fn zend_objects_clone_obj_with(
        object: *mut zend_object,
        scope: *const zend_class_entry,
        properties: *const HashTable,
    ) -> *mut zend_object;
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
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
pub type zend_lazy_object_flags_t = uint8_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber {
    pub std: zend_object,
    pub flags: uint8_t,
    pub context: zend_fiber_context,
    pub caller: *mut zend_fiber_context,
    pub previous: *mut zend_fiber_context,
    pub fci: zend_fcall_info,
    pub fci_cache: zend_fcall_info_cache,
    pub execute_data: *mut zend_execute_data,
    pub stack_bottom: *mut zend_execute_data,
    pub vm_stack: zend_vm_stack,
    pub result: zval,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_context {
    pub handle: *mut ::core::ffi::c_void,
    pub kind: *mut ::core::ffi::c_void,
    pub function: zend_fiber_coroutine,
    pub cleanup: zend_fiber_clean,
    pub stack: *mut zend_fiber_stack,
    pub status: zend_fiber_status,
    pub top_observed_frame: *mut zend_execute_data,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_fiber_status = ::core::ffi::c_uint;
pub const ZEND_FIBER_STATUS_DEAD: zend_fiber_status = 3;
pub const ZEND_FIBER_STATUS_SUSPENDED: zend_fiber_status = 2;
pub const ZEND_FIBER_STATUS_RUNNING: zend_fiber_status = 1;
pub const ZEND_FIBER_STATUS_INIT: zend_fiber_status = 0;
pub type zend_fiber_stack = _zend_fiber_stack;
pub type zend_fiber_clean = Option<unsafe extern "C" fn(*mut zend_fiber_context) -> ()>;
pub type zend_fiber_coroutine = Option<unsafe extern "C" fn(*mut zend_fiber_transfer) -> ()>;
pub type zend_fiber_transfer = _zend_fiber_transfer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_transfer {
    pub context: *mut zend_fiber_context,
    pub value: zval,
    pub flags: uint8_t,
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
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type zend_verify_prop_assignable_by_ref_context = ::core::ffi::c_uint;
pub const ZEND_VERIFY_PROP_ASSIGNABLE_BY_REF_CONTEXT_MAGIC_GET:
    zend_verify_prop_assignable_by_ref_context = 1;
pub const ZEND_VERIFY_PROP_ASSIGNABLE_BY_REF_CONTEXT_ASSIGNMENT:
    zend_verify_prop_assignable_by_ref_context = 0;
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
pub type zend_file_context = _zend_file_context;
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
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_oparray_context = _zend_oparray_context;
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
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_expected_type = _zend_expected_type;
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
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_DOUBLE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const _IS_BOOL: ::core::ffi::c_int = 18;
pub const ZEND_GUARD_PROPERTY_GET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_GUARD_PROPERTY_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_GUARD_PROPERTY_UNSET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_GUARD_PROPERTY_ISSET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_GUARD_PROPERTY_MASK: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_type(mut gc_type_info: uint32_t) -> uint8_t {
    return (gc_type_info & GC_TYPE_MASK as uint32_t) as uint8_t;
}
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
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_try_addref(mut p: *mut zend_refcounted_h) {
    if crate::zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_add(1);
    }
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
pub const IS_PROP_UNINIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_PROP_REINITABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_PROP_LAZY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_WRONG_PROPERTY_INFO: *mut _zend_property_info =
    -(1 as ::core::ffi::c_int) as intptr_t as *mut _zend_property_info;
pub const ZEND_DYNAMIC_PROPERTY_OFFSET: uintptr_t =
    -(1 as ::core::ffi::c_int) as intptr_t as uintptr_t;
pub const ZEND_PROPERTY_NOT_EMPTY: ::core::ffi::c_int = ZEND_ISEMPTY;
pub const ZEND_PROPERTY_EXISTS: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_std_get_properties_ex(mut object: *mut zend_object) -> *mut HashTable {
    if zend_lazy_object_must_init(object) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_lazy_object_get_properties(object);
    }
    if crate::zend_type_core::ptr_is_absent((*object).properties.is_null()) {
        return rebuild_object_properties_internal(object);
    }
    return (*object).properties;
}
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_CHANGED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_STATIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_READONLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_VIRTUAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_PUBLIC_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_CALL_VIA_TRAMPOLINE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_NODISCARD: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_ACC_STRICT_TYPES: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_ACC_PPP_SET_MASK: ::core::ffi::c_int =
    ZEND_ACC_PUBLIC_SET | ZEND_ACC_PROTECTED_SET | ZEND_ACC_PRIVATE_SET;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const BP_VAR_R: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BP_VAR_W: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BP_VAR_RW: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BP_VAR_IS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const BP_VAR_UNSET: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_ISEMPTY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_LAZY_OBJECT_SKIP_INITIALIZATION_ON_SERIALIZE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t)
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy_proxy(mut obj: *const zend_object) -> bool {
    return crate::zend_type_core::flags_any_set((*obj).extra_flags, IS_OBJ_LAZY_PROXY as uint32_t);
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_initialized(mut obj: *const zend_object) -> bool {
    return crate::zend_type_core::flags_are_clear((*obj).extra_flags, IS_OBJ_LAZY_UNINITIALIZED as uint32_t);
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_must_init(mut obj: *const zend_object) -> bool {
    return zend_object_is_lazy(obj);
}
#[inline]
unsafe extern "C" fn zend_lazy_object_initialize_on_serialize(mut obj: *const zend_object) -> bool {
    return crate::zend_type_core::flags_are_clear(zend_lazy_object_get_flags(obj) as ::core::ffi::c_int, ZEND_LAZY_OBJECT_SKIP_INITIALIZATION_ON_SERIALIZE);
}
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_R: ::core::ffi::c_int = 82 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
) {
    zend_call_known_function(
        fn_0,
        object,
        (*object).ce as *mut zend_class_entry,
        retval_ptr,
        param_count,
        params,
        ::core::ptr::null_mut::<HashTable>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method_with_0_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
) {
    zend_call_known_instance_method(
        fn_0,
        object,
        retval_ptr,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method_with_1_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param: *mut zval,
) {
    zend_call_known_instance_method(fn_0, object, retval_ptr, 1 as uint32_t, param);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if crate::zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
        && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
#[inline(always)]
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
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
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const HASH_FLAG_HAS_EMPTY_IND: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_new_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add_new(ht, key, &raw mut tmp);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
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
unsafe extern "C" fn _zend_hash_append_ex(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut zv: *mut zval,
    mut key_guaranteed_interned: bool,
) -> *mut zval {
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    let mut _z1: *mut zval = &raw mut (*p).val;
    let mut _z2: *const zval = zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if !key_guaranteed_interned
        && crate::zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
        zend_string_addref(key);
        zend_string_hash_val(key);
    }
    (*p).key = key as *mut zend_string;
    (*p).h = (*key).h;
    nIndex = (*p).h as uint32_t | (*ht).nTableMask;
    (*p).val.u2.next = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize) = idx;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
    return &raw mut (*p).val;
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut zv: *mut zval,
) -> *mut zval {
    return _zend_hash_append_ex(ht, key, zv, 0 as ::core::ffi::c_int != 0);
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ind(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut zval,
) {
    let fresh1 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh1;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    (*p).val.value.zv = ptr;
    (*p).val.u1.type_info = IS_INDIRECT as uint32_t;
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
        zend_string_addref(key);
        zend_string_hash_val(key);
    }
    (*p).key = key as *mut zend_string;
    (*p).h = (*key).h;
    nIndex = (*p).h as uint32_t | (*ht).nTableMask;
    (*p).val.u2.next = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize) = idx;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[inline(always)]
unsafe extern "C" fn gc_check_possible_root_no_ref(mut ref_0: *mut zend_refcounted) {
    if ((*ref_0).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(ref_0);
    }
}
pub const ZEND_WRONG_PROPERTY_OFFSET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HOOKED_PROPERTY_OFFSET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IN_GET: ::core::ffi::c_int = ZEND_GUARD_PROPERTY_GET;
pub const IN_SET: ::core::ffi::c_int = ZEND_GUARD_PROPERTY_SET;
pub const IN_UNSET: ::core::ffi::c_int = ZEND_GUARD_PROPERTY_UNSET;
pub const IN_ISSET: ::core::ffi::c_int = ZEND_GUARD_PROPERTY_ISSET;
#[inline(always)]
unsafe extern "C" fn zend_objects_check_stack_limit() -> bool {
    return zend_call_stack_overflowed(executor_globals.stack_limit);
}
#[no_mangle]
pub unsafe extern "C" fn rebuild_object_properties_internal(
    mut zobj: *mut zend_object,
) -> *mut HashTable {
    if crate::zend_type_core::ptr_is_absent((*zobj).properties.is_null()) {
        let mut prop_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
        let mut ce: *mut zend_class_entry = (*zobj).ce as *mut zend_class_entry;
        let mut i: ::core::ffi::c_int = 0;
        (*zobj).properties = if 0 != 0 {
            if (*ce).default_properties_count as uint32_t <= HT_MIN_SIZE as uint32_t {
                _zend_new_array_0()
            } else {
                _zend_new_array((*ce).default_properties_count as uint32_t)
            }
        } else {
            _zend_new_array((*ce).default_properties_count as uint32_t)
        };
        if crate::zend_type_core::value_is_nonzero((*ce).default_properties_count) {
            zend_hash_real_init_mixed((*zobj).properties);
            i = 0 as ::core::ffi::c_int;
            while i < (*ce).default_properties_count {
                prop_info =
                    *(*ce).properties_info_table.offset(i as isize) as *mut zend_property_info;
                if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                    if (zval_get_type(
                        (zobj as *mut ::core::ffi::c_char).offset((*prop_info).offset as isize)
                            as *mut zval,
                    ) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        (*(*zobj).properties).u.flags |= HASH_FLAG_HAS_EMPTY_IND as uint32_t;
                    }
                    _zend_hash_append_ind(
                        (*zobj).properties,
                        (*prop_info).name as *mut zend_string,
                        (zobj as *mut ::core::ffi::c_char).offset((*prop_info).offset as isize)
                            as *mut zval,
                    );
                }
                i += 1;
            }
        }
    }
    return (*zobj).properties;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_build_object_properties_array(
    mut zobj: *mut zend_object,
) -> *mut HashTable {
    let mut prop_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut ce: *mut zend_class_entry = (*zobj).ce as *mut zend_class_entry;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: ::core::ffi::c_int = 0;
    ht = if 0 != 0 {
        if (*ce).default_properties_count as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0()
        } else {
            _zend_new_array((*ce).default_properties_count as uint32_t)
        }
    } else {
        _zend_new_array((*ce).default_properties_count as uint32_t)
    };
    if crate::zend_type_core::value_is_nonzero((*ce).default_properties_count) {
        zend_hash_real_init_mixed(ht);
        i = 0 as ::core::ffi::c_int;
        while i < (*ce).default_properties_count {
            prop_info = *(*ce).properties_info_table.offset(i as isize) as *mut zend_property_info;
            if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                prop = (zobj as *mut ::core::ffi::c_char).offset((*prop_info).offset as isize)
                    as *mut zval;
                if !((crate::zend_type_core::value_is_zero(zval_get_type(prop) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    if zval_get_type(prop) as ::core::ffi::c_int == IS_REFERENCE
                        && zval_refcount_p(prop) == 1 as uint32_t
                    {
                        prop = &raw mut (*(*prop).value.ref_0).val as *mut zval;
                    }
                    let mut _pz: *mut zval = prop;
                    if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                        zval_addref_p(_pz as *mut zval);
                    }
                    _zend_hash_append(ht, (*prop_info).name as *mut zend_string, prop as *mut zval);
                }
            }
            i += 1;
        }
    }
    return ht;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_properties(mut zobj: *mut zend_object) -> *mut HashTable {
    return zend_std_get_properties_ex(zobj);
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_properties_no_lazy_init(
    mut zobj: *mut zend_object,
) -> *mut HashTable {
    if (*(*zobj).handlers).get_properties
        == Some(zend_std_get_properties as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable)
    {
        if (crate::zend_type_core::value_is_nonzero(zend_object_is_lazy_proxy(zobj) as ::core::ffi::c_int)
            && crate::zend_type_core::value_is_nonzero(zend_lazy_object_initialized(zobj) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            let mut instance: *mut zend_object = zend_lazy_object_get_instance(zobj);
            return zend_get_properties_no_lazy_init(instance);
        }
        if crate::zend_type_core::ptr_is_absent((*zobj).properties.is_null()) {
            rebuild_object_properties_internal(zobj);
        }
        return (*zobj).properties;
    }
    return (*(*zobj).handlers)
        .get_properties
        .expect("non-null function pointer")(zobj);
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_gc(
    mut zobj: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    if (*(*zobj).handlers).get_properties
        != Some(zend_std_get_properties as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable)
    {
        *table = ::core::ptr::null_mut::<zval>();
        *n = 0 as ::core::ffi::c_int;
        return (*(*zobj).handlers)
            .get_properties
            .expect("non-null function pointer")(zobj);
    } else if zend_object_is_lazy(zobj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_lazy_object_get_gc(zobj, table as *mut *mut zval, n);
    } else if crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) {
        *table = ::core::ptr::null_mut::<zval>();
        *n = 0 as ::core::ffi::c_int;
        return (*zobj).properties;
    } else {
        *table = &raw mut (*zobj).properties_table as *mut zval as *mut zval;
        *n = (*(*zobj).ce).default_properties_count;
        return ::core::ptr::null_mut::<HashTable>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_debug_info(
    mut object: *mut zend_object,
    mut is_temp: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut ce: *mut zend_class_entry = (*object).ce as *mut zend_class_entry;
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if crate::zend_type_core::ptr_is_absent((*ce).__debugInfo.is_null()) {
        if zend_object_is_lazy(object) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return zend_lazy_object_debug_info(object, is_temp);
        }
        *is_temp = 0 as ::core::ffi::c_int;
        return (*(*object).handlers)
            .get_properties
            .expect("non-null function pointer")(object);
    }
    zend_call_known_instance_method_with_0_params(
        (*ce).__debugInfo as *mut zend_function,
        object,
        &raw mut retval,
    );
    if (zval_get_type(&raw mut retval) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_unwrap_reference(&raw mut retval);
    }
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_ARRAY {
        if !(crate::zend_type_core::value_is_nonzero(retval.u1.v.type_flags as ::core::ffi::c_int)) {
            *is_temp = 1 as ::core::ffi::c_int;
            return zend_array_dup(retval.value.arr);
        } else if zval_refcount_p(&raw mut retval) <= 1 as uint32_t {
            *is_temp = 1 as ::core::ffi::c_int;
            ht = retval.value.arr as *mut HashTable;
            return ht;
        } else {
            *is_temp = 0 as ::core::ffi::c_int;
            zval_ptr_dtor(&raw mut retval);
            return retval.value.arr as *mut HashTable;
        }
    } else if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_NULL {
        zend_error(
            E_DEPRECATED,
            b"Returning null from %s::__debugInfo() is deprecated, return an empty array instead\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        *is_temp = 1 as ::core::ffi::c_int;
        ht = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
                _zend_new_array_0()
            } else {
                _zend_new_array(0 as uint32_t)
            }
        } else {
            _zend_new_array(0 as uint32_t)
        };
        return ht;
    }
    zend_error_noreturn(
        E_ERROR,
        b"__debuginfo() must return an array\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn zend_std_call_getter(
    mut zobj: *mut zend_object,
    mut prop_name: *mut zend_string,
    mut retval: *mut zval,
) {
    let mut member: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut member;
    let mut __s: *mut zend_string = prop_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_call_known_instance_method_with_1_params(
        (*(*zobj).ce).__get as *mut zend_function,
        zobj,
        retval,
        &raw mut member,
    );
}
unsafe extern "C" fn zend_std_call_setter(
    mut zobj: *mut zend_object,
    mut prop_name: *mut zend_string,
    mut value: *mut zval,
) {
    let mut args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut __z: *mut zval =
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = prop_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let mut _z1: *mut zval =
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    zend_call_known_instance_method(
        (*(*zobj).ce).__set as *mut zend_function,
        zobj,
        ::core::ptr::null_mut::<zval>(),
        2 as uint32_t,
        &raw mut args as *mut zval,
    );
}
unsafe extern "C" fn zend_std_call_unsetter(
    mut zobj: *mut zend_object,
    mut prop_name: *mut zend_string,
) {
    let mut member: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut member;
    let mut __s: *mut zend_string = prop_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_call_known_instance_method_with_1_params(
        (*(*zobj).ce).__unset as *mut zend_function,
        zobj,
        ::core::ptr::null_mut::<zval>(),
        &raw mut member,
    );
}
unsafe extern "C" fn zend_std_call_issetter(
    mut zobj: *mut zend_object,
    mut prop_name: *mut zend_string,
    mut retval: *mut zval,
) {
    let mut member: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut member;
    let mut __s: *mut zend_string = prop_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_call_known_instance_method_with_1_params(
        (*(*zobj).ce).__isset as *mut zend_function,
        zobj,
        retval,
        &raw mut member,
    );
}
#[inline(always)]
unsafe extern "C" fn is_derived_class(
    mut child_class: *const zend_class_entry,
    mut parent_class: *const zend_class_entry,
) -> bool {
    child_class = (*child_class).c2rust_unnamed.parent;
    while crate::zend_type_core::ptr_is_present(child_class.is_null()) {
        if child_class == parent_class {
            return 1 as ::core::ffi::c_int != 0;
        }
        child_class = (*child_class).c2rust_unnamed.parent;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[inline(never)]
unsafe extern "C" fn is_protected_compatible_scope(
    mut ce: *const zend_class_entry,
    mut scope: *const zend_class_entry,
) -> ::core::ffi::c_int {
    return (crate::zend_type_core::ptr_is_present(scope.is_null())
        && (ce == scope
            || crate::zend_type_core::value_is_nonzero(is_derived_class(ce, scope) as ::core::ffi::c_int)
            || crate::zend_type_core::value_is_nonzero(is_derived_class(scope, ce) as ::core::ffi::c_int)))
        as ::core::ffi::c_int;
}
#[inline(never)]
unsafe extern "C" fn zend_get_parent_private_property(
    mut scope: *const zend_class_entry,
    mut ce: *const zend_class_entry,
    mut member: *mut zend_string,
) -> *mut zend_property_info {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut prop_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    if scope != ce && crate::zend_type_core::ptr_is_present(scope.is_null()) && crate::zend_type_core::value_is_nonzero(is_derived_class(ce, scope) as ::core::ffi::c_int) {
        zv = zend_hash_find(
            &raw const (*scope).properties_info,
            member as *mut zend_string,
        ) as *mut zval;
        if crate::zend_type_core::ptr_is_present(zv.is_null()) {
            prop_info = (*zv).value.ptr as *mut zend_property_info;
            if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_PRIVATE as uint32_t)
                && (*prop_info).ce == scope as *mut zend_class_entry
            {
                return prop_info;
            }
        }
    }
    return ::core::ptr::null_mut::<zend_property_info>();
}
#[inline(never)]
unsafe extern "C" fn zend_bad_property_access(
    mut property_info: *const zend_property_info,
    mut ce: *const zend_class_entry,
    mut member: *const zend_string,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot access %s property %s::$%s\0" as *const u8 as *const ::core::ffi::c_char,
        zend_visibility_string((*property_info).flags),
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        &raw const (*member).val as *const ::core::ffi::c_char,
    );
}
#[inline(never)]
unsafe extern "C" fn zend_bad_property_name() {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot access property starting with \"\\0\"\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
#[inline(never)]
unsafe extern "C" fn zend_forbidden_dynamic_property(
    mut ce: *const zend_class_entry,
    mut member: *const zend_string,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot create dynamic property %s::$%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        &raw const (*member).val as *const ::core::ffi::c_char,
    );
}
#[inline(never)]
unsafe extern "C" fn zend_deprecated_dynamic_property(
    mut obj: *mut zend_object,
    mut member: *const zend_string,
) -> bool {
    zend_gc_addref(&raw mut (*obj).gc);
    zend_error(
        E_DEPRECATED,
        b"Creation of dynamic property %s::$%s is deprecated\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*(*obj).ce).name).val as *mut ::core::ffi::c_char,
        &raw const (*member).val as *const ::core::ffi::c_char,
    );
    if (zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ce: *mut zend_class_entry = (*obj).ce as *mut zend_class_entry;
        zend_objects_store_del(obj);
        if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot create dynamic property %s::$%s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw const (*member).val as *const ::core::ffi::c_char,
            );
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(never)]
unsafe extern "C" fn zend_readonly_property_unset_error(
    mut ce: *mut zend_class_entry,
    mut member: *mut zend_string,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot unset readonly property %s::$%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        &raw mut (*member).val as *mut ::core::ffi::c_char,
    );
}
#[inline(always)]
unsafe extern "C" fn get_fake_or_executed_scope() -> *const zend_class_entry {
    if crate::zend_type_core::ptr_is_present(executor_globals.fake_scope.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return executor_globals.fake_scope;
    } else {
        return zend_get_executed_scope();
    };
}
#[inline(always)]
unsafe extern "C" fn zend_get_property_offset(
    mut ce: *mut zend_class_entry,
    mut member: *mut zend_string,
    mut silent: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
    mut info_ptr: *mut *const zend_property_info,
) -> uintptr_t {
    let mut current_block: u64;
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut property_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut flags: uint32_t = 0;
    let mut offset: uintptr_t = 0;
    if crate::zend_type_core::ptr_is_present(cache_slot.is_null())
        && (ce == *cache_slot.offset(0 as ::core::ffi::c_int as isize) as *mut zend_class_entry)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *info_ptr = *cache_slot
            .offset(2 as ::core::ffi::c_int as isize)
            .offset(0 as ::core::ffi::c_int as isize)
            as *const zend_property_info;
        return *cache_slot
            .offset(1 as ::core::ffi::c_int as isize)
            .offset(0 as ::core::ffi::c_int as isize) as uintptr_t;
    }
    if (zend_hash_num_elements(&raw mut (*ce).properties_info) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
        || {
            zv = zend_hash_find(&raw mut (*ce).properties_info, member as *mut zend_string)
                as *mut zval;
            crate::zend_type_core::ptr_is_absent(zv.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        }
    {
        if (*(&raw mut (*member).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            && crate::zend_type_core::value_is_nonzero((*member).len)
        {
            if crate::zend_type_core::value_is_zero(silent) {
                zend_bad_property_name();
            }
            return ZEND_WRONG_PROPERTY_OFFSET as uintptr_t;
        }
    } else {
        property_info = (*zv).value.ptr as *mut zend_property_info;
        flags = (*property_info).flags;
        if flags & (ZEND_ACC_CHANGED | ZEND_ACC_PRIVATE | ZEND_ACC_PROTECTED) as uint32_t != 0 {
            let mut scope: *const zend_class_entry = get_fake_or_executed_scope();
            if (*property_info).ce != scope as *mut zend_class_entry {
                if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_CHANGED as uint32_t) {
                    let mut p: *mut zend_property_info =
                        zend_get_parent_private_property(scope, ce, member);
                    if crate::zend_type_core::ptr_is_present(p.is_null())
                        && (crate::zend_type_core::flags_are_clear((*p).flags, ZEND_ACC_STATIC as uint32_t)
                            || crate::zend_type_core::flags_any_set(flags, ZEND_ACC_STATIC as uint32_t))
                    {
                        property_info = p;
                        flags = (*property_info).flags;
                        current_block = 14898539000031395712;
                    } else if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PUBLIC as uint32_t) {
                        current_block = 14898539000031395712;
                    } else {
                        current_block = 11057878835866523405;
                    }
                } else {
                    current_block = 11057878835866523405;
                }
                match current_block {
                    14898539000031395712 => {}
                    _ => {
                        if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PRIVATE as uint32_t) {
                            if (*property_info).ce != ce {
                                current_block = 17079087206685985473;
                            } else {
                                current_block = 8874469976328841689;
                            }
                        } else if (is_protected_compatible_scope(
                            (*(*property_info).prototype).ce,
                            scope,
                        ) == 0) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 8874469976328841689;
                        } else {
                            current_block = 14898539000031395712;
                        }
                        match current_block {
                            17079087206685985473 => {}
                            14898539000031395712 => {}
                            _ => {
                                if crate::zend_type_core::value_is_zero(silent) {
                                    zend_bad_property_access(property_info, ce, member);
                                }
                                return ZEND_WRONG_PROPERTY_OFFSET as uintptr_t;
                            }
                        }
                    }
                }
            } else {
                current_block = 14898539000031395712;
            }
        } else {
            current_block = 14898539000031395712;
        }
        match current_block {
            17079087206685985473 => {}
            _ => {
                if (flags & ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t != 0)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if crate::zend_type_core::value_is_zero(silent) {
                        zend_error(
                            E_NOTICE,
                            b"Accessing static property %s::$%s as non static\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            &raw mut (*member).val as *mut ::core::ffi::c_char,
                        );
                    }
                    return ZEND_DYNAMIC_PROPERTY_OFFSET;
                }
                if crate::zend_type_core::ptr_is_present((*property_info).hooks.is_null()) {
                    *info_ptr = property_info;
                    if crate::zend_type_core::ptr_is_present(cache_slot.is_null()) {
                        let ref mut fresh5 = *cache_slot.offset(0 as ::core::ffi::c_int as isize);
                        *fresh5 = ce as *mut ::core::ffi::c_void;
                        let ref mut fresh6 = *cache_slot.offset(1 as ::core::ffi::c_int as isize);
                        *fresh6 = 1 as ::core::ffi::c_int as *mut ::core::ffi::c_void;
                        let ref mut fresh7 = *cache_slot
                            .offset(2 as ::core::ffi::c_int as isize)
                            .offset(0 as ::core::ffi::c_int as isize);
                        *fresh7 = property_info as *mut ::core::ffi::c_void;
                    }
                    return ZEND_HOOKED_PROPERTY_OFFSET as uintptr_t;
                }
                offset = (*property_info).offset as uintptr_t;
                if !((*property_info).type_0.type_mask
                    & ((1 as uint32_t) << 25 as ::core::ffi::c_int).wrapping_sub(1 as uint32_t)
                    != 0 as uint32_t) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    property_info = ::core::ptr::null_mut::<zend_property_info>();
                } else {
                    *info_ptr = property_info;
                }
                if crate::zend_type_core::ptr_is_present(cache_slot.is_null()) {
                    let ref mut fresh8 = *cache_slot.offset(0 as ::core::ffi::c_int as isize);
                    *fresh8 = ce as *mut ::core::ffi::c_void;
                    let ref mut fresh9 = *cache_slot.offset(1 as ::core::ffi::c_int as isize);
                    *fresh9 = offset as *mut ::core::ffi::c_void;
                    let ref mut fresh10 = *cache_slot
                        .offset(2 as ::core::ffi::c_int as isize)
                        .offset(0 as ::core::ffi::c_int as isize);
                    *fresh10 = property_info as *mut ::core::ffi::c_void;
                }
                return offset;
            }
        }
    }
    if crate::zend_type_core::ptr_is_present(cache_slot.is_null()) {
        let ref mut fresh2 = *cache_slot.offset(0 as ::core::ffi::c_int as isize);
        *fresh2 = ce as *mut ::core::ffi::c_void;
        let ref mut fresh3 = *cache_slot.offset(1 as ::core::ffi::c_int as isize);
        *fresh3 = -(1 as ::core::ffi::c_int) as intptr_t as uintptr_t as *mut ::core::ffi::c_void;
        let ref mut fresh4 = *cache_slot
            .offset(2 as ::core::ffi::c_int as isize)
            .offset(0 as ::core::ffi::c_int as isize);
        *fresh4 = ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    return ZEND_DYNAMIC_PROPERTY_OFFSET;
}
unsafe extern "C" fn zend_wrong_offset(
    mut ce: *mut zend_class_entry,
    mut member: *mut zend_string,
) {
    let mut dummy: *const zend_property_info = ::core::ptr::null::<zend_property_info>();
    zend_get_property_offset(
        ce,
        member,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        &raw mut dummy,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_property_info(
    mut ce: *const zend_class_entry,
    mut member: *mut zend_string,
    mut silent: ::core::ffi::c_int,
) -> *mut _zend_property_info {
    let mut current_block: u64;
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut property_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut flags: uint32_t = 0;
    if (zend_hash_num_elements(&raw const (*ce).properties_info) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
        || {
            zv = zend_hash_find(&raw const (*ce).properties_info, member as *mut zend_string)
                as *mut zval;
            crate::zend_type_core::ptr_is_absent(zv.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        }
    {
        if (*(&raw mut (*member).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            && crate::zend_type_core::value_is_nonzero((*member).len)
        {
            if crate::zend_type_core::value_is_zero(silent) {
                zend_bad_property_name();
            }
            return ZEND_WRONG_PROPERTY_INFO;
        }
    } else {
        property_info = (*zv).value.ptr as *mut zend_property_info;
        flags = (*property_info).flags;
        if flags & (ZEND_ACC_CHANGED | ZEND_ACC_PRIVATE | ZEND_ACC_PROTECTED) as uint32_t != 0 {
            let mut scope: *const zend_class_entry = get_fake_or_executed_scope();
            if (*property_info).ce != scope as *mut zend_class_entry {
                if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_CHANGED as uint32_t) {
                    let mut p: *mut zend_property_info =
                        zend_get_parent_private_property(scope, ce, member);
                    if crate::zend_type_core::ptr_is_present(p.is_null()) {
                        property_info = p;
                        flags = (*property_info).flags;
                        current_block = 17482449709032838834;
                    } else if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PUBLIC as uint32_t) {
                        current_block = 17482449709032838834;
                    } else {
                        current_block = 1054647088692577877;
                    }
                } else {
                    current_block = 1054647088692577877;
                }
                match current_block {
                    17482449709032838834 => {}
                    _ => {
                        if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PRIVATE as uint32_t) {
                            if (*property_info).ce != ce as *mut zend_class_entry {
                                current_block = 1504996890386035553;
                            } else {
                                current_block = 18355458080625890378;
                            }
                        } else if (is_protected_compatible_scope(
                            (*(*property_info).prototype).ce,
                            scope,
                        ) == 0) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 18355458080625890378;
                        } else {
                            current_block = 17482449709032838834;
                        }
                        match current_block {
                            1504996890386035553 => {}
                            17482449709032838834 => {}
                            _ => {
                                if crate::zend_type_core::value_is_zero(silent) {
                                    zend_bad_property_access(property_info, ce, member);
                                }
                                return ZEND_WRONG_PROPERTY_INFO;
                            }
                        }
                    }
                }
            } else {
                current_block = 17482449709032838834;
            }
        } else {
            current_block = 17482449709032838834;
        }
        match current_block {
            1504996890386035553 => {}
            _ => {
                if (flags & ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t != 0)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if crate::zend_type_core::value_is_zero(silent) {
                        zend_error(
                            E_NOTICE,
                            b"Accessing static property %s::$%s as non static\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            &raw mut (*member).val as *mut ::core::ffi::c_char,
                        );
                    }
                }
                return property_info as *mut _zend_property_info;
            }
        }
    }
    return ::core::ptr::null_mut::<_zend_property_info>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_check_property_access(
    mut zobj: *const zend_object,
    mut prop_info_name: *mut zend_string,
    mut is_dynamic: bool,
) -> zend_result {
    let mut property_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut member: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut prop_name_len: size_t = 0;
    if *(&raw mut (*prop_info_name).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        if is_dynamic {
            return SUCCESS;
        }
        zend_unmangle_property_name_ex(
            prop_info_name,
            &raw mut class_name,
            &raw mut prop_name,
            &raw mut prop_name_len,
        );
        member = zend_string_init(prop_name, prop_name_len, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
        property_info = zend_get_property_info((*zobj).ce, member, 1 as ::core::ffi::c_int)
            as *mut zend_property_info;
        zend_string_release_ex(member as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        if crate::zend_type_core::ptr_is_absent(property_info.is_null()) || property_info == ZEND_WRONG_PROPERTY_INFO {
            return FAILURE;
        }
        if *class_name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '*' as i32
        {
            if crate::zend_type_core::flags_are_clear((*property_info).flags, ZEND_ACC_PRIVATE as uint32_t) {
                return FAILURE;
            } else if strcmp(
                (&raw mut (*prop_info_name).val as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                (&raw mut (*(*property_info).name).val as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
            ) != 0
            {
                return FAILURE;
            }
        } else if crate::zend_type_core::flags_any_set((*property_info).flags, ZEND_ACC_PRIVATE as uint32_t) {
            return FAILURE;
        }
        return SUCCESS;
    } else {
        property_info = zend_get_property_info((*zobj).ce, prop_info_name, 1 as ::core::ffi::c_int)
            as *mut zend_property_info;
        if crate::zend_type_core::ptr_is_absent(property_info.is_null()) {
            return SUCCESS;
        } else if property_info == ZEND_WRONG_PROPERTY_INFO {
            return FAILURE;
        }
        return (if crate::zend_type_core::flags_any_set((*property_info).flags, ZEND_ACC_PUBLIC as uint32_t) {
            SUCCESS as ::core::ffi::c_int
        } else {
            FAILURE as ::core::ffi::c_int
        }) as zend_result;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_asymmetric_property_has_set_access(
    mut prop_info: *const zend_property_info,
) -> bool {
    let mut scope: *const zend_class_entry = get_fake_or_executed_scope();
    if (*prop_info).ce == scope as *mut zend_class_entry {
        return true_0 != 0;
    }
    return ((*prop_info).flags
        & ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t
        != 0
        && is_protected_compatible_scope((*(*prop_info).prototype).ce, scope) != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
}
unsafe extern "C" fn zend_property_guard_dtor(mut el: *mut zval) {
    let mut ptr: *mut uint32_t = (*el).value.ptr as *mut uint32_t;
    if (ptr as uintptr_t & 1 as ::core::ffi::c_int as uintptr_t == 0) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        if 0 != 0 {
            if ::core::mem::size_of::<uint32_t>() as usize <= 8 as usize {
                _efree_8(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 16 as usize {
                _efree_16(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 24 as usize {
                _efree_24(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 32 as usize {
                _efree_32(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 40 as usize {
                _efree_40(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 48 as usize {
                _efree_48(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 56 as usize {
                _efree_56(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 64 as usize {
                _efree_64(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 80 as usize {
                _efree_80(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 96 as usize {
                _efree_96(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 112 as usize {
                _efree_112(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 128 as usize {
                _efree_128(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 160 as usize {
                _efree_160(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 192 as usize {
                _efree_192(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 224 as usize {
                _efree_224(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 256 as usize {
                _efree_256(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 320 as usize {
                _efree_320(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 384 as usize {
                _efree_384(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 448 as usize {
                _efree_448(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 512 as usize {
                _efree_512(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 640 as usize {
                _efree_640(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 768 as usize {
                _efree_768(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 896 as usize {
                _efree_896(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 1024 as usize {
                _efree_1024(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 1280 as usize {
                _efree_1280(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 1536 as usize {
                _efree_1536(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 1792 as usize {
                _efree_1792(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 2048 as usize {
                _efree_2048(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 2560 as usize {
                _efree_2560(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= 3072 as usize {
                _efree_3072(ptr as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<uint32_t>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    ptr as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<uint32_t>() as size_t,
                );
            } else {
                _efree_huge(
                    ptr as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<uint32_t>() as size_t,
                );
            }
        } else {
            _efree(ptr as *mut ::core::ffi::c_void);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_get_guard_value(mut zobj: *mut zend_object) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval)
        .offset((*(*zobj).ce).default_properties_count as isize);
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_property_guard(
    mut zobj: *mut zend_object,
    mut member: *mut zend_string,
) -> *mut uint32_t {
    let mut guards: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ptr: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    zv = zend_get_guard_value(zobj);
    if (zval_get_type(zv) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut str: *mut zend_string = (*zv).value.str_0 as *mut zend_string;
        if (str == member) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            || zend_string_equal_content(str, member) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            return &raw mut (*zv).u2.guard;
        } else if (crate::zend_type_core::value_is_zero((*zv).u2.guard)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor_str(zv as *mut zval);
            let mut __z: *mut zval = zv;
            let mut __s: *mut zend_string = member;
            (*__z).value.str_0 = __s as *mut zend_string;
            if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            } else {
                zend_gc_addref(&raw mut (*__s).gc);
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            }
            return &raw mut (*zv).u2.guard;
        } else {
            guards = (if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<HashTable>() as size_t)
            }) as *mut HashTable;
            _zend_hash_init(
                guards,
                8 as uint32_t,
                Some(zend_property_guard_dtor as unsafe extern "C" fn(*mut zval) -> ()),
                0 as ::core::ffi::c_int != 0,
            );
            zend_hash_add_new_ptr(
                guards,
                str as *mut zend_string,
                (&raw mut (*zv).u2.guard as uintptr_t | 1 as ::core::ffi::c_int as uintptr_t)
                    as *mut ::core::ffi::c_void,
            );
            zval_ptr_dtor_str(zv as *mut zval);
            let mut __arr: *mut zend_array = guards as *mut zend_array;
            let mut __z_0: *mut zval = zv;
            (*__z_0).value.arr = __arr as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        }
    } else if (zval_get_type(zv) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        guards = (*zv).value.arr as *mut HashTable;
        zv = zend_hash_find(guards, member as *mut zend_string) as *mut zval;
        if crate::zend_type_core::ptr_is_present(zv.is_null()) {
            return ((*zv).value.ptr as uintptr_t & !(1 as ::core::ffi::c_int) as uintptr_t)
                as *mut uint32_t;
        }
    } else {
        let mut __z_1: *mut zval = zv;
        let mut __s_0: *mut zend_string = member;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_0).gc);
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
        (*zv).u2.guard &= !ZEND_GUARD_PROPERTY_MASK as uint32_t;
        return &raw mut (*zv).u2.guard;
    }
    ptr = (if 0 != 0 {
        if ::core::mem::size_of::<uint32_t>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<uint32_t>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<uint32_t>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<uint32_t>() as size_t)
    }) as *mut uint32_t;
    *ptr = 0 as uint32_t;
    return zend_hash_add_new_ptr(
        guards,
        member as *mut zend_string,
        ptr as *mut ::core::ffi::c_void,
    ) as *mut uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_recursion_guard(mut zobj: *mut zend_object) -> *mut uint32_t {
    if crate::zend_type_core::flags_are_clear((*(*zobj).ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
        return ::core::ptr::null_mut::<uint32_t>();
    }
    let mut zv: *mut zval = zend_get_guard_value(zobj);
    return &raw mut (*zv).u2.guard;
}
unsafe extern "C" fn zend_typed_property_uninitialized_access(
    mut prop_info: *const zend_property_info,
    mut name: *mut zend_string,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Typed property %s::$%s must not be accessed before initialization\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*(*prop_info).ce).name).val as *mut ::core::ffi::c_char,
        &raw mut (*name).val as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn zend_is_in_hook(mut prop_info: *const zend_property_info) -> bool {
    let mut execute_data: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    if crate::zend_type_core::ptr_is_absent(execute_data.is_null())
        || crate::zend_type_core::ptr_is_absent((*execute_data).func.is_null())
        || (*(*execute_data).func).common.prop_info.is_null()
    {
        return false_0 != 0;
    }
    let mut parent_info: *const zend_property_info = (*(*execute_data).func).common.prop_info;
    return (*prop_info).prototype == (*parent_info).prototype;
}
unsafe extern "C" fn zend_should_call_hook(
    mut prop_info: *const zend_property_info,
    mut obj: *const zend_object,
) -> bool {
    if !zend_is_in_hook(prop_info) {
        return true_0 != 0;
    }
    let mut parent_obj: *mut zend_object =
        (*executor_globals.current_execute_data).This.value.obj as *mut zend_object;
    if parent_obj == obj as *mut zend_object {
        return false_0 != 0;
    }
    if crate::zend_type_core::value_is_nonzero(zend_object_is_lazy_proxy(parent_obj) as ::core::ffi::c_int)
        && crate::zend_type_core::value_is_nonzero(zend_lazy_object_initialized(parent_obj) as ::core::ffi::c_int)
        && zend_lazy_object_get_instance(parent_obj) == obj as *mut zend_object
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn zend_throw_no_prop_backing_value_access(
    mut class_name: *mut zend_string,
    mut prop_name: *mut zend_string,
    mut is_read: bool,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Must not %s virtual property %s::$%s\0" as *const u8 as *const ::core::ffi::c_char,
        if crate::zend_type_core::value_is_nonzero(is_read as ::core::ffi::c_int) {
            b"read from\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"write to\0" as *const u8 as *const ::core::ffi::c_char
        },
        &raw mut (*class_name).val as *mut ::core::ffi::c_char,
        &raw mut (*prop_name).val as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn zend_call_get_hook(
    mut prop_info: *const zend_property_info,
    mut prop_name: *mut zend_string,
    mut get: *mut zend_function,
    mut zobj: *mut zend_object,
    mut rv: *mut zval,
) -> bool {
    if !zend_should_call_hook(prop_info, zobj) {
        if ((*prop_info).flags & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_throw_no_prop_backing_value_access((*(*zobj).ce).name, prop_name, true_0 != 0);
        }
        return false_0 != 0;
    }
    zend_gc_addref(&raw mut (*zobj).gc);
    zend_call_known_instance_method_with_0_params(get, zobj, rv);
    zend_object_release(zobj);
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_read_property(
    mut zobj: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
    mut rv: *mut zval,
) -> *mut zval {
    let mut current_block: u64;
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut property_offset: uintptr_t = 0;
    let mut prop_info: *const zend_property_info = ::core::ptr::null::<zend_property_info>();
    let mut guard: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    property_offset = zend_get_property_offset(
        (*zobj).ce as *mut zend_class_entry,
        name,
        (type_0 == BP_VAR_IS || !(*(*zobj).ce).__get.is_null()) as ::core::ffi::c_int,
        cache_slot,
        &raw mut prop_info,
    );
    if (property_offset as intptr_t
        >= ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as intptr_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        current_block = 2718583037610225226;
    } else if ((property_offset as intptr_t) < 0 as intptr_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        if crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if !(property_offset == ZEND_DYNAMIC_PROPERTY_OFFSET) {
                let mut idx: uintptr_t = (-(property_offset as intptr_t)
                    - 2 as ::core::ffi::c_int as intptr_t)
                    as uintptr_t;
                if (idx
                    < ((*(*zobj).properties).nNumUsed as uintptr_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as uintptr_t))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    let mut p: *mut Bucket =
                        ((*(*zobj).properties).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
                            .offset(idx as isize) as *mut Bucket;
                    if ((*p).key == name) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        || ((*p).h == (*name).h) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            && crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            && zend_string_equal_content((*p).key, name) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                    {
                        retval = &raw mut (*p).val as *mut zval;
                        current_block = 16995694936992622591;
                    } else {
                        current_block = 18377268871191777778;
                    }
                } else {
                    current_block = 18377268871191777778;
                }
                match current_block {
                    16995694936992622591 => {}
                    _ => {
                        let ref mut fresh15 = *cache_slot
                            .offset(1 as ::core::ffi::c_int as isize)
                            .offset(0 as ::core::ffi::c_int as isize);
                        *fresh15 = -(1 as ::core::ffi::c_int) as intptr_t as uintptr_t
                            as *mut ::core::ffi::c_void;
                        current_block = 2604890879466389055;
                    }
                }
            } else {
                current_block = 2604890879466389055;
            }
            match current_block {
                16995694936992622591 => {}
                _ => {
                    retval =
                        zend_hash_find((*zobj).properties, name as *mut zend_string) as *mut zval;
                    if crate::zend_type_core::ptr_is_present(retval.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        if crate::zend_type_core::ptr_is_present(cache_slot.is_null()) {
                            let mut idx_0: uintptr_t =
                                (retval as *mut ::core::ffi::c_char).offset_from(
                                    (*(*zobj).properties).c2rust_unnamed.arData
                                        as *mut ::core::ffi::c_char,
                                ) as ::core::ffi::c_long
                                    as uintptr_t;
                            let ref mut fresh16 = *cache_slot
                                .offset(1 as ::core::ffi::c_int as isize)
                                .offset(0 as ::core::ffi::c_int as isize);
                            *fresh16 = -(idx_0 as intptr_t + 2 as ::core::ffi::c_int as intptr_t)
                                as uintptr_t
                                as *mut ::core::ffi::c_void;
                        }
                        current_block = 16995694936992622591;
                    } else {
                        current_block = 4804377075063615140;
                    }
                }
            }
        } else {
            current_block = 4804377075063615140;
        }
    } else if crate::zend_type_core::value_is_positive(property_offset as intptr_t)
        && (property_offset as intptr_t) < 16 as ::core::ffi::c_int as intptr_t
    {
        let mut get: *mut zend_function = *(*prop_info)
            .hooks
            .offset(ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as isize);
        if crate::zend_type_core::ptr_is_absent(get.is_null()) {
            if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Property %s::$%s is write-only\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                );
                return &raw mut executor_globals.uninitialized_zval;
            }
            let mut __cache_slot: *mut *mut ::core::ffi::c_void = cache_slot;
            if crate::zend_type_core::ptr_is_present(__cache_slot.is_null()) {
                let ref mut fresh17 = *__cache_slot
                    .offset(1 as ::core::ffi::c_int as isize)
                    .offset(0 as ::core::ffi::c_int as isize);
                *fresh17 = (*__cache_slot
                    .offset(1 as ::core::ffi::c_int as isize)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as uintptr_t
                    | 2 as ::core::ffi::c_uint as uintptr_t)
                    as *mut ::core::ffi::c_void;
            }
            retval = (zobj as *mut ::core::ffi::c_char).offset((*prop_info).offset as isize)
                as *mut zval;
            if (crate::zend_type_core::value_is_zero(zval_get_type(retval) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block = 14499324165706106185;
            } else if (type_0 == 1 as ::core::ffi::c_int
                || type_0 == 2 as ::core::ffi::c_int
                || type_0 == 5 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                if (zval_get_type(retval) as ::core::ffi::c_int != 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"Indirect modification of %s::$%s is not allowed\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*name).val as *mut ::core::ffi::c_char,
                    );
                } else {
                    let mut _z1_0: *mut zval = rv;
                    let mut _z2_0: *const zval = retval;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                    if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_0).gc);
                    }
                    retval = rv;
                }
                current_block = 16995694936992622591;
            } else {
                current_block = 16995694936992622591;
            }
        } else {
            let mut ce: *mut zend_class_entry = (*zobj).ce as *mut zend_class_entry;
            if !zend_call_get_hook(prop_info, name, get, zobj, rv) {
                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    return &raw mut executor_globals.uninitialized_zval;
                }
                let mut execute_data: *mut zend_execute_data =
                    executor_globals.current_execute_data as *mut zend_execute_data;
                if crate::zend_type_core::ptr_is_present(cache_slot.is_null())
                    && crate::zend_type_core::ptr_is_present((*execute_data).opline.is_null())
                    && (*(*execute_data).opline).opcode as ::core::ffi::c_int == ZEND_FETCH_OBJ_R
                    && (*(*execute_data).opline).op1_type as ::core::ffi::c_int == IS_UNUSED
                {
                    let mut __cache_slot_0: *mut *mut ::core::ffi::c_void = cache_slot;
                    if crate::zend_type_core::ptr_is_present(__cache_slot_0.is_null()) {
                        let ref mut fresh18 = *__cache_slot_0
                            .offset(1 as ::core::ffi::c_int as isize)
                            .offset(0 as ::core::ffi::c_int as isize);
                        *fresh18 = (*__cache_slot_0
                            .offset(1 as ::core::ffi::c_int as isize)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as uintptr_t
                            | 2 as ::core::ffi::c_uint as uintptr_t)
                            as *mut ::core::ffi::c_void;
                    }
                }
                property_offset = (*prop_info).offset as uintptr_t;
                if !((*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t) {
                    prop_info = ::core::ptr::null::<zend_property_info>();
                }
                current_block = 2718583037610225226;
            } else {
                if (crate::zend_type_core::ptr_is_present(cache_slot.is_null())
                    && zend_execute_ex
                        == Some(execute_ex as unsafe extern "C" fn(*mut zend_execute_data) -> ())
                    && (*(*ce).default_object_handlers).read_property
                        == Some(
                            zend_std_read_property
                                as unsafe extern "C" fn(
                                    *mut zend_object,
                                    *mut zend_string,
                                    ::core::ffi::c_int,
                                    *mut *mut ::core::ffi::c_void,
                                    *mut zval,
                                )
                                    -> *mut zval,
                        )
                    && (*ce).c2rust_unnamed_0.create_object.is_none()
                    && !zend_is_in_hook(prop_info)
                    && (**(*prop_info)
                        .hooks
                        .offset(ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as isize))
                    .common
                    .fn_flags
                        & ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int) as uint32_t
                        == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    let mut __cache_slot_1: *mut *mut ::core::ffi::c_void = cache_slot;
                    if crate::zend_type_core::ptr_is_present(__cache_slot_1.is_null()) {
                        let ref mut fresh19 = *__cache_slot_1
                            .offset(1 as ::core::ffi::c_int as isize)
                            .offset(0 as ::core::ffi::c_int as isize);
                        *fresh19 = (*__cache_slot_1
                            .offset(1 as ::core::ffi::c_int as isize)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as uintptr_t
                            | 8 as ::core::ffi::c_uint as uintptr_t)
                            as *mut ::core::ffi::c_void;
                    }
                }
                if zval_get_type(rv) as ::core::ffi::c_int != IS_UNDEF {
                    retval = rv;
                    if !(zval_get_type(rv) as ::core::ffi::c_int == IS_REFERENCE)
                        && (type_0 == BP_VAR_W || type_0 == BP_VAR_RW || type_0 == BP_VAR_UNSET)
                        && (zval_get_type(rv) as ::core::ffi::c_int != 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                    {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            b"Indirect modification of %s::$%s is not allowed\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            &raw mut (*name).val as *mut ::core::ffi::c_char,
                        );
                    }
                } else {
                    retval = &raw mut executor_globals.uninitialized_zval;
                }
                current_block = 16995694936992622591;
            }
        }
    } else if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        retval = &raw mut executor_globals.uninitialized_zval;
        current_block = 16995694936992622591;
    } else {
        current_block = 4804377075063615140;
    }
    match current_block {
        2718583037610225226 => {
            retval =
                (zobj as *mut ::core::ffi::c_char).offset(property_offset as isize) as *mut zval;
            if crate::zend_type_core::ptr_is_present(prop_info.is_null())
                && ((*prop_info).flags
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int))
                        as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                && (type_0 == BP_VAR_W || type_0 == BP_VAR_RW || type_0 == BP_VAR_UNSET)
                && (crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_READONLY as uint32_t)
                    || !zend_asymmetric_property_has_set_access(prop_info))
            {
                if zval_get_type(retval) as ::core::ffi::c_int == IS_OBJECT {
                    let mut _z1: *mut zval = rv;
                    let mut _z2: *const zval = retval;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                    retval = rv;
                } else if zval_get_type(retval) as ::core::ffi::c_int == IS_UNDEF
                    && type_0 == BP_VAR_UNSET
                {
                    retval = &raw mut executor_globals.uninitialized_zval;
                } else {
                    if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_READONLY as uint32_t) {
                        zend_readonly_property_indirect_modification_error(prop_info);
                    } else {
                        zend_asymmetric_visibility_property_modification_error(
                            prop_info,
                            b"indirectly modify\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    retval = &raw mut executor_globals.uninitialized_zval;
                }
                current_block = 16995694936992622591;
            } else if (crate::zend_type_core::value_is_nonzero(zval_get_type(retval) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block = 16995694936992622591;
            } else if ((*retval).u2.extra
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block = 14499324165706106185;
            } else {
                current_block = 4804377075063615140;
            }
        }
        _ => {}
    }
    match current_block {
        4804377075063615140 => {
            retval = &raw mut executor_globals.uninitialized_zval;
            if (crate::zend_type_core::value_is_nonzero(zend_object_is_lazy_proxy(zobj) as ::core::ffi::c_int)
                && crate::zend_type_core::value_is_nonzero(zend_lazy_object_initialized(zobj) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                let mut instance: *mut zend_object = zend_lazy_object_get_instance(zobj);
                if crate::zend_type_core::flags_any_set((*(*instance).ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                    let mut instance_guard: *mut uint32_t = zend_get_property_guard(instance, name);
                    let mut guard_type: uint32_t =
                        (if type_0 == BP_VAR_IS && !(*(*zobj).ce).__isset.is_null() {
                            IN_ISSET
                        } else {
                            IN_GET
                        }) as uint32_t;
                    if *instance_guard & guard_type != 0 {
                        retval = zend_std_read_property(instance, name, type_0, cache_slot, rv)
                            as *mut zval;
                        if retval == &raw mut executor_globals.uninitialized_zval {
                            (*rv).u1.type_info = IS_NULL as uint32_t;
                            retval = rv;
                        }
                        return retval as *mut zval;
                    }
                }
            }
            if type_0 == BP_VAR_IS && !(*(*zobj).ce).__isset.is_null() {
                let mut tmp_result: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                guard = zend_get_property_guard(zobj, name);
                if crate::zend_type_core::flags_are_clear(*guard, IN_ISSET as uint32_t) {
                    zend_gc_addref(&raw mut (*zobj).gc);
                    *guard |= IN_ISSET as uint32_t;
                    zend_std_call_issetter(zobj, name, &raw mut tmp_result);
                    *guard &= !IN_ISSET as uint32_t;
                    if !zend_is_true(&raw mut tmp_result) {
                        retval = &raw mut executor_globals.uninitialized_zval;
                        zend_object_release(zobj);
                        zval_ptr_dtor(&raw mut tmp_result);
                        current_block = 16995694936992622591;
                    } else {
                        zval_ptr_dtor(&raw mut tmp_result);
                        if !(*(*zobj).ce).__get.is_null() && crate::zend_type_core::flags_are_clear(*guard, IN_GET as uint32_t) {
                            current_block = 1563132745070619084;
                        } else {
                            zend_object_release(zobj);
                            current_block = 14499324165706106185;
                        }
                    }
                } else if !(*(*zobj).ce).__get.is_null() && crate::zend_type_core::flags_are_clear(*guard, IN_GET as uint32_t) {
                    current_block = 13975875303307902086;
                } else {
                    current_block = 14499324165706106185;
                }
            } else if !(*(*zobj).ce).__get.is_null() {
                guard = zend_get_property_guard(zobj, name);
                if crate::zend_type_core::flags_are_clear(*guard, IN_GET as uint32_t) {
                    current_block = 13975875303307902086;
                } else if (crate::zend_type_core::value_is_zero(property_offset as intptr_t)) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    zend_wrong_offset((*zobj).ce as *mut zend_class_entry, name);
                    retval = &raw mut executor_globals.uninitialized_zval;
                    current_block = 16995694936992622591;
                } else {
                    current_block = 14499324165706106185;
                }
            } else {
                current_block = 14499324165706106185;
            }
            match current_block {
                16995694936992622591 => {}
                14499324165706106185 => {}
                _ => {
                    match current_block {
                        13975875303307902086 => {
                            zend_gc_addref(&raw mut (*zobj).gc);
                        }
                        _ => {}
                    }
                    *guard |= IN_GET as uint32_t;
                    zend_std_call_getter(zobj, name, rv);
                    *guard &= !IN_GET as uint32_t;
                    if zval_get_type(rv) as ::core::ffi::c_int != IS_UNDEF {
                        retval = rv;
                        if !(zval_get_type(rv) as ::core::ffi::c_int == IS_REFERENCE)
                            && (type_0 == BP_VAR_W || type_0 == BP_VAR_RW || type_0 == BP_VAR_UNSET)
                        {
                            if (zval_get_type(rv) as ::core::ffi::c_int != 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                zend_error(
                                    E_NOTICE,
                                    b"Indirect modification of overloaded property %s::$%s has no effect\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut (*(*(*zobj).ce).name).val
                                        as *mut ::core::ffi::c_char,
                                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    } else {
                        retval = &raw mut executor_globals.uninitialized_zval;
                    }
                    if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                        zend_verify_prop_assignable_by_ref_ex(
                            prop_info,
                            retval,
                            crate::zend_type_core::flags_any_set((*(*(*zobj).ce).__get).common.fn_flags, ZEND_ACC_STRICT_TYPES as uint32_t),
                            ZEND_VERIFY_PROP_ASSIGNABLE_BY_REF_CONTEXT_MAGIC_GET,
                        );
                    }
                    zend_object_release(zobj);
                    current_block = 16995694936992622591;
                }
            }
        }
        _ => {}
    }
    match current_block {
        14499324165706106185 => {
            if zend_lazy_object_must_init(zobj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                if crate::zend_type_core::ptr_is_absent(prop_info.is_null()) || crate::zend_type_core::flags_any_set((*retval).u2.extra, IS_PROP_LAZY as uint32_t) {
                    let mut instance_0: *mut zend_object = zend_lazy_object_init(zobj);
                    if crate::zend_type_core::ptr_is_absent(instance_0.is_null()) {
                        retval = &raw mut executor_globals.uninitialized_zval;
                    } else {
                        if (crate::zend_type_core::ptr_is_present(guard.is_null())
                            && (*(*instance_0).ce).ce_flags
                                & ((1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int)
                                    as uint32_t
                                != 0) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            let mut guard_type_0: uint32_t =
                                (if type_0 == BP_VAR_IS && !(*(*zobj).ce).__isset.is_null() {
                                    IN_ISSET
                                } else {
                                    IN_GET
                                }) as uint32_t;
                            guard = zend_get_property_guard(instance_0, name);
                            if *guard & guard_type_0 == 0 {
                                *guard |= guard_type_0;
                                retval = zend_std_read_property(
                                    instance_0, name, type_0, cache_slot, rv,
                                ) as *mut zval;
                                *guard &= !guard_type_0;
                                return retval as *mut zval;
                            }
                        }
                        return zend_std_read_property(instance_0, name, type_0, cache_slot, rv);
                    }
                    current_block = 16995694936992622591;
                } else {
                    current_block = 9657096306311191688;
                }
            } else {
                current_block = 9657096306311191688;
            }
            match current_block {
                16995694936992622591 => {}
                _ => {
                    if type_0 != BP_VAR_IS {
                        if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                            zend_typed_property_uninitialized_access(prop_info, name);
                        } else {
                            zend_error(
                                E_WARNING,
                                b"Undefined property: %s::$%s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
                                &raw mut (*name).val as *mut ::core::ffi::c_char,
                            );
                        }
                    }
                    retval = &raw mut executor_globals.uninitialized_zval;
                }
            }
        }
        _ => {}
    }
    return retval as *mut zval;
}
#[inline(always)]
unsafe extern "C" fn property_uses_strict_types() -> bool {
    let mut execute_data: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    return crate::zend_type_core::ptr_is_present(execute_data.is_null())
        && crate::zend_type_core::ptr_is_present((*execute_data).func.is_null())
        && crate::zend_type_core::flags_any_set((*(*executor_globals.current_execute_data).func).common.fn_flags, ZEND_ACC_STRICT_TYPES as uint32_t);
}
unsafe extern "C" fn forward_write_to_lazy_object(
    mut zobj: *mut zend_object,
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
    mut guarded: bool,
) -> *mut zval {
    let mut current_block: u64;
    let mut variable_ptr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut backup: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut backup;
    let mut _z2: *const zval = value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    let mut instance: *mut zend_object = zend_lazy_object_init(zobj);
    if crate::zend_type_core::ptr_is_absent(instance.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(&raw mut backup);
        return &raw mut executor_globals.error_zval;
    }
    if (crate::zend_type_core::value_is_nonzero(guarded as ::core::ffi::c_int)
        && (*(*instance).ce).ce_flags
            & ((1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut guard: *mut uint32_t = zend_get_property_guard(instance, name);
        if crate::zend_type_core::flags_are_clear(*guard, IN_SET as uint32_t) {
            *guard |= IN_SET as uint32_t;
            variable_ptr =
                zend_std_write_property(instance, name, &raw mut backup, cache_slot) as *mut zval;
            *guard &= !IN_SET as uint32_t;
            current_block = 14082921118270302663;
        } else {
            current_block = 8457315219000651999;
        }
    } else {
        current_block = 8457315219000651999;
    }
    match current_block {
        8457315219000651999 => {
            variable_ptr =
                zend_std_write_property(instance, name, &raw mut backup, cache_slot) as *mut zval;
        }
        _ => {}
    }
    zval_ptr_dtor(&raw mut backup);
    if variable_ptr == &raw mut backup {
        variable_ptr = value;
    }
    return variable_ptr;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_write_property(
    mut zobj: *mut zend_object,
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut current_block: u64;
    let mut variable_ptr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut property_offset: uintptr_t = 0;
    let mut prop_info: *const zend_property_info = ::core::ptr::null::<zend_property_info>();
    let mut guard: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    property_offset = zend_get_property_offset(
        (*zobj).ce as *mut zend_class_entry,
        name,
        ((*(*zobj).ce).__set != NULL as *mut zend_function) as ::core::ffi::c_int,
        cache_slot,
        &raw mut prop_info,
    );
    if (property_offset as intptr_t
        >= ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as intptr_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        current_block = 4057412851405358511;
    } else if ((property_offset as intptr_t) < 0 as intptr_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        if crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                    == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_gc_delref(&raw mut (*(*zobj).properties).gc);
                }
                (*zobj).properties = zend_array_dup((*zobj).properties);
            }
            variable_ptr =
                zend_hash_find((*zobj).properties, name as *mut zend_string) as *mut zval;
            if crate::zend_type_core::ptr_is_present(variable_ptr.is_null()) {
                let mut _pz_0: *mut zval = value;
                if crate::zend_type_core::value_is_nonzero((*_pz_0).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz_0 as *mut zval);
                }
                current_block = 10891380440665537214;
            } else {
                current_block = 5916212523694105379;
            }
        } else {
            current_block = 5916212523694105379;
        }
    } else if crate::zend_type_core::value_is_positive(property_offset as intptr_t)
        && (property_offset as intptr_t) < 16 as ::core::ffi::c_int as intptr_t
    {
        let mut set: *mut zend_function = *(*prop_info)
            .hooks
            .offset(ZEND_PROPERTY_HOOK_SET as ::core::ffi::c_int as isize);
        if crate::zend_type_core::ptr_is_absent(set.is_null()) {
            if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Property %s::$%s is read-only\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                );
                variable_ptr = &raw mut executor_globals.error_zval;
                current_block = 17810579991616153654;
            } else {
                let mut __cache_slot: *mut *mut ::core::ffi::c_void = cache_slot;
                if crate::zend_type_core::ptr_is_present(__cache_slot.is_null()) {
                    let ref mut fresh13 = *__cache_slot
                        .offset(1 as ::core::ffi::c_int as isize)
                        .offset(0 as ::core::ffi::c_int as isize);
                    *fresh13 = (*__cache_slot
                        .offset(1 as ::core::ffi::c_int as isize)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as uintptr_t
                        | 4 as ::core::ffi::c_uint as uintptr_t)
                        as *mut ::core::ffi::c_void;
                }
                property_offset = (*prop_info).offset as uintptr_t;
                if !((*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t) {
                    prop_info = ::core::ptr::null::<zend_property_info>();
                }
                current_block = 4057412851405358511;
            }
        } else if !zend_should_call_hook(prop_info, zobj) {
            if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t) {
                zend_throw_no_prop_backing_value_access((*(*zobj).ce).name, name, false_0 != 0);
                variable_ptr = &raw mut executor_globals.error_zval;
                current_block = 17810579991616153654;
            } else {
                let mut execute_data_0: *mut zend_execute_data =
                    executor_globals.current_execute_data as *mut zend_execute_data;
                if crate::zend_type_core::ptr_is_present(cache_slot.is_null())
                    && crate::zend_type_core::ptr_is_present((*execute_data_0).opline.is_null())
                    && (*(*execute_data_0).opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OBJ
                    && (*(*execute_data_0).opline).op1_type as ::core::ffi::c_int == IS_UNUSED
                {
                    let mut __cache_slot_0: *mut *mut ::core::ffi::c_void = cache_slot;
                    if crate::zend_type_core::ptr_is_present(__cache_slot_0.is_null()) {
                        let ref mut fresh14 = *__cache_slot_0
                            .offset(1 as ::core::ffi::c_int as isize)
                            .offset(0 as ::core::ffi::c_int as isize);
                        *fresh14 = (*__cache_slot_0
                            .offset(1 as ::core::ffi::c_int as isize)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as uintptr_t
                            | 4 as ::core::ffi::c_uint as uintptr_t)
                            as *mut ::core::ffi::c_void;
                    }
                }
                property_offset = (*prop_info).offset as uintptr_t;
                if !((*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t) {
                    prop_info = ::core::ptr::null::<zend_property_info>();
                }
                current_block = 4057412851405358511;
            }
        } else {
            if ((*prop_info).flags
                & ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int)
                    as uint32_t
                != 0
                && !zend_asymmetric_property_has_set_access(prop_info))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_asymmetric_visibility_property_modification_error(
                    prop_info,
                    b"modify\0" as *const u8 as *const ::core::ffi::c_char,
                );
                variable_ptr = &raw mut executor_globals.error_zval;
            } else {
                zend_gc_addref(&raw mut (*zobj).gc);
                zend_call_known_instance_method_with_1_params(
                    set,
                    zobj,
                    ::core::ptr::null_mut::<zval>(),
                    value,
                );
                zend_object_release(zobj);
                variable_ptr = value;
            }
            current_block = 17810579991616153654;
        }
    } else if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        variable_ptr = &raw mut executor_globals.error_zval;
        current_block = 17810579991616153654;
    } else {
        current_block = 5916212523694105379;
    }
    match current_block {
        4057412851405358511 => {
            variable_ptr =
                (zobj as *mut ::core::ffi::c_char).offset(property_offset as isize) as *mut zval;
            if crate::zend_type_core::ptr_is_present(prop_info.is_null())
                && ((*prop_info).flags
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int))
                        as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                let mut error: bool = false;
                if zval_get_type(variable_ptr) as ::core::ffi::c_int != IS_UNDEF
                    || crate::zend_type_core::flags_any_set((*variable_ptr).u2.extra, IS_PROP_UNINIT as uint32_t)
                    || (*(*zobj).ce).__set.is_null()
                {
                    error = true_0 != 0;
                } else {
                    guard = zend_get_property_guard(zobj, name);
                    error = crate::zend_type_core::flags_any_set(*guard, IN_SET as uint32_t);
                }
                if error {
                    if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_READONLY as uint32_t)
                        && zval_get_type(variable_ptr) as ::core::ffi::c_int != IS_UNDEF
                        && crate::zend_type_core::flags_are_clear((*variable_ptr).u2.extra, IS_PROP_REINITABLE as uint32_t)
                    {
                        zend_readonly_property_modification_error(prop_info);
                        variable_ptr = &raw mut executor_globals.error_zval;
                        current_block = 17810579991616153654;
                    } else if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_PPP_SET_MASK as uint32_t)
                        && !zend_asymmetric_property_has_set_access(prop_info)
                    {
                        zend_asymmetric_visibility_property_modification_error(
                            prop_info,
                            b"modify\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        variable_ptr = &raw mut executor_globals.error_zval;
                        current_block = 17810579991616153654;
                    } else {
                        current_block = 15652330335145281839;
                    }
                } else {
                    current_block = 15652330335145281839;
                }
            } else {
                current_block = 15652330335145281839;
            }
            match current_block {
                17810579991616153654 => {}
                _ => {
                    if zval_get_type(variable_ptr) as ::core::ffi::c_int != IS_UNDEF {
                        let mut _pz: *mut zval = value;
                        if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                            zval_addref_p(_pz as *mut zval);
                        }
                        if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                            current_block = 16275376789815956266;
                        } else {
                            current_block = 10891380440665537214;
                        }
                    } else if crate::zend_type_core::flags_any_set((*variable_ptr).u2.extra, IS_PROP_UNINIT as uint32_t) {
                        if zend_lazy_object_must_init(zobj) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            if crate::zend_type_core::flags_any_set((*variable_ptr).u2.extra, IS_PROP_LAZY as uint32_t) {
                                current_block = 1204099815317413075;
                            } else {
                                current_block = 3989389943434719855;
                            }
                        } else {
                            current_block = 3989389943434719855;
                        }
                    } else {
                        current_block = 5916212523694105379;
                    }
                }
            }
        }
        _ => {}
    }
    match current_block {
        5916212523694105379 => {
            if (crate::zend_type_core::value_is_nonzero(zend_object_is_lazy_proxy(zobj) as ::core::ffi::c_int)
                && crate::zend_type_core::value_is_nonzero(zend_lazy_object_initialized(zobj) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                let mut instance: *mut zend_object = zend_lazy_object_get_instance(zobj);
                if crate::zend_type_core::flags_any_set((*(*instance).ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                    let mut instance_guard: *mut uint32_t = zend_get_property_guard(instance, name);
                    if crate::zend_type_core::flags_any_set(*instance_guard, IN_SET as uint32_t) {
                        return zend_std_write_property(instance, name, value, cache_slot);
                    }
                }
            }
            if !(*(*zobj).ce).__set.is_null() {
                if crate::zend_type_core::ptr_is_absent(guard.is_null()) {
                    guard = zend_get_property_guard(zobj, name);
                }
                if crate::zend_type_core::flags_are_clear(*guard, IN_SET as uint32_t) {
                    zend_gc_addref(&raw mut (*zobj).gc);
                    *guard |= IN_SET as uint32_t;
                    zend_std_call_setter(zobj, name, value);
                    *guard &= !IN_SET as uint32_t;
                    zend_object_release(zobj);
                    variable_ptr = value;
                    current_block = 17810579991616153654;
                } else if !(crate::zend_type_core::value_is_zero(property_offset as intptr_t)) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    if zend_lazy_object_must_init(zobj) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        return forward_write_to_lazy_object(
                            zobj,
                            name,
                            value,
                            cache_slot,
                            true_0 != 0,
                        ) as *mut zval;
                    }
                    current_block = 3989389943434719855;
                } else {
                    zend_wrong_offset((*zobj).ce as *mut zend_class_entry, name);
                    variable_ptr = &raw mut executor_globals.error_zval;
                    current_block = 17810579991616153654;
                }
            } else if zend_lazy_object_must_init(zobj) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block = 1204099815317413075;
            } else {
                current_block = 3989389943434719855;
            }
        }
        _ => {}
    }
    match current_block {
        3989389943434719855 => {
            if (property_offset as intptr_t
                >= ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as intptr_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                variable_ptr = (zobj as *mut ::core::ffi::c_char).offset(property_offset as isize)
                    as *mut zval;
                let mut _pz_1: *mut zval = value;
                if crate::zend_type_core::value_is_nonzero((*_pz_1).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz_1 as *mut zval);
                }
                if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                    current_block = 16275376789815956266;
                } else {
                    let mut _z1_1: *mut zval = variable_ptr;
                    let mut _z2_1: *const zval = value;
                    let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                    let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                    (*_z1_1).value.counted = _gc_1;
                    (*_z1_1).u1.type_info = _t_1;
                    current_block = 17810579991616153654;
                }
            } else {
                if ((*(*zobj).ce).ce_flags
                    & ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_forbidden_dynamic_property((*zobj).ce, name);
                    variable_ptr = &raw mut executor_globals.error_zval;
                } else {
                    if ((*(*zobj).ce).ce_flags
                        & ((1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int) as uint32_t
                        == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        if !zend_deprecated_dynamic_property(zobj, name) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            variable_ptr = &raw mut executor_globals.error_zval;
                            current_block = 17810579991616153654;
                        } else {
                            current_block = 145651165234646754;
                        }
                    } else {
                        current_block = 145651165234646754;
                    }
                    match current_block {
                        17810579991616153654 => {}
                        _ => {
                            let mut _pz_2: *mut zval = value;
                            if (*_pz_2).u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                            {
                                zval_addref_p(_pz_2 as *mut zval);
                            }
                            variable_ptr = zend_hash_add_new(
                                zend_std_get_properties(zobj),
                                name as *mut zend_string,
                                value as *mut zval,
                            ) as *mut zval;
                        }
                    }
                }
                current_block = 17810579991616153654;
            }
        }
        1204099815317413075 => {
            return forward_write_to_lazy_object(zobj, name, value, cache_slot, false_0 != 0)
                as *mut zval;
        }
        _ => {}
    }
    match current_block {
        16275376789815956266 => {
            let mut _z1: *mut zval = &raw mut tmp;
            let mut _z2: *const zval = value;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            zend_gc_addref(&raw mut (*zobj).gc);
            let mut type_matched: bool =
                zend_verify_property_type(prop_info, &raw mut tmp, property_uses_strict_types());
            if (zend_gc_delref(&raw mut (*zobj).gc) == 0 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zend_object_released_while_assigning_to_property_error(prop_info);
                zend_objects_store_del(zobj);
                zval_ptr_dtor(&raw mut tmp);
                variable_ptr = &raw mut executor_globals.error_zval;
                current_block = 17810579991616153654;
            } else if !type_matched as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zval_ptr_dtor(&raw mut tmp);
                variable_ptr = &raw mut executor_globals.error_zval;
                current_block = 17810579991616153654;
            } else {
                (*variable_ptr).u2.extra &= !(IS_PROP_UNINIT | IS_PROP_REINITABLE) as uint32_t;
                value = &raw mut tmp;
                current_block = 10891380440665537214;
            }
        }
        _ => {}
    }
    match current_block {
        10891380440665537214 => {
            let mut garbage: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
            variable_ptr = zend_assign_to_variable_ex(
                variable_ptr,
                value,
                IS_TMP_VAR as zend_uchar,
                property_uses_strict_types(),
                &raw mut garbage,
            );
            if crate::zend_type_core::ptr_is_present(garbage.is_null()) {
                if zend_gc_delref(&raw mut (*garbage).gc) == 0 as uint32_t {
                    let mut execute_data: *mut zend_execute_data =
                        executor_globals.current_execute_data as *mut zend_execute_data;
                    if crate::zend_type_core::ptr_is_present(execute_data.is_null())
                        && crate::zend_type_core::ptr_is_present((*execute_data).func.is_null())
                        && (*(*execute_data).func).common.type_0 as ::core::ffi::c_int
                            != ZEND_INTERNAL_FUNCTION
                        && crate::zend_type_core::ptr_is_present((*execute_data).opline.is_null())
                        && (*(*execute_data).opline).opcode as ::core::ffi::c_int == ZEND_ASSIGN_OBJ
                        && crate::zend_type_core::value_is_nonzero((*(*execute_data).opline).result_type as ::core::ffi::c_int)
                    {
                        let mut _z3: *mut zval = variable_ptr;
                        if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                            if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                                if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t)
                                {
                                    zval_addref_p(_z3 as *mut zval);
                                }
                            } else {
                                zval_addref_p(_z3 as *mut zval);
                            }
                        }
                        let mut _z1_0: *mut zval = (execute_data as *mut ::core::ffi::c_char)
                            .offset(
                                (*(*execute_data).opline).result.var as ::core::ffi::c_int as isize,
                            ) as *mut zval;
                        let mut _z2_0: *const zval = _z3;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0;
                        variable_ptr = ::core::ptr::null_mut::<zval>();
                    }
                    rc_dtor_func(garbage);
                } else {
                    gc_check_possible_root_no_ref(garbage);
                }
            }
        }
        _ => {}
    }
    return variable_ptr as *mut zval;
}
#[inline(never)]
unsafe extern "C" fn zend_bad_array_access(mut ce: *mut zend_class_entry) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot use object of type %s as array\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_read_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut type_0: ::core::ffi::c_int,
    mut rv: *mut zval,
) -> *mut zval {
    let mut ce: *mut zend_class_entry = (*object).ce as *mut zend_class_entry;
    let mut tmp_offset: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut funcs: *mut zend_class_arrayaccess_funcs = (*ce).arrayaccess_funcs_ptr;
    if crate::zend_type_core::ptr_is_present(funcs.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::ptr_is_absent(offset.is_null()) {
            tmp_offset.u1.type_info = IS_NULL as uint32_t;
        } else {
            let mut _z3: *mut zval = offset;
            if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                    if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zval_addref_p(_z3 as *mut zval);
                    }
                } else {
                    zval_addref_p(_z3 as *mut zval);
                }
            }
            let mut _z1: *mut zval = &raw mut tmp_offset;
            let mut _z2: *const zval = _z3;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        }
        zend_gc_addref(&raw mut (*object).gc);
        if type_0 == BP_VAR_IS {
            zend_call_known_instance_method_with_1_params(
                (*funcs).zf_offsetexists as *mut zend_function,
                object,
                rv,
                &raw mut tmp_offset,
            );
            if (crate::zend_type_core::value_is_zero(zval_get_type(rv) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_object_release(object);
                zval_ptr_dtor(&raw mut tmp_offset);
                return ::core::ptr::null_mut::<zval>();
            }
            if !i_zend_is_true(rv) {
                zend_object_release(object);
                zval_ptr_dtor(&raw mut tmp_offset);
                zval_ptr_dtor(rv as *mut zval);
                return &raw mut executor_globals.uninitialized_zval;
            }
            zval_ptr_dtor(rv as *mut zval);
        }
        zend_call_known_instance_method_with_1_params(
            (*funcs).zf_offsetget as *mut zend_function,
            object,
            rv,
            &raw mut tmp_offset,
        );
        zend_object_release(object);
        zval_ptr_dtor(&raw mut tmp_offset);
        if (crate::zend_type_core::value_is_zero(zval_get_type(rv) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Undefined offset for object of type %s used as array\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
            }
            return ::core::ptr::null_mut::<zval>();
        }
        return rv as *mut zval;
    } else {
        zend_bad_array_access(ce);
        return ::core::ptr::null_mut::<zval>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_write_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut value: *mut zval,
) {
    let mut ce: *mut zend_class_entry = (*object).ce as *mut zend_class_entry;
    let mut tmp_offset: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut funcs: *mut zend_class_arrayaccess_funcs = (*ce).arrayaccess_funcs_ptr;
    if crate::zend_type_core::ptr_is_present(funcs.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::ptr_is_absent(offset.is_null()) {
            tmp_offset.u1.type_info = IS_NULL as uint32_t;
        } else {
            let mut _z3: *mut zval = offset;
            if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                    if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zval_addref_p(_z3 as *mut zval);
                    }
                } else {
                    zval_addref_p(_z3 as *mut zval);
                }
            }
            let mut _z1: *mut zval = &raw mut tmp_offset;
            let mut _z2: *const zval = _z3;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        }
        zend_gc_addref(&raw mut (*object).gc);
        zend_call_known_instance_method_with_2_params(
            (*funcs).zf_offsetset as *mut zend_function,
            object,
            ::core::ptr::null_mut::<zval>(),
            &raw mut tmp_offset,
            value,
        );
        zend_object_release(object);
        zval_ptr_dtor(&raw mut tmp_offset);
    } else {
        zend_bad_array_access(ce);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_has_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut check_empty: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ce: *mut zend_class_entry = (*object).ce as *mut zend_class_entry;
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut tmp_offset: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut result: bool = false;
    let mut funcs: *mut zend_class_arrayaccess_funcs = (*ce).arrayaccess_funcs_ptr;
    if crate::zend_type_core::ptr_is_present(funcs.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut _z3: *mut zval = offset;
        if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zval_addref_p(_z3 as *mut zval);
                }
            } else {
                zval_addref_p(_z3 as *mut zval);
            }
        }
        let mut _z1: *mut zval = &raw mut tmp_offset;
        let mut _z2: *const zval = _z3;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        zend_gc_addref(&raw mut (*object).gc);
        zend_call_known_instance_method_with_1_params(
            (*funcs).zf_offsetexists as *mut zend_function,
            object,
            &raw mut retval,
            &raw mut tmp_offset,
        );
        result = i_zend_is_true(&raw mut retval);
        zval_ptr_dtor(&raw mut retval);
        if crate::zend_type_core::value_is_nonzero(check_empty)
            && crate::zend_type_core::value_is_nonzero(result as ::core::ffi::c_int)
            && crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            zend_call_known_instance_method_with_1_params(
                (*funcs).zf_offsetget as *mut zend_function,
                object,
                &raw mut retval,
                &raw mut tmp_offset,
            );
            result = i_zend_is_true(&raw mut retval);
            zval_ptr_dtor(&raw mut retval);
        }
        zend_object_release(object);
        zval_ptr_dtor(&raw mut tmp_offset);
    } else {
        zend_bad_array_access(ce);
        return 0 as ::core::ffi::c_int;
    }
    return result as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_property_ptr_ptr(
    mut zobj: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut property_offset: uintptr_t = 0;
    let mut prop_info: *const zend_property_info = ::core::ptr::null::<zend_property_info>();
    property_offset = zend_get_property_offset(
        (*zobj).ce as *mut zend_class_entry,
        name,
        ((*(*zobj).ce).__get != NULL as *mut zend_function) as ::core::ffi::c_int,
        cache_slot,
        &raw mut prop_info,
    );
    let mut current_block_100: u64;
    if (property_offset as intptr_t
        >= ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as intptr_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        current_block_100 = 17542245455777192422;
    } else if ((property_offset as intptr_t) < 0 as intptr_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        if crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                    == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_gc_delref(&raw mut (*(*zobj).properties).gc);
                }
                (*zobj).properties = zend_array_dup((*zobj).properties);
            }
            retval = zend_hash_find((*zobj).properties, name as *mut zend_string) as *mut zval;
            if crate::zend_type_core::ptr_is_present(retval.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return retval as *mut zval;
            }
        }
        if (*(*zobj).ce).__get.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
            || (*zend_get_property_guard(zobj, name)
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            if zend_lazy_object_must_init(zobj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                let mut guarded_0: bool = !(*(*zobj).ce).__get.is_null();
                let mut instance_0: *mut zend_object = zend_lazy_object_init(zobj);
                if crate::zend_type_core::ptr_is_absent(instance_0.is_null()) {
                    return &raw mut executor_globals.error_zval;
                }
                if crate::zend_type_core::value_is_nonzero(guarded_0 as ::core::ffi::c_int)
                    && crate::zend_type_core::flags_any_set((*(*instance_0).ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t)
                {
                    let mut guard_0: *mut uint32_t = zend_get_property_guard(instance_0, name);
                    if crate::zend_type_core::flags_are_clear(*guard_0, IN_GET as uint32_t) {
                        *guard_0 |= IN_GET as uint32_t;
                        retval = zend_std_get_property_ptr_ptr(instance_0, name, type_0, cache_slot)
                            as *mut zval;
                        *guard_0 &= !IN_GET as uint32_t;
                        return retval as *mut zval;
                    }
                }
                return zend_std_get_property_ptr_ptr(instance_0, name, type_0, cache_slot);
            }
            if ((*(*zobj).ce).ce_flags
                & ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_forbidden_dynamic_property((*zobj).ce, name);
                return &raw mut executor_globals.error_zval;
            }
            if ((*(*zobj).ce).ce_flags
                & ((1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if !zend_deprecated_dynamic_property(zobj, name) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    return &raw mut executor_globals.error_zval;
                }
            }
            if crate::zend_type_core::ptr_is_absent((*zobj).properties.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                rebuild_object_properties_internal(zobj);
            }
            if (type_0 == 2 as ::core::ffi::c_int || type_0 == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_error(
                    E_WARNING,
                    b"Undefined property: %s::$%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                );
            }
            retval = zend_hash_add(
                (*zobj).properties,
                name as *mut zend_string,
                &raw mut executor_globals.uninitialized_zval,
            ) as *mut zval;
        }
        current_block_100 = 15864857819291709765;
    } else if crate::zend_type_core::value_is_positive(property_offset as intptr_t)
        && (property_offset as intptr_t) < 16 as ::core::ffi::c_int as intptr_t
    {
        if crate::zend_type_core::flags_are_clear((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t)
            && !zend_should_call_hook(prop_info, zobj)
        {
            property_offset = (*prop_info).offset as uintptr_t;
            if !((*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t) {
                prop_info = ::core::ptr::null::<zend_property_info>();
            }
            current_block_100 = 17542245455777192422;
        } else {
            current_block_100 = 15864857819291709765;
        }
    } else {
        if (*(*zobj).ce).__get.is_null() {
            retval = &raw mut executor_globals.error_zval;
        }
        current_block_100 = 15864857819291709765;
    }
    match current_block_100 {
        17542245455777192422 => {
            retval =
                (zobj as *mut ::core::ffi::c_char).offset(property_offset as isize) as *mut zval;
            if (crate::zend_type_core::value_is_zero(zval_get_type(retval) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if (*(*zobj).ce).__get.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    || (*zend_get_property_guard(zobj, name)
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
                        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    || (crate::zend_type_core::ptr_is_present(prop_info.is_null())
                        && (*retval).u2.extra
                            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
                            != 0) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                {
                    if (crate::zend_type_core::value_is_nonzero(zend_lazy_object_must_init(zobj) as ::core::ffi::c_int)
                        && (*retval).u2.extra
                            & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
                            != 0) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        let mut guarded: bool = !(*(*zobj).ce).__get.is_null()
                            && crate::zend_type_core::flags_any_set(*zend_get_property_guard(zobj, name), IN_GET as uint32_t);
                        let mut instance: *mut zend_object = zend_lazy_object_init(zobj);
                        if crate::zend_type_core::ptr_is_absent(instance.is_null()) {
                            return &raw mut executor_globals.error_zval;
                        }
                        if crate::zend_type_core::value_is_nonzero(guarded as ::core::ffi::c_int)
                            && crate::zend_type_core::flags_any_set((*(*instance).ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t)
                        {
                            let mut guard: *mut uint32_t = zend_get_property_guard(instance, name);
                            if crate::zend_type_core::flags_are_clear(*guard, IN_GET as uint32_t) {
                                *guard |= IN_GET as uint32_t;
                                retval = zend_std_get_property_ptr_ptr(
                                    instance, name, type_0, cache_slot,
                                ) as *mut zval;
                                *guard &= !IN_GET as uint32_t;
                                return retval as *mut zval;
                            }
                        }
                        return zend_std_get_property_ptr_ptr(instance, name, type_0, cache_slot);
                    }
                    if (type_0 == 2 as ::core::ffi::c_int || type_0 == 0 as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                            zend_typed_property_uninitialized_access(prop_info, name);
                            retval = &raw mut executor_globals.error_zval;
                        } else {
                            zend_error(
                                E_WARNING,
                                b"Undefined property: %s::$%s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
                                &raw mut (*name).val as *mut ::core::ffi::c_char,
                            );
                            if (zval_get_type(retval) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                (*retval).u1.type_info = IS_NULL as uint32_t;
                            }
                        }
                    } else if crate::zend_type_core::ptr_is_present(prop_info.is_null())
                        && ((*prop_info).flags
                            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int))
                                as uint32_t
                            != 0) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                    {
                        if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_READONLY as uint32_t)
                            || !zend_asymmetric_property_has_set_access(prop_info)
                        {
                            retval = ::core::ptr::null_mut::<zval>();
                        }
                    } else if crate::zend_type_core::ptr_is_absent(prop_info.is_null())
                        || !((*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t
                            != 0 as uint32_t)
                    {
                        (*retval).u1.type_info = IS_NULL as uint32_t;
                    }
                } else {
                    retval = ::core::ptr::null_mut::<zval>();
                }
            } else if crate::zend_type_core::ptr_is_present(prop_info.is_null())
                && ((*prop_info).flags
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int))
                        as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_READONLY as uint32_t)
                    || !zend_asymmetric_property_has_set_access(prop_info)
                {
                    retval = ::core::ptr::null_mut::<zval>();
                }
            }
        }
        _ => {}
    }
    return retval as *mut zval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_unset_property(
    mut zobj: *mut zend_object,
    mut name: *mut zend_string,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) {
    let mut property_offset: uintptr_t = 0;
    let mut prop_info: *const zend_property_info = ::core::ptr::null::<zend_property_info>();
    let mut guard: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    property_offset = zend_get_property_offset(
        (*zobj).ce as *mut zend_class_entry,
        name,
        ((*(*zobj).ce).__unset != NULL as *mut zend_function) as ::core::ffi::c_int,
        cache_slot,
        &raw mut prop_info,
    );
    if (property_offset as intptr_t
        >= ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as intptr_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut slot: *mut zval =
            (zobj as *mut ::core::ffi::c_char).offset(property_offset as isize) as *mut zval;
        if crate::zend_type_core::ptr_is_present(prop_info.is_null())
            && ((*prop_info).flags
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int))
                    as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            let mut error: bool = false;
            if zval_get_type(slot) as ::core::ffi::c_int != IS_UNDEF
                || crate::zend_type_core::flags_any_set((*slot).u2.extra, IS_PROP_UNINIT as uint32_t)
                || (*(*zobj).ce).__unset.is_null()
            {
                error = true_0 != 0;
            } else {
                guard = zend_get_property_guard(zobj, name);
                error = crate::zend_type_core::flags_any_set(*guard, IN_UNSET as uint32_t);
            }
            if error {
                if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_READONLY as uint32_t)
                    && zval_get_type(slot) as ::core::ffi::c_int != IS_UNDEF
                    && crate::zend_type_core::flags_are_clear((*slot).u2.extra, IS_PROP_REINITABLE as uint32_t)
                {
                    zend_readonly_property_unset_error((*prop_info).ce, name);
                    return;
                }
                if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_PPP_SET_MASK as uint32_t)
                    && !zend_asymmetric_property_has_set_access(prop_info)
                {
                    zend_asymmetric_visibility_property_modification_error(
                        prop_info,
                        b"unset\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
            }
        }
        if zval_get_type(slot) as ::core::ffi::c_int != IS_UNDEF {
            if (zval_get_type(slot) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
                && (crate::zend_type_core::value_is_nonzero(ZEND_DEBUG) || !(*(*slot).value.ref_0).sources.ptr.is_null())
            {
                if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                    zend_ref_del_type_source(&raw mut (*(*slot).value.ref_0).sources, prop_info);
                }
            }
            let mut tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut _z1: *mut zval = &raw mut tmp;
            let mut _z2: *const zval = slot;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            (*slot).u1.type_info = IS_UNDEF as uint32_t;
            zval_ptr_dtor(&raw mut tmp);
            if crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) {
                (*(*zobj).properties).u.flags |= HASH_FLAG_HAS_EMPTY_IND as uint32_t;
            }
            return;
        }
        if ((*slot).u2.extra & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if (crate::zend_type_core::value_is_nonzero(zend_lazy_object_must_init(zobj) as ::core::ffi::c_int)
                && (*slot).u2.extra
                    & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zobj = zend_lazy_object_init(zobj);
                if crate::zend_type_core::ptr_is_absent(zobj.is_null()) {
                    return;
                }
                zend_std_unset_property(zobj, name, cache_slot);
                return;
            }
            (*slot).u2.extra = 0 as uint32_t;
            return;
        }
    } else if ((property_offset as intptr_t) < 0 as intptr_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        && crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_gc_delref(&raw mut (*(*zobj).properties).gc);
            }
            (*zobj).properties = zend_array_dup((*zobj).properties);
        }
        if (zend_hash_del((*zobj).properties, name as *mut zend_string) as ::core::ffi::c_int
            != FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
    } else if crate::zend_type_core::value_is_positive(property_offset as intptr_t)
        && (property_offset as intptr_t) < 16 as ::core::ffi::c_int as intptr_t
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot unset hooked property %s::$%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
        );
        return;
    } else if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    if (crate::zend_type_core::value_is_nonzero(zend_object_is_lazy_proxy(zobj) as ::core::ffi::c_int)
        && crate::zend_type_core::value_is_nonzero(zend_lazy_object_initialized(zobj) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut instance: *mut zend_object = zend_lazy_object_get_instance(zobj);
        if crate::zend_type_core::flags_any_set((*(*instance).ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
            let mut instance_guard: *mut uint32_t = zend_get_property_guard(instance, name);
            if crate::zend_type_core::flags_any_set(*instance_guard, IN_UNSET as uint32_t) {
                zend_std_unset_property(instance, name, cache_slot);
                return;
            }
        }
    }
    if !(*(*zobj).ce).__unset.is_null() {
        if crate::zend_type_core::ptr_is_absent(guard.is_null()) {
            guard = zend_get_property_guard(zobj, name);
        }
        if crate::zend_type_core::flags_are_clear(*guard, IN_UNSET as uint32_t) {
            zend_gc_addref(&raw mut (*zobj).gc);
            *guard |= IN_UNSET as uint32_t;
            zend_std_call_unsetter(zobj, name);
            *guard &= !IN_UNSET as uint32_t;
            zend_object_release(zobj);
            return;
        } else if (crate::zend_type_core::value_is_zero(property_offset as intptr_t)) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zend_wrong_offset((*zobj).ce as *mut zend_class_entry, name);
            return;
        }
    }
    if zend_lazy_object_must_init(zobj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zobj = zend_lazy_object_init(zobj);
        if crate::zend_type_core::ptr_is_absent(zobj.is_null()) {
            return;
        }
        if (crate::zend_type_core::ptr_is_present(guard.is_null())
            && (*(*zobj).ce).ce_flags
                & ((1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            guard = zend_get_property_guard(zobj, name);
            if crate::zend_type_core::flags_are_clear(*guard, IN_UNSET as uint32_t) {
                *guard |= IN_UNSET as uint32_t;
                zend_std_unset_property(zobj, name, cache_slot);
                *guard &= !IN_UNSET as uint32_t;
                return;
            }
        }
        zend_std_unset_property(zobj, name, cache_slot);
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_unset_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
) {
    let mut ce: *mut zend_class_entry = (*object).ce as *mut zend_class_entry;
    let mut tmp_offset: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut funcs: *mut zend_class_arrayaccess_funcs = (*ce).arrayaccess_funcs_ptr;
    if crate::zend_type_core::ptr_is_present(funcs.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut _z3: *mut zval = offset;
        if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zval_addref_p(_z3 as *mut zval);
                }
            } else {
                zval_addref_p(_z3 as *mut zval);
            }
        }
        let mut _z1: *mut zval = &raw mut tmp_offset;
        let mut _z2: *const zval = _z3;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        zend_gc_addref(&raw mut (*object).gc);
        zend_call_known_instance_method_with_1_params(
            (*funcs).zf_offsetunset as *mut zend_function,
            object,
            ::core::ptr::null_mut::<zval>(),
            &raw mut tmp_offset,
        );
        zend_object_release(object);
        zval_ptr_dtor(&raw mut tmp_offset);
    } else {
        zend_bad_array_access(ce);
    };
}
#[inline(never)]
unsafe extern "C" fn zend_get_parent_private_method(
    mut scope: *mut zend_class_entry,
    mut ce: *mut zend_class_entry,
    mut function_name: *mut zend_string,
) -> *mut zend_function {
    let mut func: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fbc: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if scope != ce && crate::zend_type_core::ptr_is_present(scope.is_null()) && crate::zend_type_core::value_is_nonzero(is_derived_class(ce, scope) as ::core::ffi::c_int) {
        func = zend_hash_find(
            &raw mut (*scope).function_table,
            function_name as *mut zend_string,
        ) as *mut zval;
        if crate::zend_type_core::ptr_is_present(func.is_null()) {
            fbc = (*func).value.func as *mut zend_function;
            if crate::zend_type_core::flags_any_set((*fbc).common.fn_flags, ZEND_ACC_PRIVATE as uint32_t)
                && (*fbc).common.scope == scope
            {
                return fbc;
            }
        }
    }
    return ::core::ptr::null_mut::<zend_function>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_check_protected(
    mut ce: *const zend_class_entry,
    mut scope: *const zend_class_entry,
) -> bool {
    let mut fbc_scope: *const zend_class_entry = ce;
    while crate::zend_type_core::ptr_is_present(fbc_scope.is_null()) {
        if fbc_scope == scope {
            return 1 as ::core::ffi::c_int != 0;
        }
        fbc_scope = (*fbc_scope).c2rust_unnamed.parent;
    }
    while crate::zend_type_core::ptr_is_present(scope.is_null()) {
        if scope == ce {
            return 1 as ::core::ffi::c_int != 0;
        }
        scope = (*scope).c2rust_unnamed.parent;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_call_trampoline_func(
    mut ce: *const zend_class_entry,
    mut method_name: *mut zend_string,
    mut is_static: bool,
) -> *mut zend_function {
    let mut mname_len: size_t = 0;
    let mut func: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut fbc: *mut zend_function = if crate::zend_type_core::value_is_nonzero(is_static as ::core::ffi::c_int) {
        (*ce).__callstatic as *mut zend_function
    } else {
        (*ce).__call as *mut zend_function
    };
    static mut dummy: *const ::core::ffi::c_void =
        unsafe { 2 as ::core::ffi::c_int as intptr_t as *mut ::core::ffi::c_void };
    static mut arg_info: [zend_arg_info; 1] = [_zend_arg_info {
        name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        type_0: zend_type {
            ptr: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<zend_string>() as *mut zend_string,
    }];
    if crate::zend_type_core::ptr_is_absent(executor_globals.trampoline.common.function_name.is_null()) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        func = &raw mut executor_globals.trampoline.op_array;
    } else {
        func = _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<zend_op_array>() as size_t,
        ) as *mut zend_op_array;
    }
    (*func).type_0 = ZEND_USER_FUNCTION as uint8_t;
    (*func).arg_flags[0 as ::core::ffi::c_int as usize] = 0 as uint8_t;
    (*func).arg_flags[1 as ::core::ffi::c_int as usize] = 0 as uint8_t;
    (*func).arg_flags[2 as ::core::ffi::c_int as usize] = 0 as uint8_t;
    (*func).fn_flags = (ZEND_ACC_CALL_VIA_TRAMPOLINE | ZEND_ACC_PUBLIC | ZEND_ACC_VARIADIC)
        as uint32_t
        | (*fbc).common.fn_flags
            & (ZEND_ACC_RETURN_REFERENCE
                | ZEND_ACC_ABSTRACT
                | ZEND_ACC_DEPRECATED
                | ZEND_ACC_NODISCARD) as uint32_t;
    (*func).attributes = (*fbc).common.attributes;
    if is_static {
        (*func).fn_flags |= ZEND_ACC_STATIC as uint32_t;
    }
    (*func).opcodes = &raw mut executor_globals.call_trampoline_op;
    (*func).run_time_cache__ptr = dummy as *mut *mut ::core::ffi::c_void;
    (*func).scope = (*fbc).common.scope;
    (*func).last_var = 0 as ::core::ffi::c_int;
    let mut min_T: uint32_t = (2 as ::core::ffi::c_int
        + (zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int))
            as ::core::ffi::c_int) as uint32_t;
    (*func).T = if (*fbc).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        if ((*fbc).op_array.last_var as uint32_t).wrapping_add((*fbc).op_array.T) > min_T {
            ((*fbc).op_array.last_var as uint32_t).wrapping_add((*fbc).op_array.T)
        } else {
            min_T
        }
    } else {
        min_T
    };
    (*func).filename = if (*fbc).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        (*fbc).op_array.filename
    } else {
        zend_empty_string as *mut zend_string
    };
    (*func).line_start = if (*fbc).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        (*fbc).op_array.line_start
    } else {
        0 as uint32_t
    };
    (*func).line_end = if (*fbc).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        (*fbc).op_array.line_end
    } else {
        0 as uint32_t
    };
    mname_len = strlen(&raw mut (*method_name).val as *mut ::core::ffi::c_char);
    if (mname_len != (*method_name).len) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*func).function_name = zend_string_init(
            &raw mut (*method_name).val as *mut ::core::ffi::c_char,
            mname_len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else {
        (*func).function_name =
            zend_string_copy(method_name as *mut zend_string) as *mut zend_string;
    }
    (*func).prototype = ::core::ptr::null_mut::<zend_function>();
    (*func).prop_info = ::core::ptr::null::<zend_property_info>();
    (*func).num_args = 0 as uint32_t;
    (*func).required_num_args = 0 as uint32_t;
    (*func).arg_info = &raw const arg_info as *const zend_arg_info as *mut zend_arg_info;
    return func as *mut zend_function;
}
unsafe extern "C" fn zif_zend_parent_hook_get_trampoline(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut obj: *mut zend_object = (*execute_data).This.value.ptr as *mut zend_object;
    let mut prop_name: *mut zend_string = (*(*execute_data).func).internal_function.reserved
        [0 as ::core::ffi::c_int as usize]
        as *mut zend_string;
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
    } else {
        rv = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        retval = (*(*obj).handlers)
            .read_property
            .expect("non-null function pointer")(
            obj,
            prop_name,
            BP_VAR_R,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
            &raw mut rv,
        ) as *mut zval;
        if retval == &raw mut rv {
            let mut _z1: *mut zval = return_value;
            let mut _z2: *const zval = retval;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        } else {
            let mut _z1_0: *mut zval = return_value;
            let mut _z2_0: *const zval = retval;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_0).gc);
            }
        }
    }
    zend_string_release((*(*execute_data).func).common.function_name as *mut zend_string);
    if (*execute_data).func == &raw mut executor_globals.trampoline {
        executor_globals.trampoline.common.attributes = ::core::ptr::null_mut::<HashTable>();
        executor_globals.trampoline.common.function_name = ::core::ptr::null_mut::<zend_string>();
    } else {
        _efree((*execute_data).func as *mut ::core::ffi::c_void);
    }
    (*execute_data).func = ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn zif_zend_parent_hook_set_trampoline(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = (*execute_data).This.value.ptr as *mut zend_object;
    let mut prop_name: *mut zend_string = (*(*execute_data).func).internal_function.reserved
        [0 as ::core::ffi::c_int as usize]
        as *mut zend_string;
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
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
    let mut current_block_40: u64;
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
                current_block_40 = 1847472278776910194;
            } else {
                current_block_40 = 26972500619410423;
            }
        } else {
            current_block_40 = 26972500619410423;
        }
        match current_block_40 {
            1847472278776910194 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(_arg, &raw mut value, 0 as ::core::ffi::c_int != 0);
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
    } else {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = (*(*obj).handlers)
            .write_property
            .expect("non-null function pointer")(
            obj,
            prop_name,
            value as *mut zval,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        );
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    }
    zend_string_release((*(*execute_data).func).common.function_name as *mut zend_string);
    if (*execute_data).func == &raw mut executor_globals.trampoline {
        executor_globals.trampoline.common.attributes = ::core::ptr::null_mut::<HashTable>();
        executor_globals.trampoline.common.function_name = ::core::ptr::null_mut::<zend_string>();
    } else {
        _efree((*execute_data).func as *mut ::core::ffi::c_void);
    }
    (*execute_data).func = ::core::ptr::null_mut::<zend_function>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_property_hook_trampoline(
    mut prop_info: *const zend_property_info,
    mut kind: zend_property_hook_kind,
    mut prop_name: *mut zend_string,
) -> *mut zend_function {
    static mut arg_info: [zend_internal_arg_info; 2] = [
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
                type_mask: 0,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
                type_mask: 0,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if crate::zend_type_core::ptr_is_absent(executor_globals.trampoline.common.function_name.is_null()) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        func = &raw mut executor_globals.trampoline;
    } else {
        func = _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        ) as uintptr_t as *mut zend_function;
    }
    (*func).type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
    (*func).common.T = 0 as uint32_t;
    (*func).common.arg_flags[0 as ::core::ffi::c_int as usize] = 0 as uint8_t;
    (*func).common.arg_flags[1 as ::core::ffi::c_int as usize] = 0 as uint8_t;
    (*func).common.arg_flags[2 as ::core::ffi::c_int as usize] = 0 as uint8_t;
    (*func).common.fn_flags = ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t;
    (*func).common.function_name = zend_string_concat3(
        b"$\0" as *const u8 as *const ::core::ffi::c_char,
        1 as size_t,
        &raw mut (*prop_name).val as *mut ::core::ffi::c_char,
        (*prop_name).len,
        if kind as ::core::ffi::c_uint
            == ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            b"::get\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"::set\0" as *const u8 as *const ::core::ffi::c_char
        },
        5 as size_t,
    ) as *mut zend_string;
    let mut args: uint32_t = (if kind as ::core::ffi::c_uint
        == ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        0 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) as uint32_t;
    (*func).common.num_args = args;
    (*func).common.required_num_args = args;
    (*func).common.scope = (*prop_info).ce;
    (*func).common.prototype = ::core::ptr::null_mut::<zend_function>();
    (*func).common.prop_info = prop_info;
    (*func).common.arg_info =
        &raw const arg_info as *const zend_internal_arg_info as *mut zend_arg_info;
    (*func).internal_function.handler = (if kind as ::core::ffi::c_uint
        == ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        Some(
            zif_zend_parent_hook_get_trampoline
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        )
    } else {
        Some(
            zif_zend_parent_hook_set_trampoline
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        )
    }) as zif_handler;
    (*func).internal_function.module = ::core::ptr::null_mut::<_zend_module_entry>();
    (*func).internal_function.reserved[0 as ::core::ffi::c_int as usize] =
        prop_name as *mut ::core::ffi::c_void;
    (*func).internal_function.reserved[1 as ::core::ffi::c_int as usize] = NULL;
    return func as *mut zend_function;
}
#[inline(always)]
unsafe extern "C" fn zend_get_user_call_function(
    mut ce: *mut zend_class_entry,
    mut method_name: *mut zend_string,
) -> *mut zend_function {
    return zend_get_call_trampoline_func(ce, method_name, 0 as ::core::ffi::c_int != 0)
        as *mut zend_function;
}
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn zend_bad_method_call(
    mut fbc: *const zend_function,
    mut method_name: *const zend_string,
    mut scope: *const zend_class_entry,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Call to %s method %s::%s() from %s%s\0" as *const u8 as *const ::core::ffi::c_char,
        zend_visibility_string((*fbc).common.fn_flags),
        if crate::zend_type_core::ptr_is_present(fbc.is_null()) && crate::zend_type_core::ptr_is_present((*fbc).common.scope.is_null()) {
            &raw mut (*(*(*fbc).common.scope).name).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        &raw const (*method_name).val as *const ::core::ffi::c_char,
        if crate::zend_type_core::ptr_is_present(scope.is_null()) {
            b"scope \0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"global scope\0" as *const u8 as *const ::core::ffi::c_char
        },
        if crate::zend_type_core::ptr_is_present(scope.is_null()) {
            &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
}
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn zend_abstract_method_call(mut fbc: *const zend_function) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot call abstract method %s::%s()\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*(*fbc).common.scope).name).val as *mut ::core::ffi::c_char,
        &raw mut (*(*fbc).common.function_name).val as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_method(
    mut obj_ptr: *mut *mut zend_object,
    mut method_name: *mut zend_string,
    mut key: *const zval,
) -> *mut zend_function {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut current_block: u64;
    let mut zobj: *mut zend_object = *obj_ptr;
    let mut func: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fbc: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut lc_method_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut scope: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut use_heap: bool = false;
    if crate::zend_type_core::ptr_is_present(key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        lc_method_name = (*key).value.str_0 as *mut zend_string;
        use_heap = 0 as ::core::ffi::c_int != 0;
    } else {
        use_heap = ((24 as size_t)
            .wrapping_add((*method_name).len)
            .wrapping_add(1 as size_t)
            .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
            > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0;
        lc_method_name = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
            if 0 != 0 {
                if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 8 as size_t
                {
                    _emalloc_8()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 16 as size_t
                {
                    _emalloc_16()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 24 as size_t
                {
                    _emalloc_24()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 32 as size_t
                {
                    _emalloc_32()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 40 as size_t
                {
                    _emalloc_40()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 48 as size_t
                {
                    _emalloc_48()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 56 as size_t
                {
                    _emalloc_56()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 64 as size_t
                {
                    _emalloc_64()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 80 as size_t
                {
                    _emalloc_80()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 96 as size_t
                {
                    _emalloc_96()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 112 as size_t
                {
                    _emalloc_112()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 128 as size_t
                {
                    _emalloc_128()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 160 as size_t
                {
                    _emalloc_160()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 192 as size_t
                {
                    _emalloc_192()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 224 as size_t
                {
                    _emalloc_224()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 256 as size_t
                {
                    _emalloc_256()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 320 as size_t
                {
                    _emalloc_320()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 384 as size_t
                {
                    _emalloc_384()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 448 as size_t
                {
                    _emalloc_448()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 512 as size_t
                {
                    _emalloc_512()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 640 as size_t
                {
                    _emalloc_640()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 768 as size_t
                {
                    _emalloc_768()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 896 as size_t
                {
                    _emalloc_896()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 1024 as size_t
                {
                    _emalloc_1024()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 1280 as size_t
                {
                    _emalloc_1280()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 1536 as size_t
                {
                    _emalloc_1536()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 1792 as size_t
                {
                    _emalloc_1792()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 2048 as size_t
                {
                    _emalloc_2048()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 2560 as size_t
                {
                    _emalloc_2560()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= 3072 as size_t
                {
                    _emalloc_3072()
                } else if (24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (24 as size_t)
                            .wrapping_add((*method_name).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                    )
                } else {
                    _emalloc_huge(
                        (24 as size_t)
                            .wrapping_add((*method_name).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                    )
                }
            } else {
                _emalloc(
                    (24 as size_t)
                        .wrapping_add((*method_name).len)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(
                            (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
            }
        } else {
            alloca_allocations.push(::std::vec::from_elem(
                0,
                ((24 as size_t)
                    .wrapping_add((*method_name).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    as usize,
            ));
            alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
        }) as *mut zend_string;
        zend_gc_set_refcount(&raw mut (*lc_method_name).gc, 1 as uint32_t);
        (*lc_method_name).gc.u.type_info = GC_STRING as uint32_t;
        (*lc_method_name).h = 0 as zend_ulong;
        (*lc_method_name).len = (*method_name).len;
        zend_str_tolower_copy(
            &raw mut (*lc_method_name).val as *mut ::core::ffi::c_char,
            &raw mut (*method_name).val as *mut ::core::ffi::c_char,
            (*method_name).len,
        );
    }
    func = zend_hash_find(
        &raw mut (*(*zobj).ce).function_table,
        lc_method_name as *mut zend_string,
    ) as *mut zval;
    if crate::zend_type_core::ptr_is_absent(func.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::ptr_is_absent(key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                _efree(lc_method_name as *mut ::core::ffi::c_void);
            }
        }
        if !(*(*zobj).ce).__call.is_null() {
            return zend_get_user_call_function((*zobj).ce as *mut zend_class_entry, method_name)
                as *mut zend_function;
        } else {
            return ::core::ptr::null_mut::<zend_function>();
        }
    }
    fbc = (*func).value.func as *mut zend_function;
    if (*fbc).op_array.fn_flags
        & (ZEND_ACC_CHANGED | ZEND_ACC_PRIVATE | ZEND_ACC_PROTECTED) as uint32_t
        != 0
    {
        scope = zend_get_executed_scope();
        if (*fbc).common.scope != scope {
            if crate::zend_type_core::flags_any_set((*fbc).op_array.fn_flags, ZEND_ACC_CHANGED as uint32_t) {
                let mut updated_fbc: *mut zend_function = zend_get_parent_private_method(
                    scope,
                    (*zobj).ce as *mut zend_class_entry,
                    lc_method_name,
                );
                if crate::zend_type_core::ptr_is_present(updated_fbc.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    fbc = updated_fbc;
                    current_block = 11429616576753731568;
                } else if crate::zend_type_core::flags_any_set((*fbc).op_array.fn_flags, ZEND_ACC_PUBLIC as uint32_t) {
                    current_block = 11429616576753731568;
                } else {
                    current_block = 11932355480408055363;
                }
            } else {
                current_block = 11932355480408055363;
            }
            match current_block {
                11429616576753731568 => {}
                _ => {
                    if ((*fbc).op_array.fn_flags
                        & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
                        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                        || !zend_check_protected(
                            (if crate::zend_type_core::ptr_is_present((*fbc).common.prototype.is_null()) {
                                (*(*fbc).common.prototype).common.scope
                            } else {
                                (*fbc).common.scope
                            }),
                            scope,
                        ) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                    {
                        if !(*(*zobj).ce).__call.is_null() {
                            fbc = zend_get_user_call_function(
                                (*zobj).ce as *mut zend_class_entry,
                                method_name,
                            );
                        } else {
                            zend_bad_method_call(fbc, method_name, scope);
                            fbc = ::core::ptr::null_mut::<zend_function>();
                        }
                    }
                }
            }
        }
    }
    if crate::zend_type_core::ptr_is_present(fbc.is_null())
        && ((*fbc).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        zend_abstract_method_call(fbc);
        fbc = ::core::ptr::null_mut::<zend_function>();
    }
    if crate::zend_type_core::ptr_is_absent(key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(lc_method_name as *mut ::core::ffi::c_void);
        }
    }
    return fbc as *mut zend_function;
}
#[inline(always)]
unsafe extern "C" fn zend_get_user_callstatic_function(
    mut ce: *mut zend_class_entry,
    mut method_name: *mut zend_string,
) -> *mut zend_function {
    return zend_get_call_trampoline_func(ce, method_name, 1 as ::core::ffi::c_int != 0)
        as *mut zend_function;
}
#[inline(always)]
unsafe extern "C" fn get_static_method_fallback(
    mut ce: *mut zend_class_entry,
    mut function_name: *mut zend_string,
) -> *mut zend_function {
    let mut object: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    if crate::zend_type_core::ptr_is_present((*ce).__call.is_null())
        && {
            object = zend_get_this_object(
                executor_globals.current_execute_data as *mut zend_execute_data,
            );
            crate::zend_type_core::ptr_is_present(object.is_null())
        }
        && crate::zend_type_core::value_is_nonzero(instanceof_function((*object).ce, ce) as ::core::ffi::c_int)
    {
        return zend_get_user_call_function((*object).ce as *mut zend_class_entry, function_name);
    } else if crate::zend_type_core::ptr_is_present((*ce).__callstatic.is_null()) {
        return zend_get_user_callstatic_function(ce, function_name);
    } else {
        return ::core::ptr::null_mut::<zend_function>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_static_method(
    mut ce: *mut zend_class_entry,
    mut function_name: *mut zend_string,
    mut key: *const zval,
) -> *mut zend_function {
    let mut current_block: u64;
    let mut lc_function_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if crate::zend_type_core::ptr_is_present(key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        lc_function_name = (*key).value.str_0 as *mut zend_string;
    } else {
        lc_function_name = zend_string_tolower(function_name);
    }
    let mut fbc: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut func: *mut zval = zend_hash_find(
        &raw mut (*ce).function_table,
        lc_function_name as *mut zend_string,
    ) as *mut zval;
    if crate::zend_type_core::ptr_is_present(func.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        fbc = (*func).value.func as *mut zend_function;
        if crate::zend_type_core::flags_are_clear((*fbc).common.fn_flags, ZEND_ACC_PUBLIC as uint32_t) {
            let mut scope: *mut zend_class_entry = zend_get_executed_scope();
            if !zend_check_method_accessible(fbc, scope) {
                let mut fallback_fbc: *mut zend_function =
                    get_static_method_fallback(ce, function_name);
                if crate::zend_type_core::ptr_is_absent(fallback_fbc.is_null()) {
                    zend_bad_method_call(fbc, function_name, scope);
                }
                fbc = fallback_fbc;
            }
        }
    } else {
        fbc = get_static_method_fallback(ce, function_name);
    }
    if crate::zend_type_core::ptr_is_absent(key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(
            lc_function_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if crate::zend_type_core::ptr_is_present(fbc.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if ((*fbc).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_abstract_method_call(fbc);
            current_block = 7367339479517147410;
        } else if ((*(*fbc).common.scope).ce_flags
            & ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_error(
                E_DEPRECATED,
                b"Calling static trait method %s::%s is deprecated, it should only be called on a class using the trait\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*fbc).common.scope).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*fbc).common.function_name).val as *mut ::core::ffi::c_char,
            );
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                current_block = 7367339479517147410;
            } else {
                current_block = 4068382217303356765;
            }
        } else {
            current_block = 4068382217303356765;
        }
        match current_block {
            4068382217303356765 => {}
            _ => {
                if ((*fbc).common.fn_flags
                    & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_string_release_ex(
                        (*fbc).common.function_name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    if fbc == &raw mut executor_globals.trampoline {
                        executor_globals.trampoline.common.attributes =
                            ::core::ptr::null_mut::<HashTable>();
                        executor_globals.trampoline.common.function_name =
                            ::core::ptr::null_mut::<zend_string>();
                    } else {
                        _efree(fbc as *mut ::core::ffi::c_void);
                    }
                }
                return ::core::ptr::null_mut::<zend_function>();
            }
        }
    }
    return fbc as *mut zend_function;
}
#[no_mangle]
pub unsafe extern "C" fn zend_class_init_statics(mut class_type: *mut zend_class_entry) {
    let mut i: ::core::ffi::c_int = 0;
    let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::value_is_nonzero((*class_type).default_static_members_count)
        && ((if (*class_type).static_members_table__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*class_type).static_members_table__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*class_type).static_members_table__ptr as *mut ::core::ffi::c_void
        }) as *mut zval)
            .is_null()
    {
        if crate::zend_type_core::ptr_is_present((*class_type).c2rust_unnamed.parent.is_null()) {
            zend_class_init_statics((*class_type).c2rust_unnamed.parent as *mut zend_class_entry);
        }
        if (*class_type).static_members_table__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            let mut __p: *mut *mut ::core::ffi::c_void = (compiler_globals.map_ptr_base
                as *mut ::core::ffi::c_char)
                .offset((*class_type).static_members_table__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void;
            *__p = if 0 != 0 {
                if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= ((2 as ::core::ffi::c_int
                        * 1024 as ::core::ffi::c_int
                        * 1024 as ::core::ffi::c_int) as size_t)
                        .wrapping_sub(
                            (4 as ::core::ffi::c_int
                                * 1024 as ::core::ffi::c_int
                                * 1 as ::core::ffi::c_int) as size_t,
                        )
                {
                    _emalloc_large(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*class_type).default_static_members_count as size_t),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*class_type).default_static_members_count as size_t),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*class_type).default_static_members_count as size_t),
                )
            };
        } else {
            (*class_type).static_members_table__ptr = (if 0 != 0 {
                if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*class_type).default_static_members_count as usize)
                    <= ((2 as ::core::ffi::c_int
                        * 1024 as ::core::ffi::c_int
                        * 1024 as ::core::ffi::c_int) as size_t)
                        .wrapping_sub(
                            (4 as ::core::ffi::c_int
                                * 1024 as ::core::ffi::c_int
                                * 1 as ::core::ffi::c_int) as size_t,
                        )
                {
                    _emalloc_large(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*class_type).default_static_members_count as size_t),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*class_type).default_static_members_count as size_t),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*class_type).default_static_members_count as size_t),
                )
            }) as *mut zval;
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*class_type).default_static_members_count {
            p = (*class_type)
                .default_static_members_table
                .offset(i as isize) as *mut zval as *mut zval;
            if zval_get_type(p) as ::core::ffi::c_int == IS_INDIRECT {
                let mut q: *mut zval = ((if (*(*class_type).c2rust_unnamed.parent)
                    .static_members_table__ptr
                    as uintptr_t
                    & 1 as ::core::ffi::c_long as uintptr_t
                    != 0
                {
                    *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char).offset(
                        (*(*class_type).c2rust_unnamed.parent).static_members_table__ptr as intptr_t
                            as isize,
                    ) as *mut *mut ::core::ffi::c_void)
                } else {
                    (*(*class_type).c2rust_unnamed.parent).static_members_table__ptr
                        as *mut ::core::ffi::c_void
                }) as *mut zval)
                    .offset(i as isize) as *mut zval;
                if zval_get_type(q) as ::core::ffi::c_int == IS_INDIRECT {
                    q = (*q).value.zv as *mut zval;
                }
                let ref mut fresh20 = (*((if (*class_type).static_members_table__ptr as uintptr_t
                    & 1 as ::core::ffi::c_long as uintptr_t
                    != 0
                {
                    *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                        .offset((*class_type).static_members_table__ptr as intptr_t as isize)
                        as *mut *mut ::core::ffi::c_void)
                } else {
                    (*class_type).static_members_table__ptr as *mut ::core::ffi::c_void
                }) as *mut zval)
                    .offset(i as isize))
                .value
                .zv;
                *fresh20 = q as *mut zval;
                (*((if (*class_type).static_members_table__ptr as uintptr_t
                    & 1 as ::core::ffi::c_long as uintptr_t
                    != 0
                {
                    *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                        .offset((*class_type).static_members_table__ptr as intptr_t as isize)
                        as *mut *mut ::core::ffi::c_void)
                } else {
                    (*class_type).static_members_table__ptr as *mut ::core::ffi::c_void
                }) as *mut zval)
                    .offset(i as isize))
                .u1
                .type_info = IS_INDIRECT as uint32_t;
            } else {
                let mut _z1: *mut zval = ((if (*class_type).static_members_table__ptr as uintptr_t
                    & 1 as ::core::ffi::c_long as uintptr_t
                    != 0
                {
                    *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                        .offset((*class_type).static_members_table__ptr as intptr_t as isize)
                        as *mut *mut ::core::ffi::c_void)
                } else {
                    (*class_type).static_members_table__ptr as *mut ::core::ffi::c_void
                }) as *mut zval)
                    .offset(i as isize) as *mut zval;
                let mut _z2: *const zval = p;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    if (zval_gc_flags((*_gc).gc.u.type_info)
                        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                        == 0
                        || zval_gc_type((*_gc).gc.u.type_info) as ::core::ffi::c_int
                            == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    } else {
                        zval_copy_ctor_func(_z1 as *mut zval);
                    }
                }
            }
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_static_property_with_info(
    mut ce: *mut zend_class_entry,
    mut property_name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut property_info_ptr: *mut *mut zend_property_info,
) -> *mut zval {
    let mut ret: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut property_info: *mut zend_property_info = zend_hash_find_ptr(
        &raw mut (*ce).properties_info,
        property_name as *mut zend_string,
    ) as *mut zend_property_info;
    *property_info_ptr = property_info;
    if !(crate::zend_type_core::ptr_is_absent(property_info.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0) {
        if crate::zend_type_core::flags_are_clear((*property_info).flags, ZEND_ACC_PUBLIC as uint32_t) {
            let mut scope: *const zend_class_entry = get_fake_or_executed_scope();
            if (*property_info).ce != scope as *mut zend_class_entry {
                if ((*property_info).flags
                    & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                    || (is_protected_compatible_scope((*(*property_info).prototype).ce, scope) == 0)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                {
                    if type_0 != BP_VAR_IS {
                        zend_bad_property_access(property_info, ce, property_name);
                    }
                    return ::core::ptr::null_mut::<zval>();
                }
            }
        }
        if !(((*property_info).flags
            & ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t
            == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            if ((*ce).ce_flags
                & ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if (zend_update_class_constants(ce) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    return ::core::ptr::null_mut::<zval>();
                }
            }
            if ((if (*ce).static_members_table__ptr as uintptr_t
                & 1 as ::core::ffi::c_long as uintptr_t
                != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset((*ce).static_members_table__ptr as intptr_t as isize)
                    as *mut *mut ::core::ffi::c_void)
            } else {
                (*ce).static_members_table__ptr as *mut ::core::ffi::c_void
            }) as *mut zval)
                .is_null() as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_class_init_statics(ce);
            }
            ret = ((if (*ce).static_members_table__ptr as uintptr_t
                & 1 as ::core::ffi::c_long as uintptr_t
                != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset((*ce).static_members_table__ptr as intptr_t as isize)
                    as *mut *mut ::core::ffi::c_void)
            } else {
                (*ce).static_members_table__ptr as *mut ::core::ffi::c_void
            }) as *mut zval)
                .offset((*property_info).offset as isize);
            if zval_get_type(ret) as ::core::ffi::c_int == IS_INDIRECT {
                ret = (*ret).value.zv as *mut zval;
            }
            if ((type_0 == 0 as ::core::ffi::c_int || type_0 == 2 as ::core::ffi::c_int)
                && crate::zend_type_core::value_is_zero(zval_get_type(ret) as ::core::ffi::c_int)
                && (*property_info).type_0.type_mask
                    & ((1 as uint32_t) << 25 as ::core::ffi::c_int).wrapping_sub(1 as uint32_t)
                    != 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Typed static property %s::$%s must not be accessed before initialization\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*property_info).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*property_name).val as *mut ::core::ffi::c_char,
                );
                return ::core::ptr::null_mut::<zval>();
            }
            if ((*ce).ce_flags & ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_error(
                    E_DEPRECATED,
                    b"Accessing static trait property %s::$%s is deprecated, it should only be accessed on a class using the trait\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*property_info).ce).name).val
                        as *mut ::core::ffi::c_char,
                    &raw mut (*property_name).val as *mut ::core::ffi::c_char,
                );
            }
            return ret as *mut zval;
        }
    }
    if type_0 != BP_VAR_IS {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Access to undeclared static property %s::$%s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*property_name).val as *mut ::core::ffi::c_char,
        );
    }
    return ::core::ptr::null_mut::<zval>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_static_property(
    mut ce: *mut zend_class_entry,
    mut property_name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
) -> *mut zval {
    let mut prop_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    return zend_std_get_static_property_with_info(ce, property_name, type_0, &raw mut prop_info);
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_unset_static_property(
    mut ce: *const zend_class_entry,
    mut property_name: *const zend_string,
) -> bool {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Attempt to unset static property %s::$%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        &raw const (*property_name).val as *const ::core::ffi::c_char,
    );
    return 0 as ::core::ffi::c_int != 0;
}
#[inline(never)]
unsafe extern "C" fn zend_bad_constructor_call(
    mut constructor: *const zend_function,
    mut scope: *const zend_class_entry,
) {
    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Call to %s %s::%s() from scope %s\0" as *const u8 as *const ::core::ffi::c_char,
            zend_visibility_string((*constructor).common.fn_flags),
            &raw mut (*(*(*constructor).common.scope).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*constructor).common.function_name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char,
        );
    } else {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Call to %s %s::%s() from global scope\0" as *const u8 as *const ::core::ffi::c_char,
            zend_visibility_string((*constructor).common.fn_flags),
            &raw mut (*(*(*constructor).common.scope).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*constructor).common.function_name).val as *mut ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_constructor(
    mut zobj: *mut zend_object,
) -> *mut zend_function {
    let mut constructor: *mut zend_function = (*(*zobj).ce).constructor as *mut zend_function;
    if crate::zend_type_core::ptr_is_present(constructor.is_null()) {
        if ((*constructor).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
            == 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            let mut scope: *const zend_class_entry = get_fake_or_executed_scope();
            if !zend_check_method_accessible(constructor, scope) {
                zend_bad_constructor_call(constructor, scope);
                zend_object_store_ctor_failed(zobj);
                constructor = ::core::ptr::null_mut::<zend_function>();
            }
        }
    }
    return constructor as *mut zend_function;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_compare_objects(
    mut o1: *mut zval,
    mut o2: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut zobj1: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut zobj2: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    if zend_objects_check_stack_limit() {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Maximum call stack size reached during object comparison\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ZEND_UNCOMPARABLE;
    }
    if zval_get_type(o1) as ::core::ffi::c_int != zval_get_type(o2) as ::core::ffi::c_int {
        let mut object: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut casted: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut object_lhs: bool = false;
        if zval_get_type(o1) as ::core::ffi::c_int == IS_OBJECT {
            object = o1;
            value = o2;
            object_lhs = true_0 != 0;
        } else {
            object = o2;
            value = o1;
            object_lhs = false_0 != 0;
        }
        let mut target_type: uint8_t = zval_get_type(value);
        if (*(*(*object).value.obj).handlers)
            .cast_object
            .expect("non-null function pointer")(
            (*object).value.obj as *mut zend_object,
            &raw mut casted,
            target_type as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            if target_type as ::core::ffi::c_int == IS_LONG
                || target_type as ::core::ffi::c_int == IS_DOUBLE
            {
                zend_error(
                    E_NOTICE,
                    b"Object of class %s could not be converted to %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*(*(*object).value.obj).ce).name).val as *mut ::core::ffi::c_char,
                    zend_get_type_by_const(target_type as ::core::ffi::c_int),
                );
                if target_type as ::core::ffi::c_int == IS_LONG {
                    let mut __z: *mut zval = &raw mut casted;
                    (*__z).value.lval = 1 as zend_long;
                    (*__z).u1.type_info = IS_LONG as uint32_t;
                } else {
                    let mut __z_0: *mut zval = &raw mut casted;
                    (*__z_0).value.dval = 1.0f64;
                    (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                }
            } else {
                return if crate::zend_type_core::value_is_nonzero(object_lhs as ::core::ffi::c_int) {
                    1 as ::core::ffi::c_int
                } else {
                    -(1 as ::core::ffi::c_int)
                };
            }
        }
        let mut ret: ::core::ffi::c_int = if crate::zend_type_core::value_is_nonzero(object_lhs as ::core::ffi::c_int) {
            zend_compare(&raw mut casted, value as *mut zval)
        } else {
            zend_compare(value as *mut zval, &raw mut casted)
        };
        zval_ptr_dtor(&raw mut casted);
        return ret;
    }
    zobj1 = (*o1).value.obj as *mut zend_object;
    zobj2 = (*o2).value.obj as *mut zend_object;
    if zobj1 == zobj2 {
        return 0 as ::core::ffi::c_int;
    }
    if (*zobj1).ce != (*zobj2).ce {
        return ZEND_UNCOMPARABLE;
    }
    if crate::zend_type_core::ptr_is_absent((*zobj1).properties.is_null())
        && crate::zend_type_core::ptr_is_absent((*zobj2).properties.is_null())
        && !zend_object_is_lazy(zobj1)
        && !zend_object_is_lazy(zobj2)
    {
        let mut info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
        let mut i: ::core::ffi::c_int = 0;
        if (*(*zobj1).ce).default_properties_count == 0 {
            return 0 as ::core::ffi::c_int;
        }
        if (zval_gc_flags((*(*o1).value.counted).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Nesting level too deep - recursive dependency?\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ZEND_UNCOMPARABLE;
        }
        (*(*o1).value.counted).gc.u.type_info |=
            (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
        zend_gc_addref(&raw mut (*zobj1).gc);
        zend_gc_addref(&raw mut (*zobj2).gc);
        let mut ret_0: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        loop {
            if !(i < (*(*zobj1).ce).default_properties_count) {
                current_block = 5854763015135596753;
                break;
            }
            let mut p1: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut p2: *mut zval = ::core::ptr::null_mut::<zval>();
            info =
                *(*(*zobj1).ce).properties_info_table.offset(i as isize) as *mut zend_property_info;
            if crate::zend_type_core::ptr_is_present(info.is_null()) {
                p1 = (zobj1 as *mut ::core::ffi::c_char).offset((*info).offset as isize)
                    as *mut zval;
                p2 = (zobj2 as *mut ::core::ffi::c_char).offset((*info).offset as isize)
                    as *mut zval;
                if zval_get_type(p1) as ::core::ffi::c_int != IS_UNDEF {
                    if zval_get_type(p2) as ::core::ffi::c_int != IS_UNDEF {
                        ret_0 = zend_compare(p1 as *mut zval, p2 as *mut zval);
                        if ret_0 != 0 as ::core::ffi::c_int {
                            (*(*o1).value.counted).gc.u.type_info &=
                                !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT) as uint32_t;
                            current_block = 13962457182791342291;
                            break;
                        }
                    } else {
                        (*(*o1).value.counted).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                        ret_0 = 1 as ::core::ffi::c_int;
                        current_block = 13962457182791342291;
                        break;
                    }
                } else if zval_get_type(p2) as ::core::ffi::c_int != IS_UNDEF {
                    (*(*o1).value.counted).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                    ret_0 = 1 as ::core::ffi::c_int;
                    current_block = 13962457182791342291;
                    break;
                }
            }
            i += 1;
        }
        match current_block {
            5854763015135596753 => {
                (*(*o1).value.counted).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                ret_0 = 0 as ::core::ffi::c_int;
            }
            _ => {}
        }
        zend_object_release(zobj1);
        zend_object_release(zobj2);
        return ret_0;
    } else {
        zend_gc_addref(&raw mut (*zobj1).gc);
        zend_gc_addref(&raw mut (*zobj2).gc);
        let mut ret_1: ::core::ffi::c_int = zend_compare_symbol_tables(
            zend_std_get_properties_ex(zobj1),
            zend_std_get_properties_ex(zobj2),
        );
        zend_object_release(zobj1);
        zend_object_release(zobj2);
        return ret_1;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_objects_not_comparable(
    mut o1: *mut zval,
    mut o2: *mut zval,
) -> ::core::ffi::c_int {
    return ZEND_UNCOMPARABLE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_has_property(
    mut zobj: *mut zend_object,
    mut name: *mut zend_string,
    mut has_set_exists: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut result: bool = false;
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut property_offset: uintptr_t = 0;
    let mut prop_info: *const zend_property_info = ::core::ptr::null::<zend_property_info>();
    property_offset = zend_get_property_offset(
        (*zobj).ce as *mut zend_class_entry,
        name,
        1 as ::core::ffi::c_int,
        cache_slot,
        &raw mut prop_info,
    );
    if (property_offset as intptr_t
        >= ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as intptr_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        current_block = 4858321410631856038;
    } else if ((property_offset as intptr_t) < 0 as intptr_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        if crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if !(property_offset == ZEND_DYNAMIC_PROPERTY_OFFSET) {
                let mut idx: uintptr_t = (-(property_offset as intptr_t)
                    - 2 as ::core::ffi::c_int as intptr_t)
                    as uintptr_t;
                if (idx
                    < ((*(*zobj).properties).nNumUsed as uintptr_t)
                        .wrapping_mul(::core::mem::size_of::<Bucket>() as uintptr_t))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    let mut p: *mut Bucket =
                        ((*(*zobj).properties).c2rust_unnamed.arData as *mut ::core::ffi::c_char)
                            .offset(idx as isize) as *mut Bucket;
                    if ((*p).key == name) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        || ((*p).h == (*name).h) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            && crate::zend_type_core::ptr_is_present((*p).key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            && zend_string_equal_content((*p).key, name) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                    {
                        value = &raw mut (*p).val as *mut zval;
                        current_block = 16237013466522222720;
                    } else {
                        current_block = 13586036798005543211;
                    }
                } else {
                    current_block = 13586036798005543211;
                }
                match current_block {
                    16237013466522222720 => {}
                    _ => {
                        let ref mut fresh11 = *cache_slot
                            .offset(1 as ::core::ffi::c_int as isize)
                            .offset(0 as ::core::ffi::c_int as isize);
                        *fresh11 = -(1 as ::core::ffi::c_int) as intptr_t as uintptr_t
                            as *mut ::core::ffi::c_void;
                        current_block = 7149356873433890176;
                    }
                }
            } else {
                current_block = 7149356873433890176;
            }
            match current_block {
                16237013466522222720 => {}
                _ => {
                    value =
                        zend_hash_find((*zobj).properties, name as *mut zend_string) as *mut zval;
                    if crate::zend_type_core::ptr_is_present(value.is_null()) {
                        if crate::zend_type_core::ptr_is_present(cache_slot.is_null()) {
                            let mut idx_0: uintptr_t =
                                (value as *mut ::core::ffi::c_char).offset_from(
                                    (*(*zobj).properties).c2rust_unnamed.arData
                                        as *mut ::core::ffi::c_char,
                                ) as ::core::ffi::c_long
                                    as uintptr_t;
                            let ref mut fresh12 = *cache_slot
                                .offset(1 as ::core::ffi::c_int as isize)
                                .offset(0 as ::core::ffi::c_int as isize);
                            *fresh12 = -(idx_0 as intptr_t + 2 as ::core::ffi::c_int as intptr_t)
                                as uintptr_t
                                as *mut ::core::ffi::c_void;
                        }
                        current_block = 16237013466522222720;
                    } else {
                        current_block = 7252614138838059896;
                    }
                }
            }
        } else {
            current_block = 7252614138838059896;
        }
    } else if crate::zend_type_core::value_is_positive(property_offset as intptr_t)
        && (property_offset as intptr_t) < 16 as ::core::ffi::c_int as intptr_t
    {
        let mut get: *mut zend_function = *(*prop_info)
            .hooks
            .offset(ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as isize);
        if has_set_exists == ZEND_PROPERTY_EXISTS {
            if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t) {
                return true_0;
            }
            property_offset = (*prop_info).offset as uintptr_t;
        } else if crate::zend_type_core::ptr_is_absent(get.is_null()) {
            if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Property %s::$%s is write-only\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*zobj).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                );
                return 0 as ::core::ffi::c_int;
            } else {
                property_offset = (*prop_info).offset as uintptr_t;
            }
        } else {
            let mut rv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            if !zend_call_get_hook(prop_info, name, get, zobj, &raw mut rv) {
                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    return 0 as ::core::ffi::c_int;
                }
                property_offset = (*prop_info).offset as uintptr_t;
            } else {
                if has_set_exists == ZEND_PROPERTY_NOT_EMPTY {
                    result = zend_is_true(&raw mut rv);
                } else {
                    result = zval_get_type(&raw mut rv) as ::core::ffi::c_int != IS_NULL
                        && (zval_get_type(&raw mut rv) as ::core::ffi::c_int != IS_REFERENCE
                            || zval_get_type(&raw mut (*rv.value.ref_0).val) as ::core::ffi::c_int
                                != IS_NULL);
                }
                zval_ptr_dtor(&raw mut rv);
                return result as ::core::ffi::c_int;
            }
        }
        current_block = 4858321410631856038;
    } else if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        result = false_0 != 0;
        current_block = 11092528744281296355;
    } else {
        current_block = 7252614138838059896;
    }
    match current_block {
        4858321410631856038 => {
            value =
                (zobj as *mut ::core::ffi::c_char).offset(property_offset as isize) as *mut zval;
            if zval_get_type(value) as ::core::ffi::c_int != IS_UNDEF {
                current_block = 16237013466522222720;
            } else if ((*value).u2.extra
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block = 17602085171738371469;
            } else {
                current_block = 7252614138838059896;
            }
        }
        _ => {}
    }
    match current_block {
        7252614138838059896 => {
            if (crate::zend_type_core::value_is_nonzero(zend_object_is_lazy_proxy(zobj) as ::core::ffi::c_int)
                && crate::zend_type_core::value_is_nonzero(zend_lazy_object_initialized(zobj) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                let mut instance: *mut zend_object = zend_lazy_object_get_instance(zobj);
                if crate::zend_type_core::flags_any_set((*(*instance).ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                    let mut instance_guard: *mut uint32_t = zend_get_property_guard(instance, name);
                    if crate::zend_type_core::flags_any_set(*instance_guard, IN_ISSET as uint32_t) {
                        return zend_std_has_property(instance, name, has_set_exists, cache_slot);
                    }
                }
            }
            if (*(*zobj).ce).__isset.is_null() {
                current_block = 17602085171738371469;
            } else {
                result = false_0 != 0;
                if has_set_exists != ZEND_PROPERTY_EXISTS {
                    let mut guard: *mut uint32_t = zend_get_property_guard(zobj, name);
                    if crate::zend_type_core::flags_are_clear(*guard, IN_ISSET as uint32_t) {
                        let mut rv_0: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        zend_gc_addref(&raw mut (*zobj).gc);
                        *guard |= IN_ISSET as uint32_t;
                        zend_std_call_issetter(zobj, name, &raw mut rv_0);
                        result = zend_is_true(&raw mut rv_0);
                        zval_ptr_dtor(&raw mut rv_0);
                        if has_set_exists == ZEND_PROPERTY_NOT_EMPTY
                            && crate::zend_type_core::value_is_nonzero(result as ::core::ffi::c_int)
                        {
                            if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                                && !(*(*zobj).ce).__get.is_null()
                                && crate::zend_type_core::flags_are_clear(*guard, IN_GET as uint32_t)
                            {
                                *guard |= IN_GET as uint32_t;
                                zend_std_call_getter(zobj, name, &raw mut rv_0);
                                *guard &= !IN_GET as uint32_t;
                                result = i_zend_is_true(&raw mut rv_0);
                                zval_ptr_dtor(&raw mut rv_0);
                            } else {
                                result = false_0 != 0;
                            }
                        }
                        *guard &= !IN_ISSET as uint32_t;
                        zend_object_release(zobj);
                        current_block = 11092528744281296355;
                    } else {
                        current_block = 17602085171738371469;
                    }
                } else {
                    current_block = 11092528744281296355;
                }
            }
        }
        16237013466522222720 => {
            if has_set_exists == ZEND_PROPERTY_NOT_EMPTY {
                result = zend_is_true(value);
            } else if has_set_exists < ZEND_PROPERTY_NOT_EMPTY {
                if (zval_get_type(value) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    value = &raw mut (*(*value).value.ref_0).val as *mut zval;
                }
                result = zval_get_type(value) as ::core::ffi::c_int != IS_NULL;
            } else {
                result = true_0 != 0;
            }
            current_block = 11092528744281296355;
        }
        _ => {}
    }
    match current_block {
        17602085171738371469 => {
            if zend_lazy_object_must_init(zobj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                if crate::zend_type_core::ptr_is_absent(value.is_null()) || crate::zend_type_core::flags_any_set((*value).u2.extra, IS_PROP_LAZY as uint32_t) {
                    zobj = zend_lazy_object_init(zobj);
                    if crate::zend_type_core::ptr_is_absent(zobj.is_null()) {
                        result = 0 as ::core::ffi::c_int != 0;
                    } else {
                        if !(*(*zobj).ce).__isset.is_null() as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            let mut guard_0: *mut uint32_t = zend_get_property_guard(zobj, name);
                            if crate::zend_type_core::flags_are_clear(*guard_0, IN_ISSET as uint32_t) {
                                *guard_0 |= IN_ISSET as uint32_t;
                                result =
                                    zend_std_has_property(zobj, name, has_set_exists, cache_slot)
                                        != 0;
                                *guard_0 &= !IN_ISSET as uint32_t;
                                return result as ::core::ffi::c_int;
                            }
                        }
                        return zend_std_has_property(zobj, name, has_set_exists, cache_slot);
                    }
                    current_block = 11092528744281296355;
                } else {
                    current_block = 1428307939028130064;
                }
            } else {
                current_block = 1428307939028130064;
            }
            match current_block {
                11092528744281296355 => {}
                _ => {
                    result = 0 as ::core::ffi::c_int != 0;
                }
            }
        }
        _ => {}
    }
    return result as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_class_name(mut zobj: *const zend_object) -> *mut zend_string {
    return zend_string_copy((*(*zobj).ce).name as *mut zend_string) as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_cast_object_tostring(
    mut readobj: *mut zend_object,
    mut writeobj: *mut zval,
    mut type_0: ::core::ffi::c_int,
) -> zend_result {
    match type_0 {
        IS_STRING => {
            let mut ce: *mut zend_class_entry = (*readobj).ce as *mut zend_class_entry;
            if crate::zend_type_core::ptr_is_present((*ce).__tostring.is_null()) {
                let mut retval: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                zend_gc_addref(&raw mut (*readobj).gc);
                zend_call_known_instance_method_with_0_params(
                    (*ce).__tostring as *mut zend_function,
                    readobj,
                    &raw mut retval,
                );
                zend_object_release(readobj);
                's_75: {
                    if !((zval_get_type(&raw mut retval) as ::core::ffi::c_int
                        == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0)
                    {
                        if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_REFERENCE {
                            zend_unwrap_reference(&raw mut retval);
                        } else {
                            break 's_75;
                        }
                    }
                    let mut _z1: *mut zval = writeobj;
                    let mut _z2: *const zval = &raw mut retval;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    return SUCCESS;
                }
                zval_ptr_dtor(&raw mut retval);
                if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"Method %s::__toString() must return a string value\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    );
                }
            }
            return FAILURE;
        }
        _IS_BOOL => {
            (*writeobj).u1.type_info = IS_TRUE as uint32_t;
            return SUCCESS;
        }
        _ => return FAILURE,
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_closure(
    mut obj: *mut zend_object,
    mut ce_ptr: *mut *mut zend_class_entry,
    mut fptr_ptr: *mut *mut zend_function,
    mut obj_ptr: *mut *mut zend_object,
    mut check_only: bool,
) -> zend_result {
    let mut ce: *mut zend_class_entry = (*obj).ce as *mut zend_class_entry;
    let mut func: *mut zval = zend_hash_find_known_hash(
        &raw mut (*ce).function_table,
        *zend_known_strings.offset(ZEND_STR_MAGIC_INVOKE as ::core::ffi::c_int as isize),
    ) as *mut zval;
    if crate::zend_type_core::ptr_is_absent(func.is_null()) {
        return FAILURE;
    }
    *fptr_ptr = (*func).value.func as *mut zend_function;
    *ce_ptr = ce;
    *obj_ptr = obj;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_std_get_properties_for(
    mut obj: *mut zend_object,
    mut purpose: zend_prop_purpose,
) -> *mut HashTable {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    match purpose as ::core::ffi::c_uint {
        0 => {
            if (*(*obj).handlers).get_debug_info.is_some() {
                let mut is_temp: ::core::ffi::c_int = 0;
                ht = (*(*obj).handlers)
                    .get_debug_info
                    .expect("non-null function pointer")(obj, &raw mut is_temp);
                if crate::zend_type_core::ptr_is_present(ht.is_null()) && crate::zend_type_core::value_is_zero(is_temp) {
                    zend_gc_try_addref(&raw mut (*ht).gc);
                }
                return ht;
            }
        }
        4 | 5 | 3 => {}
        1 => {
            ht = zend_get_properties_no_lazy_init(obj);
            if crate::zend_type_core::ptr_is_present(ht.is_null()) {
                zend_gc_try_addref(&raw mut (*ht).gc);
            }
            return ht;
        }
        2 => {
            if crate::zend_type_core::value_is_nonzero(zend_object_is_lazy(obj) as ::core::ffi::c_int)
                && !zend_lazy_object_initialize_on_serialize(obj)
            {
                ht = zend_get_properties_no_lazy_init(obj);
            } else {
                ht = (*(*obj).handlers)
                    .get_properties
                    .expect("non-null function pointer")(obj);
            }
            if crate::zend_type_core::ptr_is_present(ht.is_null()) {
                zend_gc_try_addref(&raw mut (*ht).gc);
            }
            return ht;
        }
        _ => {
            unreachable!();
        }
    }
    if (*(*obj).ce).num_hooked_props != 0 {
        return zend_hooked_object_build_properties(obj) as *mut HashTable;
    }
    ht = (*(*obj).handlers)
        .get_properties
        .expect("non-null function pointer")(obj);
    if crate::zend_type_core::ptr_is_present(ht.is_null()) {
        zend_gc_try_addref(&raw mut (*ht).gc);
    }
    return ht;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_properties_for(
    mut obj: *mut zval,
    mut purpose: zend_prop_purpose,
) -> *mut HashTable {
    let mut zobj: *mut zend_object = (*obj).value.obj as *mut zend_object;
    if (*(*zobj).handlers).get_properties_for.is_some() {
        return (*(*zobj).handlers)
            .get_properties_for
            .expect("non-null function pointer")(zobj, purpose) as *mut HashTable;
    }
    return zend_std_get_properties_for(zobj, purpose);
}
#[no_mangle]
pub static mut std_object_handlers: zend_object_handlers = unsafe {
    _zend_object_handlers {
        offset: 0 as ::core::ffi::c_int,
        free_obj: Some(zend_object_std_dtor as unsafe extern "C" fn(*mut zend_object) -> ()),
        dtor_obj: Some(zend_objects_destroy_object as unsafe extern "C" fn(*mut zend_object) -> ()),
        clone_obj: Some(
            zend_objects_clone_obj as unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
        ),
        clone_obj_with: Some(
            zend_objects_clone_obj_with
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *const zend_class_entry,
                    *const HashTable,
                ) -> *mut zend_object,
        ),
        read_property: Some(
            zend_std_read_property
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut zend_string,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                    *mut zval,
                ) -> *mut zval,
        ),
        write_property: Some(
            zend_std_write_property
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut zend_string,
                    *mut zval,
                    *mut *mut ::core::ffi::c_void,
                ) -> *mut zval,
        ),
        read_dimension: Some(
            zend_std_read_dimension
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut zval,
                    ::core::ffi::c_int,
                    *mut zval,
                ) -> *mut zval,
        ),
        write_dimension: Some(
            zend_std_write_dimension
                as unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
        ),
        get_property_ptr_ptr: Some(
            zend_std_get_property_ptr_ptr
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut zend_string,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> *mut zval,
        ),
        has_property: Some(
            zend_std_has_property
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut zend_string,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        unset_property: Some(
            zend_std_unset_property
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut zend_string,
                    *mut *mut ::core::ffi::c_void,
                ) -> (),
        ),
        has_dimension: Some(
            zend_std_has_dimension
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut zval,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        unset_dimension: Some(
            zend_std_unset_dimension as unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
        ),
        get_properties: Some(
            zend_std_get_properties as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
        ),
        get_method: Some(
            zend_std_get_method
                as unsafe extern "C" fn(
                    *mut *mut zend_object,
                    *mut zend_string,
                    *const zval,
                ) -> *mut zend_function,
        ),
        get_constructor: Some(
            zend_std_get_constructor
                as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
        ),
        get_class_name: Some(
            zend_std_get_class_name as unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
        ),
        cast_object: Some(
            zend_std_cast_object_tostring
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut zval,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        count_elements: None,
        get_debug_info: Some(
            zend_std_get_debug_info
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut ::core::ffi::c_int,
                ) -> *mut HashTable,
        ),
        get_closure: Some(
            zend_std_get_closure
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut *mut zend_class_entry,
                    *mut *mut zend_function,
                    *mut *mut zend_object,
                    bool,
                ) -> zend_result,
        ),
        get_gc: Some(
            zend_std_get_gc
                as unsafe extern "C" fn(
                    *mut zend_object,
                    *mut *mut zval,
                    *mut ::core::ffi::c_int,
                ) -> *mut HashTable,
        ),
        do_operation: None,
        compare: Some(
            zend_std_compare_objects
                as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
        ),
        get_properties_for: None,
    }
};
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || crate::zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn i_zend_is_true(mut op: *const zval) -> bool {
    // pure-Rust line: truthiness logic in forbid php-zend-type-core.
    use crate::zend_type_core::{IsTrueDecision, IsTrueInput};
    loop {
        let input = match zval_get_type(op) as ::core::ffi::c_int {
            IS_TRUE => IsTrueInput::True,
            IS_LONG => IsTrueInput::Long((*op).value.lval),
            IS_DOUBLE => IsTrueInput::Double((*op).value.dval),
            IS_STRING => IsTrueInput::Str {
                len: (*(*op).value.str_0).len as usize,
                first: if (*(*op).value.str_0).len == 0 {
                    0
                } else {
                    *(&raw mut (*(*op).value.str_0).val as *mut u8)
                },
            },
            IS_ARRAY => IsTrueInput::Array(zend_hash_num_elements((*op).value.arr)),
            IS_OBJECT => IsTrueInput::Object,
            IS_RESOURCE => IsTrueInput::Resource((*(*op).value.res).handle),
            IS_REFERENCE => IsTrueInput::Reference,
            _ => IsTrueInput::Other,
        };
        match crate::zend_type_core::is_true_value(input) {
            IsTrueDecision::Bool(b) => return b,
            IsTrueDecision::NanBool(b) => {
                zend_nan_coerced_to_type_warning(_IS_BOOL as uint8_t);
                return b;
            }
            IsTrueDecision::Object => {
                if ((*(*(*op).value.obj).handlers).cast_object
                    == Some(
                        zend_std_cast_object_tostring
                            as unsafe extern "C" fn(
                                *mut zend_object,
                                *mut zval,
                                ::core::ffi::c_int,
                            ) -> zend_result,
                    )) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return true;
                } else {
                    return zend_object_is_true(op);
                }
            }
            IsTrueDecision::Reference => {
                op = &raw mut (*(*op).value.ref_0).val;
            }
        }
    }
}
pub const ZEND_UNCOMPARABLE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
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
unsafe extern "C" fn zend_copy_to_variable(
    mut variable_ptr: *mut zval,
    mut value: *mut zval,
    mut value_type: uint8_t,
) {
    let mut ref_0: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
    if (if 0 != 0 {
        value_type as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && zval_get_type(value) as ::core::ffi::c_int == IS_REFERENCE
    {
        ref_0 = (*value).value.counted;
        value = &raw mut (*(*value).value.ref_0).val as *mut zval;
    }
    let mut _z1: *mut zval = variable_ptr;
    let mut _z2: *const zval = value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if if 0 != 0 {
        (value_type as ::core::ffi::c_int == (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        if ((*variable_ptr).u1.type_info & 0xff00 as uint32_t != 0 as uint32_t)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zval_addref_p(variable_ptr as *mut zval);
        }
    } else if value_type as ::core::ffi::c_int & (IS_CONST | IS_CV) != 0 {
        if crate::zend_type_core::flags_any_set((*variable_ptr).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            zval_addref_p(variable_ptr as *mut zval);
        }
    } else if (if 0 != 0 {
        (value_type as ::core::ffi::c_int == (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_present(ref_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (zend_gc_delref(&raw mut (*ref_0).gc) == 0 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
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
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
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
        } else if crate::zend_type_core::flags_any_set((*variable_ptr).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            zval_addref_p(variable_ptr as *mut zval);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_assign_to_variable_ex(
    mut variable_ptr: *mut zval,
    mut value: *mut zval,
    mut value_type: zend_uchar,
    mut strict: bool,
    mut garbage_ptr: *mut *mut zend_refcounted,
) -> *mut zval {
    let mut current_block_4: u64;
    if (crate::zend_type_core::value_is_nonzero((*variable_ptr).u1.v.type_flags as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if zval_get_type(variable_ptr) as ::core::ffi::c_int == IS_REFERENCE {
            if !(*(*variable_ptr).value.ref_0).sources.ptr.is_null() as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                return zend_assign_to_typed_ref_ex(
                    variable_ptr,
                    value,
                    value_type as uint8_t,
                    strict,
                    garbage_ptr,
                );
            }
            variable_ptr = &raw mut (*(*variable_ptr).value.ref_0).val as *mut zval;
            if !(crate::zend_type_core::value_is_nonzero((*variable_ptr).u1.v.type_flags as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block_4 = 8515828400728868193;
            } else {
                current_block_4 = 2473556513754201174;
            }
        } else {
            current_block_4 = 2473556513754201174;
        }
        match current_block_4 {
            8515828400728868193 => {}
            _ => {
                *garbage_ptr = (*variable_ptr).value.counted;
            }
        }
    }
    zend_copy_to_variable(variable_ptr, value, value_type as uint8_t);
    return variable_ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_object_store_ctor_failed(mut obj: *mut zend_object) {
    (*obj).gc.u.type_info |=
        (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_check_method_accessible(
    mut fn_0: *const zend_function,
    mut scope: *const zend_class_entry,
) -> bool {
    if crate::zend_type_core::flags_are_clear((*fn_0).common.fn_flags, ZEND_ACC_PUBLIC as uint32_t)
        && (*fn_0).common.scope != scope as *mut zend_class_entry
        && (((*fn_0).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            || !zend_check_protected(
                (if crate::zend_type_core::ptr_is_present((*fn_0).common.prototype.is_null()) {
                    (*(*fn_0).common.prototype).common.scope
                } else {
                    (*fn_0).common.scope
                }),
                scope,
            ) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_call_stack_overflowed(mut stack_limit: *mut ::core::ffi::c_void) -> bool {
    return zend_call_stack_position() as uintptr_t <= stack_limit as uintptr_t;
}

// ---------------------------------------------------------------------------
// Fixup (hand-written stub): zend_call_stack_position() lives in
// Zend/zend_call_stack.c and uses __builtin_frame_address, which c2rust
// cannot translate (same failure as round 1's zend_hash.c). PRIVATE here:
// round 1 already defines the #[no_mangle] pub version in zend_hash.rs,
// and a second exported one would be a duplicate symbol. It is only used
// inside this module by zend_call_stack_overflowed; returning the address
// of a stack slot is a faithful stand-in.
// ---------------------------------------------------------------------------
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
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
