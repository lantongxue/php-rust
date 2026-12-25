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
pub struct _zend_strtod_bigint {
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
    fn memrchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_bad_method_call(
        fbc: *const zend_function,
        method_name: *const zend_string,
        scope: *const zend_class_entry,
    );
    fn zend_abstract_method_call(fbc: *const zend_function);
    fn zend_std_build_object_properties_array(zobj: *mut zend_object) -> *mut HashTable;
    fn zend_check_protected(ce: *const zend_class_entry, scope: *const zend_class_entry) -> bool;
    fn zend_get_properties_for(obj: *mut zval, purpose: zend_prop_purpose) -> *mut HashTable;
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
    static mut zend_standard_class_def: *mut zend_class_entry;
    fn get_unary_op(opcode: ::core::ffi::c_int) -> unary_op_type;
    fn get_binary_op(opcode: ::core::ffi::c_int) -> binary_op_type;
    fn function_add_ref(function: *mut zend_function);
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_binary_op_produces_error(opcode: uint32_t, op1: *const zval, op2: *const zval) -> bool;
    fn zend_wrong_property_read(object: *mut zval, property: *mut zval);
    fn zend_read_property_ex(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn array_set_zval_key(ht: *mut HashTable, key: *mut zval, value: *mut zval) -> zend_result;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    static zend_empty_array: HashTable;
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_symtable_to_proptable(ht: *mut HashTable) -> *mut HashTable;
    fn zend_proptable_to_symtable(ht: *mut HashTable, always_duplicate: bool) -> *mut HashTable;
    fn zend_hash_find_ptr_lc(
        ht: *const HashTable,
        key: *mut zend_string,
    ) -> *mut ::core::ffi::c_void;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_copy_ctor_func(zvalue: *mut zval);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn add_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn mul_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn concat_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn is_smaller_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn is_smaller_or_equal_function(
        result: *mut zval,
        op1: *mut zval,
        op2: *mut zval,
    ) -> zend_result;
    fn zend_nan_coerced_to_type_warning(type_0: uint8_t);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_invalid_class_constant_type_error(type_0: uint8_t);
    fn zend_fetch_class_with_scope(
        class_name: *mut zend_string,
        fetch_type: uint32_t,
        scope: *mut zend_class_entry,
    ) -> *mut zend_class_entry;
    fn zend_fetch_function(name: *mut zend_string) -> *mut zend_function;
    fn zend_fetch_function_str(name: *const ::core::ffi::c_char, len: size_t)
        -> *mut zend_function;
    fn zend_fetch_dimension_const(
        result: *mut zval,
        container: *mut zval,
        dim: *mut zval,
        type_0: ::core::ffi::c_int,
    );
    fn zend_undefined_method(ce: *const zend_class_entry, method: *const zend_string);
    fn zend_non_static_method_call(fbc: *const zend_function);
    fn zend_objects_new(ce: *mut zend_class_entry) -> *mut zend_object;
    fn zend_get_constant_ex(
        name: *mut zend_string,
        scope: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zval;
    fn zend_get_class_constant_ex(
        class_name: *mut zend_string,
        constant_name: *mut zend_string,
        scope: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zval;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_append_double(
        str: *mut smart_str,
        num: ::core::ffi::c_double,
        precision: ::core::ffi::c_int,
        zero_fraction: bool,
    );
    fn zend_create_closure(
        res: *mut zval,
        op_array: *mut zend_function,
        scope: *mut zend_class_entry,
        called_scope: *mut zend_class_entry,
        this_ptr: *mut zval,
    );
    fn zend_create_fake_closure(
        res: *mut zval,
        op_array: *mut zend_function,
        scope: *mut zend_class_entry,
        called_scope: *mut zend_class_entry,
        this_ptr: *mut zval,
    );
    fn zend_enum_new(
        result: *mut zval,
        ce: *mut zend_class_entry,
        case_name: *mut zend_string,
        backing_value_zv: *mut zval,
    ) -> *mut zend_object;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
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
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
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
pub type _zend_ast_kind = ::core::ffi::c_uint;
pub const ZEND_AST_PARAM: _zend_ast_kind = 1536;
pub const ZEND_AST_PROP_ELEM: _zend_ast_kind = 1027;
pub const ZEND_AST_ENUM_CASE: _zend_ast_kind = 1026;
pub const ZEND_AST_FOREACH: _zend_ast_kind = 1025;
pub const ZEND_AST_FOR: _zend_ast_kind = 1024;
pub const ZEND_AST_CONST_ENUM_INIT: _zend_ast_kind = 777;
pub const ZEND_AST_CLASS_CONST_GROUP: _zend_ast_kind = 776;
pub const ZEND_AST_CONST_ELEM: _zend_ast_kind = 775;
pub const ZEND_AST_PROP_GROUP: _zend_ast_kind = 774;
pub const ZEND_AST_CATCH: _zend_ast_kind = 773;
pub const ZEND_AST_TRY: _zend_ast_kind = 772;
pub const ZEND_AST_CONDITIONAL: _zend_ast_kind = 771;
pub const ZEND_AST_STATIC_CALL: _zend_ast_kind = 770;
pub const ZEND_AST_NULLSAFE_METHOD_CALL: _zend_ast_kind = 769;
pub const ZEND_AST_METHOD_CALL: _zend_ast_kind = 768;
pub const ZEND_AST_PIPE: _zend_ast_kind = 551;
pub const ZEND_AST_PARENT_PROPERTY_HOOK_CALL: _zend_ast_kind = 550;
pub const ZEND_AST_NAMED_ARG: _zend_ast_kind = 549;
pub const ZEND_AST_MATCH_ARM: _zend_ast_kind = 548;
pub const ZEND_AST_MATCH: _zend_ast_kind = 547;
pub const ZEND_AST_ATTRIBUTE: _zend_ast_kind = 546;
pub const ZEND_AST_GROUP_USE: _zend_ast_kind = 545;
pub const ZEND_AST_TRAIT_ALIAS: _zend_ast_kind = 544;
pub const ZEND_AST_USE_ELEM: _zend_ast_kind = 543;
pub const ZEND_AST_NAMESPACE: _zend_ast_kind = 542;
pub const ZEND_AST_METHOD_REFERENCE: _zend_ast_kind = 541;
pub const ZEND_AST_TRAIT_PRECEDENCE: _zend_ast_kind = 540;
pub const ZEND_AST_USE_TRAIT: _zend_ast_kind = 539;
pub const ZEND_AST_DECLARE: _zend_ast_kind = 538;
pub const ZEND_AST_SWITCH_CASE: _zend_ast_kind = 537;
pub const ZEND_AST_SWITCH: _zend_ast_kind = 536;
pub const ZEND_AST_IF_ELEM: _zend_ast_kind = 535;
pub const ZEND_AST_DO_WHILE: _zend_ast_kind = 534;
pub const ZEND_AST_WHILE: _zend_ast_kind = 533;
pub const ZEND_AST_STATIC: _zend_ast_kind = 532;
pub const ZEND_AST_ASSIGN_COALESCE: _zend_ast_kind = 531;
pub const ZEND_AST_COALESCE: _zend_ast_kind = 530;
pub const ZEND_AST_YIELD: _zend_ast_kind = 529;
pub const ZEND_AST_INSTANCEOF: _zend_ast_kind = 528;
pub const ZEND_AST_NEW: _zend_ast_kind = 527;
pub const ZEND_AST_ARRAY_ELEM: _zend_ast_kind = 526;
pub const ZEND_AST_OR: _zend_ast_kind = 525;
pub const ZEND_AST_AND: _zend_ast_kind = 524;
pub const ZEND_AST_GREATER_EQUAL: _zend_ast_kind = 523;
pub const ZEND_AST_GREATER: _zend_ast_kind = 522;
pub const ZEND_AST_BINARY_OP: _zend_ast_kind = 521;
pub const ZEND_AST_ASSIGN_OP: _zend_ast_kind = 520;
pub const ZEND_AST_ASSIGN_REF: _zend_ast_kind = 519;
pub const ZEND_AST_ASSIGN: _zend_ast_kind = 518;
pub const ZEND_AST_CLASS_CONST: _zend_ast_kind = 517;
pub const ZEND_AST_CALL: _zend_ast_kind = 516;
pub const ZEND_AST_STATIC_PROP: _zend_ast_kind = 515;
pub const ZEND_AST_NULLSAFE_PROP: _zend_ast_kind = 514;
pub const ZEND_AST_PROP: _zend_ast_kind = 513;
pub const ZEND_AST_DIM: _zend_ast_kind = 512;
pub const ZEND_AST_PROPERTY_HOOK_SHORT_BODY: _zend_ast_kind = 287;
pub const ZEND_AST_CONTINUE: _zend_ast_kind = 286;
pub const ZEND_AST_BREAK: _zend_ast_kind = 285;
pub const ZEND_AST_GOTO: _zend_ast_kind = 284;
pub const ZEND_AST_THROW: _zend_ast_kind = 283;
pub const ZEND_AST_ECHO: _zend_ast_kind = 282;
pub const ZEND_AST_HALT_COMPILER: _zend_ast_kind = 281;
pub const ZEND_AST_REF: _zend_ast_kind = 280;
pub const ZEND_AST_LABEL: _zend_ast_kind = 279;
pub const ZEND_AST_RETURN: _zend_ast_kind = 278;
pub const ZEND_AST_UNSET: _zend_ast_kind = 277;
pub const ZEND_AST_GLOBAL: _zend_ast_kind = 276;
pub const ZEND_AST_CLASS_NAME: _zend_ast_kind = 275;
pub const ZEND_AST_YIELD_FROM: _zend_ast_kind = 274;
pub const ZEND_AST_POST_DEC: _zend_ast_kind = 273;
pub const ZEND_AST_POST_INC: _zend_ast_kind = 272;
pub const ZEND_AST_PRE_DEC: _zend_ast_kind = 271;
pub const ZEND_AST_PRE_INC: _zend_ast_kind = 270;
pub const ZEND_AST_UNARY_OP: _zend_ast_kind = 269;
pub const ZEND_AST_INCLUDE_OR_EVAL: _zend_ast_kind = 268;
pub const ZEND_AST_PRINT: _zend_ast_kind = 267;
pub const ZEND_AST_SHELL_EXEC: _zend_ast_kind = 266;
pub const ZEND_AST_SILENCE: _zend_ast_kind = 265;
pub const ZEND_AST_ISSET: _zend_ast_kind = 264;
pub const ZEND_AST_EMPTY: _zend_ast_kind = 263;
pub const ZEND_AST_CAST_VOID: _zend_ast_kind = 262;
pub const ZEND_AST_CAST: _zend_ast_kind = 261;
pub const ZEND_AST_UNARY_MINUS: _zend_ast_kind = 260;
pub const ZEND_AST_UNARY_PLUS: _zend_ast_kind = 259;
pub const ZEND_AST_UNPACK: _zend_ast_kind = 258;
pub const ZEND_AST_CONST: _zend_ast_kind = 257;
pub const ZEND_AST_VAR: _zend_ast_kind = 256;
pub const ZEND_AST_CALLABLE_CONVERT: _zend_ast_kind = 3;
pub const ZEND_AST_CONSTANT_CLASS: _zend_ast_kind = 2;
pub const ZEND_AST_TYPE: _zend_ast_kind = 1;
pub const ZEND_AST_MAGIC_CONST: _zend_ast_kind = 0;
pub const ZEND_AST_MODIFIER_LIST: _zend_ast_kind = 149;
pub const ZEND_AST_MATCH_ARM_LIST: _zend_ast_kind = 148;
pub const ZEND_AST_ATTRIBUTE_GROUP: _zend_ast_kind = 147;
pub const ZEND_AST_ATTRIBUTE_LIST: _zend_ast_kind = 146;
pub const ZEND_AST_TYPE_INTERSECTION: _zend_ast_kind = 145;
pub const ZEND_AST_TYPE_UNION: _zend_ast_kind = 144;
pub const ZEND_AST_USE: _zend_ast_kind = 143;
pub const ZEND_AST_TRAIT_ADAPTATIONS: _zend_ast_kind = 142;
pub const ZEND_AST_NAME_LIST: _zend_ast_kind = 141;
pub const ZEND_AST_CLASS_CONST_DECL: _zend_ast_kind = 140;
pub const ZEND_AST_CONST_DECL: _zend_ast_kind = 139;
pub const ZEND_AST_PROP_DECL: _zend_ast_kind = 138;
pub const ZEND_AST_CLOSURE_USES: _zend_ast_kind = 137;
pub const ZEND_AST_PARAM_LIST: _zend_ast_kind = 136;
pub const ZEND_AST_CATCH_LIST: _zend_ast_kind = 135;
pub const ZEND_AST_SWITCH_LIST: _zend_ast_kind = 134;
pub const ZEND_AST_IF: _zend_ast_kind = 133;
pub const ZEND_AST_STMT_LIST: _zend_ast_kind = 132;
pub const ZEND_AST_EXPR_LIST: _zend_ast_kind = 131;
pub const ZEND_AST_ENCAPS_LIST: _zend_ast_kind = 130;
pub const ZEND_AST_ARRAY: _zend_ast_kind = 129;
pub const ZEND_AST_ARG_LIST: _zend_ast_kind = 128;
pub const ZEND_AST_PROPERTY_HOOK: _zend_ast_kind = 73;
pub const ZEND_AST_ARROW_FUNC: _zend_ast_kind = 72;
pub const ZEND_AST_CLASS: _zend_ast_kind = 71;
pub const ZEND_AST_METHOD: _zend_ast_kind = 70;
pub const ZEND_AST_CLOSURE: _zend_ast_kind = 69;
pub const ZEND_AST_FUNC_DECL: _zend_ast_kind = 68;
pub const ZEND_AST_ZNODE: _zend_ast_kind = 67;
pub const ZEND_AST_OP_ARRAY: _zend_ast_kind = 66;
pub const ZEND_AST_CONSTANT: _zend_ast_kind = 65;
pub const ZEND_AST_ZVAL: _zend_ast_kind = 64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_list {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub children: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast_list = _zend_ast_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_zval {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub val: zval,
}
pub type zend_ast_zval = _zend_ast_zval;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_op_array {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub op_array: *mut zend_op_array,
}
pub type zend_ast_op_array = _zend_ast_op_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_decl {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub start_lineno: uint32_t,
    pub end_lineno: uint32_t,
    pub flags: uint32_t,
    pub doc_comment: *mut zend_string,
    pub name: *mut zend_string,
    pub child: [*mut zend_ast; 5],
}
pub type zend_ast_decl = _zend_ast_decl;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_fcc {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub fptr__ptr: *mut zend_function,
}
pub type zend_ast_fcc = _zend_ast_fcc;
pub type zend_ast_process_t = Option<unsafe extern "C" fn(*mut zend_ast) -> ()>;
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
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
pub type zend_llist = _zend_llist;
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
pub type zend_llist_element = _zend_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_ast_evaluate_ctx {
    pub had_side_effects: bool,
}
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
pub type zend_oom_info = _zend_oom_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oom_info {
    pub state: zend_oom_state,
    pub lineno: uint32_t,
    pub message: *mut zend_string,
    pub filename: *mut zend_string,
}
pub type zend_oom_state = _zend_oom_state;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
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
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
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
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub type unary_op_type = Option<unsafe extern "C" fn(*mut zval, *mut zval) -> zend_result>;
pub type binary_op_type =
    Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
pub type zend_modifier_target = ::core::ffi::c_uint;
pub const ZEND_MODIFIER_TARGET_PROPERTY_HOOK: zend_modifier_target = 4;
pub const ZEND_MODIFIER_TARGET_CPP: zend_modifier_target = 3;
pub const ZEND_MODIFIER_TARGET_CONSTANT: zend_modifier_target = 2;
pub const ZEND_MODIFIER_TARGET_METHOD: zend_modifier_target = 1;
pub const ZEND_MODIFIER_TARGET_PROPERTY: zend_modifier_target = 0;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const T_CLASS_C: zendtokentype = 349;
pub const T_NS_C: zendtokentype = 354;
pub const T_PROPERTY_C: zendtokentype = 353;
pub const T_FUNC_C: zendtokentype = 352;
pub const T_METHOD_C: zendtokentype = 351;
pub const T_TRAIT_C: zendtokentype = 350;
pub const T_DIR: zendtokentype = 348;
pub const T_FILE: zendtokentype = 347;
pub const T_LINE: zendtokentype = 346;
pub type zend_ast_apply_func =
    Option<unsafe extern "C" fn(*mut *mut zend_ast, *mut ::core::ffi::c_void) -> ()>;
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
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _znode {
    pub op_type: uint8_t,
    pub flag: uint8_t,
    pub u: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub op: znode_op,
    pub constant: zval,
}
pub type znode = _znode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_znode {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub node: znode,
}
pub type zend_ast_znode = _zend_ast_znode;
pub type zendtokentype = ::core::ffi::c_int;
pub const T_ERROR: zendtokentype = 412;
pub const T_BAD_CHARACTER: zendtokentype = 411;
pub const T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG: zendtokentype = 410;
pub const T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG: zendtokentype = 409;
pub const T_PIPE: zendtokentype = 408;
pub const T_POW_EQUAL: zendtokentype = 407;
pub const T_POW: zendtokentype = 406;
pub const T_COALESCE: zendtokentype = 405;
pub const T_ELLIPSIS: zendtokentype = 404;
pub const T_NS_SEPARATOR: zendtokentype = 403;
pub const T_PAAMAYIM_NEKUDOTAYIM: zendtokentype = 402;
pub const T_CURLY_OPEN: zendtokentype = 401;
pub const T_DOLLAR_OPEN_CURLY_BRACES: zendtokentype = 400;
pub const T_END_HEREDOC: zendtokentype = 399;
pub const T_START_HEREDOC: zendtokentype = 398;
pub const T_WHITESPACE: zendtokentype = 397;
pub const T_CLOSE_TAG: zendtokentype = 396;
pub const T_OPEN_TAG_WITH_ECHO: zendtokentype = 395;
pub const T_OPEN_TAG: zendtokentype = 394;
pub const T_DOC_COMMENT: zendtokentype = 393;
pub const T_COMMENT: zendtokentype = 392;
pub const T_DOUBLE_ARROW: zendtokentype = 391;
pub const T_NULLSAFE_OBJECT_OPERATOR: zendtokentype = 390;
pub const T_OBJECT_OPERATOR: zendtokentype = 389;
pub const T_VOID_CAST: zendtokentype = 388;
pub const T_UNSET_CAST: zendtokentype = 387;
pub const T_BOOL_CAST: zendtokentype = 386;
pub const T_OBJECT_CAST: zendtokentype = 385;
pub const T_ARRAY_CAST: zendtokentype = 384;
pub const T_STRING_CAST: zendtokentype = 383;
pub const T_DOUBLE_CAST: zendtokentype = 382;
pub const T_INT_CAST: zendtokentype = 381;
pub const T_DEC: zendtokentype = 380;
pub const T_INC: zendtokentype = 379;
pub const T_SR: zendtokentype = 378;
pub const T_SL: zendtokentype = 377;
pub const T_SPACESHIP: zendtokentype = 376;
pub const T_IS_GREATER_OR_EQUAL: zendtokentype = 375;
pub const T_IS_SMALLER_OR_EQUAL: zendtokentype = 374;
pub const T_IS_NOT_IDENTICAL: zendtokentype = 373;
pub const T_IS_IDENTICAL: zendtokentype = 372;
pub const T_IS_NOT_EQUAL: zendtokentype = 371;
pub const T_IS_EQUAL: zendtokentype = 370;
pub const T_BOOLEAN_AND: zendtokentype = 369;
pub const T_BOOLEAN_OR: zendtokentype = 368;
pub const T_COALESCE_EQUAL: zendtokentype = 367;
pub const T_SR_EQUAL: zendtokentype = 366;
pub const T_SL_EQUAL: zendtokentype = 365;
pub const T_XOR_EQUAL: zendtokentype = 364;
pub const T_OR_EQUAL: zendtokentype = 363;
pub const T_AND_EQUAL: zendtokentype = 362;
pub const T_MOD_EQUAL: zendtokentype = 361;
pub const T_CONCAT_EQUAL: zendtokentype = 360;
pub const T_DIV_EQUAL: zendtokentype = 359;
pub const T_MUL_EQUAL: zendtokentype = 358;
pub const T_MINUS_EQUAL: zendtokentype = 357;
pub const T_PLUS_EQUAL: zendtokentype = 356;
pub const T_ATTRIBUTE: zendtokentype = 355;
pub const T_CALLABLE: zendtokentype = 345;
pub const T_ARRAY: zendtokentype = 344;
pub const T_LIST: zendtokentype = 343;
pub const T_NAMESPACE: zendtokentype = 342;
pub const T_IMPLEMENTS: zendtokentype = 341;
pub const T_EXTENDS: zendtokentype = 340;
pub const T_ENUM: zendtokentype = 339;
pub const T_INTERFACE: zendtokentype = 338;
pub const T_TRAIT: zendtokentype = 337;
pub const T_CLASS: zendtokentype = 336;
pub const T_HALT_COMPILER: zendtokentype = 335;
pub const T_EMPTY: zendtokentype = 334;
pub const T_ISSET: zendtokentype = 333;
pub const T_UNSET: zendtokentype = 332;
pub const T_VAR: zendtokentype = 331;
pub const T_READONLY: zendtokentype = 330;
pub const T_PUBLIC_SET: zendtokentype = 329;
pub const T_PROTECTED_SET: zendtokentype = 328;
pub const T_PRIVATE_SET: zendtokentype = 327;
pub const T_PUBLIC: zendtokentype = 326;
pub const T_PROTECTED: zendtokentype = 325;
pub const T_PRIVATE: zendtokentype = 324;
pub const T_FINAL: zendtokentype = 323;
pub const T_ABSTRACT: zendtokentype = 322;
pub const T_STATIC: zendtokentype = 321;
pub const T_GLOBAL: zendtokentype = 320;
pub const T_INSTEADOF: zendtokentype = 319;
pub const T_USE: zendtokentype = 318;
pub const T_THROW: zendtokentype = 317;
pub const T_FINALLY: zendtokentype = 316;
pub const T_CATCH: zendtokentype = 315;
pub const T_TRY: zendtokentype = 314;
pub const T_RETURN: zendtokentype = 313;
pub const T_CONST: zendtokentype = 312;
pub const T_FN: zendtokentype = 311;
pub const T_FUNCTION: zendtokentype = 310;
pub const T_GOTO: zendtokentype = 309;
pub const T_CONTINUE: zendtokentype = 308;
pub const T_BREAK: zendtokentype = 307;
pub const T_MATCH: zendtokentype = 306;
pub const T_DEFAULT: zendtokentype = 305;
pub const T_CASE: zendtokentype = 304;
pub const T_ENDSWITCH: zendtokentype = 303;
pub const T_SWITCH: zendtokentype = 302;
pub const T_AS: zendtokentype = 301;
pub const T_ENDDECLARE: zendtokentype = 300;
pub const T_DECLARE: zendtokentype = 299;
pub const T_ENDFOREACH: zendtokentype = 298;
pub const T_FOREACH: zendtokentype = 297;
pub const T_ENDFOR: zendtokentype = 296;
pub const T_FOR: zendtokentype = 295;
pub const T_ENDWHILE: zendtokentype = 294;
pub const T_WHILE: zendtokentype = 293;
pub const T_DO: zendtokentype = 292;
pub const T_ECHO: zendtokentype = 291;
pub const T_ENDIF: zendtokentype = 290;
pub const T_ELSE: zendtokentype = 289;
pub const T_ELSEIF: zendtokentype = 288;
pub const T_IF: zendtokentype = 287;
pub const T_EXIT: zendtokentype = 286;
pub const T_CLONE: zendtokentype = 285;
pub const T_NEW: zendtokentype = 284;
pub const T_INSTANCEOF: zendtokentype = 283;
pub const T_YIELD_FROM: zendtokentype = 282;
pub const T_YIELD: zendtokentype = 281;
pub const T_PRINT: zendtokentype = 280;
pub const T_LOGICAL_AND: zendtokentype = 279;
pub const T_LOGICAL_XOR: zendtokentype = 278;
pub const T_LOGICAL_OR: zendtokentype = 277;
pub const T_REQUIRE_ONCE: zendtokentype = 276;
pub const T_REQUIRE: zendtokentype = 275;
pub const T_EVAL: zendtokentype = 274;
pub const T_INCLUDE_ONCE: zendtokentype = 273;
pub const T_INCLUDE: zendtokentype = 272;
pub const T_NUM_STRING: zendtokentype = 271;
pub const T_STRING_VARNAME: zendtokentype = 270;
pub const T_CONSTANT_ENCAPSED_STRING: zendtokentype = 269;
pub const T_ENCAPSED_AND_WHITESPACE: zendtokentype = 268;
pub const T_INLINE_HTML: zendtokentype = 267;
pub const T_VARIABLE: zendtokentype = 266;
pub const T_NAME_QUALIFIED: zendtokentype = 265;
pub const T_NAME_RELATIVE: zendtokentype = 264;
pub const T_NAME_FULLY_QUALIFIED: zendtokentype = 263;
pub const T_STRING: zendtokentype = 262;
pub const T_DNUMBER: zendtokentype = 261;
pub const T_LNUMBER: zendtokentype = 260;
pub const T_NOELSE: zendtokentype = 259;
pub const PREC_ARROW_FUNCTION: zendtokentype = 258;
pub const ZENDUNDEF: zendtokentype = 257;
pub const ZENDerror: zendtokentype = 256;
pub const END: zendtokentype = 0;
pub const ZENDEMPTY: zendtokentype = -2;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_DOUBLE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11;
pub const IS_CALLABLE: ::core::ffi::c_int = 12;
pub const IS_STATIC: ::core::ffi::c_int = 15;
pub const IS_MIXED: ::core::ffi::c_int = 16;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const _IS_BOOL: ::core::ffi::c_int = 18;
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
pub const GC_CONSTANT_AST: ::core::ffi::c_int =
    IS_CONSTANT_AST | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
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
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_STATIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_EXPLICIT_ABSTRACT_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_READONLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_PUBLIC_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_INTERFACE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_READONLY_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_SELF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_PARENT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_EXCEPTION: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const ZEND_PARAM_REF: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_PARAM_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_NAME_FQ: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_NAME_RELATIVE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_CONST_EXPR_NEW_FETCH_TYPE_SHIFT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_TYPE_NULLABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const BP_VAR_R: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BP_VAR_IS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_EVAL: ::core::ffi::c_int = 1;
pub const ZEND_INCLUDE: ::core::ffi::c_int = 2;
pub const ZEND_INCLUDE_ONCE: ::core::ffi::c_int = 4;
pub const ZEND_REQUIRE: ::core::ffi::c_int = 8;
pub const ZEND_REQUIRE_ONCE: ::core::ffi::c_int = 16;
pub const ZEND_DIM_IS: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_BIND_REF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_PARENTHESIZED_ARROW_FUNC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_SYMBOL_FUNCTION: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_SYMBOL_CONST: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy_proxy(mut obj: *const zend_object) -> bool {
    return crate::zend_type_core::flags_any_set((*obj).extra_flags, IS_OBJ_LAZY_PROXY as uint32_t);
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_initialized(mut obj: *const zend_object) -> bool {
    return crate::zend_type_core::flags_are_clear((*obj).extra_flags, IS_OBJ_LAZY_UNINITIALIZED as uint32_t);
}
pub const ZEND_AST_SPECIAL_SHIFT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const ZEND_AST_IS_LIST_SHIFT: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ZEND_AST_NUM_CHILDREN_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_ast_create_ex_2(
    mut kind: zend_ast_kind,
    mut attr: zend_ast_attr,
    mut child1: *mut zend_ast,
    mut child2: *mut zend_ast,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast = zend_ast_create_2(kind, child1, child2);
    (*ast).attr = attr;
    return ast;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_size(mut children: uint32_t) -> size_t {
    return (8 as size_t).wrapping_add(
        (::core::mem::size_of::<*mut zend_ast>() as size_t).wrapping_mul(children as size_t),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_ast_is_special(mut ast: *const zend_ast) -> bool {
    return (*ast).kind as ::core::ffi::c_int >> ZEND_AST_SPECIAL_SHIFT & 1 as ::core::ffi::c_int
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_is_decl(mut ast: *const zend_ast) -> bool {
    return crate::zend_type_core::value_is_nonzero(zend_ast_is_special(ast) as ::core::ffi::c_int)
        && (*ast).kind as ::core::ffi::c_int >= ZEND_AST_FUNC_DECL as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_is_list(mut ast: *const zend_ast) -> bool {
    return (*ast).kind as ::core::ffi::c_int >> ZEND_AST_IS_LIST_SHIFT & 1 as ::core::ffi::c_int
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_list(mut ast: *mut zend_ast) -> *mut zend_ast_list {
    return ast as *mut zend_ast_list;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_zval(mut ast: *mut zend_ast) -> *mut zval {
    return &raw mut (*(ast as *mut zend_ast_zval)).val;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_str(mut ast: *mut zend_ast) -> *mut zend_string {
    let mut zv: *const zval = zend_ast_get_zval(ast);
    return (*zv).value.str_0 as *mut zend_string;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_op_array(mut ast: *mut zend_ast) -> *mut zend_ast_op_array {
    return ast as *mut zend_ast_op_array;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_constant_name(mut ast: *mut zend_ast) -> *mut zend_string {
    return (*(ast as *mut zend_ast_zval)).val.value.str_0 as *mut zend_string;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_num_children(mut ast: *const zend_ast) -> uint32_t {
    return ((*ast).kind as ::core::ffi::c_int >> ZEND_AST_NUM_CHILDREN_SHIFT) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_lineno(mut ast: *mut zend_ast) -> uint32_t {
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int {
        let mut zv: *const zval = zend_ast_get_zval(ast);
        return (*zv).u2.lineno;
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_CONSTANT as ::core::ffi::c_int {
        let mut zv_0: *const zval = &raw const (*(ast as *const zend_ast_zval)).val;
        return (*zv_0).u2.lineno;
    } else {
        return (*ast).lineno;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_ast_create_binary_op(
    mut opcode: uint32_t,
    mut op0: *mut zend_ast,
    mut op1: *mut zend_ast,
) -> *mut zend_ast {
    return zend_ast_create_ex_2(
        ZEND_AST_BINARY_OP as ::core::ffi::c_int as zend_ast_kind,
        opcode as zend_ast_attr,
        op0,
        op1,
    );
}
pub const ZEND_ADD: ::core::ffi::c_int = 1;
pub const ZEND_SUB: ::core::ffi::c_int = 2;
pub const ZEND_MUL: ::core::ffi::c_int = 3;
pub const ZEND_DIV: ::core::ffi::c_int = 4;
pub const ZEND_MOD: ::core::ffi::c_int = 5;
pub const ZEND_SL: ::core::ffi::c_int = 6;
pub const ZEND_SR: ::core::ffi::c_int = 7;
pub const ZEND_CONCAT: ::core::ffi::c_int = 8;
pub const ZEND_BW_OR: ::core::ffi::c_int = 9;
pub const ZEND_BW_AND: ::core::ffi::c_int = 10;
pub const ZEND_BW_XOR: ::core::ffi::c_int = 11;
pub const ZEND_POW: ::core::ffi::c_int = 12;
pub const ZEND_BW_NOT: ::core::ffi::c_int = 13;
pub const ZEND_BOOL_NOT: ::core::ffi::c_int = 14;
pub const ZEND_BOOL_XOR: ::core::ffi::c_int = 15;
pub const ZEND_IS_IDENTICAL: ::core::ffi::c_int = 16;
pub const ZEND_IS_NOT_IDENTICAL: ::core::ffi::c_int = 17;
pub const ZEND_IS_EQUAL: ::core::ffi::c_int = 18;
pub const ZEND_IS_NOT_EQUAL: ::core::ffi::c_int = 19;
pub const ZEND_IS_SMALLER: ::core::ffi::c_int = 20;
pub const ZEND_IS_SMALLER_OR_EQUAL: ::core::ffi::c_int = 21;
pub const ZEND_SPACESHIP: ::core::ffi::c_int = 170;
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
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
#[no_mangle]
pub static mut zend_ast_process: zend_ast_process_t = None;
#[inline]
unsafe extern "C" fn zend_ast_alloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    return zend_arena_alloc(&raw mut compiler_globals.ast_arena, size);
}
#[inline]
unsafe extern "C" fn zend_ast_realloc(
    mut old: *const ::core::ffi::c_void,
    mut old_size: size_t,
    mut new_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut new: *mut ::core::ffi::c_void = zend_ast_alloc(new_size);
    memcpy(new, old, old_size);
    return new;
}
#[inline]
unsafe extern "C" fn zend_ast_list_size(mut children: uint32_t) -> size_t {
    return (::core::mem::size_of::<zend_ast_list>() as size_t)
        .wrapping_sub(::core::mem::size_of::<*mut zend_ast>() as size_t)
        .wrapping_add(
            (::core::mem::size_of::<*mut zend_ast>() as size_t).wrapping_mul(children as size_t),
        );
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_znode(mut node: *const znode) -> *mut zend_ast {
    let mut ast: *mut zend_ast_znode = ::core::ptr::null_mut::<zend_ast_znode>();
    ast = zend_ast_alloc(::core::mem::size_of::<zend_ast_znode>() as size_t) as *mut zend_ast_znode;
    (*ast).kind = ZEND_AST_ZNODE as ::core::ffi::c_int as zend_ast_kind;
    (*ast).attr = 0 as zend_ast_attr;
    (*ast).lineno = compiler_globals.zend_lineno as uint32_t;
    (*ast).node = *node;
    return ast as *mut zend_ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_fcc() -> *mut zend_ast {
    let mut ast: *mut zend_ast_fcc = ::core::ptr::null_mut::<zend_ast_fcc>();
    ast = zend_ast_alloc(::core::mem::size_of::<zend_ast_fcc>() as size_t) as *mut zend_ast_fcc;
    (*ast).kind = ZEND_AST_CALLABLE_CONVERT as ::core::ffi::c_int as zend_ast_kind;
    (*ast).attr = 0 as zend_ast_attr;
    (*ast).lineno = compiler_globals.zend_lineno as uint32_t;
    (*ast).fptr__ptr = ::core::ptr::null_mut::<zend_function>();
    return ast as *mut zend_ast;
}
#[inline(always)]
unsafe extern "C" fn zend_ast_create_zval_int(
    mut zv: *const zval,
    mut attr: uint32_t,
    mut lineno: uint32_t,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast_zval = ::core::ptr::null_mut::<zend_ast_zval>();
    ast = zend_ast_alloc(::core::mem::size_of::<zend_ast_zval>() as size_t) as *mut zend_ast_zval;
    (*ast).kind = ZEND_AST_ZVAL as ::core::ffi::c_int as zend_ast_kind;
    (*ast).attr = attr as zend_ast_attr;
    let mut _z1: *mut zval = &raw mut (*ast).val;
    let mut _z2: *const zval = zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    (*ast).val.u2.lineno = lineno;
    return ast as *mut zend_ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_zval_with_lineno(
    mut zv: *const zval,
    mut lineno: uint32_t,
) -> *mut zend_ast {
    return zend_ast_create_zval_int(zv, 0 as uint32_t, lineno);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_zval_ex(
    mut zv: *const zval,
    mut attr: zend_ast_attr,
) -> *mut zend_ast {
    return zend_ast_create_zval_int(
        zv,
        attr as uint32_t,
        compiler_globals.zend_lineno as uint32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_zval(mut zv: *const zval) -> *mut zend_ast {
    return zend_ast_create_zval_int(zv, 0 as uint32_t, compiler_globals.zend_lineno as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_zval_from_str(mut str: *mut zend_string) -> *mut zend_ast {
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut zv;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    return zend_ast_create_zval_int(
        &raw mut zv,
        0 as uint32_t,
        compiler_globals.zend_lineno as uint32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_zval_from_long(mut lval: zend_long) -> *mut zend_ast {
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut zv;
    (*__z).value.lval = lval;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return zend_ast_create_zval_int(
        &raw mut zv,
        0 as uint32_t,
        compiler_globals.zend_lineno as uint32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_constant(
    mut name: *mut zend_string,
    mut attr: zend_ast_attr,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast_zval = ::core::ptr::null_mut::<zend_ast_zval>();
    ast = zend_ast_alloc(::core::mem::size_of::<zend_ast_zval>() as size_t) as *mut zend_ast_zval;
    (*ast).kind = ZEND_AST_CONSTANT as ::core::ffi::c_int as zend_ast_kind;
    (*ast).attr = attr;
    let mut __z: *mut zval = &raw mut (*ast).val;
    let mut __s: *mut zend_string = name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    (*ast).val.u2.lineno = compiler_globals.zend_lineno as uint32_t;
    return ast as *mut zend_ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_op_array(
    mut op_array: *mut zend_op_array,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast_op_array = ::core::ptr::null_mut::<zend_ast_op_array>();
    ast = zend_ast_alloc(::core::mem::size_of::<zend_ast_op_array>() as size_t)
        as *mut zend_ast_op_array;
    (*ast).kind = ZEND_AST_OP_ARRAY as ::core::ffi::c_int as zend_ast_kind;
    (*ast).attr = 0 as zend_ast_attr;
    (*ast).lineno = compiler_globals.zend_lineno as uint32_t;
    (*ast).op_array = op_array as *mut zend_op_array;
    return ast as *mut zend_ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_class_const_or_name(
    mut class_name: *mut zend_ast,
    mut name: *mut zend_ast,
) -> *mut zend_ast {
    let mut name_str: *mut zend_string = zend_ast_get_str(name) as *mut zend_string;
    if (*name_str).len
        == (**zend_known_strings.offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize)).len
        && zend_binary_strcasecmp(
            &raw mut (*name_str).val as *mut ::core::ffi::c_char,
            (*name_str).len,
            &raw mut (**zend_known_strings.offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
            (**zend_known_strings.offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize)).len,
        ) == 0
    {
        zend_string_release(name_str as *mut zend_string);
        return zend_ast_create_1(
            ZEND_AST_CLASS_NAME as ::core::ffi::c_int as zend_ast_kind,
            class_name,
        );
    } else {
        return zend_ast_create_2(
            ZEND_AST_CLASS_CONST as ::core::ffi::c_int as zend_ast_kind,
            class_name,
            name,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_decl(
    mut kind: zend_ast_kind,
    mut flags: uint32_t,
    mut start_lineno: uint32_t,
    mut doc_comment: *mut zend_string,
    mut name: *mut zend_string,
    mut child0: *mut zend_ast,
    mut child1: *mut zend_ast,
    mut child2: *mut zend_ast,
    mut child3: *mut zend_ast,
    mut child4: *mut zend_ast,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast_decl = ::core::ptr::null_mut::<zend_ast_decl>();
    ast = zend_ast_alloc(::core::mem::size_of::<zend_ast_decl>() as size_t) as *mut zend_ast_decl;
    (*ast).kind = kind;
    (*ast).attr = 0 as zend_ast_attr;
    (*ast).start_lineno = start_lineno;
    (*ast).end_lineno = compiler_globals.zend_lineno as uint32_t;
    (*ast).flags = flags;
    (*ast).doc_comment = doc_comment as *mut zend_string;
    (*ast).name = name as *mut zend_string;
    (*ast).child[0 as ::core::ffi::c_int as usize] = child0;
    (*ast).child[1 as ::core::ffi::c_int as usize] = child1;
    (*ast).child[2 as ::core::ffi::c_int as usize] = child2;
    (*ast).child[3 as ::core::ffi::c_int as usize] = child3;
    (*ast).child[4 as ::core::ffi::c_int as usize] = child4;
    return ast as *mut zend_ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_0(mut kind: zend_ast_kind) -> *mut zend_ast {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    ast = zend_ast_alloc(zend_ast_size(0 as uint32_t)) as *mut zend_ast;
    (*ast).kind = kind;
    (*ast).attr = 0 as zend_ast_attr;
    (*ast).lineno = compiler_globals.zend_lineno as uint32_t;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_1(
    mut kind: zend_ast_kind,
    mut child: *mut zend_ast,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut lineno: uint32_t = 0;
    ast = zend_ast_alloc(zend_ast_size(1 as uint32_t)) as *mut zend_ast;
    (*ast).kind = kind;
    (*ast).attr = 0 as zend_ast_attr;
    let ref mut fresh2 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(0 as ::core::ffi::c_int as isize);
    *fresh2 = child;
    if crate::zend_type_core::ptr_is_present(child.is_null()) {
        lineno = zend_ast_get_lineno(child);
    } else {
        lineno = compiler_globals.zend_lineno as uint32_t;
    }
    (*ast).lineno = lineno;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_2(
    mut kind: zend_ast_kind,
    mut child1: *mut zend_ast,
    mut child2: *mut zend_ast,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut lineno: uint32_t = 0;
    ast = zend_ast_alloc(zend_ast_size(2 as uint32_t)) as *mut zend_ast;
    (*ast).kind = kind;
    (*ast).attr = 0 as zend_ast_attr;
    let ref mut fresh0 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(0 as ::core::ffi::c_int as isize);
    *fresh0 = child1;
    let ref mut fresh1 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(1 as ::core::ffi::c_int as isize);
    *fresh1 = child2;
    if crate::zend_type_core::ptr_is_present(child1.is_null()) {
        lineno = zend_ast_get_lineno(child1);
    } else if crate::zend_type_core::ptr_is_present(child2.is_null()) {
        lineno = zend_ast_get_lineno(child2);
    } else {
        lineno = compiler_globals.zend_lineno as uint32_t;
    }
    (*ast).lineno = lineno;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_3(
    mut kind: zend_ast_kind,
    mut child1: *mut zend_ast,
    mut child2: *mut zend_ast,
    mut child3: *mut zend_ast,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut lineno: uint32_t = 0;
    ast = zend_ast_alloc(zend_ast_size(3 as uint32_t)) as *mut zend_ast;
    (*ast).kind = kind;
    (*ast).attr = 0 as zend_ast_attr;
    let ref mut fresh3 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(0 as ::core::ffi::c_int as isize);
    *fresh3 = child1;
    let ref mut fresh4 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(1 as ::core::ffi::c_int as isize);
    *fresh4 = child2;
    let ref mut fresh5 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(2 as ::core::ffi::c_int as isize);
    *fresh5 = child3;
    if crate::zend_type_core::ptr_is_present(child1.is_null()) {
        lineno = zend_ast_get_lineno(child1);
    } else if crate::zend_type_core::ptr_is_present(child2.is_null()) {
        lineno = zend_ast_get_lineno(child2);
    } else if crate::zend_type_core::ptr_is_present(child3.is_null()) {
        lineno = zend_ast_get_lineno(child3);
    } else {
        lineno = compiler_globals.zend_lineno as uint32_t;
    }
    (*ast).lineno = lineno;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_4(
    mut kind: zend_ast_kind,
    mut child1: *mut zend_ast,
    mut child2: *mut zend_ast,
    mut child3: *mut zend_ast,
    mut child4: *mut zend_ast,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut lineno: uint32_t = 0;
    ast = zend_ast_alloc(zend_ast_size(4 as uint32_t)) as *mut zend_ast;
    (*ast).kind = kind;
    (*ast).attr = 0 as zend_ast_attr;
    let ref mut fresh6 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(0 as ::core::ffi::c_int as isize);
    *fresh6 = child1;
    let ref mut fresh7 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(1 as ::core::ffi::c_int as isize);
    *fresh7 = child2;
    let ref mut fresh8 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(2 as ::core::ffi::c_int as isize);
    *fresh8 = child3;
    let ref mut fresh9 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(3 as ::core::ffi::c_int as isize);
    *fresh9 = child4;
    if crate::zend_type_core::ptr_is_present(child1.is_null()) {
        lineno = zend_ast_get_lineno(child1);
    } else if crate::zend_type_core::ptr_is_present(child2.is_null()) {
        lineno = zend_ast_get_lineno(child2);
    } else if crate::zend_type_core::ptr_is_present(child3.is_null()) {
        lineno = zend_ast_get_lineno(child3);
    } else if crate::zend_type_core::ptr_is_present(child4.is_null()) {
        lineno = zend_ast_get_lineno(child4);
    } else {
        lineno = compiler_globals.zend_lineno as uint32_t;
    }
    (*ast).lineno = lineno;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_5(
    mut kind: zend_ast_kind,
    mut child1: *mut zend_ast,
    mut child2: *mut zend_ast,
    mut child3: *mut zend_ast,
    mut child4: *mut zend_ast,
    mut child5: *mut zend_ast,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut lineno: uint32_t = 0;
    ast = zend_ast_alloc(zend_ast_size(5 as uint32_t)) as *mut zend_ast;
    (*ast).kind = kind;
    (*ast).attr = 0 as zend_ast_attr;
    let ref mut fresh10 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(0 as ::core::ffi::c_int as isize);
    *fresh10 = child1;
    let ref mut fresh11 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(1 as ::core::ffi::c_int as isize);
    *fresh11 = child2;
    let ref mut fresh12 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(2 as ::core::ffi::c_int as isize);
    *fresh12 = child3;
    let ref mut fresh13 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(3 as ::core::ffi::c_int as isize);
    *fresh13 = child4;
    let ref mut fresh14 =
        *(&raw mut (*ast).child as *mut *mut zend_ast).offset(4 as ::core::ffi::c_int as isize);
    *fresh14 = child5;
    if crate::zend_type_core::ptr_is_present(child1.is_null()) {
        lineno = zend_ast_get_lineno(child1);
    } else if crate::zend_type_core::ptr_is_present(child2.is_null()) {
        lineno = zend_ast_get_lineno(child2);
    } else if crate::zend_type_core::ptr_is_present(child3.is_null()) {
        lineno = zend_ast_get_lineno(child3);
    } else if crate::zend_type_core::ptr_is_present(child4.is_null()) {
        lineno = zend_ast_get_lineno(child4);
    } else if crate::zend_type_core::ptr_is_present(child5.is_null()) {
        lineno = zend_ast_get_lineno(child5);
    } else {
        lineno = compiler_globals.zend_lineno as uint32_t;
    }
    (*ast).lineno = lineno;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_va(
    mut kind: zend_ast_kind,
    mut attr: zend_ast_attr,
    mut va: *mut ::core::ffi::VaList<'_>,
) -> *mut zend_ast {
    let mut lineno: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut children: uint32_t =
        (kind as ::core::ffi::c_int >> ZEND_AST_NUM_CHILDREN_SHIFT) as uint32_t;
    let mut ast: *mut zend_ast = zend_ast_alloc(zend_ast_size(children)) as *mut zend_ast;
    (*ast).kind = kind;
    (*ast).attr = attr;
    let mut i: uint32_t = 0 as uint32_t;
    while i < children {
        let ref mut fresh15 = *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize);
        *fresh15 = (*va).next_arg::<*mut zend_ast>();
        if lineno == -(1 as ::core::ffi::c_int) as uint32_t
            && !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize)).is_null()
        {
            lineno = zend_ast_get_lineno(
                *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize),
            );
        }
        i = i.wrapping_add(1);
    }
    if lineno == -(1 as ::core::ffi::c_int) as uint32_t {
        lineno = compiler_globals.zend_lineno as uint32_t;
    }
    (*ast).lineno = lineno;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_n(
    mut kind: ::core::ffi::c_uint,
    mut args: ...
) -> *mut zend_ast {
    let mut va: ::core::ffi::VaList<'_>;
    va = args.clone();
    let mut ast: *mut zend_ast =
        zend_ast_create_va(kind as zend_ast_kind, 0 as zend_ast_attr, &raw mut va);
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_ex_n(
    mut kind: zend_ast_kind,
    mut attr: ::core::ffi::c_uint,
    mut args: ...
) -> *mut zend_ast {
    let mut va: ::core::ffi::VaList<'_>;
    va = args.clone();
    let mut ast: *mut zend_ast = zend_ast_create_va(kind, attr as zend_ast_attr, &raw mut va);
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_list_0(mut kind: zend_ast_kind) -> *mut zend_ast {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut list: *mut zend_ast_list = ::core::ptr::null_mut::<zend_ast_list>();
    ast = zend_ast_alloc(zend_ast_list_size(4 as uint32_t)) as *mut zend_ast;
    list = ast as *mut zend_ast_list;
    (*list).kind = kind;
    (*list).attr = 0 as zend_ast_attr;
    (*list).lineno = compiler_globals.zend_lineno as uint32_t;
    (*list).children = 0 as uint32_t;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_list_1(
    mut kind: zend_ast_kind,
    mut child: *mut zend_ast,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut list: *mut zend_ast_list = ::core::ptr::null_mut::<zend_ast_list>();
    let mut lineno: uint32_t = 0;
    ast = zend_ast_alloc(zend_ast_list_size(4 as uint32_t)) as *mut zend_ast;
    list = ast as *mut zend_ast_list;
    (*list).kind = kind;
    (*list).attr = 0 as zend_ast_attr;
    (*list).children = 1 as uint32_t;
    let ref mut fresh16 =
        *(&raw mut (*list).child as *mut *mut zend_ast).offset(0 as ::core::ffi::c_int as isize);
    *fresh16 = child;
    if crate::zend_type_core::ptr_is_present(child.is_null()) {
        lineno = zend_ast_get_lineno(child);
        if lineno > compiler_globals.zend_lineno as uint32_t {
            lineno = compiler_globals.zend_lineno as uint32_t;
        }
    } else {
        lineno = compiler_globals.zend_lineno as uint32_t;
    }
    (*list).lineno = lineno;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_list_2(
    mut kind: zend_ast_kind,
    mut child1: *mut zend_ast,
    mut child2: *mut zend_ast,
) -> *mut zend_ast {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut list: *mut zend_ast_list = ::core::ptr::null_mut::<zend_ast_list>();
    let mut lineno: uint32_t = 0;
    ast = zend_ast_alloc(zend_ast_list_size(4 as uint32_t)) as *mut zend_ast;
    list = ast as *mut zend_ast_list;
    (*list).kind = kind;
    (*list).attr = 0 as zend_ast_attr;
    (*list).children = 2 as uint32_t;
    let ref mut fresh17 =
        *(&raw mut (*list).child as *mut *mut zend_ast).offset(0 as ::core::ffi::c_int as isize);
    *fresh17 = child1;
    let ref mut fresh18 =
        *(&raw mut (*list).child as *mut *mut zend_ast).offset(1 as ::core::ffi::c_int as isize);
    *fresh18 = child2;
    if crate::zend_type_core::ptr_is_present(child1.is_null()) {
        lineno = zend_ast_get_lineno(child1);
        if lineno > compiler_globals.zend_lineno as uint32_t {
            lineno = compiler_globals.zend_lineno as uint32_t;
        }
    } else if crate::zend_type_core::ptr_is_present(child2.is_null()) {
        lineno = zend_ast_get_lineno(child2);
        if lineno > compiler_globals.zend_lineno as uint32_t {
            lineno = compiler_globals.zend_lineno as uint32_t;
        }
    } else {
        (*list).children = 0 as uint32_t;
        lineno = compiler_globals.zend_lineno as uint32_t;
    }
    (*list).lineno = lineno;
    return ast;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_create_concat_op(
    mut op0: *mut zend_ast,
    mut op1: *mut zend_ast,
) -> *mut zend_ast {
    if (*op0).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int
        && (*op1).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int
    {
        let mut zv0: *mut zval = zend_ast_get_zval(op0) as *mut zval;
        let mut zv1: *mut zval = zend_ast_get_zval(op1) as *mut zval;
        if !zend_binary_op_produces_error(ZEND_CONCAT as uint32_t, zv0, zv1)
            && concat_function(zv0 as *mut zval, zv0 as *mut zval, zv1 as *mut zval)
                as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
        {
            zval_ptr_dtor_nogc(zv1 as *mut zval);
            return zend_ast_create_zval(zv0);
        }
    }
    return zend_ast_create_binary_op(ZEND_CONCAT as uint32_t, op0, op1);
}
#[inline]
unsafe extern "C" fn is_power_of_two(mut n: uint32_t) -> bool {
    return crate::zend_type_core::value_is_nonzero(n) && n == n & (!n).wrapping_add(1 as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_list_add(
    mut ast: *mut zend_ast,
    mut op: *mut zend_ast,
) -> *mut zend_ast {
    let mut list: *mut zend_ast_list = zend_ast_get_list(ast);
    if (*list).children >= 4 as uint32_t
        && crate::zend_type_core::value_is_nonzero(is_power_of_two((*list).children) as ::core::ffi::c_int)
    {
        list = zend_ast_realloc(
            list as *const ::core::ffi::c_void,
            zend_ast_list_size((*list).children),
            zend_ast_list_size((*list).children.wrapping_mul(2 as uint32_t)),
        ) as *mut zend_ast_list;
    }
    let fresh19 = (*list).children;
    (*list).children = (*list).children.wrapping_add(1);
    let ref mut fresh20 = *(&raw mut (*list).child as *mut *mut zend_ast).offset(fresh19 as isize);
    *fresh20 = op;
    return list as *mut zend_ast;
}
unsafe extern "C" fn zend_ast_add_array_element(
    mut result: *const zval,
    mut offset: *mut zval,
    mut expr: *mut zval,
) -> zend_result {
    if zval_get_type(offset) as ::core::ffi::c_int == IS_UNDEF {
        if zend_hash_next_index_insert((*result).value.arr as *mut HashTable, expr as *mut zval)
            .is_null()
        {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot add element to the array as the next element is already occupied\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
        return SUCCESS;
    }
    if array_set_zval_key((*result).value.arr as *mut HashTable, offset, expr) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    zval_ptr_dtor_nogc(offset as *mut zval);
    zval_ptr_dtor_nogc(expr as *mut zval);
    return SUCCESS;
}
unsafe extern "C" fn zend_ast_add_unpacked_element(
    mut result: *const zval,
    mut expr: *const zval,
) -> zend_result {
    if (zval_get_type(expr) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ht: *const HashTable = (*expr).value.arr;
        let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = ht;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while crate::zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = __key;
                val = _z;
                if crate::zend_type_core::ptr_is_present(key.is_null()) {
                    zend_hash_update(
                        (*result).value.arr as *mut HashTable,
                        key as *mut zend_string,
                        val as *mut zval,
                    );
                } else if zend_hash_next_index_insert(
                    (*result).value.arr as *mut HashTable,
                    val as *mut zval,
                )
                .is_null()
                {
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"Cannot add element to the array as the next element is already occupied\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return FAILURE;
                }
                let mut _pz: *mut zval = val;
                if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz as *mut zval);
                }
            }
            _count = _count.wrapping_sub(1);
        }
        return SUCCESS;
    }
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Only arrays can be unpacked in constant expression\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return FAILURE;
}
unsafe extern "C" fn zend_ast_fetch_class(
    mut ast: *mut zend_ast,
    mut scope: *mut zend_class_entry,
) -> *mut zend_class_entry {
    return zend_fetch_class_with_scope(
        zend_ast_get_str(ast) as *mut zend_string,
        ((*ast).attr as ::core::ffi::c_int >> ZEND_CONST_EXPR_NEW_FETCH_TYPE_SHIFT
            | ZEND_FETCH_CLASS_EXCEPTION) as uint32_t,
        scope,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_evaluate_ex(
    mut result: *mut zval,
    mut ast: *mut zend_ast,
    mut scope: *mut zend_class_entry,
    mut short_circuited_ptr: *mut bool,
    mut ctx: *mut zend_ast_evaluate_ctx,
) -> zend_result {
    let mut previous_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut previous_lineno: zend_long = 0;
    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
        previous_filename = executor_globals.filename_override;
        previous_lineno = executor_globals.lineno_override;
        executor_globals.filename_override = (*scope).info.user.filename;
        executor_globals.lineno_override = zend_ast_get_lineno(ast) as zend_long;
    }
    let mut r: zend_result = zend_ast_evaluate_inner(result, ast, scope, short_circuited_ptr, ctx);
    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
        executor_globals.filename_override = previous_filename;
        executor_globals.lineno_override = previous_lineno;
    }
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_evaluate_inner(
    mut result: *mut zval,
    mut ast: *mut zend_ast,
    mut scope: *mut zend_class_entry,
    mut short_circuited_ptr: *mut bool,
    mut ctx: *mut zend_ast_evaluate_ctx,
) -> zend_result {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut op1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut op2: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: zend_result = SUCCESS;
    let mut short_circuited: bool = false;
    *short_circuited_ptr = false_0 != 0;
    let mut current_block_541: u64;
    match (*ast).kind as ::core::ffi::c_int {
        521 => {
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else if (zend_ast_evaluate_ex(
                &raw mut op2,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zval_ptr_dtor_nogc(&raw mut op1);
                ret = FAILURE;
            } else {
                let mut op: binary_op_type = get_binary_op((*ast).attr as ::core::ffi::c_int);
                op.expect("non-null function pointer")(result, &raw mut op1, &raw mut op2);
                zval_ptr_dtor_nogc(&raw mut op1);
                zval_ptr_dtor_nogc(&raw mut op2);
                ret = (if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    FAILURE as ::core::ffi::c_int
                } else {
                    SUCCESS as ::core::ffi::c_int
                }) as zend_result;
            }
        }
        522 | 523 => {
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else if (zend_ast_evaluate_ex(
                &raw mut op2,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zval_ptr_dtor_nogc(&raw mut op1);
                ret = FAILURE;
            } else {
                let mut op_0: binary_op_type = if (*ast).kind as ::core::ffi::c_int
                    == ZEND_AST_GREATER as ::core::ffi::c_int
                {
                    Some(
                        is_smaller_function
                            as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
                    )
                } else {
                    Some(
                        is_smaller_or_equal_function
                            as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
                    )
                };
                op_0.expect("non-null function pointer")(result, &raw mut op2, &raw mut op1);
                zval_ptr_dtor_nogc(&raw mut op1);
                zval_ptr_dtor_nogc(&raw mut op2);
                ret = (if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    FAILURE as ::core::ffi::c_int
                } else {
                    SUCCESS as ::core::ffi::c_int
                }) as zend_result;
            }
        }
        269 => {
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else {
                let mut op_1: unary_op_type = get_unary_op((*ast).attr as ::core::ffi::c_int);
                ret = op_1.expect("non-null function pointer")(result, &raw mut op1);
                zval_ptr_dtor_nogc(&raw mut op1);
            }
        }
        64 => {
            let mut zv: *mut zval = zend_ast_get_zval(ast) as *mut zval;
            let mut _z1: *mut zval = result;
            let mut _z2: *const zval = zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        }
        65 => {
            let mut name: *mut zend_string = zend_ast_get_constant_name(ast) as *mut zend_string;
            let mut zv_0: *mut zval = zend_get_constant_ex(name, scope, (*ast).attr as uint32_t);
            if crate::zend_type_core::ptr_is_absent(zv_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
                return FAILURE;
            }
            let mut _z1_0: *mut zval = result;
            let mut _z2_0: *const zval = zv_0;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                if (zval_gc_flags((*_gc_0).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                    == 0
                    || zval_gc_type((*_gc_0).gc.u.type_info) as ::core::ffi::c_int
                        == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                } else {
                    zval_copy_ctor_func(_z1_0 as *mut zval);
                }
            }
        }
        2 => {
            if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                let mut __z: *mut zval = result;
                let mut __s: *mut zend_string = (*scope).name;
                (*__z).value.str_0 = __s as *mut zend_string;
                if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s).gc);
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                }
            } else {
                let mut __z_0: *mut zval = result;
                let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            }
        }
        275 => {
            if crate::zend_type_core::ptr_is_absent(scope.is_null()) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Cannot use \"self\" when no class scope is active\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAILURE;
            }
            if (*ast).attr as ::core::ffi::c_int == ZEND_FETCH_CLASS_SELF {
                let mut __z_1: *mut zval = result;
                let mut __s_1: *mut zend_string = (*scope).name;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s_1).gc);
                    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                }
            } else if (*ast).attr as ::core::ffi::c_int == ZEND_FETCH_CLASS_PARENT {
                if crate::zend_type_core::ptr_is_absent((*scope).c2rust_unnamed.parent.is_null()) {
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"Cannot use \"parent\" when current class scope has no parent\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return FAILURE;
                }
                let mut __z_2: *mut zval = result;
                let mut __s_2: *mut zend_string = (*(*scope).c2rust_unnamed.parent).name;
                (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s_2).gc);
                    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                }
            }
        }
        524 => {
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else {
                if zend_is_true(&raw mut op1) {
                    if (zend_ast_evaluate_ex(
                        &raw mut op2,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        scope,
                        &raw mut short_circuited,
                        ctx,
                    ) as ::core::ffi::c_int
                        != SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        zval_ptr_dtor_nogc(&raw mut op1);
                        ret = FAILURE;
                        current_block_541 = 2753962211632912778;
                    } else {
                        (*result).u1.type_info =
                            (if crate::zend_type_core::value_is_nonzero(zend_is_true(&raw mut op2) as ::core::ffi::c_int) {
                                IS_TRUE
                            } else {
                                IS_FALSE
                            }) as uint32_t;
                        zval_ptr_dtor_nogc(&raw mut op2);
                        current_block_541 = 2956972668325154207;
                    }
                } else {
                    (*result).u1.type_info = IS_FALSE as uint32_t;
                    current_block_541 = 2956972668325154207;
                }
                match current_block_541 {
                    2753962211632912778 => {}
                    _ => {
                        zval_ptr_dtor_nogc(&raw mut op1);
                    }
                }
            }
        }
        261 => {
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else if (*ast).attr as ::core::ffi::c_int
                == zval_get_type(&raw mut op1) as ::core::ffi::c_int
            {
                let mut _z1_1: *mut zval = result;
                let mut _z2_1: *const zval = &raw mut op1;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
            } else {
                match (*ast).attr as ::core::ffi::c_int {
                    _IS_BOOL => {
                        (*result).u1.type_info =
                            (if crate::zend_type_core::value_is_nonzero(zend_is_true(&raw mut op1) as ::core::ffi::c_int) {
                                IS_TRUE
                            } else {
                                IS_FALSE
                            }) as uint32_t;
                    }
                    IS_LONG => {
                        let mut __z_3: *mut zval = result;
                        (*__z_3).value.lval =
                            zval_get_long_func(&raw mut op1, 0 as ::core::ffi::c_int != 0);
                        (*__z_3).u1.type_info = IS_LONG as uint32_t;
                    }
                    IS_DOUBLE => {
                        let mut __z_4: *mut zval = result;
                        (*__z_4).value.dval = zval_get_double_func(&raw mut op1);
                        (*__z_4).u1.type_info = IS_DOUBLE as uint32_t;
                    }
                    IS_STRING => {
                        let mut __z_5: *mut zval = result;
                        let mut __s_3: *mut zend_string = zval_get_string_func(&raw mut op1);
                        (*__z_5).value.str_0 = __s_3 as *mut zend_string;
                        (*__z_5).u1.type_info = (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_3).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                    }
                    IS_ARRAY => {
                        zend_cast_zval_to_array(result, &raw mut op1, IS_VAR as uint8_t);
                    }
                    IS_OBJECT => {
                        zend_cast_zval_to_object(result, &raw mut op1, IS_VAR as uint8_t);
                    }
                    _ => {
                        unreachable!();
                    }
                }
                zval_ptr_dtor_nogc(&raw mut op1);
                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    ret = FAILURE;
                }
            }
        }
        525 => {
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else {
                if zend_is_true(&raw mut op1) {
                    (*result).u1.type_info = IS_TRUE as uint32_t;
                    current_block_541 = 10091327613172628239;
                } else if (zend_ast_evaluate_ex(
                    &raw mut op2,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    scope,
                    &raw mut short_circuited,
                    ctx,
                ) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zval_ptr_dtor_nogc(&raw mut op1);
                    ret = FAILURE;
                    current_block_541 = 2753962211632912778;
                } else {
                    (*result).u1.type_info =
                        (if crate::zend_type_core::value_is_nonzero(zend_is_true(&raw mut op2) as ::core::ffi::c_int) {
                            IS_TRUE
                        } else {
                            IS_FALSE
                        }) as uint32_t;
                    zval_ptr_dtor_nogc(&raw mut op2);
                    current_block_541 = 10091327613172628239;
                }
                match current_block_541 {
                    2753962211632912778 => {}
                    _ => {
                        zval_ptr_dtor_nogc(&raw mut op1);
                    }
                }
            }
        }
        771 => {
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else if zend_is_true(&raw mut op1) {
                if (*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    *result = op1;
                } else if (zend_ast_evaluate_ex(
                    result,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    scope,
                    &raw mut short_circuited,
                    ctx,
                ) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zval_ptr_dtor_nogc(&raw mut op1);
                    ret = FAILURE;
                } else {
                    zval_ptr_dtor_nogc(&raw mut op1);
                }
            } else if (zend_ast_evaluate_ex(
                result,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(2 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zval_ptr_dtor_nogc(&raw mut op1);
                ret = FAILURE;
            } else {
                zval_ptr_dtor_nogc(&raw mut op1);
            }
        }
        530 => {
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else if zval_get_type(&raw mut op1) as ::core::ffi::c_int > IS_NULL {
                *result = op1;
            } else if (zend_ast_evaluate_ex(
                result,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zval_ptr_dtor_nogc(&raw mut op1);
                ret = FAILURE;
            } else {
                zval_ptr_dtor_nogc(&raw mut op1);
            }
        }
        259 => {
            if (zend_ast_evaluate_ex(
                &raw mut op2,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else {
                let mut __z_6: *mut zval = &raw mut op1;
                (*__z_6).value.lval = 0 as zend_long;
                (*__z_6).u1.type_info = IS_LONG as uint32_t;
                ret = add_function(result as *mut zval, &raw mut op1, &raw mut op2);
                zval_ptr_dtor_nogc(&raw mut op2);
            }
        }
        260 => {
            if (zend_ast_evaluate_ex(
                &raw mut op2,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else {
                let mut __z_7: *mut zval = &raw mut op1;
                (*__z_7).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
                (*__z_7).u1.type_info = IS_LONG as uint32_t;
                ret = mul_function(result as *mut zval, &raw mut op1, &raw mut op2);
                zval_ptr_dtor_nogc(&raw mut op2);
            }
        }
        129 => {
            let mut i: uint32_t = 0;
            let mut list: *mut zend_ast_list = zend_ast_get_list(ast);
            if crate::zend_type_core::value_is_zero((*list).children) {
                let mut __z_8: *mut zval = result;
                (*__z_8).value.arr =
                    &raw const zend_empty_array as *mut zend_array as *mut zend_array;
                (*__z_8).u1.type_info = IS_ARRAY as uint32_t;
            } else {
                let mut __arr: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_9: *mut zval = result;
                (*__z_9).value.arr = __arr as *mut zend_array;
                (*__z_9).u1.type_info = IS_ARRAY_EX as uint32_t;
                i = 0 as uint32_t;
                while i < (*list).children {
                    let mut elem: *mut zend_ast =
                        *(&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize);
                    if (*elem).kind as ::core::ffi::c_int == ZEND_AST_UNPACK as ::core::ffi::c_int {
                        if (zend_ast_evaluate_ex(
                            &raw mut op1,
                            *(&raw mut (*elem).child as *mut *mut zend_ast)
                                .offset(0 as ::core::ffi::c_int as isize),
                            scope,
                            &raw mut short_circuited,
                            ctx,
                        ) as ::core::ffi::c_int
                            != SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            zval_ptr_dtor_nogc(result as *mut zval);
                            return FAILURE;
                        }
                        if (zend_ast_add_unpacked_element(result, &raw mut op1)
                            as ::core::ffi::c_int
                            != SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            zval_ptr_dtor_nogc(&raw mut op1);
                            zval_ptr_dtor_nogc(result as *mut zval);
                            return FAILURE;
                        }
                        zval_ptr_dtor_nogc(&raw mut op1);
                    } else {
                        if !(*(&raw mut (*elem).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize))
                        .is_null()
                        {
                            if (zend_ast_evaluate_ex(
                                &raw mut op1,
                                *(&raw mut (*elem).child as *mut *mut zend_ast)
                                    .offset(1 as ::core::ffi::c_int as isize),
                                scope,
                                &raw mut short_circuited,
                                ctx,
                            ) as ::core::ffi::c_int
                                != SUCCESS as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                zval_ptr_dtor_nogc(result as *mut zval);
                                return FAILURE;
                            }
                        } else {
                            op1.u1.type_info = IS_UNDEF as uint32_t;
                        }
                        if (zend_ast_evaluate_ex(
                            &raw mut op2,
                            *(&raw mut (*elem).child as *mut *mut zend_ast)
                                .offset(0 as ::core::ffi::c_int as isize),
                            scope,
                            &raw mut short_circuited,
                            ctx,
                        ) as ::core::ffi::c_int
                            != SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            zval_ptr_dtor_nogc(&raw mut op1);
                            zval_ptr_dtor_nogc(result as *mut zval);
                            return FAILURE;
                        }
                        if (zend_ast_add_array_element(result, &raw mut op1, &raw mut op2)
                            as ::core::ffi::c_int
                            != SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            zval_ptr_dtor_nogc(&raw mut op1);
                            zval_ptr_dtor_nogc(&raw mut op2);
                            zval_ptr_dtor_nogc(result as *mut zval);
                            return FAILURE;
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        512 => {
            if (*(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(1 as ::core::ffi::c_int as isize))
            .is_null()
            {
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"Cannot use [] for reading\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                ret = FAILURE;
            } else {
                if short_circuited {
                    *short_circuited_ptr = true_0 != 0;
                    (*result).u1.type_info = IS_NULL as uint32_t;
                    return SUCCESS;
                }
                if zval_get_type(&raw mut op1) as ::core::ffi::c_int == IS_OBJECT {
                    zval_ptr_dtor_nogc(&raw mut op1);
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"Cannot use [] on objects in constant expression\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    ret = FAILURE;
                } else if (zend_ast_evaluate_ex(
                    &raw mut op2,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    scope,
                    &raw mut short_circuited,
                    ctx,
                ) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zval_ptr_dtor_nogc(&raw mut op1);
                    ret = FAILURE;
                } else {
                    zend_fetch_dimension_const(
                        result,
                        &raw mut op1,
                        &raw mut op2,
                        if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_DIM_IS) {
                            BP_VAR_IS
                        } else {
                            BP_VAR_R
                        },
                    );
                    zval_ptr_dtor_nogc(&raw mut op1);
                    zval_ptr_dtor_nogc(&raw mut op2);
                    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        return FAILURE;
                    }
                }
            }
        }
        777 => {
            if compiler_globals.in_compilation {
                return FAILURE;
            }
            let mut class_name_ast: *mut zend_ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(0 as ::core::ffi::c_int as isize);
            let mut class_name: *mut zend_string =
                zend_ast_get_str(class_name_ast) as *mut zend_string;
            let mut case_name_ast: *mut zend_ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(1 as ::core::ffi::c_int as isize);
            let mut case_name: *mut zend_string =
                zend_ast_get_str(case_name_ast) as *mut zend_string;
            let mut case_value_ast: *mut zend_ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(2 as ::core::ffi::c_int as isize);
            let mut case_value_zv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            case_value_zv.u1.type_info = IS_UNDEF as uint32_t;
            if crate::zend_type_core::ptr_is_present(case_value_ast.is_null()) {
                if (zend_ast_evaluate_ex(
                    &raw mut case_value_zv,
                    case_value_ast,
                    scope,
                    &raw mut short_circuited,
                    ctx,
                ) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    return FAILURE;
                }
            }
            let mut ce: *mut zend_class_entry = zend_lookup_class(class_name);
            zend_enum_new(
                result,
                ce,
                case_name,
                if crate::zend_type_core::ptr_is_present(case_value_ast.is_null()) {
                    &raw mut case_value_zv
                } else {
                    ::core::ptr::null_mut::<zval>()
                },
            );
            zval_ptr_dtor_nogc(&raw mut case_value_zv);
        }
        517 => {
            let mut class_name_0: *mut zend_string = zend_ast_get_str(
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
            ) as *mut zend_string;
            if (zend_ast_evaluate_ex(
                &raw mut op2,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                return FAILURE;
            }
            if (zval_get_type(&raw mut op2) as ::core::ffi::c_int != 6 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_invalid_class_constant_type_error(zval_get_type(&raw mut op2));
                zval_ptr_dtor_nogc(&raw mut op2);
                return FAILURE;
            }
            let mut const_name: *mut zend_string = op2.value.str_0 as *mut zend_string;
            let mut previous_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut previous_lineno: zend_long = 0;
            if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                previous_filename = executor_globals.filename_override;
                previous_lineno = executor_globals.lineno_override;
                executor_globals.filename_override = (*scope).info.user.filename;
                executor_globals.lineno_override = zend_ast_get_lineno(ast) as zend_long;
            }
            let mut zv_1: *mut zval = zend_get_class_constant_ex(
                class_name_0,
                const_name,
                scope,
                (*ast).attr as uint32_t,
            );
            if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                executor_globals.filename_override = previous_filename;
                executor_globals.lineno_override = previous_lineno;
            }
            if crate::zend_type_core::ptr_is_absent(zv_1.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                (*result).u1.type_info = IS_UNDEF as uint32_t;
                zval_ptr_dtor_nogc(&raw mut op2);
                return FAILURE;
            }
            let mut _z1_2: *mut zval = result;
            let mut _z2_2: *const zval = zv_1;
            let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
            let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
            (*_z1_2).value.counted = _gc_2;
            (*_z1_2).u1.type_info = _t_2;
            if crate::zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                if (zval_gc_flags((*_gc_2).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                    == 0
                    || zval_gc_type((*_gc_2).gc.u.type_info) as ::core::ffi::c_int
                        == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    zend_gc_addref(&raw mut (*_gc_2).gc);
                } else {
                    zval_copy_ctor_func(_z1_2 as *mut zval);
                }
            }
            zval_ptr_dtor_nogc(&raw mut op2);
        }
        527 => {
            let mut ce_0: *mut zend_class_entry = zend_ast_fetch_class(
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
            );
            if crate::zend_type_core::ptr_is_absent(ce_0.is_null()) {
                return FAILURE;
            }
            if object_init_ex(result, ce_0) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int {
                return FAILURE;
            }
            (*ctx).had_side_effects = true_0 != 0;
            let mut args_ast: *mut zend_ast_list = zend_ast_get_list(
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize),
            );
            if crate::zend_type_core::value_is_nonzero((*args_ast).attr) {
                let mut args: *mut HashTable = if 0 != 0 {
                    if (*args_ast).children <= HT_MIN_SIZE as uint32_t {
                        _zend_new_array_0()
                    } else {
                        _zend_new_array((*args_ast).children)
                    }
                } else {
                    _zend_new_array((*args_ast).children)
                };
                let mut i_0: uint32_t = 0 as uint32_t;
                while i_0 < (*args_ast).children {
                    let mut arg_ast: *mut zend_ast =
                        *(&raw mut (*args_ast).child as *mut *mut zend_ast).offset(i_0 as isize);
                    let mut name_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                    let mut arg: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    if (*arg_ast).kind as ::core::ffi::c_int
                        == ZEND_AST_NAMED_ARG as ::core::ffi::c_int
                    {
                        name_0 = zend_ast_get_str(
                            *(&raw mut (*arg_ast).child as *mut *mut zend_ast)
                                .offset(0 as ::core::ffi::c_int as isize),
                        ) as *mut zend_string;
                        arg_ast = *(&raw mut (*arg_ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize);
                    }
                    if zend_ast_evaluate_ex(
                        &raw mut arg,
                        arg_ast,
                        scope,
                        &raw mut short_circuited,
                        ctx,
                    ) as ::core::ffi::c_int
                        == FAILURE as ::core::ffi::c_int
                    {
                        zend_array_destroy(args);
                        zval_ptr_dtor(result as *mut zval);
                        return FAILURE;
                    }
                    if crate::zend_type_core::ptr_is_present(name_0.is_null()) {
                        if zend_hash_add(args, name_0 as *mut zend_string, &raw mut arg).is_null() {
                            zend_throw_error(
                                ::core::ptr::null_mut::<zend_class_entry>(),
                                b"Named parameter $%s overwrites previous argument\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*name_0).val as *mut ::core::ffi::c_char,
                            );
                            zval_ptr_dtor(&raw mut arg);
                            zend_array_destroy(args);
                            zval_ptr_dtor(result as *mut zval);
                            return FAILURE;
                        }
                    } else {
                        zend_hash_next_index_insert(args, &raw mut arg);
                    }
                    i_0 = i_0.wrapping_add(1);
                }
                let mut ctor: *mut zend_function = (*(*(*result).value.obj).handlers)
                    .get_constructor
                    .expect("non-null function pointer")(
                    (*result).value.obj as *mut zend_object
                ) as *mut zend_function;
                if crate::zend_type_core::ptr_is_present(ctor.is_null()) {
                    zend_call_known_function(
                        ctor,
                        (*result).value.obj as *mut zend_object,
                        (*(*result).value.obj).ce as *mut zend_class_entry,
                        ::core::ptr::null_mut::<zval>(),
                        0 as uint32_t,
                        ::core::ptr::null_mut::<zval>(),
                        args,
                    );
                }
                zend_array_destroy(args);
            } else {
                let mut use_heap: bool = false;
                use_heap = ((::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*args_ast).children as usize)
                    > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0;
                let mut args_0: *mut zval = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
                    if 0 != 0 {
                        if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 8 as usize
                        {
                            _emalloc_8()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                (::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_mul((*args_ast).children as size_t),
                            )
                        } else {
                            _emalloc_huge(
                                (::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_mul((*args_ast).children as size_t),
                            )
                        }
                    } else {
                        _emalloc(
                            (::core::mem::size_of::<zval>() as size_t)
                                .wrapping_mul((*args_ast).children as size_t),
                        )
                    }
                } else {
                    alloca_allocations.push(::std::vec::from_elem(
                        0,
                        (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*args_ast).children as usize)
                            as usize,
                    ));
                    alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
                }) as *mut zval;
                let mut i_1: uint32_t = 0 as uint32_t;
                while i_1 < (*args_ast).children {
                    if zend_ast_evaluate_ex(
                        args_0.offset(i_1 as isize) as *mut zval,
                        *(&raw mut (*args_ast).child as *mut *mut zend_ast).offset(i_1 as isize),
                        scope,
                        &raw mut short_circuited,
                        ctx,
                    ) as ::core::ffi::c_int
                        == FAILURE as ::core::ffi::c_int
                    {
                        let mut j: uint32_t = 0 as uint32_t;
                        while j < i_1 {
                            zval_ptr_dtor(args_0.offset(j as isize) as *mut zval);
                            j = j.wrapping_add(1);
                        }
                        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            _efree(args_0 as *mut ::core::ffi::c_void);
                        }
                        zval_ptr_dtor(result as *mut zval);
                        return FAILURE;
                    }
                    i_1 = i_1.wrapping_add(1);
                }
                let mut ctor_0: *mut zend_function = (*(*(*result).value.obj).handlers)
                    .get_constructor
                    .expect("non-null function pointer")(
                    (*result).value.obj as *mut zend_object
                ) as *mut zend_function;
                if crate::zend_type_core::ptr_is_present(ctor_0.is_null()) {
                    zend_call_known_instance_method(
                        ctor_0,
                        (*result).value.obj as *mut zend_object,
                        ::core::ptr::null_mut::<zval>(),
                        (*args_ast).children,
                        args_0,
                    );
                }
                let mut i_2: uint32_t = 0 as uint32_t;
                while i_2 < (*args_ast).children {
                    zval_ptr_dtor(args_0.offset(i_2 as isize) as *mut zval);
                    i_2 = i_2.wrapping_add(1);
                }
                if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    _efree(args_0 as *mut ::core::ffi::c_void);
                }
            }
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                zend_object_store_ctor_failed((*result).value.obj as *mut zend_object);
                zval_ptr_dtor(result as *mut zval);
                return FAILURE;
            }
            return SUCCESS;
        }
        516 | 770 => {
            if compiler_globals.in_compilation {
                return FAILURE;
            }
            let mut fptr: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
            let mut called_scope: *mut zend_class_entry =
                ::core::ptr::null_mut::<zend_class_entry>();
            match (*ast).kind as ::core::ffi::c_int {
                516 => {
                    let mut fcc_ast: *mut zend_ast_fcc = *(&raw mut (*ast).child
                        as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut zend_ast_fcc;
                    fptr = (if (*fcc_ast).fptr__ptr as uintptr_t
                        & 1 as ::core::ffi::c_long as uintptr_t
                        != 0
                    {
                        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                            .offset((*fcc_ast).fptr__ptr as intptr_t as isize)
                            as *mut *mut ::core::ffi::c_void)
                    } else {
                        (*fcc_ast).fptr__ptr as *mut ::core::ffi::c_void
                    }) as *mut zend_function;
                    if crate::zend_type_core::ptr_is_absent(fptr.is_null()) {
                        let mut function_name: *mut zend_string = zend_ast_get_str(
                            *(&raw mut (*ast).child as *mut *mut zend_ast)
                                .offset(0 as ::core::ffi::c_int as isize),
                        )
                            as *mut zend_string;
                        let mut function_name_lc: *mut zend_string =
                            zend_string_tolower(function_name);
                        fptr = zend_fetch_function(function_name_lc);
                        if crate::zend_type_core::ptr_is_absent(fptr.is_null())
                            && (**(&raw mut (*ast).child as *mut *mut zend_ast)
                                .offset(0 as ::core::ffi::c_int as isize))
                            .attr as ::core::ffi::c_int
                                != ZEND_NAME_FQ
                        {
                            let mut backslash: *const ::core::ffi::c_char = zend_memrchr(
                                &raw mut (*function_name_lc).val as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                '\\' as i32,
                                (*function_name_lc).len,
                            )
                                as *const ::core::ffi::c_char;
                            if crate::zend_type_core::ptr_is_present(backslash.is_null()) {
                                fptr = zend_fetch_function_str(
                                    backslash.offset(1 as ::core::ffi::c_int as isize),
                                    (*function_name_lc).len.wrapping_sub(
                                        (backslash.offset_from(
                                            &raw mut (*function_name_lc).val
                                                as *mut ::core::ffi::c_char,
                                        )
                                            as ::core::ffi::c_long
                                            + 1 as ::core::ffi::c_long)
                                            as size_t,
                                    ),
                                );
                            }
                        }
                        zend_string_release(function_name_lc as *mut zend_string);
                        if crate::zend_type_core::ptr_is_absent(fptr.is_null()) {
                            zend_throw_error(
                                ::core::ptr::null_mut::<zend_class_entry>(),
                                b"Call to undefined function %s()\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut (*function_name).val as *mut ::core::ffi::c_char,
                            );
                            return FAILURE;
                        }
                        if (*fcc_ast).fptr__ptr as uintptr_t & 1 as ::core::ffi::c_long as uintptr_t
                            != 0
                        {
                            let mut __p: *mut *mut ::core::ffi::c_void =
                                (compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                                    .offset((*fcc_ast).fptr__ptr as intptr_t as isize)
                                    as *mut *mut ::core::ffi::c_void;
                            *__p = fptr as *mut ::core::ffi::c_void;
                        } else {
                            (*fcc_ast).fptr__ptr = fptr as *mut zend_function;
                        }
                    }
                }
                770 => {
                    let mut fcc_ast_0: *mut zend_ast_fcc = *(&raw mut (*ast).child
                        as *mut *mut zend_ast)
                        .offset(2 as ::core::ffi::c_int as isize)
                        as *mut zend_ast_fcc;
                    let mut ce_1: *mut zend_class_entry = zend_ast_fetch_class(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                        scope,
                    );
                    if crate::zend_type_core::ptr_is_absent(ce_1.is_null()) {
                        return FAILURE;
                    }
                    called_scope = ce_1;
                    fptr = (if (*fcc_ast_0).fptr__ptr as uintptr_t
                        & 1 as ::core::ffi::c_long as uintptr_t
                        != 0
                    {
                        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                            .offset((*fcc_ast_0).fptr__ptr as intptr_t as isize)
                            as *mut *mut ::core::ffi::c_void)
                    } else {
                        (*fcc_ast_0).fptr__ptr as *mut ::core::ffi::c_void
                    }) as *mut zend_function;
                    if crate::zend_type_core::ptr_is_absent(fptr.is_null()) {
                        let mut method_name: *mut zend_string = zend_ast_get_str(
                            *(&raw mut (*ast).child as *mut *mut zend_ast)
                                .offset(1 as ::core::ffi::c_int as isize),
                        )
                            as *mut zend_string;
                        if (*ce_1).get_static_method.is_some() {
                            fptr = (*ce_1)
                                .get_static_method
                                .expect("non-null function pointer")(
                                ce_1 as *mut zend_class_entry,
                                method_name,
                            ) as *mut zend_function;
                        } else {
                            fptr = zend_hash_find_ptr_lc(
                                &raw mut (*ce_1).function_table,
                                method_name as *mut zend_string,
                            ) as *mut zend_function;
                            if crate::zend_type_core::ptr_is_present(fptr.is_null()) {
                                if !zend_check_method_accessible(fptr, scope) {
                                    if crate::zend_type_core::ptr_is_present((*ce_1).__callstatic.is_null()) {
                                        zend_throw_error(
                                            ::core::ptr::null_mut::<zend_class_entry>(),
                                            b"Creating a callable for the magic __callStatic() method is not supported in constant expressions\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    } else {
                                        zend_bad_method_call(fptr, method_name, scope);
                                    }
                                    return FAILURE;
                                }
                            } else {
                                if crate::zend_type_core::ptr_is_present((*ce_1).__callstatic.is_null()) {
                                    zend_throw_error(
                                        ::core::ptr::null_mut::<zend_class_entry>(),
                                        b"Creating a callable for the magic __callStatic() method is not supported in constant expressions\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                } else {
                                    zend_undefined_method(ce_1, method_name);
                                }
                                return FAILURE;
                            }
                        }
                        if crate::zend_type_core::flags_are_clear((*fptr).common.fn_flags, ZEND_ACC_STATIC as uint32_t) {
                            zend_non_static_method_call(fptr);
                            return FAILURE;
                        }
                        if crate::zend_type_core::flags_any_set((*fptr).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t) {
                            zend_abstract_method_call(fptr);
                            return FAILURE;
                        } else if crate::zend_type_core::flags_any_set((*(*fptr).common.scope).ce_flags, ZEND_ACC_TRAIT as uint32_t)
                        {
                            zend_error(
                                E_DEPRECATED,
                                b"Calling static trait method %s::%s is deprecated, it should only be called on a class using the trait\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*(*(*fptr).common.scope).name).val
                                    as *mut ::core::ffi::c_char,
                                &raw mut (*(*fptr).common.function_name).val
                                    as *mut ::core::ffi::c_char,
                            );
                            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                return FAILURE;
                            }
                        }
                        if (**(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize))
                        .attr as ::core::ffi::c_int
                            >> ZEND_CONST_EXPR_NEW_FETCH_TYPE_SHIFT
                            == ZEND_FETCH_CLASS_DEFAULT
                            && crate::zend_type_core::flags_any_set((*fptr).common.fn_flags, ZEND_ACC_PUBLIC as uint32_t)
                        {
                            if (*fcc_ast_0).fptr__ptr as uintptr_t
                                & 1 as ::core::ffi::c_long as uintptr_t
                                != 0
                            {
                                let mut __p_0: *mut *mut ::core::ffi::c_void =
                                    (compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                                        .offset((*fcc_ast_0).fptr__ptr as intptr_t as isize)
                                        as *mut *mut ::core::ffi::c_void;
                                *__p_0 = fptr as *mut ::core::ffi::c_void;
                            } else {
                                (*fcc_ast_0).fptr__ptr = fptr as *mut zend_function;
                            }
                        }
                    }
                }
                _ => {}
            }
            zend_create_fake_closure(
                result,
                fptr,
                (*fptr).common.scope,
                called_scope,
                ::core::ptr::null_mut::<zval>(),
            );
            return SUCCESS;
        }
        66 => {
            if compiler_globals.in_compilation {
                return FAILURE;
            }
            let mut func: *mut zend_function =
                (*zend_ast_get_op_array(ast)).op_array as *mut zend_function;
            zend_create_closure(result, func, scope, scope, ::core::ptr::null_mut::<zval>());
            return SUCCESS;
        }
        513 | 514 => {
            if (zend_ast_evaluate_ex(
                &raw mut op1,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                return FAILURE;
            }
            if short_circuited {
                *short_circuited_ptr = true_0 != 0;
                (*result).u1.type_info = IS_NULL as uint32_t;
                return SUCCESS;
            }
            if (*ast).kind as ::core::ffi::c_int == ZEND_AST_NULLSAFE_PROP as ::core::ffi::c_int
                && zval_get_type(&raw mut op1) as ::core::ffi::c_int == IS_NULL
            {
                *short_circuited_ptr = true_0 != 0;
                (*result).u1.type_info = IS_NULL as uint32_t;
                return SUCCESS;
            }
            if (zend_ast_evaluate_ex(
                &raw mut op2,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize),
                scope,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zval_ptr_dtor_nogc(&raw mut op1);
                return FAILURE;
            }
            if !try_convert_to_string(&raw mut op2) {
                zval_ptr_dtor_nogc(&raw mut op1);
                zval_ptr_dtor_nogc(&raw mut op2);
                return FAILURE;
            }
            if zval_get_type(&raw mut op1) as ::core::ffi::c_int != IS_OBJECT {
                zend_wrong_property_read(&raw mut op1, &raw mut op2);
                zval_ptr_dtor_nogc(&raw mut op1);
                zval_ptr_dtor_nogc(&raw mut op2);
                (*result).u1.type_info = IS_NULL as uint32_t;
                return SUCCESS;
            }
            let mut zobj: *mut zend_object = op1.value.obj as *mut zend_object;
            if crate::zend_type_core::flags_are_clear((*(*zobj).ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Fetching properties on non-enums in constant expressions is not allowed\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                zval_ptr_dtor_nogc(&raw mut op1);
                zval_ptr_dtor_nogc(&raw mut op2);
                return FAILURE;
            }
            let mut name_1: *mut zend_string = op2.value.str_0 as *mut zend_string;
            let mut property_result: *mut zval =
                zend_read_property_ex(scope, zobj, name_1, 0 as ::core::ffi::c_int != 0, result);
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                zval_ptr_dtor_nogc(&raw mut op1);
                zval_ptr_dtor_nogc(&raw mut op2);
                return FAILURE;
            }
            if result != property_result {
                let mut _z1_3: *mut zval = result;
                let mut _z2_3: *const zval = property_result;
                let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
                let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                (*_z1_3).value.counted = _gc_3;
                (*_z1_3).u1.type_info = _t_3;
                if crate::zend_type_core::flags_any_set(_t_3, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_3).gc);
                }
            }
            zval_ptr_dtor_nogc(&raw mut op1);
            zval_ptr_dtor_nogc(&raw mut op2);
            return SUCCESS;
        }
        _ => {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Unsupported constant expression\0" as *const u8 as *const ::core::ffi::c_char,
            );
            ret = FAILURE;
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_evaluate(
    mut result: *mut zval,
    mut ast: *mut zend_ast,
    mut scope: *mut zend_class_entry,
) -> zend_result {
    let mut ctx: zend_ast_evaluate_ctx = zend_ast_evaluate_ctx {
        had_side_effects: 0 as ::core::ffi::c_int != 0,
    };
    let mut short_circuited: bool = false;
    return zend_ast_evaluate_ex(result, ast, scope, &raw mut short_circuited, &raw mut ctx);
}
unsafe extern "C" fn zend_ast_tree_size(mut ast: *mut zend_ast) -> size_t {
    let mut size: size_t = 0;
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int
        || (*ast).kind as ::core::ffi::c_int == ZEND_AST_CONSTANT as ::core::ffi::c_int
    {
        size = ::core::mem::size_of::<zend_ast_zval>() as usize as size_t;
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_OP_ARRAY as ::core::ffi::c_int {
        size = ::core::mem::size_of::<zend_ast_op_array>() as usize as size_t;
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_CALLABLE_CONVERT as ::core::ffi::c_int {
        size = ::core::mem::size_of::<zend_ast_fcc>() as usize as size_t;
    } else if zend_ast_is_list(ast) {
        let mut i: uint32_t = 0;
        let mut list: *const zend_ast_list = zend_ast_get_list(ast);
        size = zend_ast_list_size((*list).children);
        i = 0 as uint32_t;
        while i < (*list).children {
            if !(*(&raw const (*list).child as *const *mut zend_ast).offset(i as isize)).is_null() {
                size = size.wrapping_add(zend_ast_tree_size(
                    *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize),
                ));
            }
            i = i.wrapping_add(1);
        }
    } else if zend_ast_is_decl(ast) {
        unreachable!();
    } else {
        let mut i_0: uint32_t = 0;
        let mut children: uint32_t = zend_ast_get_num_children(ast);
        size = zend_ast_size(children);
        i_0 = 0 as uint32_t;
        while i_0 < children {
            if !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i_0 as isize)).is_null() {
                size = size.wrapping_add(zend_ast_tree_size(
                    *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i_0 as isize),
                ));
            }
            i_0 = i_0.wrapping_add(1);
        }
    }
    return size;
}
unsafe extern "C" fn zend_ast_tree_copy(
    mut ast: *mut zend_ast,
    mut buf: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int {
        let mut new: *mut zend_ast_zval = buf as *mut zend_ast_zval;
        (*new).kind = ZEND_AST_ZVAL as ::core::ffi::c_int as zend_ast_kind;
        (*new).attr = (*ast).attr;
        let mut _z1: *mut zval = &raw mut (*new).val;
        let mut _z2: *const zval = zend_ast_get_zval(ast);
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        (*new).val.u2.lineno = zend_ast_get_lineno(ast);
        buf = (buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_ast_zval>() as usize as isize)
            as *mut ::core::ffi::c_void;
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_CONSTANT as ::core::ffi::c_int {
        let mut new_0: *mut zend_ast_zval = buf as *mut zend_ast_zval;
        (*new_0).kind = ZEND_AST_CONSTANT as ::core::ffi::c_int as zend_ast_kind;
        (*new_0).attr = (*ast).attr;
        let mut __z: *mut zval = &raw mut (*new_0).val;
        let mut __s: *mut zend_string = zend_ast_get_constant_name(ast) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        (*new_0).val.u2.lineno = zend_ast_get_lineno(ast);
        buf = (buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_ast_zval>() as usize as isize)
            as *mut ::core::ffi::c_void;
    } else if zend_ast_is_list(ast) {
        let mut list: *const zend_ast_list = zend_ast_get_list(ast);
        let mut new_1: *mut zend_ast_list = buf as *mut zend_ast_list;
        let mut i: uint32_t = 0;
        (*new_1).kind = (*list).kind;
        (*new_1).attr = (*list).attr;
        (*new_1).children = (*list).children;
        (*new_1).lineno = (*list).lineno;
        buf = (buf as *mut ::core::ffi::c_char)
            .offset(zend_ast_list_size((*list).children) as isize)
            as *mut ::core::ffi::c_void;
        i = 0 as uint32_t;
        while i < (*list).children {
            if !(*(&raw const (*list).child as *const *mut zend_ast).offset(i as isize)).is_null() {
                let ref mut fresh21 =
                    *(&raw mut (*new_1).child as *mut *mut zend_ast).offset(i as isize);
                *fresh21 = buf as *mut zend_ast;
                buf = zend_ast_tree_copy(
                    *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize),
                    buf,
                );
            } else {
                let ref mut fresh22 =
                    *(&raw mut (*new_1).child as *mut *mut zend_ast).offset(i as isize);
                *fresh22 = ::core::ptr::null_mut::<zend_ast>();
            }
            i = i.wrapping_add(1);
        }
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_OP_ARRAY as ::core::ffi::c_int {
        let mut old: *const zend_ast_op_array = zend_ast_get_op_array(ast);
        let mut new_2: *mut zend_ast_op_array = buf as *mut zend_ast_op_array;
        (*new_2).kind = (*old).kind;
        (*new_2).attr = (*old).attr;
        (*new_2).lineno = (*old).lineno;
        (*new_2).op_array = (*old).op_array;
        function_add_ref((*new_2).op_array as *mut zend_function);
        buf = (buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_ast_op_array>() as usize as isize)
            as *mut ::core::ffi::c_void;
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_CALLABLE_CONVERT as ::core::ffi::c_int {
        let mut old_0: *const zend_ast_fcc = ast as *mut zend_ast_fcc;
        let mut new_3: *mut zend_ast_fcc = buf as *mut zend_ast_fcc;
        (*new_3).kind = (*old_0).kind;
        (*new_3).attr = (*old_0).attr;
        (*new_3).lineno = (*old_0).lineno;
        (*new_3).fptr__ptr = (*old_0).fptr__ptr;
        buf = (buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_ast_fcc>() as usize as isize)
            as *mut ::core::ffi::c_void;
    } else if zend_ast_is_decl(ast) {
        unreachable!();
    } else {
        let mut i_0: uint32_t = 0;
        let mut children: uint32_t = zend_ast_get_num_children(ast);
        let mut new_4: *mut zend_ast = buf as *mut zend_ast;
        (*new_4).kind = (*ast).kind;
        (*new_4).attr = (*ast).attr;
        (*new_4).lineno = (*ast).lineno;
        buf = (buf as *mut ::core::ffi::c_char).offset(zend_ast_size(children) as isize)
            as *mut ::core::ffi::c_void;
        i_0 = 0 as uint32_t;
        while i_0 < children {
            if !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i_0 as isize)).is_null() {
                let ref mut fresh23 =
                    *(&raw mut (*new_4).child as *mut *mut zend_ast).offset(i_0 as isize);
                *fresh23 = buf as *mut zend_ast;
                buf = zend_ast_tree_copy(
                    *(&raw mut (*ast).child as *mut *mut zend_ast).offset(i_0 as isize),
                    buf,
                );
            } else {
                let ref mut fresh24 =
                    *(&raw mut (*new_4).child as *mut *mut zend_ast).offset(i_0 as isize);
                *fresh24 = ::core::ptr::null_mut::<zend_ast>();
            }
            i_0 = i_0.wrapping_add(1);
        }
    }
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_copy(mut ast: *mut zend_ast) -> *mut zend_ast_ref {
    let mut tree_size: size_t = 0;
    let mut ref_0: *mut zend_ast_ref = ::core::ptr::null_mut::<zend_ast_ref>();
    tree_size =
        zend_ast_tree_size(ast).wrapping_add(::core::mem::size_of::<zend_ast_ref>() as size_t);
    ref_0 = (if 0 != 0 {
        if tree_size <= 8 as size_t {
            _emalloc_8()
        } else if tree_size <= 16 as size_t {
            _emalloc_16()
        } else if tree_size <= 24 as size_t {
            _emalloc_24()
        } else if tree_size <= 32 as size_t {
            _emalloc_32()
        } else if tree_size <= 40 as size_t {
            _emalloc_40()
        } else if tree_size <= 48 as size_t {
            _emalloc_48()
        } else if tree_size <= 56 as size_t {
            _emalloc_56()
        } else if tree_size <= 64 as size_t {
            _emalloc_64()
        } else if tree_size <= 80 as size_t {
            _emalloc_80()
        } else if tree_size <= 96 as size_t {
            _emalloc_96()
        } else if tree_size <= 112 as size_t {
            _emalloc_112()
        } else if tree_size <= 128 as size_t {
            _emalloc_128()
        } else if tree_size <= 160 as size_t {
            _emalloc_160()
        } else if tree_size <= 192 as size_t {
            _emalloc_192()
        } else if tree_size <= 224 as size_t {
            _emalloc_224()
        } else if tree_size <= 256 as size_t {
            _emalloc_256()
        } else if tree_size <= 320 as size_t {
            _emalloc_320()
        } else if tree_size <= 384 as size_t {
            _emalloc_384()
        } else if tree_size <= 448 as size_t {
            _emalloc_448()
        } else if tree_size <= 512 as size_t {
            _emalloc_512()
        } else if tree_size <= 640 as size_t {
            _emalloc_640()
        } else if tree_size <= 768 as size_t {
            _emalloc_768()
        } else if tree_size <= 896 as size_t {
            _emalloc_896()
        } else if tree_size <= 1024 as size_t {
            _emalloc_1024()
        } else if tree_size <= 1280 as size_t {
            _emalloc_1280()
        } else if tree_size <= 1536 as size_t {
            _emalloc_1536()
        } else if tree_size <= 1792 as size_t {
            _emalloc_1792()
        } else if tree_size <= 2048 as size_t {
            _emalloc_2048()
        } else if tree_size <= 2560 as size_t {
            _emalloc_2560()
        } else if tree_size <= 3072 as size_t {
            _emalloc_3072()
        } else if tree_size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(tree_size)
        } else {
            _emalloc_huge(tree_size)
        }
    } else {
        _emalloc(tree_size)
    }) as *mut zend_ast_ref;
    zend_ast_tree_copy(
        ast,
        (ref_0 as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_ast_ref>() as usize as isize)
            as *mut zend_ast as *mut ::core::ffi::c_void,
    );
    zend_gc_set_refcount(&raw mut (*ref_0).gc, 1 as uint32_t);
    (*ref_0).gc.u.type_info = GC_CONSTANT_AST as uint32_t;
    return ref_0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_destroy(mut ast: *mut zend_ast) {
    loop {
        if crate::zend_type_core::ptr_is_absent(ast.is_null()) {
            return;
        }
        if ((*ast).kind as ::core::ffi::c_int >= ZEND_AST_VAR as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            let mut i: uint32_t = 0;
            let mut children: uint32_t = zend_ast_get_num_children(ast);
            i = 1 as uint32_t;
            while i < children {
                zend_ast_destroy(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(i as isize));
                i = i.wrapping_add(1);
            }
            ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(0 as ::core::ffi::c_int as isize);
        } else if ((*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor_nogc(zend_ast_get_zval(ast));
            break;
        } else if zend_ast_is_list(ast) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            let mut list: *const zend_ast_list = zend_ast_get_list(ast);
            if !(crate::zend_type_core::value_is_nonzero((*list).children)) {
                break;
            }
            let mut i_0: uint32_t = 0;
            i_0 = 1 as uint32_t;
            while i_0 < (*list).children {
                zend_ast_destroy(
                    *(&raw const (*list).child as *const *mut zend_ast).offset(i_0 as isize),
                );
                i_0 = i_0.wrapping_add(1);
            }
            ast = *(&raw const (*list).child as *const *mut zend_ast)
                .offset(0 as ::core::ffi::c_int as isize);
        } else if ((*ast).kind as ::core::ffi::c_int == ZEND_AST_CONSTANT as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_string_release_ex(
                zend_ast_get_constant_name(ast),
                0 as ::core::ffi::c_int != 0,
            );
            break;
        } else if ((*ast).kind as ::core::ffi::c_int == ZEND_AST_OP_ARRAY as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            destroy_op_array((*zend_ast_get_op_array(ast)).op_array as *mut zend_op_array);
            break;
        } else {
            if !(zend_ast_is_decl(ast) as ::core::ffi::c_int as ::core::ffi::c_long != 0) {
                break;
            }
            let mut decl: *const zend_ast_decl = ast as *const zend_ast_decl;
            if crate::zend_type_core::ptr_is_present((*decl).name.is_null()) {
                zend_string_release_ex((*decl).name, 0 as ::core::ffi::c_int != 0);
            }
            if crate::zend_type_core::ptr_is_present((*decl).doc_comment.is_null()) {
                zend_string_release_ex((*decl).doc_comment, 0 as ::core::ffi::c_int != 0);
            }
            zend_ast_destroy((*decl).child[0 as ::core::ffi::c_int as usize]);
            zend_ast_destroy((*decl).child[1 as ::core::ffi::c_int as usize]);
            zend_ast_destroy((*decl).child[2 as ::core::ffi::c_int as usize]);
            zend_ast_destroy((*decl).child[3 as ::core::ffi::c_int as usize]);
            ast = (*decl).child[4 as ::core::ffi::c_int as usize];
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_ref_destroy(mut ast: *mut zend_ast_ref) {
    zend_ast_destroy(
        (ast as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_ast_ref>() as usize as isize)
            as *mut zend_ast,
    );
    _efree(ast as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_apply(
    mut ast: *mut zend_ast,
    mut fn_0: zend_ast_apply_func,
    mut context: *mut ::core::ffi::c_void,
) {
    if zend_ast_is_list(ast) {
        let mut list: *mut zend_ast_list = zend_ast_get_list(ast);
        let mut i: uint32_t = 0;
        i = 0 as uint32_t;
        while i < (*list).children {
            fn_0.expect("non-null function pointer")(
                (&raw mut (*list).child as *mut *mut zend_ast).offset(i as isize)
                    as *mut *mut zend_ast,
                context,
            );
            i = i.wrapping_add(1);
        }
    } else if zend_ast_is_decl(ast) {
        unreachable!();
    } else {
        let mut i_0: uint32_t = 0;
        let mut children: uint32_t = zend_ast_get_num_children(ast);
        i_0 = 0 as uint32_t;
        while i_0 < children {
            fn_0.expect("non-null function pointer")(
                (&raw mut (*ast).child as *mut *mut zend_ast).offset(i_0 as isize)
                    as *mut *mut zend_ast,
                context,
            );
            i_0 = i_0.wrapping_add(1);
        }
    };
}
unsafe extern "C" fn zend_ast_export_str(mut str: *mut smart_str, mut s: *const zend_string) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*s).len {
        let mut c: ::core::ffi::c_uchar = *(&raw const (*s).val as *const ::core::ffi::c_char)
            .offset(i as isize) as ::core::ffi::c_uchar;
        if c as ::core::ffi::c_int == '\'' as i32 || c as ::core::ffi::c_int == '\\' as i32 {
            smart_str_appendc(str, '\\' as i32 as ::core::ffi::c_char);
            smart_str_appendc(str, c as ::core::ffi::c_char);
        } else {
            smart_str_appendc(str, c as ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_ast_export_qstr(
    mut str: *mut smart_str,
    mut quote: ::core::ffi::c_char,
    mut s: *const zend_string,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*s).len {
        let mut c: ::core::ffi::c_uchar = *(&raw const (*s).val as *const ::core::ffi::c_char)
            .offset(i as isize) as ::core::ffi::c_uchar;
        if (c as ::core::ffi::c_int) < ' ' as i32 {
            match c as ::core::ffi::c_int {
                10 => {
                    smart_str_appends(str, b"\\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
                13 => {
                    smart_str_appends(str, b"\\r\0" as *const u8 as *const ::core::ffi::c_char);
                }
                9 => {
                    smart_str_appends(str, b"\\t\0" as *const u8 as *const ::core::ffi::c_char);
                }
                12 => {
                    smart_str_appends(str, b"\\f\0" as *const u8 as *const ::core::ffi::c_char);
                }
                11 => {
                    smart_str_appends(str, b"\\v\0" as *const u8 as *const ::core::ffi::c_char);
                }
                27 => {
                    smart_str_appends(str, b"\\e\0" as *const u8 as *const ::core::ffi::c_char);
                }
                _ => {
                    smart_str_appends(str, b"\\0\0" as *const u8 as *const ::core::ffi::c_char);
                    smart_str_appendc(
                        str,
                        ('0' as i32 + c as ::core::ffi::c_int / 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_char,
                    );
                    smart_str_appendc(
                        str,
                        ('0' as i32 + c as ::core::ffi::c_int % 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_char,
                    );
                }
            }
        } else {
            if c as ::core::ffi::c_int == quote as ::core::ffi::c_int
                || c as ::core::ffi::c_int == '$' as i32
                || c as ::core::ffi::c_int == '\\' as i32
            {
                smart_str_appendc(str, '\\' as i32 as ::core::ffi::c_char);
            }
            smart_str_appendc(str, c as ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_ast_export_quoted_str(mut str: *mut smart_str, mut s: *mut zend_string) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*s).len {
        if (*(&raw mut (*s).val as *mut ::core::ffi::c_char).offset(i as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int)
            < ' ' as i32
        {
            smart_str_appendc(str, '"' as i32 as ::core::ffi::c_char);
            zend_ast_export_qstr(str, '"' as i32 as ::core::ffi::c_char, s);
            smart_str_appendc(str, '"' as i32 as ::core::ffi::c_char);
            return;
        }
        i = i.wrapping_add(1);
    }
    smart_str_appendc(str, '\'' as i32 as ::core::ffi::c_char);
    zend_ast_export_str(str, s);
    smart_str_appendc(str, '\'' as i32 as ::core::ffi::c_char);
}
unsafe extern "C" fn zend_ast_export_indent(
    mut str: *mut smart_str,
    mut indent: ::core::ffi::c_int,
) {
    while indent > 0 as ::core::ffi::c_int {
        smart_str_appends(str, b"    \0" as *const u8 as *const ::core::ffi::c_char);
        indent -= 1;
    }
}
unsafe extern "C" fn zend_ast_export_name(
    mut str: *mut smart_str,
    mut ast: *mut zend_ast,
    mut priority: ::core::ffi::c_int,
    mut indent: ::core::ffi::c_int,
) {
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int {
        let mut zv: *const zval = zend_ast_get_zval(ast);
        if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
            smart_str_append(str, (*zv).value.str_0);
            return;
        }
    }
    zend_ast_export_ex(str, ast, priority, indent);
}
unsafe extern "C" fn zend_ast_export_ns_name(
    mut str: *mut smart_str,
    mut ast: *mut zend_ast,
    mut priority: ::core::ffi::c_int,
    mut indent: ::core::ffi::c_int,
) {
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int {
        let mut zv: *const zval = zend_ast_get_zval(ast);
        if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
            if (*ast).attr as ::core::ffi::c_int == ZEND_NAME_FQ {
                smart_str_appendc(str, '\\' as i32 as ::core::ffi::c_char);
            } else if (*ast).attr as ::core::ffi::c_int == ZEND_NAME_RELATIVE {
                smart_str_appends(
                    str,
                    b"namespace\\\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            smart_str_append(str, (*zv).value.str_0);
            return;
        }
    }
    zend_ast_export_ex(str, ast, priority, indent);
}
unsafe extern "C" fn zend_ast_valid_var_char(mut ch: ::core::ffi::c_char) -> bool {
    let mut c: ::core::ffi::c_uchar = ch as ::core::ffi::c_uchar;
    if c as ::core::ffi::c_int != '_' as i32
        && (c as ::core::ffi::c_int) < 127 as ::core::ffi::c_int
        && ((c as ::core::ffi::c_int) < '0' as i32 || c as ::core::ffi::c_int > '9' as i32)
        && ((c as ::core::ffi::c_int) < 'A' as i32 || c as ::core::ffi::c_int > 'Z' as i32)
        && ((c as ::core::ffi::c_int) < 'a' as i32 || c as ::core::ffi::c_int > 'z' as i32)
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn zend_ast_valid_var_name(
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    let mut c: ::core::ffi::c_uchar = 0;
    let mut i: size_t = 0;
    if crate::zend_type_core::value_is_zero(len) {
        return 0 as ::core::ffi::c_int != 0;
    }
    c = *s.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar;
    if c as ::core::ffi::c_int != '_' as i32
        && (c as ::core::ffi::c_int) < 127 as ::core::ffi::c_int
        && ((c as ::core::ffi::c_int) < 'A' as i32 || c as ::core::ffi::c_int > 'Z' as i32)
        && ((c as ::core::ffi::c_int) < 'a' as i32 || c as ::core::ffi::c_int > 'z' as i32)
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    i = 1 as size_t;
    while i < len {
        c = *s.offset(i as isize) as ::core::ffi::c_uchar;
        if c as ::core::ffi::c_int != '_' as i32
            && (c as ::core::ffi::c_int) < 127 as ::core::ffi::c_int
            && ((c as ::core::ffi::c_int) < '0' as i32 || c as ::core::ffi::c_int > '9' as i32)
            && ((c as ::core::ffi::c_int) < 'A' as i32 || c as ::core::ffi::c_int > 'Z' as i32)
            && ((c as ::core::ffi::c_int) < 'a' as i32 || c as ::core::ffi::c_int > 'z' as i32)
        {
            return 0 as ::core::ffi::c_int != 0;
        }
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn zend_ast_var_needs_braces(mut ch: ::core::ffi::c_char) -> bool {
    return ch as ::core::ffi::c_int == '[' as i32
        || crate::zend_type_core::value_is_nonzero(zend_ast_valid_var_char(ch) as ::core::ffi::c_int);
}
unsafe extern "C" fn zend_ast_export_class_const_name(
    mut str: *mut smart_str,
    mut ast: *mut zend_ast,
    mut indent: ::core::ffi::c_int,
) {
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int {
        let mut zv: *const zval = zend_ast_get_zval(ast);
        if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING
            && zend_ast_valid_var_name(
                &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*zv).value.str_0).len,
            ) as ::core::ffi::c_int
                != 0
            && !((*(*zv).value.str_0).len
                == (**zend_known_strings.offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize)).len
                && zend_binary_strcasecmp(
                    &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*zv).value.str_0).len,
                    &raw mut (**zend_known_strings
                        .offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize))
                    .val as *mut ::core::ffi::c_char,
                    (**zend_known_strings.offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize))
                        .len,
                ) == 0)
        {
            smart_str_append(str, (*zv).value.str_0);
            return;
        }
    }
    smart_str_appendc(str, '{' as i32 as ::core::ffi::c_char);
    zend_ast_export_ex(str, ast, 0 as ::core::ffi::c_int, indent);
    smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
}
unsafe extern "C" fn zend_ast_export_var(
    mut str: *mut smart_str,
    mut ast: *mut zend_ast,
    mut priority: ::core::ffi::c_int,
    mut indent: ::core::ffi::c_int,
) {
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int {
        let mut zv: *mut zval = zend_ast_get_zval(ast) as *mut zval;
        if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING
            && zend_ast_valid_var_name(
                &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*zv).value.str_0).len,
            ) as ::core::ffi::c_int
                != 0
        {
            smart_str_append(str, (*zv).value.str_0);
            return;
        }
    } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_VAR as ::core::ffi::c_int {
        zend_ast_export_ex(str, ast, 0 as ::core::ffi::c_int, indent);
        return;
    }
    smart_str_appendc(str, '{' as i32 as ::core::ffi::c_char);
    zend_ast_export_name(str, ast, 0 as ::core::ffi::c_int, indent);
    smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
}
unsafe extern "C" fn zend_ast_export_list_ex(
    mut str: *mut smart_str,
    mut list: *const zend_ast_list,
    mut separator: bool,
    mut priority: ::core::ffi::c_int,
    mut indent: ::core::ffi::c_int,
    mut children: uint32_t,
) {
    let mut i: uint32_t = 0 as uint32_t;
    while i < children {
        if crate::zend_type_core::value_is_nonzero(i) && crate::zend_type_core::value_is_nonzero(separator as ::core::ffi::c_int) {
            smart_str_appends(str, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        zend_ast_export_ex(
            str,
            *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize),
            priority,
            indent,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_ast_export_list(
    mut str: *mut smart_str,
    mut list: *const zend_ast_list,
    mut separator: bool,
    mut priority: ::core::ffi::c_int,
    mut indent: ::core::ffi::c_int,
) {
    zend_ast_export_list_ex(str, list, separator, priority, indent, (*list).children);
}
unsafe extern "C" fn zend_ast_export_encaps_list(
    mut str: *mut smart_str,
    mut quote: ::core::ffi::c_char,
    mut list: *const zend_ast_list,
    mut indent: ::core::ffi::c_int,
) {
    let mut i: uint32_t = 0 as uint32_t;
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    while i < (*list).children {
        ast = *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize);
        if (*ast).kind as ::core::ffi::c_int == ZEND_AST_ZVAL as ::core::ffi::c_int {
            let mut zv: *const zval = zend_ast_get_zval(ast);
            zend_ast_export_qstr(str, quote, (*zv).value.str_0);
        } else if (*ast).kind as ::core::ffi::c_int == ZEND_AST_VAR as ::core::ffi::c_int
            && (**(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(0 as ::core::ffi::c_int as isize))
            .kind as ::core::ffi::c_int
                == ZEND_AST_ZVAL as ::core::ffi::c_int
            && (i.wrapping_add(1 as uint32_t) == (*list).children
                || (**(&raw const (*list).child as *const *mut zend_ast)
                    .offset(i.wrapping_add(1 as uint32_t) as isize))
                .kind as ::core::ffi::c_int
                    != ZEND_AST_ZVAL as ::core::ffi::c_int
                || !zend_ast_var_needs_braces(
                    *(&raw mut (*(*(zend_ast_get_zval
                        as unsafe extern "C" fn(*mut zend_ast) -> *mut zval)(
                        *(&raw const (*list).child as *const *mut zend_ast)
                            .offset(i.wrapping_add(1 as uint32_t) as isize),
                    ))
                    .value
                    .str_0)
                        .val as *mut ::core::ffi::c_char),
                ))
        {
            zend_ast_export_ex(str, ast, 0 as ::core::ffi::c_int, indent);
        } else {
            smart_str_appendc(str, '{' as i32 as ::core::ffi::c_char);
            zend_ast_export_ex(str, ast, 0 as ::core::ffi::c_int, indent);
            smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_ast_export_name_list_ex(
    mut str: *mut smart_str,
    mut list: *const zend_ast_list,
    mut indent: ::core::ffi::c_int,
    mut separator: *const ::core::ffi::c_char,
) {
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*list).children {
        if crate::zend_type_core::value_is_nonzero(i) {
            smart_str_appends(str, separator);
        }
        zend_ast_export_ns_name(
            str,
            *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize),
            0 as ::core::ffi::c_int,
            indent,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_ast_export_var_list(
    mut str: *mut smart_str,
    mut list: *const zend_ast_list,
    mut indent: ::core::ffi::c_int,
) {
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*list).children {
        if crate::zend_type_core::value_is_nonzero(i) {
            smart_str_appends(str, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        if (**(&raw const (*list).child as *const *mut zend_ast).offset(i as isize)).attr
            as ::core::ffi::c_int & ZEND_BIND_REF != 0
        {
            smart_str_appendc(str, '&' as i32 as ::core::ffi::c_char);
        }
        smart_str_appendc(str, '$' as i32 as ::core::ffi::c_char);
        zend_ast_export_name(
            str,
            *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize),
            20 as ::core::ffi::c_int,
            indent,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_ast_export_stmt(
    mut str: *mut smart_str,
    mut ast: *mut zend_ast,
    mut indent: ::core::ffi::c_int,
) {
    if crate::zend_type_core::ptr_is_absent(ast.is_null()) {
        return;
    }
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_STMT_LIST as ::core::ffi::c_int
        || (*ast).kind as ::core::ffi::c_int == ZEND_AST_TRAIT_ADAPTATIONS as ::core::ffi::c_int
    {
        let mut list: *const zend_ast_list = ast as *const zend_ast_list;
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*list).children {
            ast = *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize);
            zend_ast_export_stmt(str, ast, indent);
            i = i.wrapping_add(1);
        }
    } else {
        zend_ast_export_indent(str, indent);
        zend_ast_export_ex(str, ast, 0 as ::core::ffi::c_int, indent);
        match (*ast).kind as ::core::ffi::c_int {
            279 | 133 | 536 | 533 | 772 | 1024 | 1025 | 68 | 70 | 71 | 539 | 542 | 538 => {}
            774 => {
                let mut first_prop: *const zend_ast = *(&raw mut (*(zend_ast_get_list
                    as unsafe extern "C" fn(*mut zend_ast) -> *mut zend_ast_list)(
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                ))
                .child
                    as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut hook_list: *const zend_ast = *(&raw const (*first_prop).child
                    as *const *mut zend_ast)
                    .offset(3 as ::core::ffi::c_int as isize);
                if crate::zend_type_core::ptr_is_absent(hook_list.is_null()) {
                    smart_str_appendc(str, ';' as i32 as ::core::ffi::c_char);
                }
            }
            _ => {
                smart_str_appendc(str, ';' as i32 as ::core::ffi::c_char);
            }
        }
        smart_str_appendc(str, '\n' as i32 as ::core::ffi::c_char);
    };
}
unsafe extern "C" fn zend_ast_export_if_stmt(
    mut str: *mut smart_str,
    mut list: *const zend_ast_list,
    mut indent: ::core::ffi::c_int,
) {
    let mut i: uint32_t = 0;
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    '_tail_call: loop {
        i = 0 as uint32_t;
        loop {
            if !(i < (*list).children) {
                break '_tail_call;
            }
            ast = *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize);
            if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(0 as ::core::ffi::c_int as isize))
            .is_null()
            {
                if crate::zend_type_core::value_is_zero(i) {
                    smart_str_appends(str, b"if (\0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    zend_ast_export_indent(str, indent);
                    smart_str_appends(
                        str,
                        b"} elseif (\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b") {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_stmt(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    indent + 1 as ::core::ffi::c_int,
                );
            } else {
                zend_ast_export_indent(str, indent);
                smart_str_appends(str, b"} else \0" as *const u8 as *const ::core::ffi::c_char);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                    && (**(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize))
                    .kind as ::core::ffi::c_int
                        == ZEND_AST_IF as ::core::ffi::c_int
                {
                    list = *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *const zend_ast_list;
                    break;
                } else {
                    smart_str_appends(str, b"{\n\0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_stmt(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        indent + 1 as ::core::ffi::c_int,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }
    zend_ast_export_indent(str, indent);
    smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
}
unsafe extern "C" fn zend_ast_export_zval(
    mut str: *mut smart_str,
    mut zv: *const zval,
    mut priority: ::core::ffi::c_int,
    mut indent: ::core::ffi::c_int,
) {
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zv = &raw mut (*(*zv).value.ref_0).val;
    }
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_NULL => {
            smart_str_appends(str, b"null\0" as *const u8 as *const ::core::ffi::c_char);
        }
        IS_FALSE => {
            smart_str_appends(str, b"false\0" as *const u8 as *const ::core::ffi::c_char);
        }
        IS_TRUE => {
            smart_str_appends(str, b"true\0" as *const u8 as *const ::core::ffi::c_char);
        }
        IS_LONG => {
            smart_str_append_long(str, (*zv).value.lval);
        }
        IS_DOUBLE => {
            smart_str_append_double(
                str,
                (*zv).value.dval,
                executor_globals.precision as ::core::ffi::c_int,
                true_0 != 0,
            );
        }
        IS_STRING => {
            zend_ast_export_quoted_str(str, (*zv).value.str_0 as *mut zend_string);
        }
        IS_ARRAY => {
            let mut idx: zend_long = 0;
            let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut first: bool = true_0 != 0;
            smart_str_appendc(str, '[' as i32 as ::core::ffi::c_char);
            let mut __ht: *const HashTable = (*zv).value.arr;
            let mut __h: zend_ulong = 0;
            let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut _idx: uint32_t = 0 as uint32_t;
            let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
            );
            let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
                .offset((_idx as size_t).wrapping_mul(_size) as isize)
                as *mut zval;
            let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
            while crate::zend_type_core::value_is_positive(_count) {
                let mut _z: *mut zval = __z;
                if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    __z = __z.offset(1);
                    __h = _idx as zend_ulong;
                    _idx = _idx.wrapping_add(1);
                } else {
                    let mut _p: *mut Bucket = __z as *mut Bucket;
                    __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                    __h = (*_p).h;
                    __key = (*_p).key as *mut zend_string;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z = (*_z).value.zv as *mut zval;
                    }
                }
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    idx = __h as zend_long;
                    key = __key;
                    val = _z;
                    if first {
                        first = false_0 != 0;
                    } else {
                        smart_str_appends(str, b", \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    if crate::zend_type_core::ptr_is_present(key.is_null()) {
                        zend_ast_export_quoted_str(str, key);
                        smart_str_appends(
                            str,
                            b" => \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        smart_str_append_long(str, idx);
                        smart_str_appends(
                            str,
                            b" => \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    zend_ast_export_zval(str, val, 0 as ::core::ffi::c_int, indent);
                }
                _count = _count.wrapping_sub(1);
            }
            smart_str_appendc(str, ']' as i32 as ::core::ffi::c_char);
        }
        IS_CONSTANT_AST => {
            zend_ast_export_ex(
                str,
                ((*zv).value.ast as *mut ::core::ffi::c_char)
                    .offset(::core::mem::size_of::<zend_ast_ref>() as usize as isize)
                    as *mut zend_ast,
                priority,
                indent,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn zend_ast_export_class_no_header(
    mut str: *mut smart_str,
    mut decl: *const zend_ast_decl,
    mut indent: ::core::ffi::c_int,
) {
    if !(*decl).child[0 as ::core::ffi::c_int as usize].is_null() {
        smart_str_appends(
            str,
            b" extends \0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_ast_export_ns_name(
            str,
            (*decl).child[0 as ::core::ffi::c_int as usize],
            0 as ::core::ffi::c_int,
            indent,
        );
    }
    if !(*decl).child[1 as ::core::ffi::c_int as usize].is_null() {
        smart_str_appends(
            str,
            if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_INTERFACE as uint32_t) {
                b" extends \0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b" implements \0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        zend_ast_export_ex(
            str,
            (*decl).child[1 as ::core::ffi::c_int as usize],
            0 as ::core::ffi::c_int,
            indent,
        );
    }
    smart_str_appends(str, b" {\n\0" as *const u8 as *const ::core::ffi::c_char);
    zend_ast_export_stmt(
        str,
        (*decl).child[2 as ::core::ffi::c_int as usize],
        indent + 1 as ::core::ffi::c_int,
    );
    zend_ast_export_indent(str, indent);
    smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
}
unsafe extern "C" fn zend_ast_export_attribute_group(
    mut str: *mut smart_str,
    mut ast: *mut zend_ast,
    mut indent: ::core::ffi::c_int,
) {
    let mut list: *const zend_ast_list = zend_ast_get_list(ast);
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*list).children {
        let mut attr: *const zend_ast =
            *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize);
        if crate::zend_type_core::value_is_nonzero(i) {
            smart_str_appends(str, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        zend_ast_export_ns_name(
            str,
            *(&raw const (*attr).child as *const *mut zend_ast)
                .offset(0 as ::core::ffi::c_int as isize),
            0 as ::core::ffi::c_int,
            indent,
        );
        if !(*(&raw const (*attr).child as *const *mut zend_ast)
            .offset(1 as ::core::ffi::c_int as isize))
        .is_null()
        {
            smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
            zend_ast_export_ex(
                str,
                *(&raw const (*attr).child as *const *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize),
                0 as ::core::ffi::c_int,
                indent,
            );
            smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_ast_export_attributes(
    mut str: *mut smart_str,
    mut ast: *mut zend_ast,
    mut indent: ::core::ffi::c_int,
    mut newlines: bool,
) {
    let mut list: *const zend_ast_list = zend_ast_get_list(ast);
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < (*list).children {
        smart_str_appends(str, b"#[\0" as *const u8 as *const ::core::ffi::c_char);
        zend_ast_export_attribute_group(
            str,
            *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize),
            indent,
        );
        smart_str_appendc(str, ']' as i32 as ::core::ffi::c_char);
        if newlines {
            smart_str_appendc(str, '\n' as i32 as ::core::ffi::c_char);
            zend_ast_export_indent(str, indent);
        } else {
            smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_ast_export_visibility(
    mut str: *mut smart_str,
    mut flags: uint32_t,
    mut target: zend_modifier_target,
) {
    if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PUBLIC as uint32_t) {
        smart_str_appends(str, b"public \0" as *const u8 as *const ::core::ffi::c_char);
    } else if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PROTECTED as uint32_t) {
        smart_str_appends(
            str,
            b"protected \0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PRIVATE as uint32_t) {
        smart_str_appends(
            str,
            b"private \0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if target as ::core::ffi::c_uint
        == ZEND_MODIFIER_TARGET_PROPERTY as ::core::ffi::c_int as ::core::ffi::c_uint
        || target as ::core::ffi::c_uint
            == ZEND_MODIFIER_TARGET_CPP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PRIVATE_SET as uint32_t) {
            smart_str_appends(
                str,
                b"private(set) \0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PROTECTED_SET as uint32_t) {
            smart_str_appends(
                str,
                b"protected(set) \0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else if crate::zend_type_core::flags_any_set(flags, ZEND_ACC_PUBLIC_SET as uint32_t) {
            smart_str_appends(
                str,
                b"public(set) \0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
}
unsafe extern "C" fn zend_ast_export_type(
    mut str: *mut smart_str,
    mut ast: *mut zend_ast,
    mut indent: ::core::ffi::c_int,
) {
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_TYPE_UNION as ::core::ffi::c_int {
        let mut list: *const zend_ast_list = zend_ast_get_list(ast);
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*list).children {
            if crate::zend_type_core::value_is_nonzero(i) {
                smart_str_appendc(str, '|' as i32 as ::core::ffi::c_char);
            }
            zend_ast_export_type(
                str,
                *(&raw const (*list).child as *const *mut zend_ast).offset(i as isize),
                indent,
            );
            i = i.wrapping_add(1);
        }
        return;
    }
    if (*ast).kind as ::core::ffi::c_int == ZEND_AST_TYPE_INTERSECTION as ::core::ffi::c_int {
        let mut list_0: *const zend_ast_list = zend_ast_get_list(ast);
        let mut i_0: uint32_t = 0 as uint32_t;
        while i_0 < (*list_0).children {
            if crate::zend_type_core::value_is_nonzero(i_0) {
                smart_str_appendc(str, '&' as i32 as ::core::ffi::c_char);
            }
            zend_ast_export_type(
                str,
                *(&raw const (*list_0).child as *const *mut zend_ast).offset(i_0 as isize),
                indent,
            );
            i_0 = i_0.wrapping_add(1);
        }
        return;
    }
    if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_TYPE_NULLABLE) {
        smart_str_appendc(str, '?' as i32 as ::core::ffi::c_char);
    }
    zend_ast_export_ns_name(str, ast, 0 as ::core::ffi::c_int, indent);
}
unsafe extern "C" fn zend_ast_export_hook_list(
    mut str: *mut smart_str,
    mut hook_list: *const zend_ast_list,
    mut indent: ::core::ffi::c_int,
) {
    smart_str_appends(str, b" {\0" as *const u8 as *const ::core::ffi::c_char);
    smart_str_appendc(str, '\n' as i32 as ::core::ffi::c_char);
    indent += 1;
    zend_ast_export_indent(str, indent);
    let mut i: uint32_t = 0 as uint32_t;
    while i < (*hook_list).children {
        let mut hook: *const zend_ast_decl =
            *(&raw const (*hook_list).child as *const *mut zend_ast).offset(i as isize)
                as *const zend_ast_decl;
        if crate::zend_type_core::flags_any_set((*hook).flags, ZEND_ACC_FINAL as uint32_t) {
            smart_str_appends(str, b"final \0" as *const u8 as *const ::core::ffi::c_char);
        }
        if crate::zend_type_core::flags_any_set((*hook).flags, ZEND_ACC_RETURN_REFERENCE as uint32_t) {
            smart_str_appendc(str, '&' as i32 as ::core::ffi::c_char);
        }
        smart_str_append(str, (*hook).name);
        let mut body: *mut zend_ast = (*hook).child[2 as ::core::ffi::c_int as usize];
        if crate::zend_type_core::ptr_is_absent(body.is_null()) {
            smart_str_appendc(str, ';' as i32 as ::core::ffi::c_char);
        } else if (*body).kind as ::core::ffi::c_int
            == ZEND_AST_PROPERTY_HOOK_SHORT_BODY as ::core::ffi::c_int
        {
            smart_str_appends(str, b" => \0" as *const u8 as *const ::core::ffi::c_char);
            zend_ast_export_ex(
                str,
                *(&raw mut (*body).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                0 as ::core::ffi::c_int,
                indent,
            );
            smart_str_appendc(str, ';' as i32 as ::core::ffi::c_char);
        } else {
            smart_str_appends(str, b" {\n\0" as *const u8 as *const ::core::ffi::c_char);
            zend_ast_export_stmt(str, body, indent + 1 as ::core::ffi::c_int);
            zend_ast_export_indent(str, indent);
            smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
        }
        if i < (*hook_list).children.wrapping_sub(1 as uint32_t) {
            smart_str_appendc(str, '\n' as i32 as ::core::ffi::c_char);
            zend_ast_export_indent(str, indent);
        }
        i = i.wrapping_add(1);
    }
    smart_str_appendc(str, '\n' as i32 as ::core::ffi::c_char);
    indent -= 1;
    zend_ast_export_indent(str, indent);
    smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
}
unsafe extern "C" fn zend_ast_export_ex(
    mut str: *mut smart_str,
    mut ast: *mut zend_ast,
    mut priority: ::core::ffi::c_int,
    mut indent: ::core::ffi::c_int,
) {
    let mut default_value: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut ast_list: *mut zend_ast_list = ::core::ptr::null_mut::<zend_ast_list>();
    let mut current_block: u64;
    let mut decl: *const zend_ast_decl = ::core::ptr::null::<zend_ast_decl>();
    let mut p: ::core::ffi::c_int = 0;
    let mut pl: ::core::ffi::c_int = 0;
    let mut pr: ::core::ffi::c_int = 0;
    let mut op: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    loop {
        if crate::zend_type_core::ptr_is_absent(ast.is_null()) {
            return;
        }
        match (*ast).kind as ::core::ffi::c_int {
            64 => {
                zend_ast_export_zval(str, zend_ast_get_zval(ast), priority, indent);
                current_block = 1873702688151070597;
                break;
            }
            65 => {
                let mut name: *mut zend_string =
                    zend_ast_get_constant_name(ast) as *mut zend_string;
                smart_str_appendl(
                    str,
                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                    (*name).len,
                );
                current_block = 1873702688151070597;
                break;
            }
            66 => {
                smart_str_appends(
                    str,
                    b"Closure(\0" as *const u8 as *const ::core::ffi::c_char,
                );
                smart_str_append(str, (*(*zend_ast_get_op_array(ast)).op_array).function_name);
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            2 => {
                smart_str_appendl(
                    str,
                    b"__CLASS__\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                current_block = 1873702688151070597;
                break;
            }
            67 => {
                unreachable!();
            }
            68 | 69 | 72 | 70 => {
                decl = ast as *const zend_ast_decl;
                if (*decl).kind as ::core::ffi::c_int == ZEND_AST_ARROW_FUNC as ::core::ffi::c_int
                    && crate::zend_type_core::flags_any_set((*decl).attr as ::core::ffi::c_int, ZEND_PARENTHESIZED_ARROW_FUNC)
                {
                    smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                }
                if !(*decl).child[4 as ::core::ffi::c_int as usize].is_null() {
                    let mut newlines: bool = !((*ast).kind as ::core::ffi::c_int
                        == ZEND_AST_CLOSURE as ::core::ffi::c_int
                        || (*ast).kind as ::core::ffi::c_int
                            == ZEND_AST_ARROW_FUNC as ::core::ffi::c_int);
                    zend_ast_export_attributes(
                        str,
                        (*decl).child[4 as ::core::ffi::c_int as usize],
                        indent,
                        newlines,
                    );
                }
                zend_ast_export_visibility(str, (*decl).flags, ZEND_MODIFIER_TARGET_METHOD);
                if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_STATIC as uint32_t) {
                    smart_str_appends(str, b"static \0" as *const u8 as *const ::core::ffi::c_char);
                }
                if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_ABSTRACT as uint32_t) {
                    smart_str_appends(
                        str,
                        b"abstract \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_FINAL as uint32_t) {
                    smart_str_appends(str, b"final \0" as *const u8 as *const ::core::ffi::c_char);
                }
                if (*decl).kind as ::core::ffi::c_int == ZEND_AST_ARROW_FUNC as ::core::ffi::c_int {
                    smart_str_appends(str, b"fn\0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    smart_str_appends(
                        str,
                        b"function \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_RETURN_REFERENCE as uint32_t) {
                    smart_str_appendc(str, '&' as i32 as ::core::ffi::c_char);
                }
                if (*ast).kind as ::core::ffi::c_int != ZEND_AST_CLOSURE as ::core::ffi::c_int
                    && (*ast).kind as ::core::ffi::c_int
                        != ZEND_AST_ARROW_FUNC as ::core::ffi::c_int
                {
                    smart_str_appendl(
                        str,
                        &raw mut (*(*decl).name).val as *mut ::core::ffi::c_char,
                        (*(*decl).name).len,
                    );
                }
                smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    (*decl).child[0 as ::core::ffi::c_int as usize],
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    (*decl).child[1 as ::core::ffi::c_int as usize],
                    0 as ::core::ffi::c_int,
                    indent,
                );
                if !(*decl).child[3 as ::core::ffi::c_int as usize].is_null() {
                    smart_str_appends(str, b": \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_type(
                        str,
                        (*decl).child[3 as ::core::ffi::c_int as usize],
                        indent,
                    );
                }
                if !(*decl).child[2 as ::core::ffi::c_int as usize].is_null() {
                    current_block = 10758786907990354186;
                    break;
                } else {
                    current_block = 15512526488502093901;
                    break;
                }
            }
            71 => {
                decl = ast as *const zend_ast_decl;
                if !(*decl).child[3 as ::core::ffi::c_int as usize].is_null() {
                    zend_ast_export_attributes(
                        str,
                        (*decl).child[3 as ::core::ffi::c_int as usize],
                        indent,
                        1 as ::core::ffi::c_int != 0,
                    );
                }
                if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_INTERFACE as uint32_t) {
                    smart_str_appends(
                        str,
                        b"interface \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_TRAIT as uint32_t) {
                    smart_str_appends(str, b"trait \0" as *const u8 as *const ::core::ffi::c_char);
                } else if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_ENUM as uint32_t) {
                    smart_str_appends(str, b"enum \0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_EXPLICIT_ABSTRACT_CLASS as uint32_t) {
                        smart_str_appends(
                            str,
                            b"abstract \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_FINAL as uint32_t) {
                        smart_str_appends(
                            str,
                            b"final \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_READONLY_CLASS as uint32_t) {
                        smart_str_appends(
                            str,
                            b"readonly \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    smart_str_appends(str, b"class \0" as *const u8 as *const ::core::ffi::c_char);
                }
                smart_str_appendl(
                    str,
                    &raw mut (*(*decl).name).val as *mut ::core::ffi::c_char,
                    (*(*decl).name).len,
                );
                if crate::zend_type_core::flags_any_set((*decl).flags, ZEND_ACC_ENUM as uint32_t)
                    && !(*decl).child[4 as ::core::ffi::c_int as usize].is_null()
                {
                    smart_str_appends(str, b": \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_type(
                        str,
                        (*decl).child[4 as ::core::ffi::c_int as usize],
                        indent,
                    );
                }
                zend_ast_export_class_no_header(str, decl, indent);
                smart_str_appendc(str, '\n' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            128 | 131 | 136 => {
                current_block = 1936400092810836210;
                break;
            }
            129 => {
                smart_str_appendc(str, '[' as i32 as ::core::ffi::c_char);
                zend_ast_export_list(
                    str,
                    zend_ast_get_list(ast),
                    1 as ::core::ffi::c_int != 0,
                    20 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ']' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            130 => {
                smart_str_appendc(str, '"' as i32 as ::core::ffi::c_char);
                zend_ast_export_encaps_list(
                    str,
                    '"' as i32 as ::core::ffi::c_char,
                    zend_ast_get_list(ast),
                    indent,
                );
                smart_str_appendc(str, '"' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            132 | 142 => {
                zend_ast_export_stmt(str, ast, indent);
                current_block = 1873702688151070597;
                break;
            }
            133 => {
                zend_ast_export_if_stmt(str, zend_ast_get_list(ast), indent);
                current_block = 1873702688151070597;
                break;
            }
            134 | 135 | 148 => {
                zend_ast_export_list(
                    str,
                    zend_ast_get_list(ast),
                    0 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            137 => {
                smart_str_appends(str, b" use(\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_var_list(str, zend_ast_get_list(ast), indent);
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            774 => {
                let mut type_ast: *mut zend_ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut prop_ast: *mut zend_ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(2 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_attributes(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(2 as ::core::ffi::c_int as isize),
                        indent,
                        1 as ::core::ffi::c_int != 0,
                    );
                }
                zend_ast_export_visibility(
                    str,
                    (*ast).attr as uint32_t,
                    ZEND_MODIFIER_TARGET_PROPERTY,
                );
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_STATIC) {
                    smart_str_appends(str, b"static \0" as *const u8 as *const ::core::ffi::c_char);
                }
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_ABSTRACT) {
                    smart_str_appends(
                        str,
                        b"abstract \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_FINAL) {
                    smart_str_appends(str, b"final \0" as *const u8 as *const ::core::ffi::c_char);
                }
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_READONLY) {
                    smart_str_appends(
                        str,
                        b"readonly \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if crate::zend_type_core::ptr_is_present(type_ast.is_null()) {
                    zend_ast_export_type(str, type_ast, indent);
                    smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
                }
                ast = prop_ast;
                current_block = 1936400092810836210;
                break;
            }
            139 => {
                ast_list = zend_ast_get_list(ast);
                if (**(&raw mut (*ast_list).child as *mut *mut zend_ast)
                    .offset((*ast_list).children.wrapping_sub(1 as uint32_t) as isize))
                .kind as ::core::ffi::c_int
                    == ZEND_AST_ATTRIBUTE_LIST as ::core::ffi::c_int
                {
                    current_block = 3951782611973701285;
                    break;
                } else {
                    current_block = 9073771928613846474;
                    break;
                }
            }
            776 => {
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_attributes(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        indent,
                        1 as ::core::ffi::c_int != 0,
                    );
                }
                zend_ast_export_visibility(
                    str,
                    (*ast).attr as uint32_t,
                    ZEND_MODIFIER_TARGET_CONSTANT,
                );
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_FINAL) {
                    smart_str_appends(str, b"final \0" as *const u8 as *const ::core::ffi::c_char);
                }
                smart_str_appends(str, b"const \0" as *const u8 as *const ::core::ffi::c_char);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(2 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_type(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(2 as ::core::ffi::c_int as isize),
                        indent,
                    );
                    smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
                }
                ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize);
                current_block = 1936400092810836210;
                break;
            }
            141 => {
                zend_ast_export_name_list_ex(
                    str,
                    zend_ast_get_list(ast),
                    indent,
                    b", \0" as *const u8 as *const ::core::ffi::c_char,
                );
                current_block = 1873702688151070597;
                break;
            }
            143 => {
                smart_str_appends(str, b"use \0" as *const u8 as *const ::core::ffi::c_char);
                if (*ast).attr as ::core::ffi::c_int == ZEND_SYMBOL_FUNCTION {
                    smart_str_appends(
                        str,
                        b"function \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else if (*ast).attr as ::core::ffi::c_int == ZEND_SYMBOL_CONST {
                    smart_str_appends(str, b"const \0" as *const u8 as *const ::core::ffi::c_char);
                }
                current_block = 1936400092810836210;
                break;
            }
            0 => match (*ast).attr as ::core::ffi::c_int {
                346 => {
                    current_block = 16077153431071379266;
                    break;
                }
                347 => {
                    current_block = 5151888778912688305;
                    break;
                }
                348 => {
                    current_block = 4871270227279186910;
                    break;
                }
                350 => {
                    current_block = 14957879348977399331;
                    break;
                }
                351 => {
                    current_block = 8880031775101799352;
                    break;
                }
                352 => {
                    current_block = 10265166559088591044;
                    break;
                }
                353 => {
                    current_block = 1228639923084383292;
                    break;
                }
                354 => {
                    current_block = 18139099716546303047;
                    break;
                }
                349 => {
                    current_block = 919396821984190499;
                    break;
                }
                _ => {
                    current_block = 2753133662530347247;
                    break;
                }
            },
            1 => match (*ast).attr as ::core::ffi::c_int & !ZEND_TYPE_NULLABLE {
                IS_ARRAY => {
                    current_block = 6644752249785531703;
                    break;
                }
                IS_CALLABLE => {
                    current_block = 6880299496751257707;
                    break;
                }
                IS_STATIC => {
                    current_block = 12340735794550998254;
                    break;
                }
                IS_MIXED => {
                    current_block = 10996290961880923853;
                    break;
                }
                _ => {
                    current_block = 15460335529902564985;
                    break;
                }
            },
            256 => {
                smart_str_appendc(str, '$' as i32 as ::core::ffi::c_char);
                zend_ast_export_var(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            257 => {
                zend_ast_export_ns_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            258 => {
                smart_str_appends(str, b"...\0" as *const u8 as *const ::core::ffi::c_char);
                ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize);
                continue;
            }
            259 => {
                op = b"+\0" as *const u8 as *const ::core::ffi::c_char;
                p = 240 as ::core::ffi::c_int;
                pl = 241 as ::core::ffi::c_int;
                current_block = 15850993100674139741;
                break;
            }
            260 => {
                op = b"-\0" as *const u8 as *const ::core::ffi::c_char;
                p = 240 as ::core::ffi::c_int;
                pl = 241 as ::core::ffi::c_int;
                current_block = 15850993100674139741;
                break;
            }
            261 => match (*ast).attr as ::core::ffi::c_int {
                IS_NULL => {
                    current_block = 7142959534011586167;
                    break;
                }
                _IS_BOOL => {
                    current_block = 17170253997621722914;
                    break;
                }
                IS_LONG => {
                    current_block = 8499731551232998623;
                    break;
                }
                IS_DOUBLE => {
                    current_block = 6091595930016798176;
                    break;
                }
                IS_STRING => {
                    current_block = 11510301253690344784;
                    break;
                }
                IS_ARRAY => {
                    current_block = 1622976744501948573;
                    break;
                }
                IS_OBJECT => {
                    current_block = 15905385608785565022;
                    break;
                }
                _ => {
                    current_block = 3039290801661258565;
                    break;
                }
            },
            262 => {
                op = b"(void)\0" as *const u8 as *const ::core::ffi::c_char;
                p = 240 as ::core::ffi::c_int;
                pl = 241 as ::core::ffi::c_int;
                current_block = 15850993100674139741;
                break;
            }
            263 => {
                op = b"empty\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 15874138504187915606;
                break;
            }
            264 => {
                op = b"isset\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 15874138504187915606;
                break;
            }
            265 => {
                op = b"@\0" as *const u8 as *const ::core::ffi::c_char;
                p = 240 as ::core::ffi::c_int;
                pl = 241 as ::core::ffi::c_int;
                current_block = 15850993100674139741;
                break;
            }
            266 => {
                smart_str_appendc(str, '`' as i32 as ::core::ffi::c_char);
                if (**(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .kind as ::core::ffi::c_int
                    == ZEND_AST_ENCAPS_LIST as ::core::ffi::c_int
                {
                    zend_ast_export_encaps_list(
                        str,
                        '`' as i32 as ::core::ffi::c_char,
                        zend_ast_get_list(
                            *(&raw mut (*ast).child as *mut *mut zend_ast)
                                .offset(0 as ::core::ffi::c_int as isize),
                        ),
                        indent,
                    );
                } else {
                    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
                    zv = zend_ast_get_zval(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                    ) as *mut zval;
                    zend_ast_export_qstr(str, '`' as i32 as ::core::ffi::c_char, (*zv).value.str_0);
                }
                smart_str_appendc(str, '`' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            267 => {
                op = b"print \0" as *const u8 as *const ::core::ffi::c_char;
                p = 60 as ::core::ffi::c_int;
                pl = 61 as ::core::ffi::c_int;
                current_block = 15850993100674139741;
                break;
            }
            268 => match (*ast).attr as ::core::ffi::c_int {
                ZEND_INCLUDE_ONCE => {
                    current_block = 7986280648684494582;
                    break;
                }
                ZEND_INCLUDE => {
                    current_block = 2674984171342855654;
                    break;
                }
                ZEND_REQUIRE_ONCE => {
                    current_block = 8291680902000829970;
                    break;
                }
                ZEND_REQUIRE => {
                    current_block = 17836586256320518600;
                    break;
                }
                ZEND_EVAL => {
                    current_block = 5570191647560941737;
                    break;
                }
                _ => {
                    current_block = 13057446286048001705;
                    break;
                }
            },
            269 => match (*ast).attr as ::core::ffi::c_int {
                ZEND_BW_NOT => {
                    current_block = 573237344297737569;
                    break;
                }
                ZEND_BOOL_NOT => {
                    current_block = 15712984148872257586;
                    break;
                }
                _ => {
                    current_block = 17953415439521115509;
                    break;
                }
            },
            270 => {
                op = b"++\0" as *const u8 as *const ::core::ffi::c_char;
                p = 240 as ::core::ffi::c_int;
                pl = 241 as ::core::ffi::c_int;
                current_block = 15850993100674139741;
                break;
            }
            271 => {
                op = b"--\0" as *const u8 as *const ::core::ffi::c_char;
                p = 240 as ::core::ffi::c_int;
                pl = 241 as ::core::ffi::c_int;
                current_block = 15850993100674139741;
                break;
            }
            272 => {
                op = b"++\0" as *const u8 as *const ::core::ffi::c_char;
                p = 240 as ::core::ffi::c_int;
                pl = 241 as ::core::ffi::c_int;
                current_block = 8847142166550999787;
                break;
            }
            273 => {
                op = b"--\0" as *const u8 as *const ::core::ffi::c_char;
                p = 240 as ::core::ffi::c_int;
                pl = 241 as ::core::ffi::c_int;
                current_block = 8847142166550999787;
                break;
            }
            276 => {
                op = b"global\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 4789339745677033204;
            }
            277 => {
                op = b"unset\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 15874138504187915606;
                break;
            }
            278 => {
                op = b"return\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 4789339745677033204;
            }
            279 => {
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ':' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            280 => {
                smart_str_appendc(str, '&' as i32 as ::core::ffi::c_char);
                ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize);
                continue;
            }
            281 => {
                op = b"__HALT_COMPILER()\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 17463774527146793400;
                break;
            }
            282 => {
                op = b"echo\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 4789339745677033204;
            }
            283 => {
                op = b"throw\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 4789339745677033204;
            }
            284 => {
                smart_str_appends(str, b"goto \0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            285 => {
                op = b"break\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 4789339745677033204;
            }
            286 => {
                op = b"continue\0" as *const u8 as *const ::core::ffi::c_char;
                current_block = 4789339745677033204;
            }
            512 => {
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    260 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, '[' as i32 as ::core::ffi::c_char);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                smart_str_appendc(str, ']' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            513 | 514 => {
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(
                    str,
                    if (*ast).kind as ::core::ffi::c_int
                        == ZEND_AST_NULLSAFE_PROP as ::core::ffi::c_int
                    {
                        b"?->\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"->\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                zend_ast_export_var(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            515 => {
                zend_ast_export_ns_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b"::$\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_var(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            516 => {
                let mut left: *mut zend_ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize);
                if (*left).kind as ::core::ffi::c_int == ZEND_AST_ARROW_FUNC as ::core::ffi::c_int
                    || (*left).kind as ::core::ffi::c_int == ZEND_AST_CLOSURE as ::core::ffi::c_int
                {
                    smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                    zend_ast_export_ns_name(str, left, 0 as ::core::ffi::c_int, indent);
                    smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                } else {
                    zend_ast_export_ns_name(str, left, 0 as ::core::ffi::c_int, indent);
                }
                smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            550 => {
                smart_str_append(
                    str,
                    (*zend_ast_get_zval(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                    ))
                    .value
                    .str_0,
                );
                smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            3 => {
                smart_str_appends(str, b"...\0" as *const u8 as *const ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            517 => {
                zend_ast_export_ns_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b"::\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_class_const_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            275 => {
                if (*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    match (*ast).attr as ::core::ffi::c_int {
                        ZEND_FETCH_CLASS_SELF => {
                            smart_str_append(
                                str,
                                *zend_known_strings
                                    .offset(ZEND_STR_SELF as ::core::ffi::c_int as isize),
                            );
                        }
                        ZEND_FETCH_CLASS_PARENT => {
                            smart_str_append(
                                str,
                                *zend_known_strings
                                    .offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    zend_ast_export_ns_name(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                smart_str_appends(str, b"::class\0" as *const u8 as *const ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            518 => {
                op = b" = \0" as *const u8 as *const ::core::ffi::c_char;
                p = 90 as ::core::ffi::c_int;
                pl = 91 as ::core::ffi::c_int;
                pr = 90 as ::core::ffi::c_int;
                current_block = 3170247743876347290;
                break;
            }
            519 => {
                op = b" =& \0" as *const u8 as *const ::core::ffi::c_char;
                p = 90 as ::core::ffi::c_int;
                pl = 91 as ::core::ffi::c_int;
                pr = 90 as ::core::ffi::c_int;
                current_block = 3170247743876347290;
                break;
            }
            520 => match (*ast).attr as ::core::ffi::c_int {
                ZEND_ADD => {
                    current_block = 15752106442776732052;
                    break;
                }
                ZEND_SUB => {
                    current_block = 1091589840091910776;
                    break;
                }
                ZEND_MUL => {
                    current_block = 9032728402242067558;
                    break;
                }
                ZEND_DIV => {
                    current_block = 15451600762152631869;
                    break;
                }
                ZEND_MOD => {
                    current_block = 12467499376334016911;
                    break;
                }
                ZEND_SL => {
                    current_block = 166025003974853318;
                    break;
                }
                ZEND_SR => {
                    current_block = 583050819838508811;
                    break;
                }
                ZEND_CONCAT => {
                    current_block = 6370352200643422387;
                    break;
                }
                ZEND_BW_OR => {
                    current_block = 17717764135671659597;
                    break;
                }
                ZEND_BW_AND => {
                    current_block = 17980238584994315532;
                    break;
                }
                ZEND_BW_XOR => {
                    current_block = 17805278019125751582;
                    break;
                }
                ZEND_POW => {
                    current_block = 107893022332852760;
                    break;
                }
                _ => {
                    current_block = 8997798430247862213;
                    break;
                }
            },
            531 => {
                op = b" ??= \0" as *const u8 as *const ::core::ffi::c_char;
                p = 90 as ::core::ffi::c_int;
                pl = 91 as ::core::ffi::c_int;
                pr = 90 as ::core::ffi::c_int;
                current_block = 3170247743876347290;
                break;
            }
            521 => match (*ast).attr as ::core::ffi::c_int {
                ZEND_ADD => {
                    current_block = 10800801741953260091;
                    break;
                }
                ZEND_SUB => {
                    current_block = 13752454990775524574;
                    break;
                }
                ZEND_MUL => {
                    current_block = 10435042142024407134;
                    break;
                }
                ZEND_DIV => {
                    current_block = 7419013994347863417;
                    break;
                }
                ZEND_MOD => {
                    current_block = 4479675968943646228;
                    break;
                }
                ZEND_SL => {
                    current_block = 3407993898096344868;
                    break;
                }
                ZEND_SR => {
                    current_block = 6031918995612662703;
                    break;
                }
                ZEND_CONCAT => {
                    current_block = 6335071251550267427;
                    break;
                }
                ZEND_BW_OR => {
                    current_block = 1863993923982565458;
                    break;
                }
                ZEND_BW_AND => {
                    current_block = 9733005882474406399;
                    break;
                }
                ZEND_BW_XOR => {
                    current_block = 10472996458323577595;
                    break;
                }
                ZEND_IS_IDENTICAL => {
                    current_block = 12253497932303007810;
                    break;
                }
                ZEND_IS_NOT_IDENTICAL => {
                    current_block = 6861181574786303139;
                    break;
                }
                ZEND_IS_EQUAL => {
                    current_block = 14410773951667535844;
                    break;
                }
                ZEND_IS_NOT_EQUAL => {
                    current_block = 4014953649076014837;
                    break;
                }
                ZEND_IS_SMALLER => {
                    current_block = 7095713685536014726;
                    break;
                }
                ZEND_IS_SMALLER_OR_EQUAL => {
                    current_block = 4628801227340634442;
                    break;
                }
                ZEND_POW => {
                    current_block = 12606395348786443986;
                    break;
                }
                ZEND_BOOL_XOR => {
                    current_block = 10325342238833500232;
                    break;
                }
                ZEND_SPACESHIP => {
                    current_block = 3509629950308138630;
                    break;
                }
                _ => {
                    current_block = 5482129467319465949;
                    break;
                }
            },
            522 => {
                op = b" > \0" as *const u8 as *const ::core::ffi::c_char;
                p = 180 as ::core::ffi::c_int;
                pl = 181 as ::core::ffi::c_int;
                pr = 181 as ::core::ffi::c_int;
                current_block = 3170247743876347290;
                break;
            }
            523 => {
                op = b" >= \0" as *const u8 as *const ::core::ffi::c_char;
                p = 180 as ::core::ffi::c_int;
                pl = 181 as ::core::ffi::c_int;
                pr = 181 as ::core::ffi::c_int;
                current_block = 3170247743876347290;
                break;
            }
            524 => {
                op = b" && \0" as *const u8 as *const ::core::ffi::c_char;
                p = 130 as ::core::ffi::c_int;
                pl = 130 as ::core::ffi::c_int;
                pr = 131 as ::core::ffi::c_int;
                current_block = 3170247743876347290;
                break;
            }
            525 => {
                op = b" || \0" as *const u8 as *const ::core::ffi::c_char;
                p = 120 as ::core::ffi::c_int;
                pl = 120 as ::core::ffi::c_int;
                pr = 121 as ::core::ffi::c_int;
                current_block = 3170247743876347290;
                break;
            }
            551 => {
                op = b" |> \0" as *const u8 as *const ::core::ffi::c_char;
                p = 183 as ::core::ffi::c_int;
                pl = 183 as ::core::ffi::c_int;
                pr = 184 as ::core::ffi::c_int;
                current_block = 3170247743876347290;
                break;
            }
            526 => {
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        80 as ::core::ffi::c_int,
                        indent,
                    );
                    smart_str_appends(str, b" => \0" as *const u8 as *const ::core::ffi::c_char);
                }
                if crate::zend_type_core::value_is_nonzero((*ast).attr) {
                    smart_str_appendc(str, '&' as i32 as ::core::ffi::c_char);
                }
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    80 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            527 => {
                smart_str_appends(str, b"new \0" as *const u8 as *const ::core::ffi::c_char);
                if (**(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .kind as ::core::ffi::c_int
                    == ZEND_AST_CLASS as ::core::ffi::c_int
                {
                    let mut decl_0: *const zend_ast_decl = *(&raw mut (*ast).child
                        as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *const zend_ast_decl;
                    if !(*decl_0).child[3 as ::core::ffi::c_int as usize].is_null() {
                        zend_ast_export_attributes(
                            str,
                            (*decl_0).child[3 as ::core::ffi::c_int as usize],
                            indent,
                            0 as ::core::ffi::c_int != 0,
                        );
                    }
                    if crate::zend_type_core::flags_any_set((*decl_0).flags, ZEND_ACC_READONLY_CLASS as uint32_t) {
                        smart_str_appends(
                            str,
                            b"readonly \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    smart_str_appends(str, b"class\0" as *const u8 as *const ::core::ffi::c_char);
                    if !zend_ast_is_list(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                    ) || (*zend_ast_get_list(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                    ))
                    .children
                        != 0
                    {
                        smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                        zend_ast_export_ex(
                            str,
                            *(&raw mut (*ast).child as *mut *mut zend_ast)
                                .offset(1 as ::core::ffi::c_int as isize),
                            0 as ::core::ffi::c_int,
                            indent,
                        );
                        smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                    }
                    zend_ast_export_class_no_header(str, decl_0, indent);
                } else {
                    zend_ast_export_ns_name(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                    smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                    smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                }
                current_block = 1873702688151070597;
                break;
            }
            528 => {
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(
                    str,
                    b" instanceof \0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_ast_export_ns_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            529 => {
                if priority > 70 as ::core::ffi::c_int {
                    smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                }
                smart_str_appends(str, b"yield \0" as *const u8 as *const ::core::ffi::c_char);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize))
                    .is_null()
                    {
                        zend_ast_export_ex(
                            str,
                            *(&raw mut (*ast).child as *mut *mut zend_ast)
                                .offset(1 as ::core::ffi::c_int as isize),
                            70 as ::core::ffi::c_int,
                            indent,
                        );
                        smart_str_appends(
                            str,
                            b" => \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                        70 as ::core::ffi::c_int,
                        indent,
                    );
                }
                if priority > 70 as ::core::ffi::c_int {
                    smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                }
                current_block = 1873702688151070597;
                break;
            }
            274 => {
                op = b"yield from \0" as *const u8 as *const ::core::ffi::c_char;
                p = 85 as ::core::ffi::c_int;
                pl = 86 as ::core::ffi::c_int;
                current_block = 15850993100674139741;
                break;
            }
            530 => {
                op = b" ?? \0" as *const u8 as *const ::core::ffi::c_char;
                p = 110 as ::core::ffi::c_int;
                pl = 111 as ::core::ffi::c_int;
                pr = 110 as ::core::ffi::c_int;
                current_block = 3170247743876347290;
                break;
            }
            532 => {
                smart_str_appends(
                    str,
                    b"static $\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                p = 1 as ::core::ffi::c_int;
                current_block = 6216253637102085376;
            }
            533 => {
                smart_str_appends(str, b"while (\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b") {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_stmt(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    indent + 1 as ::core::ffi::c_int,
                );
                zend_ast_export_indent(str, indent);
                smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            534 => {
                smart_str_appends(str, b"do {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_stmt(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    indent + 1 as ::core::ffi::c_int,
                );
                zend_ast_export_indent(str, indent);
                smart_str_appends(
                    str,
                    b"} while (\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            535 => {
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b"if (\0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                    smart_str_appends(str, b") {\n\0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_stmt(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        indent + 1 as ::core::ffi::c_int,
                    );
                } else {
                    smart_str_appends(
                        str,
                        b"else {\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    zend_ast_export_stmt(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        indent + 1 as ::core::ffi::c_int,
                    );
                }
                zend_ast_export_indent(str, indent);
                smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            536 => {
                smart_str_appends(
                    str,
                    b"switch (\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b") {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent + 1 as ::core::ffi::c_int,
                );
                zend_ast_export_indent(str, indent);
                smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            537 => {
                zend_ast_export_indent(str, indent);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b"case \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                    smart_str_appends(str, b":\n\0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    smart_str_appends(
                        str,
                        b"default:\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                zend_ast_export_stmt(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    indent + 1 as ::core::ffi::c_int,
                );
                current_block = 1873702688151070597;
                break;
            }
            547 => {
                smart_str_appends(str, b"match (\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b") {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent + 1 as ::core::ffi::c_int,
                );
                zend_ast_export_indent(str, indent);
                smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            548 => {
                zend_ast_export_indent(str, indent);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_list(
                        str,
                        zend_ast_get_list(
                            *(&raw mut (*ast).child as *mut *mut zend_ast)
                                .offset(0 as ::core::ffi::c_int as isize),
                        ),
                        1 as ::core::ffi::c_int != 0,
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                    smart_str_appends(str, b" => \0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    smart_str_appends(
                        str,
                        b"default => \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                smart_str_appends(str, b",\n\0" as *const u8 as *const ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            538 => {
                smart_str_appends(
                    str,
                    b"declare(\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_ast_export_list(
                    str,
                    zend_ast_get_list(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                    ),
                    1 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b" {\n\0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_stmt(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        indent + 1 as ::core::ffi::c_int,
                    );
                    zend_ast_export_indent(str, indent);
                    smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                } else {
                    smart_str_appendc(str, ';' as i32 as ::core::ffi::c_char);
                }
                current_block = 1873702688151070597;
                break;
            }
            1027 => {
                smart_str_appendc(str, '$' as i32 as ::core::ffi::c_char);
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                default_value = *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize);
                if crate::zend_type_core::ptr_is_present(default_value.is_null()) {
                    smart_str_appends(str, b" = \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        default_value,
                        0 as ::core::ffi::c_int,
                        indent + 1 as ::core::ffi::c_int,
                    );
                }
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(3 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_hook_list(
                        str,
                        zend_ast_get_list(
                            *(&raw mut (*ast).child as *mut *mut zend_ast)
                                .offset(3 as ::core::ffi::c_int as isize),
                        ),
                        indent,
                    );
                }
                current_block = 1873702688151070597;
                break;
            }
            775 => {
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                p = 1 as ::core::ffi::c_int;
                current_block = 6216253637102085376;
            }
            539 => {
                smart_str_appends(str, b"use \0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b" {\n\0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent + 1 as ::core::ffi::c_int,
                    );
                    zend_ast_export_indent(str, indent);
                    smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                } else {
                    smart_str_appendc(str, ';' as i32 as ::core::ffi::c_char);
                }
                current_block = 1873702688151070597;
                break;
            }
            540 => {
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(
                    str,
                    b" insteadof \0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            541 => {
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_ns_name(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                    smart_str_appends(str, b"::\0" as *const u8 as *const ::core::ffi::c_char);
                }
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                current_block = 1873702688151070597;
                break;
            }
            542 => {
                smart_str_appends(
                    str,
                    b"namespace\0" as *const u8 as *const ::core::ffi::c_char,
                );
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
                    zend_ast_export_name(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b" {\n\0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_stmt(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        indent + 1 as ::core::ffi::c_int,
                    );
                    zend_ast_export_indent(str, indent);
                    smart_str_appends(str, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    smart_str_appendc(str, ';' as i32 as ::core::ffi::c_char);
                }
                current_block = 1873702688151070597;
                break;
            }
            543 => {
                if (*ast).attr as ::core::ffi::c_int == ZEND_SYMBOL_FUNCTION {
                    smart_str_appends(
                        str,
                        b"function \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else if (*ast).attr as ::core::ffi::c_int == ZEND_SYMBOL_CONST {
                    smart_str_appends(str, b"const \0" as *const u8 as *const ::core::ffi::c_char);
                }
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b" as \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_name(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                current_block = 1873702688151070597;
                break;
            }
            544 => {
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_PUBLIC) {
                    smart_str_appends(
                        str,
                        b" as public\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_PROTECTED) {
                    smart_str_appends(
                        str,
                        b" as protected\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_PRIVATE) {
                    smart_str_appends(
                        str,
                        b" as private\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b" as\0" as *const u8 as *const ::core::ffi::c_char);
                }
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
                    zend_ast_export_name(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                current_block = 1873702688151070597;
                break;
            }
            549 => {
                smart_str_append(
                    str,
                    zend_ast_get_str(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                    ),
                );
                smart_str_appends(str, b": \0" as *const u8 as *const ::core::ffi::c_char);
                ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize);
                continue;
            }
            545 => {
                smart_str_appends(str, b"use \0" as *const u8 as *const ::core::ffi::c_char);
                if (*ast).attr as ::core::ffi::c_int == ZEND_SYMBOL_FUNCTION {
                    smart_str_appends(
                        str,
                        b"function \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else if (*ast).attr as ::core::ffi::c_int == ZEND_SYMBOL_CONST {
                    smart_str_appends(str, b"const \0" as *const u8 as *const ::core::ffi::c_char);
                }
                smart_str_append(
                    str,
                    zend_ast_get_str(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                    ),
                );
                smart_str_appends(str, b"\\{\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_list(
                    str,
                    zend_ast_get_list(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                    ),
                    true_0 != 0,
                    20 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b"}\0" as *const u8 as *const ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            768 | 769 => {
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(
                    str,
                    if (*ast).kind as ::core::ffi::c_int
                        == ZEND_AST_NULLSAFE_METHOD_CALL as ::core::ffi::c_int
                    {
                        b"?->\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"->\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                zend_ast_export_var(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(2 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            770 => {
                zend_ast_export_ns_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b"::\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_var(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(2 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            771 => {
                if priority > 100 as ::core::ffi::c_int {
                    smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
                }
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    100 as ::core::ffi::c_int,
                    indent,
                );
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b" ? \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        101 as ::core::ffi::c_int,
                        indent,
                    );
                    smart_str_appends(str, b" : \0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    smart_str_appends(str, b" ?: \0" as *const u8 as *const ::core::ffi::c_char);
                }
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(2 as ::core::ffi::c_int as isize),
                    101 as ::core::ffi::c_int,
                    indent,
                );
                if priority > 100 as ::core::ffi::c_int {
                    smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                }
                current_block = 1873702688151070597;
                break;
            }
            772 => {
                smart_str_appends(str, b"try {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_stmt(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    indent + 1 as ::core::ffi::c_int,
                );
                zend_ast_export_indent(str, indent);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(2 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(
                        str,
                        b"} finally {\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    zend_ast_export_stmt(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(2 as ::core::ffi::c_int as isize),
                        indent + 1 as ::core::ffi::c_int,
                    );
                    zend_ast_export_indent(str, indent);
                }
                smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            773 => {
                smart_str_appends(
                    str,
                    b"} catch (\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_ast_export_name_list_ex(
                    str,
                    zend_ast_get_list(
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                    ),
                    indent,
                    b"|\0" as *const u8 as *const ::core::ffi::c_char,
                );
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b" $\0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_var(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                smart_str_appends(str, b") {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_stmt(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(2 as ::core::ffi::c_int as isize),
                    indent + 1 as ::core::ffi::c_int,
                );
                zend_ast_export_indent(str, indent);
                current_block = 1873702688151070597;
                break;
            }
            1536 => {
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(3 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_attributes(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(3 as ::core::ffi::c_int as isize),
                        indent,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                zend_ast_export_visibility(str, (*ast).attr as uint32_t, ZEND_MODIFIER_TARGET_CPP);
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_FINAL) {
                    smart_str_appends(str, b"final \0" as *const u8 as *const ::core::ffi::c_char);
                }
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_ACC_READONLY) {
                    smart_str_appends(
                        str,
                        b"readonly \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_type(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(0 as ::core::ffi::c_int as isize),
                        indent,
                    );
                    smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
                }
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_PARAM_REF) {
                    smart_str_appendc(str, '&' as i32 as ::core::ffi::c_char);
                }
                if crate::zend_type_core::flags_any_set((*ast).attr as ::core::ffi::c_int, ZEND_PARAM_VARIADIC) {
                    smart_str_appends(str, b"...\0" as *const u8 as *const ::core::ffi::c_char);
                }
                smart_str_appendc(str, '$' as i32 as ::core::ffi::c_char);
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(2 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b" = \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(2 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(5 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_hook_list(
                        str,
                        zend_ast_get_list(
                            *(&raw mut (*ast).child as *mut *mut zend_ast)
                                .offset(5 as ::core::ffi::c_int as isize),
                        ),
                        indent,
                    );
                }
                current_block = 1873702688151070597;
                break;
            }
            1026 => {
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(3 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_attributes(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(3 as ::core::ffi::c_int as isize),
                        indent,
                        1 as ::core::ffi::c_int != 0,
                    );
                }
                smart_str_appends(str, b"case \0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_name(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appends(str, b" = \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                current_block = 1873702688151070597;
                break;
            }
            1024 => {
                smart_str_appends(str, b"for (\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appendc(str, ';' as i32 as ::core::ffi::c_char);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(1 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                smart_str_appendc(str, ';' as i32 as ::core::ffi::c_char);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(2 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(2 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                }
                smart_str_appends(str, b") {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_stmt(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(3 as ::core::ffi::c_int as isize),
                    indent + 1 as ::core::ffi::c_int,
                );
                zend_ast_export_indent(str, indent);
                smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            1025 => {
                smart_str_appends(
                    str,
                    b"foreach (\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b" as \0" as *const u8 as *const ::core::ffi::c_char);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(2 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    zend_ast_export_ex(
                        str,
                        *(&raw mut (*ast).child as *mut *mut zend_ast)
                            .offset(2 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                        indent,
                    );
                    smart_str_appends(str, b" => \0" as *const u8 as *const ::core::ffi::c_char);
                }
                zend_ast_export_ex(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(1 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    indent,
                );
                smart_str_appends(str, b") {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_stmt(
                    str,
                    *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(3 as ::core::ffi::c_int as isize),
                    indent + 1 as ::core::ffi::c_int,
                );
                zend_ast_export_indent(str, indent);
                smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                current_block = 1873702688151070597;
                break;
            }
            _ => {
                unreachable!();
            }
        }
        match current_block {
            4789339745677033204 => {
                smart_str_appends(str, op);
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                {
                    smart_str_appendc(str, ' ' as i32 as ::core::ffi::c_char);
                    ast = *(&raw mut (*ast).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize);
                } else {
                    return;
                }
            }
            _ => {
                if !(*(&raw mut (*ast).child as *mut *mut zend_ast).offset(p as isize)).is_null() {
                    smart_str_appends(str, b" = \0" as *const u8 as *const ::core::ffi::c_char);
                    ast = *(&raw mut (*ast).child as *mut *mut zend_ast).offset(p as isize);
                } else {
                    return;
                }
            }
        }
    }
    match current_block {
        9032728402242067558 => {
            op = b" *= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        1091589840091910776 => {
            op = b" -= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        15752106442776732052 => {
            op = b" += \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        10325342238833500232 => {
            op = b" xor \0" as *const u8 as *const ::core::ffi::c_char;
            p = 40 as ::core::ffi::c_int;
            pl = 40 as ::core::ffi::c_int;
            pr = 41 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        12606395348786443986 => {
            op = b" ** \0" as *const u8 as *const ::core::ffi::c_char;
            p = 250 as ::core::ffi::c_int;
            pl = 251 as ::core::ffi::c_int;
            pr = 250 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        4628801227340634442 => {
            op = b" <= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 180 as ::core::ffi::c_int;
            pl = 181 as ::core::ffi::c_int;
            pr = 181 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        7095713685536014726 => {
            op = b" < \0" as *const u8 as *const ::core::ffi::c_char;
            p = 180 as ::core::ffi::c_int;
            pl = 181 as ::core::ffi::c_int;
            pr = 181 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        4014953649076014837 => {
            op = b" != \0" as *const u8 as *const ::core::ffi::c_char;
            p = 170 as ::core::ffi::c_int;
            pl = 171 as ::core::ffi::c_int;
            pr = 171 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        14410773951667535844 => {
            op = b" == \0" as *const u8 as *const ::core::ffi::c_char;
            p = 170 as ::core::ffi::c_int;
            pl = 171 as ::core::ffi::c_int;
            pr = 171 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        6861181574786303139 => {
            op = b" !== \0" as *const u8 as *const ::core::ffi::c_char;
            p = 170 as ::core::ffi::c_int;
            pl = 171 as ::core::ffi::c_int;
            pr = 171 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        12253497932303007810 => {
            op = b" === \0" as *const u8 as *const ::core::ffi::c_char;
            p = 170 as ::core::ffi::c_int;
            pl = 171 as ::core::ffi::c_int;
            pr = 171 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        10472996458323577595 => {
            op = b" ^ \0" as *const u8 as *const ::core::ffi::c_char;
            p = 150 as ::core::ffi::c_int;
            pl = 150 as ::core::ffi::c_int;
            pr = 151 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        9733005882474406399 => {
            op = b" & \0" as *const u8 as *const ::core::ffi::c_char;
            p = 160 as ::core::ffi::c_int;
            pl = 160 as ::core::ffi::c_int;
            pr = 161 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        1863993923982565458 => {
            op = b" | \0" as *const u8 as *const ::core::ffi::c_char;
            p = 140 as ::core::ffi::c_int;
            pl = 140 as ::core::ffi::c_int;
            pr = 141 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        6335071251550267427 => {
            op = b" . \0" as *const u8 as *const ::core::ffi::c_char;
            p = 185 as ::core::ffi::c_int;
            pl = 185 as ::core::ffi::c_int;
            pr = 186 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        6031918995612662703 => {
            op = b" >> \0" as *const u8 as *const ::core::ffi::c_char;
            p = 190 as ::core::ffi::c_int;
            pl = 190 as ::core::ffi::c_int;
            pr = 191 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        15712984148872257586 => {
            op = b"!\0" as *const u8 as *const ::core::ffi::c_char;
            p = 240 as ::core::ffi::c_int;
            pl = 241 as ::core::ffi::c_int;
            current_block = 15850993100674139741;
        }
        573237344297737569 => {
            op = b"~\0" as *const u8 as *const ::core::ffi::c_char;
            p = 240 as ::core::ffi::c_int;
            pl = 241 as ::core::ffi::c_int;
            current_block = 15850993100674139741;
        }
        3407993898096344868 => {
            op = b" << \0" as *const u8 as *const ::core::ffi::c_char;
            p = 190 as ::core::ffi::c_int;
            pl = 190 as ::core::ffi::c_int;
            pr = 191 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        4479675968943646228 => {
            op = b" % \0" as *const u8 as *const ::core::ffi::c_char;
            p = 210 as ::core::ffi::c_int;
            pl = 210 as ::core::ffi::c_int;
            pr = 211 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        7419013994347863417 => {
            op = b" / \0" as *const u8 as *const ::core::ffi::c_char;
            p = 210 as ::core::ffi::c_int;
            pl = 210 as ::core::ffi::c_int;
            pr = 211 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        10435042142024407134 => {
            op = b" * \0" as *const u8 as *const ::core::ffi::c_char;
            p = 210 as ::core::ffi::c_int;
            pl = 210 as ::core::ffi::c_int;
            pr = 211 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        15905385608785565022 => {
            op = b"(object)\0" as *const u8 as *const ::core::ffi::c_char;
            p = 240 as ::core::ffi::c_int;
            pl = 241 as ::core::ffi::c_int;
            current_block = 15850993100674139741;
        }
        1622976744501948573 => {
            op = b"(array)\0" as *const u8 as *const ::core::ffi::c_char;
            p = 240 as ::core::ffi::c_int;
            pl = 241 as ::core::ffi::c_int;
            current_block = 15850993100674139741;
        }
        11510301253690344784 => {
            op = b"(string)\0" as *const u8 as *const ::core::ffi::c_char;
            p = 240 as ::core::ffi::c_int;
            pl = 241 as ::core::ffi::c_int;
            current_block = 15850993100674139741;
        }
        6091595930016798176 => {
            op = b"(float)\0" as *const u8 as *const ::core::ffi::c_char;
            p = 240 as ::core::ffi::c_int;
            pl = 241 as ::core::ffi::c_int;
            current_block = 15850993100674139741;
        }
        8499731551232998623 => {
            op = b"(int)\0" as *const u8 as *const ::core::ffi::c_char;
            p = 240 as ::core::ffi::c_int;
            pl = 241 as ::core::ffi::c_int;
            current_block = 15850993100674139741;
        }
        17170253997621722914 => {
            op = b"(bool)\0" as *const u8 as *const ::core::ffi::c_char;
            p = 240 as ::core::ffi::c_int;
            pl = 241 as ::core::ffi::c_int;
            current_block = 15850993100674139741;
        }
        7142959534011586167 => {
            op = b"(unset)\0" as *const u8 as *const ::core::ffi::c_char;
            p = 240 as ::core::ffi::c_int;
            pl = 241 as ::core::ffi::c_int;
            current_block = 15850993100674139741;
        }
        13752454990775524574 => {
            op = b" - \0" as *const u8 as *const ::core::ffi::c_char;
            p = 200 as ::core::ffi::c_int;
            pl = 200 as ::core::ffi::c_int;
            pr = 201 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        10800801741953260091 => {
            op = b" + \0" as *const u8 as *const ::core::ffi::c_char;
            p = 200 as ::core::ffi::c_int;
            pl = 200 as ::core::ffi::c_int;
            pr = 201 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        3509629950308138630 => {
            op = b" <=> \0" as *const u8 as *const ::core::ffi::c_char;
            p = 180 as ::core::ffi::c_int;
            pl = 181 as ::core::ffi::c_int;
            pr = 181 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        107893022332852760 => {
            op = b" **= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        17805278019125751582 => {
            op = b" ^= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        3951782611973701285 => {
            zend_ast_export_attributes(
                str,
                *(&raw mut (*ast_list).child as *mut *mut zend_ast)
                    .offset((*ast_list).children.wrapping_sub(1 as uint32_t) as isize),
                indent,
                1 as ::core::ffi::c_int != 0,
            );
            smart_str_appends(str, b"const \0" as *const u8 as *const ::core::ffi::c_char);
            zend_ast_export_list_ex(
                str,
                ast_list,
                1 as ::core::ffi::c_int != 0,
                20 as ::core::ffi::c_int,
                indent,
                (*ast_list).children.wrapping_sub(1 as uint32_t),
            );
            current_block = 1873702688151070597;
        }
        17980238584994315532 => {
            op = b" &= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        17717764135671659597 => {
            op = b" |= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        6370352200643422387 => {
            op = b" .= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        583050819838508811 => {
            op = b" >>= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        166025003974853318 => {
            op = b" <<= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        12467499376334016911 => {
            op = b" %= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        15451600762152631869 => {
            op = b" /= \0" as *const u8 as *const ::core::ffi::c_char;
            p = 90 as ::core::ffi::c_int;
            pl = 91 as ::core::ffi::c_int;
            pr = 90 as ::core::ffi::c_int;
            current_block = 3170247743876347290;
        }
        10758786907990354186 => {
            if (*decl).kind as ::core::ffi::c_int == ZEND_AST_ARROW_FUNC as ::core::ffi::c_int {
                let mut body: *mut zend_ast = (*decl).child[2 as ::core::ffi::c_int as usize];
                if (*body).kind as ::core::ffi::c_int == ZEND_AST_RETURN as ::core::ffi::c_int {
                    body = *(&raw mut (*body).child as *mut *mut zend_ast)
                        .offset(0 as ::core::ffi::c_int as isize);
                }
                smart_str_appends(str, b" => \0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_ex(str, body, 0 as ::core::ffi::c_int, indent);
                if crate::zend_type_core::flags_any_set((*decl).attr as ::core::ffi::c_int, ZEND_PARENTHESIZED_ARROW_FUNC) {
                    smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
                }
            } else {
                smart_str_appends(str, b" {\n\0" as *const u8 as *const ::core::ffi::c_char);
                zend_ast_export_stmt(
                    str,
                    (*decl).child[2 as ::core::ffi::c_int as usize],
                    indent + 1 as ::core::ffi::c_int,
                );
                zend_ast_export_indent(str, indent);
                smart_str_appendc(str, '}' as i32 as ::core::ffi::c_char);
                if (*ast).kind as ::core::ffi::c_int != ZEND_AST_CLOSURE as ::core::ffi::c_int {
                    smart_str_appendc(str, '\n' as i32 as ::core::ffi::c_char);
                }
            }
            current_block = 1873702688151070597;
        }
        8847142166550999787 => {
            if priority > p {
                smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
            }
            zend_ast_export_ex(
                str,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                pl,
                indent,
            );
            smart_str_appends(str, op);
            if priority > p {
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
            }
            return;
        }
        16077153431071379266 => {
            op = b"__LINE__\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        5151888778912688305 => {
            op = b"__FILE__\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        15512526488502093901 => {
            smart_str_appends(str, b";\n\0" as *const u8 as *const ::core::ffi::c_char);
            current_block = 1873702688151070597;
        }
        4871270227279186910 => {
            op = b"__DIR__\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        14957879348977399331 => {
            op = b"__TRAIT__\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        9073771928613846474 => {
            smart_str_appends(str, b"const \0" as *const u8 as *const ::core::ffi::c_char);
            current_block = 1936400092810836210;
        }
        2753133662530347247 => {
            unreachable!();
        }
        15460335529902564985 => {
            unreachable!();
        }
        10996290961880923853 => {
            op = b"mixed\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        12340735794550998254 => {
            op = b"static\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        6880299496751257707 => {
            op = b"callable\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        3039290801661258565 => {
            unreachable!();
        }
        13057446286048001705 => {
            unreachable!();
        }
        17953415439521115509 => {
            unreachable!();
        }
        5570191647560941737 => {
            op = b"eval\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 15874138504187915606;
        }
        17836586256320518600 => {
            op = b"require\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 15874138504187915606;
        }
        8291680902000829970 => {
            op = b"require_once\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 15874138504187915606;
        }
        2674984171342855654 => {
            op = b"include\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 15874138504187915606;
        }
        7986280648684494582 => {
            op = b"include_once\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 15874138504187915606;
        }
        6644752249785531703 => {
            op = b"array\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        919396821984190499 => {
            op = b"__CLASS__\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        18139099716546303047 => {
            op = b"__NAMESPACE__\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        1228639923084383292 => {
            op = b"__PROPERTY__\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        10265166559088591044 => {
            op = b"__FUNCTION__\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        8880031775101799352 => {
            op = b"__METHOD__\0" as *const u8 as *const ::core::ffi::c_char;
            current_block = 17463774527146793400;
        }
        8997798430247862213 => {
            unreachable!();
        }
        5482129467319465949 => {
            unreachable!();
        }
        _ => {}
    }
    match current_block {
        3170247743876347290 => {
            if priority > p {
                smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
            }
            zend_ast_export_ex(
                str,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                pl,
                indent,
            );
            smart_str_appends(str, op);
            zend_ast_export_ex(
                str,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(1 as ::core::ffi::c_int as isize),
                pr,
                indent,
            );
            if priority > p {
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
            }
            return;
        }
        15850993100674139741 => {
            if priority > p {
                smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
            }
            smart_str_appends(str, op);
            zend_ast_export_ex(
                str,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                pl,
                indent,
            );
            if priority > p {
                smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
            }
            return;
        }
        15874138504187915606 => {
            smart_str_appends(str, op);
            smart_str_appendc(str, '(' as i32 as ::core::ffi::c_char);
            zend_ast_export_ex(
                str,
                *(&raw mut (*ast).child as *mut *mut zend_ast)
                    .offset(0 as ::core::ffi::c_int as isize),
                0 as ::core::ffi::c_int,
                indent,
            );
            smart_str_appendc(str, ')' as i32 as ::core::ffi::c_char);
            return;
        }
        17463774527146793400 => {
            smart_str_appends(str, op);
            return;
        }
        1936400092810836210 => {
            zend_ast_export_list(
                str,
                zend_ast_get_list(ast),
                1 as ::core::ffi::c_int != 0,
                20 as ::core::ffi::c_int,
                indent,
            );
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_export(
    mut prefix: *const ::core::ffi::c_char,
    mut ast: *mut zend_ast,
    mut suffix: *const ::core::ffi::c_char,
) -> *mut zend_string {
    let mut str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    smart_str_appends(&raw mut str, prefix);
    zend_ast_export_ex(
        &raw mut str,
        ast,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    smart_str_appends(&raw mut str, suffix);
    smart_str_0(&raw mut str);
    return str.s as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ast_with_attributes(
    mut ast: *mut zend_ast,
    mut attr: *mut zend_ast,
) -> *mut zend_ast {
    match (*ast).kind as ::core::ffi::c_int {
        68 | 69 | 70 | 72 | 73 => {
            let ref mut fresh25 =
                (*(ast as *mut zend_ast_decl)).child[4 as ::core::ffi::c_int as usize];
            *fresh25 = attr;
        }
        71 => {
            let ref mut fresh26 =
                (*(ast as *mut zend_ast_decl)).child[3 as ::core::ffi::c_int as usize];
            *fresh26 = attr;
        }
        774 => {
            let ref mut fresh27 = *(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(2 as ::core::ffi::c_int as isize);
            *fresh27 = attr;
        }
        1536 | 1026 => {
            let ref mut fresh28 = *(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(3 as ::core::ffi::c_int as isize);
            *fresh28 = attr;
        }
        776 => {
            let ref mut fresh29 = *(&raw mut (*ast).child as *mut *mut zend_ast)
                .offset(1 as ::core::ffi::c_int as isize);
            *fresh29 = attr;
        }
        139 => {
            ast = zend_ast_list_add(ast, attr);
        }
        _ => {
            unreachable!();
        }
    }
    return ast;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_memrchr(
    mut s: *const ::core::ffi::c_void,
    mut c: ::core::ffi::c_int,
    mut n: size_t,
) -> *const ::core::ffi::c_void {
    return memrchr(s, c, n) as *const ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_long_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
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
unsafe extern "C" fn zend_cast_zval_to_object(
    mut result: *mut zval,
    mut expr: *mut zval,
    mut op1_type: uint8_t,
) {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut __z: *mut zval = result;
    (*__z).value.obj =
        zend_objects_new(zend_standard_class_def as *mut zend_class_entry) as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    if zval_get_type(expr) as ::core::ffi::c_int == IS_ARRAY {
        ht = zend_symtable_to_proptable((*expr).value.arr as *mut HashTable);
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*ht).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
            ht = zend_array_dup(ht);
        }
        (*(*result).value.obj).properties = ht;
    } else if zval_get_type(expr) as ::core::ffi::c_int != IS_NULL {
        if (zval_get_type(expr) as ::core::ffi::c_int == 5 as ::core::ffi::c_int
            && crate::zend_type_core::value_is_nonzero((*expr).value.dval.is_nan() as i32)) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zend_nan_coerced_to_type_warning(IS_OBJECT as uint8_t);
        }
        ht = if 0 != 0 {
            if 1 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
                _zend_new_array_0()
            } else {
                _zend_new_array(1 as uint32_t)
            }
        } else {
            _zend_new_array(1 as uint32_t)
        };
        (*(*result).value.obj).properties = ht;
        expr = zend_hash_add_new(
            ht,
            *zend_known_strings.offset(ZEND_STR_SCALAR as ::core::ffi::c_int as isize),
            expr as *mut zval,
        ) as *mut zval;
        if op1_type as ::core::ffi::c_int == IS_CONST {
            if ((*expr).u1.type_info & 0xff00 as uint32_t != 0 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zval_addref_p(expr as *mut zval);
            }
        } else if crate::zend_type_core::flags_any_set((*expr).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            zval_addref_p(expr as *mut zval);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_cast_zval_to_array(
    mut result: *mut zval,
    mut expr: *mut zval,
    mut op1_type: uint8_t,
) {
    extern "C" {
        static mut zend_ce_closure: *mut zend_class_entry;
    }
    if op1_type as ::core::ffi::c_int == IS_CONST
        || zval_get_type(expr) as ::core::ffi::c_int != IS_OBJECT
        || (*(*expr).value.obj).ce == zend_ce_closure
    {
        if zval_get_type(expr) as ::core::ffi::c_int != IS_NULL {
            if (zval_get_type(expr) as ::core::ffi::c_int == 5 as ::core::ffi::c_int
                && crate::zend_type_core::value_is_nonzero((*expr).value.dval.is_nan() as i32)) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                zend_nan_coerced_to_type_warning(IS_ARRAY as uint8_t);
            }
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 1 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(1 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(1 as uint32_t) as *mut zend_array
            };
            let mut __z: *mut zval = result;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            expr = zend_hash_index_add_new(
                (*result).value.arr as *mut HashTable,
                0 as zend_ulong,
                expr as *mut zval,
            ) as *mut zval;
            if op1_type as ::core::ffi::c_int == IS_CONST {
                if ((*expr).u1.type_info & 0xff00 as uint32_t != 0 as uint32_t)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zval_addref_p(expr as *mut zval);
                }
            } else if crate::zend_type_core::flags_any_set((*expr).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                zval_addref_p(expr as *mut zval);
            }
        } else {
            let mut __z_0: *mut zval = result;
            (*__z_0).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY as uint32_t;
        }
    } else if (*(*expr).value.obj).properties.is_null()
        && (*(*(*expr).value.obj).handlers)
            .get_properties_for
            .is_none()
        && (*(*(*expr).value.obj).handlers).get_properties
            == Some(
                zend_std_get_properties as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
            )
        && (!zend_object_is_lazy_proxy((*expr).value.obj)
            || !zend_lazy_object_initialized((*expr).value.obj))
    {
        let mut __arr_0: *mut zend_array =
            zend_std_build_object_properties_array((*expr).value.obj as *mut zend_object)
                as *mut zend_array;
        let mut __z_1: *mut zval = result;
        (*__z_1).value.arr = __arr_0 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    } else {
        let mut obj_ht: *mut HashTable =
            zend_get_properties_for(expr as *mut zval, ZEND_PROP_PURPOSE_ARRAY_CAST);
        if crate::zend_type_core::ptr_is_present(obj_ht.is_null()) {
            let mut __arr_1: *mut zend_array = zend_proptable_to_symtable(
                obj_ht,
                (*(*(*expr).value.obj).ce).default_properties_count != 0
                    || (*(*expr).value.obj).handlers != &raw const std_object_handlers
                    || zval_gc_flags((*obj_ht).gc.u.type_info)
                        & ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t
                        != 0,
            ) as *mut zend_array;
            let mut __z_2: *mut zval = result;
            (*__z_2).value.arr = __arr_1 as *mut zend_array;
            (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
            if crate::zend_type_core::ptr_is_present(obj_ht.is_null()) {
                zend_array_release(obj_ht as *mut zend_array);
            }
        } else {
            let mut __z_3: *mut zval = result;
            (*__z_3).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
            (*__z_3).u1.type_info = IS_ARRAY as uint32_t;
        }
    };
}
#[inline(always)]
unsafe extern "C" fn zend_object_store_ctor_failed(mut obj: *mut zend_object) {
    (*obj).gc.u.type_info |=
        (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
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
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if crate::zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 4855177773798711356;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 4855177773798711356;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        4855177773798711356 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if crate::zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_ex(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
    mut persistent: bool,
) {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long_ex(
    mut dest: *mut smart_str,
    mut num: zend_long,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(mut dest: *mut smart_str, mut num: zend_long) {
    smart_str_append_long_ex(dest, num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const E_COMPILE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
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

// ---------------------------------------------------------------------------
// Fixups (hand-written, round 5).
// ---------------------------------------------------------------------------
