#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(extern_types, raw_ref_op)]
// Opaque C types (round 14): c2rust emitted these as extern
// types, which need nightly `extern_types`. They are only ever
// used behind pointers (via the `pub type X = ...` aliases
// below), so zero-sized structs are exactly equivalent.
pub struct _zend_unserialize_data { _private: [u8; 0] }
pub struct _zend_serialize_data { _private: [u8; 0] }
pub struct _zend_strtod_bigint { _private: [u8; 0] }
pub struct _zend_fiber { _private: [u8; 0] }
pub struct _zend_fiber_context { _private: [u8; 0] }
pub struct php_unserialize_data { _private: [u8; 0] }
pub struct php_serialize_data { _private: [u8; 0] }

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
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_std_cast_object_tostring(
        object: *mut zend_object,
        writeobj: *mut zval,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_std_read_dimension(
        object: *mut zend_object,
        offset: *mut zval,
        type_0: ::core::ffi::c_int,
        rv: *mut zval,
    ) -> *mut zval;
    fn zend_std_write_dimension(object: *mut zend_object, offset: *mut zval, value: *mut zval);
    fn zend_std_has_dimension(
        object: *mut zend_object,
        offset: *mut zval,
        check_empty: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_std_unset_dimension(object: *mut zend_object, offset: *mut zval);
    fn zend_std_compare_objects(o1: *mut zval, o2: *mut zval) -> ::core::ffi::c_int;
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_register_internal_interface(
        orig_class_entry: *mut zend_class_entry,
    ) -> *mut zend_class_entry;
    fn zend_class_implements(
        class_entry: *mut zend_class_entry,
        num_interfaces: ::core::ffi::c_int,
        ...
    );
    fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_class_constant;
    fn object_properties_init(object: *mut zend_object, class_type: *mut zend_class_entry);
    fn object_properties_load(object: *mut zend_object, properties: *mut HashTable);
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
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
    fn zend_parse_arg_str_or_long_slow(
        arg: *mut zval,
        dest_str: *mut *mut zend_string,
        dest_long: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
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
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_fupdate(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_index_lookup(ht: *mut HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_move_forward_ex(ht: *const HashTable, pos: *mut HashPosition) -> zend_result;
    fn zend_hash_move_backwards_ex(ht: *const HashTable, pos: *mut HashPosition) -> zend_result;
    fn zend_hash_get_current_key_type_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> zend_hash_key_type;
    fn zend_hash_get_current_data_ex(ht: *const HashTable, pos: *const HashPosition) -> *mut zval;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn zend_hash_copy(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
    );
    fn zend_hash_compare(
        ht1: *mut HashTable,
        ht2: *mut HashTable,
        compar: compare_func_t,
        ordered: bool,
    ) -> ::core::ffi::c_int;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_proptable_to_symtable(ht: *mut HashTable, always_duplicate: bool) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_add_ref(p: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn zend_is_identical(op1: *const zval, op2: *const zval) -> bool;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_nan_coerced_to_type_warning(type_0: uint8_t);
    fn zend_object_is_true(op: *const zval) -> bool;
    fn zend_compare(op1: *mut zval, op2: *mut zval) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_objects_clone_members(new_object: *mut zend_object, old_object: *mut zend_object);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn php_count_recursive(ht: *mut HashTable) -> zend_long;
    fn php_var_serialize(buf: *mut smart_str, struc: *mut zval, data: *mut php_serialize_data_t);
    fn php_var_unserialize(
        rval: *mut zval,
        p: *mut *const ::core::ffi::c_uchar,
        max: *const ::core::ffi::c_uchar,
        var_hash: *mut php_unserialize_data_t,
    ) -> ::core::ffi::c_int;
    fn php_var_serialize_init() -> php_serialize_data_t;
    fn php_var_serialize_destroy(d: php_serialize_data_t);
    fn php_var_unserialize_init() -> php_unserialize_data_t;
    fn php_var_unserialize_destroy(d: php_unserialize_data_t);
    fn var_replace(var_hash: *mut php_unserialize_data_t, ozval: *mut zval, nzval: *mut zval);
    fn var_push_dtor(var_hash: *mut php_unserialize_data_t, val: *mut zval);
    fn var_tmp_var(var_hashx: *mut php_unserialize_data_t) -> *mut zval;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut zend_ce_iterator: *mut zend_class_entry;
    static mut zend_ce_arrayaccess: *mut zend_class_entry;
    static mut zend_ce_serializable: *mut zend_class_entry;
    static mut zend_ce_countable: *mut zend_class_entry;
    fn zend_call_method(
        object: *mut zend_object,
        obj_ce: *mut zend_class_entry,
        fn_proxy: *mut *mut zend_function,
        function_name: *const ::core::ffi::c_char,
        function_name_len: size_t,
        retval: *mut zval,
        param_count: uint32_t,
        arg1: *mut zval,
        arg2: *mut zval,
    ) -> *mut zval;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    fn php_spl_object_hash(obj: *mut zend_object) -> *mut zend_string;
    static mut spl_ce_SeekableIterator: *mut zend_class_entry;
    static mut spl_ce_InvalidArgumentException: *mut zend_class_entry;
    static mut spl_ce_RuntimeException: *mut zend_class_entry;
    static mut spl_ce_OutOfBoundsException: *mut zend_class_entry;
    static mut spl_ce_UnexpectedValueException: *mut zend_class_entry;
    fn spl_set_private_debug_info_property(
        ce: *const zend_class_entry,
        property: *const ::core::ffi::c_char,
        property_len: size_t,
        debug_info: *mut HashTable,
        value: *mut zval,
    );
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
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
pub type zend_hash_key_type = ::core::ffi::c_uint;
pub const HASH_KEY_NON_EXISTENT: zend_hash_key_type = 3;
pub const HASH_KEY_IS_LONG: zend_hash_key_type = 2;
pub const HASH_KEY_IS_STRING: zend_hash_key_type = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_hash_key {
    pub h: zend_ulong,
    pub key: *mut zend_string,
}
pub type zend_hash_key = _zend_hash_key;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_constant {
    pub value: zval,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
}
pub type zend_class_constant = _zend_class_constant;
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
pub type php_serialize_data_t = *mut php_serialize_data;
pub type php_unserialize_data_t = *mut php_unserialize_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_attribute {
    pub name: *mut zend_string,
    pub lcname: *mut zend_string,
    pub validation_error: *mut zend_string,
    pub flags: uint32_t,
    pub lineno: uint32_t,
    pub offset: uint32_t,
    pub argc: uint32_t,
    pub args: [zend_attribute_arg; 1],
}
pub type zend_attribute = _zend_attribute;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const MIT_KEYS_ASSOC: C2RustUnnamed_15 = 2;
pub const MIT_KEYS_NUMERIC: C2RustUnnamed_15 = 0;
pub const MIT_NEED_ALL: C2RustUnnamed_15 = 1;
pub const MIT_NEED_ANY: C2RustUnnamed_15 = 0;
pub type spl_SplObjectStorage = _spl_SplObjectStorage;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _spl_SplObjectStorage {
    pub storage: HashTable,
    pub index: zend_long,
    pub pos: HashPosition,
    pub flags: zend_long,
    pub fptr_get_hash: *mut zend_function,
    pub std: zend_object,
}
pub type spl_SplObjectStorageElement = _spl_SplObjectStorageElement;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _spl_SplObjectStorageElement {
    pub obj: *mut zend_object,
    pub inf: zval,
}
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const _IS_BOOL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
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
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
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
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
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
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const BP_VAR_IS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_index_zval(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_index_update(
        (*arg).value.arr as *mut HashTable,
        index,
        value as *mut zval,
    )
    .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(mut arg: *mut zval, mut value: *mut zval) -> zend_result {
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, value as *mut zval)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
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
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_obj(
    mut arg: *const zval,
    mut dest: *mut *mut zend_object,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        && (php_zend_type_core::ptr_is_absent(ce.is_null())
            || (instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0)
    {
        *dest = (*arg).value.obj as *mut zend_object;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<zend_object>();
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
    *dest = if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_or_long(
    mut arg: *mut zval,
    mut dest_str: *mut *mut zend_string,
    mut dest_long: *mut zend_long,
    mut is_null: *mut bool,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if allow_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *dest_long = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *is_null = 1 as ::core::ffi::c_int != 0;
    } else {
        return zend_parse_arg_str_or_long_slow(arg, dest_str, dest_long, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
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
#[inline(always)]
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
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
            } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
                && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_realloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const HASH_NOMEM: *mut zval = -(1 as ::core::ffi::c_int) as *mut zval;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(mut ht: *const HashTable, mut key: *mut zend_string) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_has_more_elements_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> zend_result {
    return (if zend_hash_get_current_key_type_ex(ht, pos) as ::core::ffi::c_uint
        == HASH_KEY_NON_EXISTENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_move_forward(mut ht: *mut HashTable) -> zend_result {
    return zend_hash_move_forward_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_internal_pointer_reset(mut ht: *mut HashTable) {
    zend_hash_internal_pointer_reset_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as ::core::ffi::c_int != 0;
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32 || (*tmp as ::core::ffi::c_int) < '0' as i32 {
            return 0 as ::core::ffi::c_int != 0;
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
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_update(ht, idx, pData);
    } else {
        return zend_hash_update(ht, key, pData);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_ptr(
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
    zv = zend_hash_update(ht, key, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        __zend_malloc(size)
    } else if 0 != 0 {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    };
    memcpy(p, pData, size);
    return zend_hash_update_ptr(ht, key, p);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_fupdate_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut fallible: bool,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    if fallible {
        zv = zend_hash_index_fupdate(ht, h, &raw mut tmp);
        if (zv == -(1 as ::core::ffi::c_int) as *mut zval) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return HASH_NOMEM as *mut ::core::ffi::c_void;
        }
    } else {
        zv = zend_hash_index_update(ht, h, &raw mut tmp);
    }
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return zend_hash_index_fupdate_ptr(ht, h, pData, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_mem(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        __zend_malloc(size)
    } else if 0 != 0 {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    };
    memcpy(p, pData, size);
    return zend_hash_index_update_ptr(ht, h, p);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_data_ptr_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_get_current_data_ex(ht, pos);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_add_zval(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut zv: *mut zval,
) {
    if php_zend_type_core::value_is_nonzero((*zv).u1.v.type_flags as ::core::ffi::c_int) {
        if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_get_gc_buffer_grow(gc_buffer);
        }
        let mut _z1: *mut zval = (*gc_buffer).cur;
        let mut _z2: *const zval = zv;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_add_obj(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut obj: *mut zend_object,
) {
    if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_get_gc_buffer_grow(gc_buffer);
    }
    let mut __z: *mut zval = (*gc_buffer).cur;
    (*__z).value.obj = obj;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_use(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) {
    *table = (*gc_buffer).start;
    *n = (*gc_buffer).cur.offset_from((*gc_buffer).start) as ::core::ffi::c_long
        as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn i_zend_is_true(mut op: *const zval) -> bool {
    // pure-Rust line: truthiness logic in forbid php-zend-type-core.
    use php_zend_type_core::{IsTrueDecision, IsTrueInput};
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
        match php_zend_type_core::is_true_value(input) {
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
unsafe extern "C" fn fast_is_identical_function(mut op1: *mut zval, mut op2: *mut zval) -> bool {
    if zval_get_type(op1) as ::core::ffi::c_int != zval_get_type(op2) as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int != 0;
    } else if zval_get_type(op1) as ::core::ffi::c_int <= IS_TRUE {
        return 1 as ::core::ffi::c_int != 0;
    }
    return zend_is_identical(op1, op2);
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
unsafe extern "C" fn zend_object_properties_size(mut ce: *mut zend_class_entry) -> size_t {
    return (::core::mem::size_of::<zval>() as size_t).wrapping_mul(
        ((*ce).default_properties_count
            - (if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            })) as size_t,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_object_alloc(
    mut obj_size: size_t,
    mut ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    let mut obj: *mut ::core::ffi::c_void = if 0 != 0 {
        if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 8 as size_t {
            _emalloc_8()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 16 as size_t {
            _emalloc_16()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 24 as size_t {
            _emalloc_24()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 32 as size_t {
            _emalloc_32()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 40 as size_t {
            _emalloc_40()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 48 as size_t {
            _emalloc_48()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 56 as size_t {
            _emalloc_56()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 64 as size_t {
            _emalloc_64()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 80 as size_t {
            _emalloc_80()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 96 as size_t {
            _emalloc_96()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 112 as size_t {
            _emalloc_112()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 128 as size_t {
            _emalloc_128()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 160 as size_t {
            _emalloc_160()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 192 as size_t {
            _emalloc_192()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 224 as size_t {
            _emalloc_224()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 256 as size_t {
            _emalloc_256()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 320 as size_t {
            _emalloc_320()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 384 as size_t {
            _emalloc_384()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 448 as size_t {
            _emalloc_448()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 512 as size_t {
            _emalloc_512()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 640 as size_t {
            _emalloc_640()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 768 as size_t {
            _emalloc_768()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 896 as size_t {
            _emalloc_896()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 1024 as size_t {
            _emalloc_1024()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 1280 as size_t {
            _emalloc_1280()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 1536 as size_t {
            _emalloc_1536()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 1792 as size_t {
            _emalloc_1792()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 2048 as size_t {
            _emalloc_2048()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 2560 as size_t {
            _emalloc_2560()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 3072 as size_t {
            _emalloc_3072()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(obj_size.wrapping_add(zend_object_properties_size(ce)))
        } else {
            _emalloc_huge(obj_size.wrapping_add(zend_object_properties_size(ce)))
        }
    } else {
        _emalloc(obj_size.wrapping_add(zend_object_properties_size(ce)))
    };
    memset(
        obj,
        0 as ::core::ffi::c_int,
        obj_size.wrapping_sub(::core::mem::size_of::<zend_object>() as size_t),
    );
    return obj;
}
pub const PHP_COUNT_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_COUNT_RECURSIVE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 11391045513539193376;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 11391045513539193376;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        11391045513539193376 => {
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
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc((*str).s as *mut zend_string, (*(*str).s).len, persistent)
            as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string;
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, false_0 != 0);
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
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_call_method_with_1_params(
    mut object: *mut zend_object,
    mut obj_ce: *mut zend_class_entry,
    mut fn_proxy: *mut *mut zend_function,
    mut function_name: *const ::core::ffi::c_char,
    mut retval: *mut zval,
    mut arg1: *mut zval,
) -> *mut zval {
    return zend_call_method(
        object,
        obj_ce,
        fn_proxy,
        function_name,
        strlen(function_name),
        retval,
        1 as uint32_t,
        arg1,
        ::core::ptr::null_mut::<zval>(),
    );
}
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_function_attribute(
    mut func: *mut zend_function,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*func).common.type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION
    {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    return zend_add_attribute(
        &raw mut (*func).common.attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    );
}
#[no_mangle]
pub static mut spl_ce_SplObserver: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut spl_ce_SplSubject: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut spl_ce_SplObjectStorage: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut spl_ce_MultipleIterator: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
static mut spl_handler_SplObjectStorage: zend_object_handlers = _zend_object_handlers {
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
static mut spl_handler_MultipleIterator: zend_object_handlers = _zend_object_handlers {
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
pub const SOS_OVERRIDDEN_READ_DIMENSION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SOS_OVERRIDDEN_WRITE_DIMENSION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SOS_OVERRIDDEN_UNSET_DIMENSION: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn spl_object_storage_from_obj(
    mut obj: *mut zend_object,
) -> *mut spl_SplObjectStorage {
    return (obj as *mut ::core::ffi::c_char).offset(-(88 as ::core::ffi::c_ulong as isize))
        as *mut spl_SplObjectStorage;
}
unsafe extern "C" fn spl_SplObjectStorage_free_storage(mut object: *mut zend_object) {
    let mut intern: *mut spl_SplObjectStorage = spl_object_storage_from_obj(object);
    zend_object_std_dtor(&raw mut (*intern).std);
    zend_hash_destroy(&raw mut (*intern).storage);
}
unsafe extern "C" fn spl_object_storage_get_hash(
    mut key: *mut zend_hash_key,
    mut intern: *mut spl_SplObjectStorage,
    mut obj: *mut zend_object,
) -> zend_result {
    if php_zend_type_core::ptr_is_present((*intern).fptr_get_hash.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut param: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut rv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z: *mut zval = &raw mut param;
        (*__z).value.obj = obj as *mut zend_object;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        zend_call_method_with_1_params(
            &raw mut (*intern).std,
            (*intern).std.ce as *mut zend_class_entry,
            &raw mut (*intern).fptr_get_hash,
            b"getHash\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut rv,
            &raw mut param,
        );
        if (php_zend_type_core::value_is_zero(zval_get_type(&raw mut rv) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return FAILURE;
        } else if (zval_get_type(&raw mut rv) as ::core::ffi::c_int != 6 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_type_error(
                b"%s::getHash(): Return value must be of type string, %s returned\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*(*intern).std.ce).name).val as *mut ::core::ffi::c_char,
                zend_zval_value_name(&raw mut rv),
            );
            zval_ptr_dtor(&raw mut rv);
            return FAILURE;
        } else {
            (*key).key = rv.value.str_0 as *mut zend_string;
            return SUCCESS;
        }
    } else {
        (*key).key = ::core::ptr::null_mut::<zend_string>();
        (*key).h = (*obj).handle as zend_ulong;
        return SUCCESS;
    };
}
unsafe extern "C" fn spl_object_storage_free_hash(
    mut intern: *mut spl_SplObjectStorage,
    mut key: *mut zend_hash_key,
) {
    if php_zend_type_core::ptr_is_present((*key).key.is_null()) {
        zend_string_release_ex((*key).key, 0 as ::core::ffi::c_int != 0);
    }
}
unsafe extern "C" fn spl_object_storage_dtor(mut element: *mut zval) {
    let mut el: *mut spl_SplObjectStorageElement =
        (*element).value.ptr as *mut spl_SplObjectStorageElement;
    if php_zend_type_core::ptr_is_present(el.is_null()) {
        zend_object_release((*el).obj);
        zval_ptr_dtor(&raw mut (*el).inf);
        _efree(el as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn spl_object_storage_get(
    mut intern: *mut spl_SplObjectStorage,
    mut key: *mut zend_hash_key,
) -> *mut spl_SplObjectStorageElement {
    if php_zend_type_core::ptr_is_present((*key).key.is_null()) {
        return zend_hash_find_ptr(&raw mut (*intern).storage, (*key).key)
            as *mut spl_SplObjectStorageElement;
    } else {
        return zend_hash_index_find_ptr(&raw mut (*intern).storage, (*key).h)
            as *mut spl_SplObjectStorageElement;
    };
}
unsafe extern "C" fn spl_object_storage_create_element(
    mut obj: *mut zend_object,
    mut inf: *mut zval,
) -> *mut spl_SplObjectStorageElement {
    let mut pelement: *mut spl_SplObjectStorageElement = (if 0 != 0 {
        if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<spl_SplObjectStorageElement>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<spl_SplObjectStorageElement>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<spl_SplObjectStorageElement>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<spl_SplObjectStorageElement>() as size_t)
    }) as *mut spl_SplObjectStorageElement;
    (*pelement).obj = obj;
    zend_gc_addref(&raw mut (*obj).gc);
    if php_zend_type_core::ptr_is_present(inf.is_null()) {
        let mut _z1: *mut zval = &raw mut (*pelement).inf;
        let mut _z2: *const zval = inf;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    } else {
        (*pelement).inf.u1.type_info = IS_NULL as uint32_t;
    }
    return pelement;
}
unsafe extern "C" fn spl_object_storage_attach_handle(
    mut intern: *mut spl_SplObjectStorage,
    mut obj: *mut zend_object,
    mut inf: *mut zval,
) -> *mut spl_SplObjectStorageElement {
    let mut handle: uint32_t = (*obj).handle;
    let mut entry_zv: *mut zval =
        zend_hash_index_lookup(&raw mut (*intern).storage, handle as zend_ulong) as *mut zval;
    let mut pelement: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    if zval_get_type(entry_zv) as ::core::ffi::c_int != IS_NULL {
        let mut zv_inf: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        pelement = (*entry_zv).value.ptr as *mut spl_SplObjectStorageElement;
        let mut _z1: *mut zval = &raw mut zv_inf;
        let mut _z2: *const zval = &raw mut (*pelement).inf;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::ptr_is_present(inf.is_null()) {
            let mut _z1_0: *mut zval = &raw mut (*pelement).inf;
            let mut _z2_0: *const zval = inf;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_0).gc);
            }
        } else {
            (*pelement).inf.u1.type_info = IS_NULL as uint32_t;
        }
        zval_ptr_dtor(&raw mut zv_inf);
        return pelement;
    }
    (*entry_zv).value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    (*entry_zv).u1.type_info = IS_PTR as uint32_t;
    pelement = spl_object_storage_create_element(obj, inf);
    (*entry_zv).value.ptr = pelement as *mut ::core::ffi::c_void;
    return pelement;
}
unsafe extern "C" fn spl_object_storage_attach(
    mut intern: *mut spl_SplObjectStorage,
    mut obj: *mut zend_object,
    mut inf: *mut zval,
) -> *mut spl_SplObjectStorageElement {
    if ((*intern).flags & 2 as zend_long == 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return spl_object_storage_attach_handle(intern, obj, inf);
    }
    let mut pelement: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut element: spl_SplObjectStorageElement = _spl_SplObjectStorageElement {
        obj: ::core::ptr::null_mut::<zend_object>(),
        inf: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
    };
    let mut key: zend_hash_key = _zend_hash_key {
        h: 0,
        key: ::core::ptr::null_mut::<zend_string>(),
    };
    if spl_object_storage_get_hash(&raw mut key, intern, obj) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    }
    pelement = spl_object_storage_get(intern, &raw mut key);
    if php_zend_type_core::ptr_is_present(pelement.is_null()) {
        let mut zv_inf: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut zv_inf;
        let mut _z2: *const zval = &raw mut (*pelement).inf;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::ptr_is_present(inf.is_null()) {
            let mut _z1_0: *mut zval = &raw mut (*pelement).inf;
            let mut _z2_0: *const zval = inf;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_0).gc);
            }
        } else {
            (*pelement).inf.u1.type_info = IS_NULL as uint32_t;
        }
        spl_object_storage_free_hash(intern, &raw mut key);
        zval_ptr_dtor(&raw mut zv_inf);
        return pelement;
    }
    element.obj = obj;
    zend_gc_addref(&raw mut (*obj).gc);
    if php_zend_type_core::ptr_is_present(inf.is_null()) {
        let mut _z1_1: *mut zval = &raw mut element.inf;
        let mut _z2_1: *const zval = inf;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
    } else {
        element.inf.u1.type_info = IS_NULL as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(key.key.is_null()) {
        pelement = zend_hash_update_mem(
            &raw mut (*intern).storage,
            key.key,
            &raw mut element as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<spl_SplObjectStorageElement>() as size_t,
        ) as *mut spl_SplObjectStorageElement;
    } else {
        pelement = zend_hash_index_update_mem(
            &raw mut (*intern).storage,
            key.h,
            &raw mut element as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<spl_SplObjectStorageElement>() as size_t,
        ) as *mut spl_SplObjectStorageElement;
    }
    spl_object_storage_free_hash(intern, &raw mut key);
    return pelement;
}
unsafe extern "C" fn spl_object_storage_detach(
    mut intern: *mut spl_SplObjectStorage,
    mut obj: *mut zend_object,
) -> zend_result {
    if ((*intern).flags & 4 as zend_long == 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_hash_index_del(&raw mut (*intern).storage, (*obj).handle as zend_ulong);
    }
    let mut ret: zend_result = FAILURE;
    let mut key: zend_hash_key = _zend_hash_key {
        h: 0,
        key: ::core::ptr::null_mut::<zend_string>(),
    };
    if spl_object_storage_get_hash(&raw mut key, intern, obj) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return ret;
    }
    if php_zend_type_core::ptr_is_present(key.key.is_null()) {
        ret = zend_hash_del(&raw mut (*intern).storage, key.key);
    } else {
        ret = zend_hash_index_del(&raw mut (*intern).storage, key.h);
    }
    spl_object_storage_free_hash(intern, &raw mut key);
    return ret;
}
unsafe extern "C" fn spl_object_storage_addall(
    mut intern: *mut spl_SplObjectStorage,
    mut other: *mut spl_SplObjectStorage,
) {
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut __ht: *const HashTable = &raw mut (*other).storage;
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    let mut _idx: uint32_t = 0 as uint32_t;
    while _idx < (*__ht).nNumUsed {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            element = (*_z).value.ptr as *mut spl_SplObjectStorageElement;
            let mut zv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut obj: *mut zend_object = (*element).obj;
            zend_gc_addref(&raw mut (*obj).gc);
            let mut _z1: *mut zval = &raw mut zv;
            let mut _z2: *const zval = &raw mut (*element).inf;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            spl_object_storage_attach(intern, obj, &raw mut zv);
            zval_ptr_dtor(&raw mut zv);
            zend_object_release(obj);
        }
        _idx = _idx.wrapping_add(1);
        _z = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char).offset(
            (_idx as usize).wrapping_mul(
                (::core::mem::size_of::<zval>() as usize).wrapping_add(
                    ((!(*__ht).u.flags
                        & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t)
                        as usize)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as usize)
                                .wrapping_sub(::core::mem::size_of::<zval>() as usize)
                                .wrapping_div(
                                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as usize,
                                ),
                        ),
                ),
            ) as isize,
        ) as *mut zval;
    }
    (*intern).index = 0 as zend_long;
}
unsafe extern "C" fn spl_object_storage_new_ex(
    mut class_type: *mut zend_class_entry,
    mut orig: *mut zend_object,
) -> *mut zend_object {
    let mut intern: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    let mut parent: *mut zend_class_entry = class_type;
    intern = zend_object_alloc(
        ::core::mem::size_of::<spl_SplObjectStorage>() as size_t,
        parent,
    ) as *mut spl_SplObjectStorage;
    (*intern).pos = 0 as HashPosition;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    _zend_hash_init(
        &raw mut (*intern).storage,
        0 as uint32_t,
        Some(spl_object_storage_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    while php_zend_type_core::ptr_is_present(parent.is_null()) {
        if parent == spl_ce_SplObjectStorage {
            if class_type != spl_ce_SplObjectStorage {
                let mut get_hash: *mut zend_function = zend_hash_str_find_ptr(
                    &raw mut (*class_type).function_table,
                    b"gethash\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zend_function;
                if (*get_hash).common.scope != spl_ce_SplObjectStorage {
                    (*intern).fptr_get_hash = get_hash;
                }
                if php_zend_type_core::ptr_is_present((*intern).fptr_get_hash.is_null())
                    || php_zend_type_core::ptr_is_present((*class_type).arrayaccess_funcs_ptr.is_null())
                        && !(*(*class_type).arrayaccess_funcs_ptr)
                            .zf_offsetget
                            .is_null()
                    || php_zend_type_core::ptr_is_present((*class_type).arrayaccess_funcs_ptr.is_null())
                        && !(*(*class_type).arrayaccess_funcs_ptr)
                            .zf_offsetexists
                            .is_null()
                {
                    (*intern).flags |= SOS_OVERRIDDEN_READ_DIMENSION as zend_long;
                }
                if php_zend_type_core::ptr_is_present((*intern).fptr_get_hash.is_null())
                    || php_zend_type_core::ptr_is_present((*class_type).arrayaccess_funcs_ptr.is_null())
                        && !(*(*class_type).arrayaccess_funcs_ptr)
                            .zf_offsetset
                            .is_null()
                {
                    (*intern).flags |= SOS_OVERRIDDEN_WRITE_DIMENSION as zend_long;
                }
                if php_zend_type_core::ptr_is_present((*intern).fptr_get_hash.is_null())
                    || php_zend_type_core::ptr_is_present((*class_type).arrayaccess_funcs_ptr.is_null())
                        && !(*(*class_type).arrayaccess_funcs_ptr)
                            .zf_offsetunset
                            .is_null()
                {
                    (*intern).flags |= SOS_OVERRIDDEN_UNSET_DIMENSION as zend_long;
                }
            }
            break;
        } else {
            parent = (*parent).c2rust_unnamed.parent as *mut zend_class_entry;
        }
    }
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        let mut other: *mut spl_SplObjectStorage = spl_object_storage_from_obj(orig);
        spl_object_storage_addall(intern, other);
    }
    return &raw mut (*intern).std;
}
unsafe extern "C" fn spl_object_storage_clone(
    mut old_object: *mut zend_object,
) -> *mut zend_object {
    let mut new_object: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    new_object = spl_object_storage_new_ex((*old_object).ce as *mut zend_class_entry, old_object);
    zend_objects_clone_members(new_object, old_object);
    return new_object;
}
#[inline]
unsafe extern "C" fn spl_object_storage_debug_info(mut obj: *mut zend_object) -> *mut HashTable {
    let mut intern: *mut spl_SplObjectStorage = spl_object_storage_from_obj(obj);
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut props: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut storage: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut debug_info: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    props = (*(*obj).handlers)
        .get_properties
        .expect("non-null function pointer")(obj);
    debug_info = if 0 != 0 {
        if zend_hash_num_elements(props).wrapping_add(1 as uint32_t) <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0()
        } else {
            _zend_new_array(zend_hash_num_elements(props).wrapping_add(1 as uint32_t))
        }
    } else {
        _zend_new_array(zend_hash_num_elements(props).wrapping_add(1 as uint32_t))
    };
    zend_hash_copy(
        debug_info,
        props,
        ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut zval) -> ()>, copy_ctor_func_t>(
            Some(zval_add_ref as unsafe extern "C" fn(*mut zval) -> ()),
        ),
    );
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut storage;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut __ht: *const HashTable = &raw mut (*intern).storage;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            element = (*_z).value.ptr as *mut spl_SplObjectStorageElement;
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = &raw mut tmp;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            let mut obj_0: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z_1: *mut zval = &raw mut obj_0;
            let mut __o: *mut zend_object = (*element).obj;
            zend_gc_addref(&raw mut (*__o).gc);
            (*__z_1).value.obj = __o as *mut zend_object;
            (*__z_1).u1.type_info = IS_OBJECT_EX as uint32_t;
            add_assoc_zval_ex(
                &raw mut tmp,
                b"obj\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut obj_0,
            );
            let mut _pz: *mut zval = &raw mut (*element).inf;
            if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                zval_addref_p(_pz as *mut zval);
            }
            add_assoc_zval_ex(
                &raw mut tmp,
                b"inf\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut (*element).inf,
            );
            zend_hash_next_index_insert(storage.value.arr as *mut HashTable, &raw mut tmp);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    spl_set_private_debug_info_property(
        spl_ce_SplObjectStorage,
        b"storage\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"storage\0" as *const u8 as *const ::core::ffi::c_char),
        debug_info,
        &raw mut storage,
    );
    return debug_info;
}
unsafe extern "C" fn spl_object_storage_get_gc(
    mut obj: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut intern: *mut spl_SplObjectStorage = spl_object_storage_from_obj(obj);
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
    let mut __ht: *const HashTable = &raw mut (*intern).storage;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            element = (*_z).value.ptr as *mut spl_SplObjectStorageElement;
            zend_get_gc_buffer_add_obj(gc_buffer, (*element).obj as *mut zend_object);
            zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*element).inf);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    zend_get_gc_buffer_use(gc_buffer, table as *mut *mut zval, n);
    return zend_std_get_properties(obj);
}
unsafe extern "C" fn spl_object_storage_compare_info(
    mut e1: *mut zval,
    mut e2: *mut zval,
) -> ::core::ffi::c_int {
    let mut s1: *mut spl_SplObjectStorageElement =
        (*e1).value.ptr as *mut spl_SplObjectStorageElement;
    let mut s2: *mut spl_SplObjectStorageElement =
        (*e2).value.ptr as *mut spl_SplObjectStorageElement;
    return zend_compare(&raw mut (*s1).inf, &raw mut (*s2).inf);
}
unsafe extern "C" fn spl_object_storage_compare_objects(
    mut o1: *mut zval,
    mut o2: *mut zval,
) -> ::core::ffi::c_int {
    let mut zo1: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut zo2: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    if zval_get_type(o1) as ::core::ffi::c_int != IS_OBJECT
        || zval_get_type(o2) as ::core::ffi::c_int != IS_OBJECT
        || (*(*(*o1).value.obj).handlers).compare != (*(*(*o2).value.obj).handlers).compare
    {
        return zend_std_compare_objects(o1 as *mut zval, o2 as *mut zval);
    }
    zo1 = (*o1).value.obj as *mut zend_object;
    zo2 = (*o2).value.obj as *mut zend_object;
    if (*zo1).ce != spl_ce_SplObjectStorage || (*zo2).ce != spl_ce_SplObjectStorage {
        return ZEND_UNCOMPARABLE;
    }
    return zend_hash_compare(
        &raw mut (*(spl_object_storage_from_obj
            as unsafe extern "C" fn(*mut zend_object) -> *mut spl_SplObjectStorage)(
            (*o1).value.obj as *mut zend_object,
        ))
        .storage,
        &raw mut (*(spl_object_storage_from_obj
            as unsafe extern "C" fn(*mut zend_object) -> *mut spl_SplObjectStorage)(
            (*o2).value.obj as *mut zend_object,
        ))
        .storage,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>,
            compare_func_t,
        >(Some(
            spl_object_storage_compare_info
                as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
        )),
        0 as ::core::ffi::c_int != 0,
    );
}
unsafe extern "C" fn spl_SplObjectStorage_new(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    return spl_object_storage_new_ex(class_type, ::core::ptr::null_mut::<zend_object>());
}
unsafe extern "C" fn spl_object_storage_contains(
    mut intern: *mut spl_SplObjectStorage,
    mut obj: *mut zend_object,
) -> bool {
    if php_zend_type_core::ptr_is_absent((*intern).fptr_get_hash.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return !zend_hash_index_find(&raw mut (*intern).storage, (*obj).handle as zend_ulong)
            .is_null();
    }
    let mut key: zend_hash_key = _zend_hash_key {
        h: 0,
        key: ::core::ptr::null_mut::<zend_string>(),
    };
    if spl_object_storage_get_hash(&raw mut key, intern, obj) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return true_0 != 0;
    }
    let mut found: bool = zend_hash_exists(&raw mut (*intern).storage, key.key);
    zend_string_release_ex(key.key, 0 as ::core::ffi::c_int != 0);
    return found;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_attach(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut inf: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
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
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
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
                current_block_70 = 6367734732029634840;
            } else {
                current_block_70 = 26972500619410423;
            }
        } else {
            current_block_70 = 26972500619410423;
        }
        match current_block_70 {
            6367734732029634840 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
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
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 6367734732029634840;
                        } else {
                            current_block_70 = 13619784596304402172;
                        }
                    } else {
                        current_block_70 = 13619784596304402172;
                    }
                    match current_block_70 {
                        6367734732029634840 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut inf,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    spl_object_storage_attach(intern, obj, inf);
}
unsafe extern "C" fn spl_object_storage_has_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut check_empty: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut intern: *mut spl_SplObjectStorage = spl_object_storage_from_obj(object);
    if (php_zend_type_core::ptr_is_absent(offset.is_null())
        || zval_get_type(offset) as ::core::ffi::c_int != 8 as ::core::ffi::c_int
        || (*intern).flags & 1 as zend_long != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        return zend_std_has_dimension(object, offset as *mut zval, check_empty);
    }
    let mut element: *mut spl_SplObjectStorageElement = zend_hash_index_find_ptr(
        &raw mut (*intern).storage,
        (*(*offset).value.obj).handle as zend_ulong,
    ) as *mut spl_SplObjectStorageElement;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(check_empty) {
        return i_zend_is_true(&raw mut (*element).inf) as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn spl_object_storage_read_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut type_0: ::core::ffi::c_int,
    mut rv: *mut zval,
) -> *mut zval {
    let mut intern: *mut spl_SplObjectStorage = spl_object_storage_from_obj(object);
    if (php_zend_type_core::ptr_is_absent(offset.is_null())
        || zval_get_type(offset) as ::core::ffi::c_int != 8 as ::core::ffi::c_int
        || (*intern).flags & 1 as zend_long != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        return zend_std_read_dimension(object, offset as *mut zval, type_0, rv as *mut zval)
            as *mut zval;
    }
    let mut element: *mut spl_SplObjectStorageElement = zend_hash_index_find_ptr(
        &raw mut (*intern).storage,
        (*(*offset).value.obj).handle as zend_ulong,
    ) as *mut spl_SplObjectStorageElement;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        if type_0 == BP_VAR_IS {
            return &raw mut executor_globals.uninitialized_zval;
        }
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Object not found\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zval>();
    } else {
        let mut _z3: *mut zval = &raw mut (*element).inf;
        if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zval_addref_p(_z3 as *mut zval);
                }
            } else {
                zval_addref_p(_z3 as *mut zval);
            }
        }
        let mut _z1: *mut zval = rv;
        let mut _z2: *const zval = _z3;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        return rv;
    };
}
unsafe extern "C" fn spl_object_storage_write_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut inf: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = spl_object_storage_from_obj(object);
    if (php_zend_type_core::ptr_is_absent(offset.is_null())
        || zval_get_type(offset) as ::core::ffi::c_int != 8 as ::core::ffi::c_int
        || (*intern).flags & 2 as zend_long != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_std_write_dimension(object, offset as *mut zval, inf as *mut zval);
        return;
    }
    spl_object_storage_attach_handle(intern, (*offset).value.obj as *mut zend_object, inf);
}
unsafe extern "C" fn spl_multiple_iterator_write_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut inf: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = spl_object_storage_from_obj(object);
    if (php_zend_type_core::ptr_is_absent(offset.is_null())
        || zval_get_type(offset) as ::core::ffi::c_int != 8 as ::core::ffi::c_int
        || (*intern).flags & 2 as zend_long != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_std_write_dimension(object, offset as *mut zval, inf as *mut zval);
        return;
    }
    if ((*(*(*offset).value.obj).ce).iterator_funcs_ptr.is_null()
        || (*(*(*(*offset).value.obj).ce).iterator_funcs_ptr)
            .zf_valid
            .is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_type_error(
            b"Can only attach objects that implement the Iterator interface\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    spl_object_storage_attach_handle(intern, (*offset).value.obj as *mut zend_object, inf);
}
unsafe extern "C" fn spl_object_storage_unset_dimension(
    mut object: *mut zend_object,
    mut offset: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = spl_object_storage_from_obj(object);
    if (zval_get_type(offset) as ::core::ffi::c_int != 8 as ::core::ffi::c_int
        || (*intern).flags & 4 as zend_long != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_std_unset_dimension(object, offset as *mut zval);
        return;
    }
    zend_hash_index_del(
        &raw mut (*intern).storage,
        (*(*offset).value.obj).handle as zend_ulong,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_detach(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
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
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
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
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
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
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    spl_object_storage_detach(intern, obj);
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    (*intern).index = 0 as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_getHash(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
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
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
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
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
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
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = php_spl_object_hash(obj);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_offsetGet(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut key: zend_hash_key = _zend_hash_key {
        h: 0,
        key: ::core::ptr::null_mut::<zend_string>(),
    };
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
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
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
                current_block_41 = 1434579379687443766;
            } else {
                current_block_41 = 12147880666119273379;
            }
        } else {
            current_block_41 = 12147880666119273379;
        }
        match current_block_41 {
            1434579379687443766 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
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
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if spl_object_storage_get_hash(&raw mut key, intern, obj) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    element = spl_object_storage_get(intern, &raw mut key);
    spl_object_storage_free_hash(intern, &raw mut key);
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Object not found\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        let mut _z3: *mut zval = &raw mut (*element).inf;
        if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zval_addref_p(_z3 as *mut zval);
                }
            } else {
                zval_addref_p(_z3 as *mut zval);
            }
        }
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = _z3;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_addAll(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut other: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut obj,
        spl_ce_SplObjectStorage,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    other = spl_object_storage_from_obj((*obj).value.obj as *mut zend_object);
    spl_object_storage_addall(intern, other);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zend_hash_num_elements(&raw mut (*intern).storage) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_removeAll(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut other: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut obj,
        spl_ce_SplObjectStorage,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    other = spl_object_storage_from_obj((*obj).value.obj as *mut zend_object);
    zend_hash_internal_pointer_reset(&raw mut (*other).storage);
    loop {
        element = zend_hash_get_current_data_ptr_ex(
            &raw mut (*other).storage,
            &raw mut (*other).storage.nInternalPointer,
        ) as *mut spl_SplObjectStorageElement;
        if php_zend_type_core::ptr_is_absent(element.is_null()) {
            break;
        }
        if spl_object_storage_detach(intern, (*element).obj) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            zend_hash_move_forward(&raw mut (*other).storage);
        }
    }
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    (*intern).index = 0 as zend_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zend_hash_num_elements(&raw mut (*intern).storage) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_removeAllExcept(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut other: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut obj,
        spl_ce_SplObjectStorage,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    other = spl_object_storage_from_obj((*obj).value.obj as *mut zend_object);
    let mut __ht: *const HashTable = &raw mut (*intern).storage;
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    let mut _idx: uint32_t = 0 as uint32_t;
    while _idx < (*__ht).nNumUsed {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            element = (*_z).value.ptr as *mut spl_SplObjectStorageElement;
            let mut elem_obj: *mut zend_object = (*element).obj;
            zend_gc_addref(&raw mut (*elem_obj).gc);
            if !spl_object_storage_contains(other, elem_obj) {
                spl_object_storage_detach(intern, elem_obj);
            }
            zend_object_release(elem_obj);
        }
        _idx = _idx.wrapping_add(1);
        _z = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char).offset(
            (_idx as usize).wrapping_mul(
                (::core::mem::size_of::<zval>() as usize).wrapping_add(
                    ((!(*__ht).u.flags
                        & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t)
                        as usize)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as usize)
                                .wrapping_sub(::core::mem::size_of::<zval>() as usize)
                                .wrapping_div(
                                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as usize,
                                ),
                        ),
                ),
            ) as isize,
        ) as *mut zval;
    }
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    (*intern).index = 0 as zend_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zend_hash_num_elements(&raw mut (*intern).storage) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_contains(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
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
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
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
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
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
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info =
        (if php_zend_type_core::value_is_nonzero(spl_object_storage_contains(intern, obj) as ::core::ffi::c_int) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut mode: zend_long = PHP_COUNT_NORMAL as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mode,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if mode == PHP_COUNT_RECURSIVE as zend_long {
        let mut count: zend_long = php_count_recursive(&raw mut (*intern).storage);
        if (php_zend_type_core::value_is_negative(count)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = count;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = zend_hash_num_elements(&raw mut (*intern).storage) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_rewind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    (*intern).index = 0 as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_valid(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info =
        (if zend_hash_has_more_elements_ex(&raw mut (*intern).storage, &raw mut (*intern).pos)
            as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_key(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*intern).index;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_current(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    element = zend_hash_get_current_data_ptr_ex(&raw mut (*intern).storage, &raw mut (*intern).pos)
        as *mut spl_SplObjectStorageElement;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        zend_throw_exception(
            spl_ce_RuntimeException,
            b"Called current() on invalid iterator\0" as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __o: *mut zend_object = (*element).obj;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_getInfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    element = zend_hash_get_current_data_ptr_ex(&raw mut (*intern).storage, &raw mut (*intern).pos)
        as *mut spl_SplObjectStorageElement;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = &raw mut (*element).inf;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_setInfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut inf: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut inf,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    element = zend_hash_get_current_data_ptr_ex(&raw mut (*intern).storage, &raw mut (*intern).pos)
        as *mut spl_SplObjectStorageElement;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut garbage: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut garbage;
    let mut _z2: *const zval = &raw mut (*element).inf;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    let mut _z1_0: *mut zval = &raw mut (*element).inf;
    let mut _z2_0: *const zval = inf;
    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
    (*_z1_0).value.counted = _gc_0;
    (*_z1_0).u1.type_info = _t_0;
    if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc_0).gc);
    }
    zval_ptr_dtor(&raw mut garbage);
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_next(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_hash_move_forward_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    (*intern).index += 1;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_seek(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut position: zend_long = 0;
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut position,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(position)
        || position >= zend_hash_num_elements(&raw mut (*intern).storage) as zend_long
    {
        zend_throw_exception_ex(
            spl_ce_OutOfBoundsException,
            0 as zend_long,
            b"Seek position %ld is out of range\0" as *const u8 as *const ::core::ffi::c_char,
            position,
        );
        return;
    }
    if php_zend_type_core::value_is_zero(position) {
        zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
        (*intern).index = 0 as zend_long;
    } else if position > (*intern).index {
        loop {
            zend_hash_move_forward_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
            (*intern).index += 1;
            if !(position > (*intern).index) {
                break;
            }
        }
    } else if position < (*intern).index {
        if (*intern).index - position > position {
            zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
            (*intern).index = 0 as zend_long;
            loop {
                zend_hash_move_forward_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
                (*intern).index += 1;
                if !(position > (*intern).index) {
                    break;
                }
            }
        } else {
            loop {
                zend_hash_move_backwards_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
                (*intern).index -= 1;
                if !(position < (*intern).index) {
                    break;
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_serialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut members: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut flags: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut pos: HashPosition = 0;
    let mut var_hash: php_serialize_data_t = ::core::ptr::null_mut::<php_serialize_data>();
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    var_hash = php_var_serialize_init();
    smart_str_appendl(
        &raw mut buf,
        b"x:\0" as *const u8 as *const ::core::ffi::c_char,
        2 as size_t,
    );
    let mut __z: *mut zval = &raw mut flags;
    (*__z).value.lval = zend_hash_num_elements(&raw mut (*intern).storage) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    php_var_serialize(&raw mut buf, &raw mut flags, &raw mut var_hash);
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut pos);
    while zend_hash_has_more_elements_ex(&raw mut (*intern).storage, &raw mut pos)
        as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        let mut obj: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        element = zend_hash_get_current_data_ptr_ex(&raw mut (*intern).storage, &raw mut pos)
            as *mut spl_SplObjectStorageElement;
        if php_zend_type_core::ptr_is_absent(element.is_null()) {
            smart_str_free(&raw mut buf);
            php_var_serialize_destroy(var_hash);
            (*return_value).u1.type_info = IS_NULL as uint32_t;
            return;
        }
        let mut __z_0: *mut zval = &raw mut obj;
        (*__z_0).value.obj = (*element).obj as *mut zend_object;
        (*__z_0).u1.type_info = IS_OBJECT_EX as uint32_t;
        let mut inf_copy: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut inf_copy;
        let mut _z2: *const zval = &raw mut (*element).inf;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        php_var_serialize(&raw mut buf, &raw mut obj, &raw mut var_hash);
        smart_str_appendc(&raw mut buf, ',' as i32 as ::core::ffi::c_char);
        php_var_serialize(&raw mut buf, &raw mut inf_copy, &raw mut var_hash);
        smart_str_appendc(&raw mut buf, ';' as i32 as ::core::ffi::c_char);
        zend_hash_move_forward_ex(&raw mut (*intern).storage, &raw mut pos);
        zval_ptr_dtor(&raw mut inf_copy);
    }
    smart_str_appendl(
        &raw mut buf,
        b"m:\0" as *const u8 as *const ::core::ffi::c_char,
        2 as size_t,
    );
    let mut __arr: *mut zend_array = zend_array_dup(zend_std_get_properties(
        (*execute_data).This.value.obj as *mut zend_object,
    )) as *mut zend_array;
    let mut __z_1: *mut zval = &raw mut members;
    (*__z_1).value.arr = __arr as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    php_var_serialize(&raw mut buf, &raw mut members, &raw mut var_hash);
    zval_ptr_dtor(&raw mut members);
    php_var_serialize_destroy(var_hash);
    let mut __z_2: *mut zval = return_value;
    let mut __s: *mut zend_string = smart_str_extract(&raw mut buf);
    (*__z_2).value.str_0 = __s as *mut zend_string;
    (*__z_2).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage_unserialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut buf_len: size_t = 0;
    let mut p: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut s: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut var_hash: php_unserialize_data_t = ::core::ptr::null_mut::<php_unserialize_data>();
    let mut pcount: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pmembers: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut count: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut buf,
        &raw mut buf_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(buf_len) {
        return;
    }
    p = buf as *const ::core::ffi::c_uchar;
    s = p;
    var_hash = php_var_unserialize_init();
    if !(*p as ::core::ffi::c_int != 'x' as i32 || {
        p = p.offset(1);
        *p as ::core::ffi::c_int != ':' as i32
    }) {
        p = p.offset(1);
        pcount = var_tmp_var(&raw mut var_hash);
        if !(php_var_unserialize(
            pcount,
            &raw mut p,
            s.offset(buf_len as isize),
            &raw mut var_hash,
        ) == 0
            || zval_get_type(pcount) as ::core::ffi::c_int != IS_LONG)
        {
            p = p.offset(-1);
            count = (*pcount).value.lval;
            if !(php_zend_type_core::value_is_negative(count)) {
                loop {
                    let fresh6 = count;
                    count = count - 1;
                    if !(php_zend_type_core::value_is_positive(fresh6)) {
                        current_block = 12497913735442871383;
                        break;
                    }
                    let mut pelement: *mut spl_SplObjectStorageElement =
                        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
                    let mut key: zend_hash_key = _zend_hash_key {
                        h: 0,
                        key: ::core::ptr::null_mut::<zend_string>(),
                    };
                    let mut entry: *mut zval = var_tmp_var(&raw mut var_hash);
                    let mut inf: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    inf.u1.type_info = IS_UNDEF as uint32_t;
                    if *p as ::core::ffi::c_int != ';' as i32 {
                        current_block = 13362044817598122797;
                        break;
                    }
                    p = p.offset(1);
                    if *p as ::core::ffi::c_int != 'O' as i32
                        && *p as ::core::ffi::c_int != 'C' as i32
                        && *p as ::core::ffi::c_int != 'r' as i32
                    {
                        current_block = 13362044817598122797;
                        break;
                    }
                    if php_var_unserialize(
                        entry,
                        &raw mut p,
                        s.offset(buf_len as isize),
                        &raw mut var_hash,
                    ) == 0
                    {
                        current_block = 13362044817598122797;
                        break;
                    }
                    if *p as ::core::ffi::c_int == ',' as i32 {
                        p = p.offset(1);
                        if php_var_unserialize(
                            &raw mut inf,
                            &raw mut p,
                            s.offset(buf_len as isize),
                            &raw mut var_hash,
                        ) == 0
                        {
                            zval_ptr_dtor(&raw mut inf);
                            current_block = 13362044817598122797;
                            break;
                        }
                    }
                    if zval_get_type(entry) as ::core::ffi::c_int != IS_OBJECT {
                        zval_ptr_dtor(&raw mut inf);
                        current_block = 13362044817598122797;
                        break;
                    } else if spl_object_storage_get_hash(
                        &raw mut key,
                        intern,
                        (*entry).value.obj as *mut zend_object,
                    ) as ::core::ffi::c_int
                        == FAILURE as ::core::ffi::c_int
                    {
                        zval_ptr_dtor(&raw mut inf);
                        current_block = 13362044817598122797;
                        break;
                    } else {
                        pelement = spl_object_storage_get(intern, &raw mut key);
                        spl_object_storage_free_hash(intern, &raw mut key);
                        if php_zend_type_core::ptr_is_present(pelement.is_null()) {
                            let mut obj: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            if !(zval_get_type(&raw mut (*pelement).inf) as ::core::ffi::c_int
                                == IS_UNDEF)
                            {
                                var_push_dtor(&raw mut var_hash, &raw mut (*pelement).inf);
                            }
                            let mut __z: *mut zval = &raw mut obj;
                            (*__z).value.obj = (*pelement).obj as *mut zend_object;
                            (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
                            var_push_dtor(&raw mut var_hash, &raw mut obj);
                        }
                        element = spl_object_storage_attach(
                            intern,
                            (*entry).value.obj as *mut zend_object,
                            if zval_get_type(&raw mut inf) as ::core::ffi::c_int == IS_UNDEF {
                                ::core::ptr::null_mut::<zval>()
                            } else {
                                &raw mut inf
                            },
                        );
                        var_replace(&raw mut var_hash, &raw mut inf, &raw mut (*element).inf);
                        zval_ptr_dtor(&raw mut inf);
                    }
                }
                match current_block {
                    13362044817598122797 => {}
                    _ => {
                        if !(*p as ::core::ffi::c_int != ';' as i32) {
                            p = p.offset(1);
                            if !(*p as ::core::ffi::c_int != 'm' as i32 || {
                                p = p.offset(1);
                                *p as ::core::ffi::c_int != ':' as i32
                            }) {
                                p = p.offset(1);
                                pmembers = var_tmp_var(&raw mut var_hash);
                                if !(php_var_unserialize(
                                    pmembers,
                                    &raw mut p,
                                    s.offset(buf_len as isize),
                                    &raw mut var_hash,
                                ) == 0
                                    || zval_get_type(pmembers) as ::core::ffi::c_int != IS_ARRAY)
                                {
                                    object_properties_load(
                                        &raw mut (*intern).std,
                                        (*pmembers).value.arr as *mut HashTable,
                                    );
                                    php_var_unserialize_destroy(var_hash);
                                    return;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    php_var_unserialize_destroy(var_hash);
    zend_throw_exception_ex(
        spl_ce_UnexpectedValueException,
        0 as zend_long,
        b"Error at offset %zd of %zd bytes\0" as *const u8 as *const ::core::ffi::c_char,
        (p as *mut ::core::ffi::c_char).offset_from(buf) as ::core::ffi::c_long,
        buf_len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage___serialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut elem: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if (2 as uint32_t).wrapping_mul(zend_hash_num_elements(&raw mut (*intern).storage))
            <= 8 as uint32_t
        {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(
                (2 as uint32_t).wrapping_mul(zend_hash_num_elements(&raw mut (*intern).storage)),
            ) as *mut zend_array
        }
    } else {
        _zend_new_array(
            (2 as uint32_t).wrapping_mul(zend_hash_num_elements(&raw mut (*intern).storage)),
        ) as *mut zend_array
    };
    let mut __z_0: *mut zval = &raw mut tmp;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut __ht: *const HashTable = &raw mut (*intern).storage;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            elem = (*_z).value.ptr as *mut spl_SplObjectStorageElement;
            let mut obj: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z_1: *mut zval = &raw mut obj;
            let mut __o: *mut zend_object = (*elem).obj;
            zend_gc_addref(&raw mut (*__o).gc);
            (*__z_1).value.obj = __o as *mut zend_object;
            (*__z_1).u1.type_info = IS_OBJECT_EX as uint32_t;
            zend_hash_next_index_insert(tmp.value.arr as *mut HashTable, &raw mut obj);
            let mut _pz: *mut zval = &raw mut (*elem).inf;
            if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                zval_addref_p(_pz as *mut zval);
            }
            zend_hash_next_index_insert(tmp.value.arr as *mut HashTable, &raw mut (*elem).inf);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    zend_hash_next_index_insert((*return_value).value.arr as *mut HashTable, &raw mut tmp);
    let mut __arr_1: *mut zend_array = zend_proptable_to_symtable(
        zend_std_get_properties(&raw mut (*intern).std),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_array;
    let mut __z_2: *mut zval = &raw mut tmp;
    (*__z_2).value.arr = __arr_1 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    zend_hash_next_index_insert((*return_value).value.arr as *mut HashTable, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage___unserialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    let mut data: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut storage_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut members_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"h\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut data,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    storage_zv = zend_hash_index_find(data, 0 as zend_ulong) as *mut zval;
    members_zv = zend_hash_index_find(data, 1 as zend_ulong) as *mut zval;
    if php_zend_type_core::ptr_is_absent(storage_zv.is_null())
        || php_zend_type_core::ptr_is_absent(members_zv.is_null())
        || zval_get_type(storage_zv) as ::core::ffi::c_int != IS_ARRAY
        || zval_get_type(members_zv) as ::core::ffi::c_int != IS_ARRAY
    {
        zend_throw_exception(
            spl_ce_UnexpectedValueException,
            b"Incomplete or ill-typed serialization data\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return;
    }
    if zend_hash_num_elements((*storage_zv).value.arr).wrapping_rem(2 as uint32_t) != 0 as uint32_t
    {
        zend_throw_exception(
            spl_ce_UnexpectedValueException,
            b"Odd number of elements\0" as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return;
    }
    key = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = (*storage_zv).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            val = _z;
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                if zval_get_type(key) as ::core::ffi::c_int != IS_OBJECT {
                    zend_throw_exception(
                        spl_ce_UnexpectedValueException,
                        b"Non-object key\0" as *const u8 as *const ::core::ffi::c_char,
                        0 as zend_long,
                    );
                    return;
                }
                if (zval_get_type(val) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    val = &raw mut (*(*val).value.ref_0).val as *mut zval;
                }
                spl_object_storage_attach(intern, (*key).value.obj as *mut zend_object, val);
                key = ::core::ptr::null_mut::<zval>();
            } else {
                key = val;
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    object_properties_load(
        &raw mut (*intern).std,
        (*members_zv).value.arr as *mut HashTable,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SplObjectStorage___debugInfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __arr: *mut zend_array =
        spl_object_storage_debug_info((*execute_data).This.value.obj as *mut zend_object)
            as *mut zend_array;
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
}
pub const SPL_MULTIPLE_ITERATOR_GET_ALL_CURRENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SPL_MULTIPLE_ITERATOR_GET_ALL_KEY: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    let mut flags: zend_long =
        (MIT_NEED_ALL as ::core::ffi::c_int | MIT_KEYS_NUMERIC as ::core::ffi::c_int) as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flags,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    (*intern).flags = flags;
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_getFlags(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*intern).flags;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_setFlags(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    intern = spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*intern).flags,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_attachIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    let mut iterator: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut zinfo: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut info_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut info_long: zend_long = 0;
    let mut info_is_null: bool = 1 as ::core::ffi::c_int != 0;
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
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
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
                current_block_74 = 17787701279558130514;
            } else {
                current_block_74 = 15089075282327824602;
            }
        } else {
            current_block_74 = 15089075282327824602;
        }
        match current_block_74 {
            17787701279558130514 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut iterator,
                    zend_ce_iterator,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if php_zend_type_core::ptr_is_present(zend_ce_iterator.is_null()) {
                        _error =
                            &raw mut (*(*zend_ce_iterator).name).val as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_74 = 17787701279558130514;
                        } else {
                            current_block_74 = 7018308795614528254;
                        }
                    } else {
                        current_block_74 = 7018308795614528254;
                    }
                    match current_block_74 {
                        17787701279558130514 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_str_or_long(
                                _arg,
                                &raw mut info_str,
                                &raw mut info_long,
                                &raw mut info_is_null,
                                1 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING_OR_LONG as ::core::ffi::c_int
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
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    intern = spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if !info_is_null {
        let mut element: *mut spl_SplObjectStorageElement =
            ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
        if php_zend_type_core::ptr_is_present(info_str.is_null()) {
            let mut __z_1: *mut zval = &raw mut zinfo;
            let mut __s: *mut zend_string = info_str;
            (*__z_1).value.str_0 = __s as *mut zend_string;
            (*__z_1).u1.type_info =
                (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
        } else {
            let mut __z_2: *mut zval = &raw mut zinfo;
            (*__z_2).value.lval = info_long;
            (*__z_2).u1.type_info = IS_LONG as uint32_t;
        }
        zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
        loop {
            element = zend_hash_get_current_data_ptr_ex(
                &raw mut (*intern).storage,
                &raw mut (*intern).pos,
            ) as *mut spl_SplObjectStorageElement;
            if php_zend_type_core::ptr_is_absent(element.is_null()) {
                break;
            }
            if fast_is_identical_function(&raw mut zinfo, &raw mut (*element).inf) {
                zend_throw_exception(
                    spl_ce_InvalidArgumentException,
                    b"Key duplication error\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
                return;
            }
            zend_hash_move_forward_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
        }
        spl_object_storage_attach(intern, iterator, &raw mut zinfo);
    } else {
        spl_object_storage_attach(intern, iterator, ::core::ptr::null_mut::<zval>());
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_detachIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut iterator: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut iterator,
        zend_ce_iterator,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    spl_object_storage_detach(intern, (*iterator).value.obj as *mut zend_object);
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    (*intern).index = 0 as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_containsIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut iterator: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut iterator,
        zend_ce_iterator,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info =
        (if spl_object_storage_contains(intern, (*iterator).value.obj as *mut zend_object)
            as ::core::ffi::c_int
            != 0
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_countIterators(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage =
        spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zend_hash_num_elements(&raw mut (*intern).storage) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_rewind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    intern = spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    loop {
        element =
            zend_hash_get_current_data_ptr_ex(&raw mut (*intern).storage, &raw mut (*intern).pos)
                as *mut spl_SplObjectStorageElement;
        if !(php_zend_type_core::ptr_is_present(element.is_null()) && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())) {
            break;
        }
        let mut it: *mut zend_object = (*element).obj;
        zend_gc_addref(&raw mut (*it).gc);
        zend_call_known_instance_method_with_0_params(
            (*(*(*it).ce).iterator_funcs_ptr).zf_rewind as *mut zend_function,
            it,
            ::core::ptr::null_mut::<zval>(),
        );
        zend_object_release(it);
        zend_hash_move_forward_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_next(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    intern = spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    loop {
        element =
            zend_hash_get_current_data_ptr_ex(&raw mut (*intern).storage, &raw mut (*intern).pos)
                as *mut spl_SplObjectStorageElement;
        if !(php_zend_type_core::ptr_is_present(element.is_null()) && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())) {
            break;
        }
        let mut it: *mut zend_object = (*element).obj;
        zend_gc_addref(&raw mut (*it).gc);
        zend_call_known_instance_method_with_0_params(
            (*(*(*it).ce).iterator_funcs_ptr).zf_next as *mut zend_function,
            it,
            ::core::ptr::null_mut::<zval>(),
        );
        zend_object_release(it);
        zend_hash_move_forward_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_valid(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut expect: zend_long = 0;
    let mut valid: zend_long = 0;
    intern = spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if zend_hash_num_elements(&raw mut (*intern).storage) == 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    expect = (if (*intern).flags & MIT_NEED_ALL as ::core::ffi::c_int as zend_long != 0 {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as zend_long;
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    loop {
        element =
            zend_hash_get_current_data_ptr_ex(&raw mut (*intern).storage, &raw mut (*intern).pos)
                as *mut spl_SplObjectStorageElement;
        if !(php_zend_type_core::ptr_is_present(element.is_null()) && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())) {
            break;
        }
        let mut it: *mut zend_object = (*element).obj;
        zend_gc_addref(&raw mut (*it).gc);
        zend_call_known_instance_method_with_0_params(
            (*(*(*it).ce).iterator_funcs_ptr).zf_valid as *mut zend_function,
            it,
            &raw mut retval,
        );
        zend_object_release(it);
        if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
            valid = (zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_TRUE)
                as ::core::ffi::c_int as zend_long;
            zval_ptr_dtor(&raw mut retval);
        } else {
            valid = 0 as zend_long;
        }
        if expect != valid {
            (*return_value).u1.type_info =
                (if php_zend_type_core::value_is_zero(expect) { IS_TRUE } else { IS_FALSE }) as uint32_t;
            return;
        }
        zend_hash_move_forward_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    }
    (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(expect) { IS_TRUE } else { IS_FALSE }) as uint32_t;
}
unsafe extern "C" fn spl_multiple_iterator_get_all(
    mut intern: *mut spl_SplObjectStorage,
    mut get_type: ::core::ffi::c_int,
    mut return_value: *mut zval,
) {
    let mut element: *mut spl_SplObjectStorageElement =
        ::core::ptr::null_mut::<spl_SplObjectStorageElement>();
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut valid: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut num_elements: ::core::ffi::c_int = 0;
    num_elements = zend_hash_num_elements(&raw mut (*intern).storage) as ::core::ffi::c_int;
    if num_elements < 1 as ::core::ffi::c_int {
        zend_throw_exception_ex(
            spl_ce_RuntimeException,
            0 as zend_long,
            b"Called %s() on an invalid iterator\0" as *const u8 as *const ::core::ffi::c_char,
            if get_type == SPL_MULTIPLE_ITERATOR_GET_ALL_CURRENT {
                b"current\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"key\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if num_elements as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(num_elements as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(num_elements as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    zend_hash_internal_pointer_reset_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    loop {
        element =
            zend_hash_get_current_data_ptr_ex(&raw mut (*intern).storage, &raw mut (*intern).pos)
                as *mut spl_SplObjectStorageElement;
        if !(php_zend_type_core::ptr_is_present(element.is_null()) && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())) {
            break;
        }
        let mut it: *mut zend_object = (*element).obj;
        let mut inf: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        zend_gc_addref(&raw mut (*it).gc);
        let mut _z1: *mut zval = &raw mut inf;
        let mut _z2: *const zval = &raw mut (*element).inf;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        zend_call_known_instance_method_with_0_params(
            (*(*(*it).ce).iterator_funcs_ptr).zf_valid as *mut zend_function,
            it,
            &raw mut retval,
        );
        if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
            valid = (zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_TRUE)
                as ::core::ffi::c_int;
            zval_ptr_dtor(&raw mut retval);
        } else {
            valid = 0 as ::core::ffi::c_int;
        }
        if php_zend_type_core::value_is_nonzero(valid) {
            if SPL_MULTIPLE_ITERATOR_GET_ALL_CURRENT == get_type {
                zend_call_known_instance_method_with_0_params(
                    (*(*(*it).ce).iterator_funcs_ptr).zf_current as *mut zend_function,
                    it,
                    &raw mut retval,
                );
            } else {
                zend_call_known_instance_method_with_0_params(
                    (*(*(*it).ce).iterator_funcs_ptr).zf_key as *mut zend_function,
                    it,
                    &raw mut retval,
                );
            }
            if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF {
                zend_object_release(it);
                zval_ptr_dtor(&raw mut inf);
                zend_throw_exception(
                    spl_ce_RuntimeException,
                    b"Failed to call sub iterator method\0" as *const u8
                        as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
                return;
            }
        } else if (*intern).flags & MIT_NEED_ALL as ::core::ffi::c_int as zend_long != 0 {
            zend_object_release(it);
            zval_ptr_dtor(&raw mut inf);
            if SPL_MULTIPLE_ITERATOR_GET_ALL_CURRENT == get_type {
                zend_throw_exception(
                    spl_ce_RuntimeException,
                    b"Called current() with non valid sub iterator\0" as *const u8
                        as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
            } else {
                zend_throw_exception(
                    spl_ce_RuntimeException,
                    b"Called key() with non valid sub iterator\0" as *const u8
                        as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
            }
            return;
        } else {
            retval.u1.type_info = IS_NULL as uint32_t;
        }
        if (*intern).flags & MIT_KEYS_ASSOC as ::core::ffi::c_int as zend_long != 0 {
            match zval_get_type(&raw mut inf) as ::core::ffi::c_int {
                IS_LONG => {
                    add_index_zval(return_value, inf.value.lval as zend_ulong, &raw mut retval);
                }
                IS_STRING => {
                    zend_symtable_update(
                        (*return_value).value.arr as *mut HashTable,
                        inf.value.str_0 as *mut zend_string,
                        &raw mut retval,
                    );
                }
                _ => {
                    zval_ptr_dtor(&raw mut retval);
                    zend_object_release(it);
                    zval_ptr_dtor(&raw mut inf);
                    zend_throw_exception(
                        spl_ce_InvalidArgumentException,
                        b"Sub-Iterator is associated with NULL\0" as *const u8
                            as *const ::core::ffi::c_char,
                        0 as zend_long,
                    );
                    return;
                }
            }
        } else {
            add_next_index_zval(return_value, &raw mut retval);
        }
        zend_object_release(it);
        zval_ptr_dtor(&raw mut inf);
        zend_hash_move_forward_ex(&raw mut (*intern).storage, &raw mut (*intern).pos);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_current(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    intern = spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    spl_multiple_iterator_get_all(intern, SPL_MULTIPLE_ITERATOR_GET_ALL_CURRENT, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_MultipleIterator_key(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut spl_SplObjectStorage = ::core::ptr::null_mut::<spl_SplObjectStorage>();
    intern = spl_object_storage_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    spl_multiple_iterator_get_all(intern, SPL_MULTIPLE_ITERATOR_GET_ALL_KEY, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_spl_observer(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    spl_ce_SplObserver = register_class_SplObserver();
    spl_ce_SplSubject = register_class_SplSubject();
    spl_ce_SplObjectStorage = register_class_SplObjectStorage(
        zend_ce_countable,
        spl_ce_SeekableIterator,
        zend_ce_serializable,
        zend_ce_arrayaccess,
    );
    (*spl_ce_SplObjectStorage).c2rust_unnamed_0.create_object = Some(
        spl_SplObjectStorage_new as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    )
        as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*spl_ce_SplObjectStorage).default_object_handlers = &raw mut spl_handler_SplObjectStorage;
    memcpy(
        &raw mut spl_handler_SplObjectStorage as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    spl_handler_SplObjectStorage.offset = 88 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    spl_handler_SplObjectStorage.compare = Some(
        spl_object_storage_compare_objects
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    spl_handler_SplObjectStorage.clone_obj = Some(
        spl_object_storage_clone as unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
    ) as zend_object_clone_obj_t;
    spl_handler_SplObjectStorage.get_gc = Some(
        spl_object_storage_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    spl_handler_SplObjectStorage.free_obj =
        Some(spl_SplObjectStorage_free_storage as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_free_obj_t;
    spl_handler_SplObjectStorage.read_dimension = Some(
        spl_object_storage_read_dimension
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
                *mut zval,
            ) -> *mut zval,
    ) as zend_object_read_dimension_t;
    spl_handler_SplObjectStorage.write_dimension = Some(
        spl_object_storage_write_dimension
            as unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
    ) as zend_object_write_dimension_t;
    spl_handler_SplObjectStorage.has_dimension = Some(
        spl_object_storage_has_dimension
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
            ) -> ::core::ffi::c_int,
    ) as zend_object_has_dimension_t;
    spl_handler_SplObjectStorage.unset_dimension = Some(
        spl_object_storage_unset_dimension
            as unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
    ) as zend_object_unset_dimension_t;
    memcpy(
        &raw mut spl_handler_MultipleIterator as *mut ::core::ffi::c_void,
        &raw mut spl_handler_SplObjectStorage as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    spl_handler_MultipleIterator.write_dimension = Some(
        spl_multiple_iterator_write_dimension
            as unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
    ) as zend_object_write_dimension_t;
    spl_ce_MultipleIterator = register_class_MultipleIterator(zend_ce_iterator);
    (*spl_ce_MultipleIterator).c2rust_unnamed_0.create_object = Some(
        spl_SplObjectStorage_new as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    )
        as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*spl_ce_MultipleIterator).default_object_handlers = &raw mut spl_handler_MultipleIterator;
    return SUCCESS;
}
static mut arginfo_class_SplObserver_update: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplSubject_attach: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplSubject_notify: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SplObjectStorage_attach: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_SplObjectStorage_detach: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_contains: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_addAll: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_getInfo: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SplObjectStorage_setInfo: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_count: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_valid: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SplObjectStorage_key: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SplObjectStorage_current: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SplObjectStorage_seek: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_unserialize: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_serialize: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SplObjectStorage_offsetExists: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_offsetGet: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_offsetSet: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_SplObjectStorage_offsetUnset: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage_getHash: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_SplObjectStorage___serialize: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_SplObjectStorage___unserialize: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_MultipleIterator___construct: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_MultipleIterator_setFlags: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_MultipleIterator_attachIterator: [zend_internal_arg_info; 3] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 3];
static mut arginfo_class_MultipleIterator_detachIterator: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_MultipleIterator_containsIterator: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut class_SplObserver_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut class_SplSubject_methods: [zend_function_entry; 4] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut class_SplObjectStorage_methods: [zend_function_entry; 26] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 26];
static mut class_MultipleIterator_methods: [zend_function_entry; 14] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 14];
unsafe extern "C" fn register_class_SplObserver() -> *mut zend_class_entry {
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
        b"SplObserver\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SplObserver\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SplObserver_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_interface(&raw mut ce);
    return class_entry;
}
unsafe extern "C" fn register_class_SplSubject() -> *mut zend_class_entry {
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
        b"SplSubject\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SplSubject\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SplSubject_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_interface(&raw mut ce);
    return class_entry;
}
unsafe extern "C" fn register_class_SplObjectStorage(
    mut class_entry_Countable: *mut zend_class_entry,
    mut class_entry_SeekableIterator: *mut zend_class_entry,
    mut class_entry_Serializable: *mut zend_class_entry,
    mut class_entry_ArrayAccess: *mut zend_class_entry,
) -> *mut zend_class_entry {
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
        b"SplObjectStorage\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SplObjectStorage\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SplObjectStorage_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    zend_class_implements(
        class_entry,
        4 as ::core::ffi::c_int,
        class_entry_Countable,
        class_entry_SeekableIterator,
        class_entry_Serializable,
        class_entry_ArrayAccess,
    );
    let mut attribute_Deprecated_func_attach_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"attach\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings.offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_attach_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .value;
    let mut __s: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_5 as ::core::ffi::c_int as isize)
        as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh0 = (*(&raw mut (*attribute_Deprecated_func_attach_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .name;
    *fresh0 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_attach_0_arg1_str: *mut zend_string = zend_string_init(
        b"use method SplObjectStorage::offsetSet() instead\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"use method SplObjectStorage::offsetSet() instead\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
    )
        as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_attach_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .value;
    let mut __s_0: *mut zend_string = attribute_Deprecated_func_attach_0_arg1_str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh1 = (*(&raw mut (*attribute_Deprecated_func_attach_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .name;
    *fresh1 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_detach_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"detach\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings.offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_1: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_detach_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .value;
    let mut __s_1: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_5 as ::core::ffi::c_int as isize)
        as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh2 = (*(&raw mut (*attribute_Deprecated_func_detach_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .name;
    *fresh2 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_detach_0_arg1_str: *mut zend_string = zend_string_init(
        b"use method SplObjectStorage::offsetUnset() instead\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"use method SplObjectStorage::offsetUnset() instead\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
    )
        as *mut zend_string;
    let mut __z_2: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_detach_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .value;
    let mut __s_2: *mut zend_string = attribute_Deprecated_func_detach_0_arg1_str;
    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
    (*__z_2).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh3 = (*(&raw mut (*attribute_Deprecated_func_detach_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .name;
    *fresh3 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_contains_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"contains\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings.offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_3: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_contains_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .value;
    let mut __s_3: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_5 as ::core::ffi::c_int as isize)
        as *mut zend_string;
    (*__z_3).value.str_0 = __s_3 as *mut zend_string;
    (*__z_3).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_3).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh4 = (*(&raw mut (*attribute_Deprecated_func_contains_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .name;
    *fresh4 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_contains_0_arg1_str: *mut zend_string = zend_string_init(
        b"use method SplObjectStorage::offsetExists() instead\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"use method SplObjectStorage::offsetExists() instead\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
    )
        as *mut zend_string;
    let mut __z_4: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_contains_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .value;
    let mut __s_4: *mut zend_string = attribute_Deprecated_func_contains_0_arg1_str;
    (*__z_4).value.str_0 = __s_4 as *mut zend_string;
    (*__z_4).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_4).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh5 = (*(&raw mut (*attribute_Deprecated_func_contains_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .name;
    *fresh5 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    return class_entry;
}
unsafe extern "C" fn register_class_MultipleIterator(
    mut class_entry_Iterator: *mut zend_class_entry,
) -> *mut zend_class_entry {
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
        b"MultipleIterator\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"MultipleIterator\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_MultipleIterator_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    zend_class_implements(class_entry, 1 as ::core::ffi::c_int, class_entry_Iterator);
    let mut const_MIT_NEED_ANY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_MIT_NEED_ANY_value;
    (*__z).value.lval = MIT_NEED_ANY as ::core::ffi::c_int as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut const_MIT_NEED_ANY_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"MIT_NEED_ANY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_MIT_NEED_ANY_name,
        &raw mut const_MIT_NEED_ANY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_MIT_NEED_ANY_name as *mut zend_string);
    let mut const_MIT_NEED_ALL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut const_MIT_NEED_ALL_value;
    (*__z_0).value.lval = MIT_NEED_ALL as ::core::ffi::c_int as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut const_MIT_NEED_ALL_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"MIT_NEED_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_MIT_NEED_ALL_name,
        &raw mut const_MIT_NEED_ALL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_MIT_NEED_ALL_name as *mut zend_string);
    let mut const_MIT_KEYS_NUMERIC_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut const_MIT_KEYS_NUMERIC_value;
    (*__z_1).value.lval = MIT_KEYS_NUMERIC as ::core::ffi::c_int as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut const_MIT_KEYS_NUMERIC_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"MIT_KEYS_NUMERIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_MIT_KEYS_NUMERIC_name,
        &raw mut const_MIT_KEYS_NUMERIC_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_MIT_KEYS_NUMERIC_name as *mut zend_string);
    let mut const_MIT_KEYS_ASSOC_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_2: *mut zval = &raw mut const_MIT_KEYS_ASSOC_value;
    (*__z_2).value.lval = MIT_KEYS_ASSOC as ::core::ffi::c_int as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    let mut const_MIT_KEYS_ASSOC_name: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(
        b"MIT_KEYS_ASSOC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_MIT_KEYS_ASSOC_name,
        &raw mut const_MIT_KEYS_ASSOC_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_MIT_KEYS_ASSOC_name as *mut zend_string);
    return class_entry;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    class_MultipleIterator_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_MultipleIterator___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getFlags\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_getFlags
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_key
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setFlags\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_setFlags
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_MultipleIterator_setFlags
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"attachIterator\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_attachIterator
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_MultipleIterator_attachIterator
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"detachIterator\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_detachIterator
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_MultipleIterator_detachIterator
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"containsIterator\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_containsIterator
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_MultipleIterator_containsIterator
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"countIterators\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_countIterators
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_key
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"rewind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_rewind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplSubject_notify as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"valid\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_valid
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_valid
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"key\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_key
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage___serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"current\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_current
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage___serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"next\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_MultipleIterator_next
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplSubject_notify as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__debugInfo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage___debugInfo
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage___serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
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
    arginfo_class_SplObjectStorage___serialize = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
            type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                        (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_SplSubject_notify = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
            type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                        (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_SplObjectStorage_valid = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
            type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                        (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_SplObjectStorage_key = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
            type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                        (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_MultipleIterator_containsIterator = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"iterator\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Iterator\0" as *const u8 as *const ::core::ffi::c_char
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
    ];
    arginfo_class_MultipleIterator_detachIterator = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"iterator\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Iterator\0" as *const u8 as *const ::core::ffi::c_char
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
    ];
    arginfo_class_MultipleIterator_attachIterator = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"iterator\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Iterator\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"info\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_MultipleIterator_setFlags = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
    arginfo_class_MultipleIterator___construct = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"MultipleIterator::MIT_NEED_ALL | MultipleIterator::MIT_KEYS_NUMERIC\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    class_SplObjectStorage_methods = [
        _zend_function_entry {
            fname: b"attach\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_attach
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_attach
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"detach\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_detach
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_detach
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"contains\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_contains
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_contains
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"addAll\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_addAll
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_addAll
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"removeAll\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_removeAll
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_addAll
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"removeAllExcept\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_removeAllExcept
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_addAll
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getInfo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_getInfo
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_getInfo
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setInfo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_setInfo
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_setInfo
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_count
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_count
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"rewind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_rewind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplSubject_notify as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"valid\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_valid
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_valid
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"key\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_key
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_key
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"current\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_current
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_current
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"next\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_next
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplSubject_notify as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"seek\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_seek
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_seek
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"unserialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_unserialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_unserialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"serialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_serialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"offsetExists\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_contains
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_offsetExists
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"offsetGet\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_offsetGet
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_offsetGet
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"offsetSet\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_attach
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_offsetSet
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"offsetUnset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_detach
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_offsetUnset
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getHash\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage_getHash
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage_getHash
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__serialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage___serialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage___serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__unserialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage___unserialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage___unserialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__debugInfo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SplObjectStorage___debugInfo
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SplObjectStorage___serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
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
    arginfo_class_SplObjectStorage___unserialize = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
    arginfo_class_SplObjectStorage_getHash = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
    ];
    arginfo_class_SplObjectStorage_offsetUnset = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_class_SplObjectStorage_offsetSet = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"info\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SplObjectStorage_offsetGet = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_class_SplObjectStorage_offsetExists = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_class_SplObjectStorage_serialize = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
            type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                        (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_SplObjectStorage_unserialize = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
    arginfo_class_SplObjectStorage_seek = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
            name: b"offset\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
    arginfo_class_SplObjectStorage_current = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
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
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_SplObjectStorage_count = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"COUNT_NORMAL\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SplObjectStorage_setInfo = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"info\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
    ];
    arginfo_class_SplObjectStorage_getInfo = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_0,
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
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 1 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_SplObjectStorage_addAll = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"storage\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SplObjectStorage\0" as *const u8 as *const ::core::ffi::c_char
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
    ];
    arginfo_class_SplObjectStorage_contains = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
    ];
    arginfo_class_SplObjectStorage_detach = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
    ];
    arginfo_class_SplObjectStorage_attach = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            name: b"info\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    class_SplSubject_methods = [
        _zend_function_entry {
            fname: b"attach\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SplSubject_attach as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"detach\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SplSubject_attach as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"notify\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SplSubject_notify as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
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
    arginfo_class_SplSubject_attach = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"observer\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SplObserver\0" as *const u8 as *const ::core::ffi::c_char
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
    ];
    class_SplObserver_methods = [
        _zend_function_entry {
            fname: b"update\0" as *const u8 as *const ::core::ffi::c_char,
            handler: None,
            arg_info: &raw const arginfo_class_SplObserver_update as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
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
    arginfo_class_SplObserver_update = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"subject\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SplSubject\0" as *const u8 as *const ::core::ffi::c_char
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
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
