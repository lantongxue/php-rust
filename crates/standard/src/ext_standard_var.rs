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
pub struct php_unserialize_data {
    _private: [u8; 0],
}

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_get_recursion_guard(zobj: *mut zend_object) -> *mut uint32_t;
    fn zend_get_properties_for(obj: *mut zval, purpose: zend_prop_purpose) -> *mut HashTable;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    static mut zend_write: zend_write_func_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    static mut zend_standard_class_def: *mut zend_class_entry;
    fn zend_mangle_property_name(
        src1: *const ::core::ffi::c_char,
        src1_length: size_t,
        src2: *const ::core::ffi::c_char,
        src2_length: size_t,
        internal: bool,
    ) -> *mut zend_string;
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_type_to_string(type_0: zend_type) -> *mut zend_string;
    fn zend_lazy_object_get_property_info_for_slot(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn OnUpdateLong(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_read_property_ex(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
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
    fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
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
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_memory_usage(real_usage: bool) -> size_t;
    fn zend_memory_peak_usage(real_usage: bool) -> size_t;
    fn zend_memory_reset_peak_usage();
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_empty_element(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    fn zend_array_count(ht: *mut HashTable) -> uint32_t;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_gcvt(
        value: ::core::ffi::c_double,
        ndigit: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        exponent: ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_is_valid_class_name(name: *mut zend_string) -> bool;
    fn zend_call_stack_size_error();
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_get_property_info_for_slot_slow(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
    fn zend_rsrc_list_get_rsrc_type(res: *mut zend_resource) -> *const ::core::ffi::c_char;
    fn php_printf(format: *const ::core::ffi::c_char, ...) -> size_t;
    fn php_printf_unchecked(format: *const ::core::ffi::c_char, ...) -> size_t;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    static mut core_globals: _php_core_globals;
    fn php_addcslashes_str(
        str: *const ::core::ffi::c_char,
        len: size_t,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
    fn php_addcslashes(
        str: *mut zend_string,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
    fn php_str_to_str(
        haystack: *const ::core::ffi::c_char,
        length: size_t,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
    ) -> *mut zend_string;
    static mut basic_globals: php_basic_globals;
    fn php_var_unserialize(
        rval: *mut zval,
        p: *mut *const ::core::ffi::c_uchar,
        max: *const ::core::ffi::c_uchar,
        var_hash: *mut php_unserialize_data_t,
    ) -> ::core::ffi::c_int;
    fn php_var_unserialize_init() -> php_unserialize_data_t;
    fn php_var_unserialize_destroy(d: php_unserialize_data_t);
    fn php_var_unserialize_get_allowed_classes(d: php_unserialize_data_t) -> *mut HashTable;
    fn php_var_unserialize_set_allowed_classes(d: php_unserialize_data_t, classes: *mut HashTable);
    fn php_var_unserialize_set_max_depth(d: php_unserialize_data_t, max_depth: zend_long);
    fn php_var_unserialize_get_max_depth(d: php_unserialize_data_t) -> zend_long;
    fn php_var_unserialize_set_cur_depth(d: php_unserialize_data_t, cur_depth: zend_long);
    fn php_var_unserialize_get_cur_depth(d: php_unserialize_data_t) -> zend_long;
    fn var_tmp_var(var_hashx: *mut php_unserialize_data_t) -> *mut zval;
    static mut php_ce_incomplete_class: *mut zend_class_entry;
    fn php_lookup_class_name(object: *mut zend_object) -> *mut zend_string;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_append_double(
        str: *mut smart_str,
        num: ::core::ffi::c_double,
        precision: ::core::ffi::c_int,
        zero_fraction: bool,
    );
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
pub type zend_write_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: C2RustUnnamed_15 = 1;
pub const ZEND_PROPERTY_HOOK_GET: C2RustUnnamed_15 = 0;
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
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_core_globals {
    pub output_buffering: zend_long,
    pub implicit_flush: bool,
    pub enable_dl: bool,
    pub display_errors: uint8_t,
    pub display_startup_errors: bool,
    pub log_errors: bool,
    pub ignore_repeated_errors: bool,
    pub ignore_repeated_source: bool,
    pub report_memleaks: bool,
    pub output_handler: *mut ::core::ffi::c_char,
    pub unserialize_callback_func: *mut ::core::ffi::c_char,
    pub serialize_precision: zend_long,
    pub memory_limit: zend_long,
    pub max_memory_limit: zend_long,
    pub max_input_time: zend_long,
    pub error_log: *mut ::core::ffi::c_char,
    pub doc_root: *mut ::core::ffi::c_char,
    pub user_dir: *mut ::core::ffi::c_char,
    pub include_path: *mut ::core::ffi::c_char,
    pub open_basedir: *mut ::core::ffi::c_char,
    pub open_basedir_modified: bool,
    pub extension_dir: *mut ::core::ffi::c_char,
    pub php_binary: *mut ::core::ffi::c_char,
    pub sys_temp_dir: *mut ::core::ffi::c_char,
    pub upload_tmp_dir: *mut ::core::ffi::c_char,
    pub upload_max_filesize: zend_long,
    pub error_append_string: *mut ::core::ffi::c_char,
    pub error_prepend_string: *mut ::core::ffi::c_char,
    pub auto_prepend_file: *mut ::core::ffi::c_char,
    pub auto_append_file: *mut ::core::ffi::c_char,
    pub input_encoding: *mut ::core::ffi::c_char,
    pub internal_encoding: *mut ::core::ffi::c_char,
    pub output_encoding: *mut ::core::ffi::c_char,
    pub arg_separator: arg_separators,
    pub variables_order: *mut ::core::ffi::c_char,
    pub rfc1867_protected_variables: HashTable,
    pub connection_status: ::core::ffi::c_short,
    pub ignore_user_abort: bool,
    pub header_is_being_sent: ::core::ffi::c_uchar,
    pub tick_functions: zend_llist,
    pub http_globals: [zval; 6],
    pub expose_php: bool,
    pub register_argc_argv: bool,
    pub auto_globals_jit: bool,
    pub html_errors: bool,
    pub xmlrpc_errors: bool,
    pub docref_root: *mut ::core::ffi::c_char,
    pub docref_ext: *mut ::core::ffi::c_char,
    pub xmlrpc_error_number: zend_long,
    pub activated_auto_globals: [bool; 8],
    pub modules_activated: bool,
    pub file_uploads: bool,
    pub during_request_startup: bool,
    pub allow_url_fopen: bool,
    pub enable_post_data_reading: bool,
    pub report_zend_debug: bool,
    pub last_error_type: ::core::ffi::c_int,
    pub last_error_lineno: ::core::ffi::c_int,
    pub last_error_message: *mut zend_string,
    pub last_error_file: *mut zend_string,
    pub php_sys_temp_dir: *mut ::core::ffi::c_char,
    pub max_input_nesting_level: zend_long,
    pub max_input_vars: zend_long,
    pub user_ini_filename: *mut ::core::ffi::c_char,
    pub user_ini_cache_ttl: zend_long,
    pub request_order: *mut ::core::ffi::c_char,
    pub mail_log: *mut ::core::ffi::c_char,
    pub mail_cr_lf_mode: *mut zend_string,
    pub mail_x_header: bool,
    pub mail_mixed_lf_and_crlf: bool,
    pub in_error_log: bool,
    pub allow_url_include: bool,
    pub in_user_include: bool,
    pub have_called_openlog: bool,
    pub syslog_facility: zend_long,
    pub syslog_ident: *mut ::core::ffi::c_char,
    pub syslog_filter: zend_long,
    pub error_log_mode: zend_long,
}
pub type arg_separators = _arg_separators;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _arg_separators {
    pub output: *mut zend_string,
    pub input: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct url_adapt_state_ex_t {
    pub tag: smart_str,
    pub arg: smart_str,
    pub val: smart_str,
    pub buf: smart_str,
    pub result: smart_str,
    pub form_app: smart_str,
    pub url_app: smart_str,
    pub active: ::core::ffi::c_int,
    pub lookup_data: *mut ::core::ffi::c_char,
    pub state: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub attr_val: smart_str,
    pub tag_type: ::core::ffi::c_int,
    pub attr_type: ::core::ffi::c_int,
    pub tags: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_basic_globals {
    pub user_shutdown_function_names: *mut HashTable,
    pub putenv_ht: HashTable,
    pub strtok_string: *mut zend_string,
    pub ctype_string: *mut zend_string,
    pub locale_changed: bool,
    pub strtok_last: *mut ::core::ffi::c_char,
    pub strtok_table: [::core::ffi::c_char; 256],
    pub strtok_len: size_t,
    pub user_compare_fci: zend_fcall_info,
    pub user_compare_fci_cache: zend_fcall_info_cache,
    pub user_tick_functions: *mut zend_llist,
    pub active_ini_file_section: zval,
    pub last_http_headers: zval,
    pub page_uid: zend_long,
    pub page_gid: zend_long,
    pub page_inode: zend_long,
    pub page_mtime: time_t,
    pub CurrentStatFile: *mut zend_string,
    pub CurrentLStatFile: *mut zend_string,
    pub ssb: php_stream_statbuf,
    pub lssb: php_stream_statbuf,
    pub syslog_device: *mut ::core::ffi::c_char,
    pub serialize_lock: ::core::ffi::c_uint,
    pub serialize: C2RustUnnamed_17,
    pub unserialize: C2RustUnnamed_16,
    pub url_adapt_session_ex: url_adapt_state_ex_t,
    pub url_adapt_session_hosts_ht: HashTable,
    pub url_adapt_output_ex: url_adapt_state_ex_t,
    pub url_adapt_output_hosts_ht: HashTable,
    pub user_filter_map: *mut HashTable,
    pub umask: ::core::ffi::c_int,
    pub unserialize_max_depth: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub data: *mut php_unserialize_data,
    pub level: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub data: *mut php_serialize_data,
    pub level: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_serialize_data {
    pub ht: HashTable,
    pub n: uint32_t,
    pub incomplete_classes_only: bool,
}
pub type php_basic_globals = _php_basic_globals;
pub type php_serialize_data_t = *mut php_serialize_data;
pub type php_unserialize_data_t = *mut php_unserialize_data;
pub const INT64_MIN: i64 = i64::MIN;
pub const ZEND_LONG_MIN: zend_long = INT64_MIN;
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const ZEND_GUARD_RECURSION_DEBUG: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_GUARD_RECURSION_EXPORT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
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
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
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
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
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
pub const ZEND_ACC_VIRTUAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_unmangled_property_name(
    mut mangled_prop: *const zend_string,
) -> *const ::core::ffi::c_char {
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    zend_unmangle_property_name_ex(
        mangled_prop,
        &raw mut class_name,
        &raw mut prop_name,
        ::core::ptr::null_mut::<size_t>(),
    );
    return prop_name;
}
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t)
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy_proxy(mut obj: *const zend_object) -> bool {
    return php_zend_type_core::flags_any_set((*obj).extra_flags, IS_OBJ_LAZY_PROXY as uint32_t);
}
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
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_UNEXPECTED_EXTRA_NAMED: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool_ex(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = 1 as ::core::ffi::c_int != 0;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num);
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
    return zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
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
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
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
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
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
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht(
    mut arg: *const zval,
    mut dest: *mut *mut HashTable,
    mut check_null: bool,
    mut or_object: bool,
    mut separate: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.arr as *mut HashTable;
    } else if php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
        && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
        if php_zend_type_core::value_is_nonzero(separate as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present((*zobj).properties.is_null())
            && (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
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
        *dest = (*(*zobj).handlers)
            .get_properties
            .expect("non-null function pointer")(zobj);
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<HashTable>();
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
    return zend_string_falloc(len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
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
    return zend_string_frealloc(s, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_deref(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
}
#[inline(always)]
unsafe extern "C" fn gc_check_possible_root(mut ref_0: *mut zend_refcounted) {
    if ((*ref_0).gc.u.type_info
        == (10 as ::core::ffi::c_int
            | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
            as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut zv: *mut zval = &raw mut (*(ref_0 as *mut zend_reference)).val;
        if !(php_zend_type_core::flags_any_set((*zv).u1.v.type_flags as ::core::ffi::c_int, IS_TYPE_COLLECTABLE))
        {
            return;
        }
        ref_0 = (*zv).value.counted;
    }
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
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if php_zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ret: *mut zend_string = (*op).value.str_0 as *mut zend_string;
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return ret;
    } else {
        *tmp = zval_try_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, php_zend_type_core::value_is_nonzero(false_0));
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
        if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    };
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
#[inline]
unsafe extern "C" fn zend_get_property_info_for_slot(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
    if zend_object_is_lazy_proxy(obj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_lazy_object_get_property_info_for_slot(obj, slot as *mut zval)
            as *mut zend_property_info;
    }
    let mut table: *mut *mut zend_property_info =
        (*(*obj).ce).properties_info_table as *mut *mut zend_property_info;
    let mut prop_num: intptr_t =
        slot.offset_from(&raw mut (*obj).properties_table as *mut zval) as intptr_t;
    if !(*table.offset(prop_num as isize)).is_null() {
        return *table.offset(prop_num as isize);
    } else {
        return zend_get_property_info_for_slot_slow(obj, slot);
    };
}
#[inline]
unsafe extern "C" fn zend_get_typed_property_info_for_slot(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
    let mut prop_info: *mut zend_property_info = zend_get_property_info_for_slot(obj, slot);
    if php_zend_type_core::ptr_is_present(prop_info.is_null())
        && (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t
    {
        return prop_info;
    }
    return ::core::ptr::null_mut::<zend_property_info>();
}
// `zend_call_stack_position` failed to translate (Unimplemented builtin
// `__builtin_frame_address`). Private stub, same as round 3's
// `zend_object_handlers.rs` / round 6's `ext_standard_array.rs`: the
// address of a stack slot is a faithful stand-in (round 1 already
// defines the `#[no_mangle] pub` version in zend_hash.rs; a second
// exported one would be a duplicate symbol). The only caller,
// `zend_call_stack_overflowed`, compares it against the stack limit.
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}

#[inline(always)]
unsafe extern "C" fn zend_call_stack_overflowed(mut stack_limit: *mut ::core::ffi::c_void) -> bool {
    return zend_call_stack_position() as uintptr_t <= stack_limit as uintptr_t;
}
unsafe extern "C" fn php_array_element_dump(
    mut zv: *mut zval,
    mut index: zend_ulong,
    mut key: *mut zend_string,
    mut level: ::core::ffi::c_int,
) {
    if zend_call_stack_overflowed(executor_globals.stack_limit) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_printf(
            crate::var_core::dump_nesting_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        return;
    }
    if crate::var_core::dump_key_kind(php_zend_type_core::ptr_is_absent(key.is_null())) == crate::var_core::DumpKeyKind::Numeric {
        php_printf(
            crate::var_core::dump_index_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
            index,
        );
    } else {
        php_printf(
            crate::var_core::dump_string_key_open_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        php_output_write(&raw mut (*key).val as *mut ::core::ffi::c_char, (*key).len);
        php_printf(crate::var_core::dump_string_key_close_literal().as_ptr() as *const ::core::ffi::c_char);
    }
    php_var_dump(zv, level + 2 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_object_property_dump(
    mut prop_info: *mut zend_property_info,
    mut zv: *mut zval,
    mut index: zend_ulong,
    mut key: *mut zend_string,
    mut level: ::core::ffi::c_int,
) {
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if zend_call_stack_overflowed(executor_globals.stack_limit) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_printf(
            crate::var_core::dump_nesting_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        return;
    }
    if crate::var_core::dump_key_kind(php_zend_type_core::ptr_is_absent(key.is_null())) == crate::var_core::DumpKeyKind::Numeric {
        php_printf(
            crate::var_core::dump_index_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
            index,
        );
    } else {
        let mut unmangle: ::core::ffi::c_int = zend_unmangle_property_name_ex(
            key,
            &raw mut class_name,
            &raw mut prop_name,
            ::core::ptr::null_mut::<size_t>(),
        ) as ::core::ffi::c_int;
        php_printf(
            crate::var_core::dump_bracket_open_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        let __vis = crate::var_core::dump_visibility(
            php_zend_type_core::ptr_is_absent(class_name.is_null()),
            unmangle == SUCCESS as ::core::ffi::c_int,
            if php_zend_type_core::ptr_is_absent(class_name.is_null()) {
                0
            } else {
                *class_name.offset(0 as ::core::ffi::c_int as isize) as u8
            },
        );
        if __vis != crate::var_core::DumpVisibility::Plain {
            if __vis == crate::var_core::DumpVisibility::Protected {
                php_printf(
                    crate::var_core::dump_protected_format().as_ptr() as *const ::core::ffi::c_char,
                    prop_name,
                );
            } else {
                php_printf(
                    crate::var_core::dump_private_format().as_ptr() as *const ::core::ffi::c_char,
                    prop_name,
                    class_name,
                );
            }
        } else {
            php_printf(crate::var_core::dump_quote_literal().as_ptr() as *const ::core::ffi::c_char);
            php_output_write(&raw mut (*key).val as *mut ::core::ffi::c_char, (*key).len);
            php_printf(crate::var_core::dump_quote_literal().as_ptr() as *const ::core::ffi::c_char);
        }
        zend_write.expect("non-null function pointer")(
            crate::var_core::dump_arrow_literal().as_ptr() as *const ::core::ffi::c_char,
            strlen(crate::var_core::dump_arrow_literal().as_ptr() as *const ::core::ffi::c_char),
        );
    }
    if crate::var_core::dump_is_uninitialized(zval_get_type(zv) as i32) {
        let mut type_str: *mut zend_string = zend_type_to_string((*prop_info).type_0);
        php_printf(
            crate::var_core::dump_uninitialized_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
            &raw mut (*type_str).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(type_str as *mut zend_string);
    } else {
        php_var_dump(zv, level + 2 as ::core::ffi::c_int);
    };
}
unsafe extern "C" fn php_var_dump_object_prefix(
    mut obj: *mut zend_object,
) -> *const ::core::ffi::c_char {
    // pure-Rust line: prefix decision in forbid var_core.
    return crate::var_core::var_dump_object_prefix(
        zend_object_is_lazy(obj),
        &|| zend_object_is_lazy_proxy(obj),
    )
    .as_ptr() as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_dump(mut struc: *mut zval, mut level: ::core::ffi::c_int) {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut is_ref: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut num: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut count: uint32_t = 0;
    if crate::var_core::var_dump_close_indent(level) {
        php_printf(
            b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
            level - 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
    }
    loop {
        match zval_get_type(struc) as ::core::ffi::c_int {
            IS_FALSE => {
                php_printf(
                    crate::var_core::var_dump_scalar_format(zval_get_type(struc) as i32)
                        .expect("scalar format")
                        .as_ptr() as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                );
                break;
            }
            IS_TRUE => {
                php_printf(
                    crate::var_core::var_dump_scalar_format(zval_get_type(struc) as i32)
                        .expect("scalar format")
                        .as_ptr() as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                );
                break;
            }
            IS_NULL => {
                php_printf(
                    crate::var_core::var_dump_scalar_format(zval_get_type(struc) as i32)
                        .expect("scalar format")
                        .as_ptr() as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                );
                break;
            }
            IS_LONG => {
                php_printf(
                    crate::var_core::var_dump_scalar_format(zval_get_type(struc) as i32)
                        .expect("scalar format")
                        .as_ptr() as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                    (*struc).value.lval,
                );
                break;
            }
            IS_DOUBLE => {
                php_printf_unchecked(
                    crate::var_core::var_dump_scalar_format(zval_get_type(struc) as i32)
                        .expect("scalar format")
                        .as_ptr() as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                    core_globals.serialize_precision as ::core::ffi::c_int,
                    (*struc).value.dval,
                );
                break;
            }
            IS_STRING => {
                php_printf(
                    b"%sstring(%zd) \"\0" as *const u8 as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                    (*(*struc).value.str_0).len,
                );
                php_output_write(
                    &raw mut (*(*struc).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*struc).value.str_0).len,
                );
                let mut __str: *const ::core::ffi::c_char =
                    b"\"\n\0" as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str, strlen(__str));
                break;
            }
            IS_ARRAY => {
                myht = (*struc).value.arr as *mut HashTable;
                if php_zend_type_core::flags_are_clear(zval_gc_flags((*myht).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                    if php_zend_type_core::flags_any_set(zval_gc_flags((*myht).gc.u.type_info), GC_PROTECTED as uint32_t) {
                        let mut __str_0: *const ::core::ffi::c_char =
                            crate::var_core::var_dump_recursion_literal().as_ptr() as *const ::core::ffi::c_char;
                        php_output_write(__str_0, strlen(__str_0));
                        return;
                    }
                    zend_gc_addref(&raw mut (*myht).gc);
                    (*myht).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                count = zend_hash_num_elements(myht);
                php_printf(
                    crate::var_core::var_dump_array_format().as_ptr() as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                    count,
                );
                let mut __ht: *const HashTable = myht;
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
                let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
                    as *mut ::core::ffi::c_char)
                    .offset((_idx as size_t).wrapping_mul(_size) as isize)
                    as *mut zval;
                let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
                while php_zend_type_core::value_is_positive(_count) {
                    let mut _z: *mut zval = __z;
                    if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                        __z = __z.offset(1);
                        __h = _idx as zend_ulong;
                        _idx = _idx.wrapping_add(1);
                    } else {
                        let mut _p: *mut Bucket = __z as *mut Bucket;
                        __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                            as *mut zval;
                        __h = (*_p).h;
                        __key = (*_p).key as *mut zend_string;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z = (*_z).value.zv as *mut zval;
                        }
                    }
                    if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        num = __h;
                        key = __key;
                        val = _z;
                        php_array_element_dump(val, num, key, level);
                    }
                    _count = _count.wrapping_sub(1);
                }
                if php_zend_type_core::flags_are_clear(zval_gc_flags((*myht).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                    (*myht).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                    let mut _p_0: *mut zend_refcounted_h = &raw mut (*myht).gc;
                    if zend_gc_delref(_p_0) == 0 as uint32_t {
                        rc_dtor_func(_p_0 as *mut zend_refcounted);
                    } else {
                        gc_check_possible_root_no_ref(_p_0 as *mut zend_refcounted);
                    }
                }
                if crate::var_core::var_dump_close_indent(level) {
                    php_printf(
                        b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
                        level - 1 as ::core::ffi::c_int,
                        ' ' as i32,
                    );
                }
                let mut __str_1: *const ::core::ffi::c_char =
                    crate::var_core::var_dump_close_literal().as_ptr() as *const ::core::ffi::c_char;
                php_output_write(__str_1, strlen(__str_1));
                break;
            }
            IS_OBJECT => {
                let mut ce: *mut zend_class_entry =
                    (*(*struc).value.obj).ce as *mut zend_class_entry;
                if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
                    let mut case_name_zval: *mut zval =
                        zend_enum_fetch_case_name((*struc).value.obj as *mut zend_object);
                    php_printf(
                        crate::var_core::var_dump_enum_format().as_ptr() as *const ::core::ffi::c_char,
                        crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*(*case_name_zval).value.str_0).val as *mut ::core::ffi::c_char,
                    );
                    return;
                }
                let mut zobj: *mut zend_object = (*struc).value.obj as *mut zend_object;
                let mut guard: *mut uint32_t = zend_get_recursion_guard(zobj);
                if if php_zend_type_core::ptr_is_present(guard.is_null()) {
                    (php_zend_type_core::flags_any_set(*guard, ZEND_GUARD_RECURSION_DEBUG as uint32_t))
                        as ::core::ffi::c_int as uint32_t
                } else {
                    zval_gc_flags((*zobj).gc.u.type_info) & GC_PROTECTED as uint32_t
                } != 0
                {
                    let mut __str_2: *const ::core::ffi::c_char =
                        crate::var_core::var_dump_recursion_literal().as_ptr() as *const ::core::ffi::c_char;
                    php_output_write(__str_2, strlen(__str_2));
                    return;
                }
                if php_zend_type_core::ptr_is_present(guard.is_null()) {
                    *guard |= ZEND_GUARD_RECURSION_DEBUG as uint32_t;
                } else {
                    (*zobj).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                myht = zend_get_properties_for(struc as *mut zval, ZEND_PROP_PURPOSE_DEBUG);
                class_name =
                    (*(*(*struc).value.obj).handlers)
                        .get_class_name
                        .expect("non-null function pointer")((*struc).value.obj);
                let mut prefix: *const ::core::ffi::c_char =
                    php_var_dump_object_prefix((*struc).value.obj as *mut zend_object);
                php_printf(
                    crate::var_core::var_dump_object_format().as_ptr() as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                    prefix,
                    &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                    (*(*struc).value.obj).handle,
                    if php_zend_type_core::ptr_is_present(myht.is_null()) {
                        zend_array_count(myht)
                    } else {
                        0 as uint32_t
                    },
                );
                zend_string_release_ex(
                    class_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                if php_zend_type_core::ptr_is_present(myht.is_null()) {
                    let mut num_0: zend_ulong = 0;
                    let mut key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                    let mut val_0: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut __ht_0: *const HashTable = myht;
                    let mut __h_0: zend_ulong = 0;
                    let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                    let mut _idx_0: uint32_t = 0 as uint32_t;
                    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
                        as *mut ::core::ffi::c_char)
                        .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize)
                        as *mut zval;
                    let mut _count_0: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx_0);
                    while php_zend_type_core::value_is_positive(_count_0) {
                        let mut _z_0: *mut zval = __z_0;
                        if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
                            __z_0 = __z_0.offset(1);
                            __h_0 = _idx_0 as zend_ulong;
                            _idx_0 = _idx_0.wrapping_add(1);
                        } else {
                            let mut _p_1: *mut Bucket = __z_0 as *mut Bucket;
                            __z_0 = &raw mut (*_p_1.offset(1 as ::core::ffi::c_int as isize)).val
                                as *mut zval;
                            __h_0 = (*_p_1).h;
                            __key_0 = (*_p_1).key as *mut zend_string;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_0 = (*_z_0).value.zv as *mut zval;
                            }
                        }
                        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            num_0 = __h_0;
                            key_0 = __key_0;
                            val_0 = _z_0;
                            let mut prop_info: *mut zend_property_info =
                                ::core::ptr::null_mut::<zend_property_info>();
                            if zval_get_type(val_0) as ::core::ffi::c_int == IS_INDIRECT {
                                val_0 = (*val_0).value.zv as *mut zval;
                                if php_zend_type_core::ptr_is_present(key_0.is_null()) {
                                    prop_info = zend_get_typed_property_info_for_slot(
                                        (*struc).value.obj as *mut zend_object,
                                        val_0,
                                    );
                                }
                            }
                            if !(zval_get_type(val_0) as ::core::ffi::c_int == IS_UNDEF)
                                || php_zend_type_core::ptr_is_present(prop_info.is_null())
                            {
                                php_object_property_dump(prop_info, val_0, num_0, key_0, level);
                            }
                        }
                        _count_0 = _count_0.wrapping_sub(1);
                    }
                    if php_zend_type_core::ptr_is_present(myht.is_null()) {
                        zend_array_release(myht as *mut zend_array);
                    }
                }
                if crate::var_core::var_dump_close_indent(level) {
                    php_printf(
                        b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
                        level - 1 as ::core::ffi::c_int,
                        ' ' as i32,
                    );
                }
                let mut __str_3: *const ::core::ffi::c_char =
                    crate::var_core::var_dump_close_literal().as_ptr() as *const ::core::ffi::c_char;
                php_output_write(__str_3, strlen(__str_3));
                if php_zend_type_core::ptr_is_present(guard.is_null()) {
                    *guard &= !ZEND_GUARD_RECURSION_DEBUG as uint32_t;
                } else {
                    (*zobj).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                break;
            }
            IS_RESOURCE => {
                let mut type_name: *const ::core::ffi::c_char =
                    zend_rsrc_list_get_rsrc_type((*struc).value.res);
                php_printf(
                    crate::var_core::var_dump_resource_format().as_ptr() as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                    (*(*struc).value.res).handle,
                    if php_zend_type_core::ptr_is_present(type_name.is_null()) {
                        type_name
                    } else {
                        crate::var_core::var_dump_unknown_resource_type().as_ptr() as *const ::core::ffi::c_char
                    },
                );
                break;
            }
            IS_REFERENCE => {
                if zval_refcount_p(struc) > 1 as uint32_t {
                    is_ref = 1 as ::core::ffi::c_int;
                }
                struc = &raw mut (*(*struc).value.ref_0).val as *mut zval;
            }
            _ => {
                php_printf(
                    crate::var_core::var_dump_unknown_format().as_ptr()
                        as *const ::core::ffi::c_char,
                    crate::var_core::var_dump_ref_prefix(php_zend_type_core::value_is_nonzero(is_ref)).as_ptr()
                        as *const ::core::ffi::c_char,
                );
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_var_dump(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut argc: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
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
        let mut _num_varargs: uint32_t = _num_args.wrapping_sub(_i).wrapping_sub(0 as uint32_t);
        if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            argc = _num_varargs as ::core::ffi::c_int;
            _i = _i.wrapping_add(_num_varargs);
            _real_arg = _real_arg.offset(_num_varargs as isize);
        } else {
            args = ::core::ptr::null_mut::<zval>();
            argc = 0 as ::core::ffi::c_int;
        }
        if ((*execute_data).This.u1.type_info
            & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < argc {
        php_var_dump(
            args.offset(i as isize) as *mut zval,
            1 as ::core::ffi::c_int,
        );
        i += 1;
    }
}
unsafe extern "C" fn zval_array_element_dump(
    mut zv: *mut zval,
    mut index: zend_ulong,
    mut key: *mut zend_string,
    mut level: ::core::ffi::c_int,
) {
    if zend_call_stack_overflowed(executor_globals.stack_limit) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_printf(
            crate::var_core::debug_nesting_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent(key.is_null()) {
        php_printf(
            crate::var_core::debug_index_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
            index,
        );
    } else {
        php_printf(
            crate::var_core::debug_string_key_open_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        php_output_write(&raw mut (*key).val as *mut ::core::ffi::c_char, (*key).len);
        php_printf(crate::var_core::debug_string_key_close_literal().as_ptr() as *const ::core::ffi::c_char);
    }
    php_debug_zval_dump(zv, level + 2 as ::core::ffi::c_int);
}
unsafe extern "C" fn zval_object_property_dump(
    mut prop_info: *mut zend_property_info,
    mut zv: *mut zval,
    mut index: zend_ulong,
    mut key: *mut zend_string,
    mut level: ::core::ffi::c_int,
) {
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if zend_call_stack_overflowed(executor_globals.stack_limit) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        php_printf(
            crate::var_core::debug_nesting_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent(key.is_null()) {
        php_printf(
            crate::var_core::debug_index_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
            index,
        );
    } else {
        zend_unmangle_property_name_ex(
            key,
            &raw mut class_name,
            &raw mut prop_name,
            ::core::ptr::null_mut::<size_t>(),
        );
        php_printf(
            crate::var_core::debug_bracket_open_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        match crate::var_core::debug_visibility(
            php_zend_type_core::ptr_is_absent(class_name.is_null()),
            if php_zend_type_core::ptr_is_absent(class_name.is_null()) {
                0
            } else {
                *class_name.offset(0 as ::core::ffi::c_int as isize) as u8
            },
        ) {
            crate::var_core::DebugVisibility::Protected => {
                php_printf(
                    crate::var_core::debug_protected_format().as_ptr()
                        as *const ::core::ffi::c_char,
                    prop_name,
                );
            }
            crate::var_core::DebugVisibility::Private => {
                php_printf(
                    crate::var_core::debug_private_format().as_ptr()
                        as *const ::core::ffi::c_char,
                    prop_name,
                    class_name,
                );
            }
            crate::var_core::DebugVisibility::Plain => {
                php_printf(
                    crate::var_core::debug_plain_format().as_ptr()
                        as *const ::core::ffi::c_char,
                    prop_name,
                );
            }
        }
        zend_write.expect("non-null function pointer")(
            crate::var_core::debug_arrow_literal().as_ptr() as *const ::core::ffi::c_char,
            crate::var_core::debug_arrow_literal().len() - 1,
        );
    }
    if crate::var_core::debug_is_uninitialized(php_zend_type_core::ptr_is_present(prop_info.is_null()), zval_get_type(zv) as i32) {
        let mut type_str: *mut zend_string = zend_type_to_string((*prop_info).type_0);
        php_printf(
            crate::var_core::debug_uninitialized_format().as_ptr() as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
            &raw mut (*type_str).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(type_str as *mut zend_string);
    } else {
        php_debug_zval_dump(zv, level + 2 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_debug_zval_dump(mut struc: *mut zval, mut level: ::core::ffi::c_int) {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut index: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut count: uint32_t = 0;
    let mut packed: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if crate::var_core::debug_indent(level) {
        php_printf(
            b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
            level - 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
    }
    match zval_get_type(struc) as ::core::ffi::c_int {
        IS_FALSE => {
            let mut __str: *const ::core::ffi::c_char =
                crate::var_core::debug_scalar_format(zval_get_type(struc) as i32)
                        .expect("debug scalar format")
                        .as_ptr() as *const ::core::ffi::c_char;
            php_output_write(__str, strlen(__str));
        }
        IS_TRUE => {
            let mut __str_0: *const ::core::ffi::c_char =
                crate::var_core::debug_scalar_format(zval_get_type(struc) as i32)
                        .expect("debug scalar format")
                        .as_ptr() as *const ::core::ffi::c_char;
            php_output_write(__str_0, strlen(__str_0));
        }
        IS_NULL => {
            let mut __str_1: *const ::core::ffi::c_char =
                crate::var_core::debug_scalar_format(zval_get_type(struc) as i32)
                        .expect("debug scalar format")
                        .as_ptr() as *const ::core::ffi::c_char;
            php_output_write(__str_1, strlen(__str_1));
        }
        IS_LONG => {
            php_printf(
                crate::var_core::debug_scalar_format(zval_get_type(struc) as i32)
                        .expect("debug scalar format")
                        .as_ptr() as *const ::core::ffi::c_char,
                (*struc).value.lval,
            );
        }
        IS_DOUBLE => {
            php_printf_unchecked(
                crate::var_core::debug_scalar_format(zval_get_type(struc) as i32)
                        .expect("debug scalar format")
                        .as_ptr() as *const ::core::ffi::c_char,
                core_globals.serialize_precision as ::core::ffi::c_int,
                (*struc).value.dval,
            );
        }
        IS_STRING => {
            php_printf(
                crate::var_core::debug_string_header_format().as_ptr() as *const ::core::ffi::c_char,
                (*(*struc).value.str_0).len,
            );
            php_output_write(
                &raw mut (*(*struc).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*struc).value.str_0).len,
            );
            if php_zend_type_core::value_is_nonzero((*struc).u1.v.type_flags as ::core::ffi::c_int) {
                php_printf(
                    crate::var_core::debug_string_tail(true).as_ptr()
                        as *const ::core::ffi::c_char,
                    zval_refcount_p(struc),
                );
            } else {
                let mut __str_2: *const ::core::ffi::c_char =
                    crate::var_core::debug_string_tail(false).as_ptr()
                        as *const ::core::ffi::c_char;
                php_output_write(__str_2, strlen(__str_2));
            }
        }
        IS_ARRAY => {
            myht = (*struc).value.arr as *mut HashTable;
            if php_zend_type_core::flags_are_clear(zval_gc_flags((*myht).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                if php_zend_type_core::flags_any_set(zval_gc_flags((*myht).gc.u.type_info), GC_PROTECTED as uint32_t) {
                    let mut __str_3: *const ::core::ffi::c_char =
                        crate::var_core::debug_recursion_literal().as_ptr() as *const ::core::ffi::c_char;
                    php_output_write(__str_3, strlen(__str_3));
                    return;
                }
                zend_gc_addref(&raw mut (*myht).gc);
                (*myht).gc.u.type_info |= (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
            }
            count = zend_hash_num_elements(myht);
            packed = crate::var_core::debug_packed_prefix(
                php_zend_type_core::flags_any_set((*myht).u.flags, HASH_FLAG_PACKED as uint32_t),
            )
            .as_ptr() as *mut ::core::ffi::c_char;
            if php_zend_type_core::value_is_nonzero((*struc).u1.v.type_flags as ::core::ffi::c_int) {
                php_printf(
                    crate::var_core::debug_array_format(true).as_ptr()
                        as *const ::core::ffi::c_char,
                    count,
                    packed,
                    zval_refcount_p(struc).wrapping_sub(1 as uint32_t),
                );
            } else {
                php_printf(
                    crate::var_core::debug_array_format(false).as_ptr()
                        as *const ::core::ffi::c_char,
                    count,
                    packed,
                );
            }
            let mut __ht: *const HashTable = myht;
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
            while php_zend_type_core::value_is_positive(_count) {
                let mut _z: *mut zval = __z;
                if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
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
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    index = __h;
                    key = __key;
                    val = _z;
                    zval_array_element_dump(val, index, key, level);
                }
                _count = _count.wrapping_sub(1);
            }
            if php_zend_type_core::flags_are_clear(zval_gc_flags((*myht).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                (*myht).gc.u.type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
                let mut _p_0: *mut zend_refcounted_h = &raw mut (*myht).gc;
                if zend_gc_delref(_p_0) == 0 as uint32_t {
                    rc_dtor_func(_p_0 as *mut zend_refcounted);
                } else {
                    gc_check_possible_root_no_ref(_p_0 as *mut zend_refcounted);
                }
            }
            if crate::var_core::debug_indent(level) {
                php_printf(
                    b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
                    level - 1 as ::core::ffi::c_int,
                    ' ' as i32,
                );
            }
            let mut __str_4: *const ::core::ffi::c_char =
                crate::var_core::debug_close_literal().as_ptr() as *const ::core::ffi::c_char;
            php_output_write(__str_4, strlen(__str_4));
        }
        IS_OBJECT => {
            let mut zobj: *mut zend_object = (*struc).value.obj as *mut zend_object;
            let mut guard: *mut uint32_t = zend_get_recursion_guard(zobj);
            if if php_zend_type_core::ptr_is_present(guard.is_null()) {
                (php_zend_type_core::flags_any_set(*guard, ZEND_GUARD_RECURSION_DEBUG as uint32_t))
                    as ::core::ffi::c_int as uint32_t
            } else {
                zval_gc_flags((*zobj).gc.u.type_info) & GC_PROTECTED as uint32_t
            } != 0
            {
                let mut __str_5: *const ::core::ffi::c_char =
                    crate::var_core::debug_recursion_literal().as_ptr() as *const ::core::ffi::c_char;
                php_output_write(__str_5, strlen(__str_5));
                return;
            }
            if php_zend_type_core::ptr_is_present(guard.is_null()) {
                *guard |= ZEND_GUARD_RECURSION_DEBUG as uint32_t;
            } else {
                (*zobj).gc.u.type_info |= (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
            }
            myht = zend_get_properties_for(struc as *mut zval, ZEND_PROP_PURPOSE_DEBUG);
            class_name = (*(*(*struc).value.obj).handlers)
                .get_class_name
                .expect("non-null function pointer")((*struc).value.obj);
            let mut prefix: *const ::core::ffi::c_char =
                php_var_dump_object_prefix((*struc).value.obj as *mut zend_object);
            php_printf(
                crate::var_core::debug_object_format().as_ptr() as *const ::core::ffi::c_char,
                prefix,
                &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                (*(*struc).value.obj).handle,
                if php_zend_type_core::ptr_is_present(myht.is_null()) {
                    zend_array_count(myht)
                } else {
                    0 as uint32_t
                },
                zval_refcount_p(struc),
            );
            zend_string_release_ex(class_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            if php_zend_type_core::ptr_is_present(myht.is_null()) {
                let mut __ht_0: *const HashTable = myht;
                let mut __h_0: zend_ulong = 0;
                let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut _idx_0: uint32_t = 0 as uint32_t;
                let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
                    ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
                );
                let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
                    as *mut ::core::ffi::c_char)
                    .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize)
                    as *mut zval;
                let mut _count_0: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx_0);
                while php_zend_type_core::value_is_positive(_count_0) {
                    let mut _z_0: *mut zval = __z_0;
                    if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
                        __z_0 = __z_0.offset(1);
                        __h_0 = _idx_0 as zend_ulong;
                        _idx_0 = _idx_0.wrapping_add(1);
                    } else {
                        let mut _p_1: *mut Bucket = __z_0 as *mut Bucket;
                        __z_0 = &raw mut (*_p_1.offset(1 as ::core::ffi::c_int as isize)).val
                            as *mut zval;
                        __h_0 = (*_p_1).h;
                        __key_0 = (*_p_1).key as *mut zend_string;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_0 = (*_z_0).value.zv as *mut zval;
                        }
                    }
                    if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        index = __h_0;
                        key = __key_0;
                        val = _z_0;
                        let mut prop_info: *mut zend_property_info =
                            ::core::ptr::null_mut::<zend_property_info>();
                        if zval_get_type(val) as ::core::ffi::c_int == IS_INDIRECT {
                            val = (*val).value.zv as *mut zval;
                            if php_zend_type_core::ptr_is_present(key.is_null()) {
                                prop_info = zend_get_typed_property_info_for_slot(
                                    (*struc).value.obj as *mut zend_object,
                                    val,
                                );
                            }
                        }
                        if !(zval_get_type(val) as ::core::ffi::c_int == IS_UNDEF)
                            || php_zend_type_core::ptr_is_present(prop_info.is_null())
                        {
                            zval_object_property_dump(prop_info, val, index, key, level);
                        }
                    }
                    _count_0 = _count_0.wrapping_sub(1);
                }
                if php_zend_type_core::ptr_is_present(myht.is_null()) {
                    zend_array_release(myht as *mut zend_array);
                }
            }
            if crate::var_core::debug_indent(level) {
                php_printf(
                    b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
                    level - 1 as ::core::ffi::c_int,
                    ' ' as i32,
                );
            }
            let mut __str_6: *const ::core::ffi::c_char =
                crate::var_core::debug_close_literal().as_ptr() as *const ::core::ffi::c_char;
            php_output_write(__str_6, strlen(__str_6));
            if php_zend_type_core::ptr_is_present(guard.is_null()) {
                *guard &= !ZEND_GUARD_RECURSION_DEBUG as uint32_t;
            } else {
                (*zobj).gc.u.type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
            }
        }
        IS_RESOURCE => {
            let mut type_name: *const ::core::ffi::c_char =
                zend_rsrc_list_get_rsrc_type((*struc).value.res);
            php_printf(
                crate::var_core::debug_resource_format().as_ptr() as *const ::core::ffi::c_char,
                (*(*struc).value.res).handle,
                if php_zend_type_core::ptr_is_present(type_name.is_null()) {
                    type_name
                } else {
                    crate::var_core::debug_unknown_resource_type().as_ptr() as *const ::core::ffi::c_char
                },
                zval_refcount_p(struc),
            );
        }
        IS_REFERENCE => {
            php_printf(
                crate::var_core::debug_reference_format().as_ptr() as *const ::core::ffi::c_char,
                zval_refcount_p(struc),
            );
            php_debug_zval_dump(
                &raw mut (*(*struc).value.ref_0).val,
                level + 2 as ::core::ffi::c_int,
            );
            if crate::var_core::debug_indent(level) {
                php_printf(
                    b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
                    level - 1 as ::core::ffi::c_int,
                    ' ' as i32,
                );
            }
            let mut __str_7: *const ::core::ffi::c_char =
                crate::var_core::debug_close_literal().as_ptr() as *const ::core::ffi::c_char;
            php_output_write(__str_7, strlen(__str_7));
        }
        _ => {
            let mut __str_8: *const ::core::ffi::c_char =
                crate::var_core::debug_unknown_literal().as_ptr()
                        as *const ::core::ffi::c_char;
            php_output_write(__str_8, strlen(__str_8));
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_debug_zval_dump(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut argc: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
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
        let mut _num_varargs: uint32_t = _num_args.wrapping_sub(_i).wrapping_sub(0 as uint32_t);
        if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
            argc = _num_varargs as ::core::ffi::c_int;
            _i = _i.wrapping_add(_num_varargs);
            _real_arg = _real_arg.offset(_num_varargs as isize);
        } else {
            args = ::core::ptr::null_mut::<zval>();
            argc = 0 as ::core::ffi::c_int;
        }
        if ((*execute_data).This.u1.type_info
            & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < argc {
        php_debug_zval_dump(
            args.offset(i as isize) as *mut zval,
            1 as ::core::ffi::c_int,
        );
        i += 1;
    }
}
unsafe extern "C" fn php_array_element_export(
    mut zv: *mut zval,
    mut index: zend_ulong,
    mut key: *mut zend_string,
    mut level: ::core::ffi::c_int,
    mut buf: *mut smart_str,
) -> zend_result {
    if crate::var_core::export_key_kind(php_zend_type_core::ptr_is_absent(key.is_null()))
        == crate::var_core::ExportKeyKind::Index
    {
        let mut tmp_spaces: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut tmp_spaces_len: size_t = 0;
        tmp_spaces_len = zend_spprintf(
            &raw mut tmp_spaces,
            0 as size_t,
            b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        smart_str_appendl(buf, tmp_spaces, tmp_spaces_len);
        _efree(tmp_spaces as *mut ::core::ffi::c_void);
        smart_str_append_long(buf, index as zend_long);
        let lit = crate::var_core::export_arrow_literal(crate::var_core::ExportKeyKind::Index);
        smart_str_appendl(
            buf,
            lit.as_ptr() as *const ::core::ffi::c_char,
            lit.len() as size_t,
        );
    } else {
        let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut ckey: *mut zend_string = php_addcslashes(
            key,
            b"'\\\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        tmp_str = php_str_to_str(
            &raw mut (*ckey).val as *mut ::core::ffi::c_char,
            (*ckey).len,
            b"\0\0" as *const u8 as *const ::core::ffi::c_char,
            1 as size_t,
            b"' . \"\\0\" . '\0" as *const u8 as *const ::core::ffi::c_char,
            12 as size_t,
        );
        let mut tmp_spaces_0: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut tmp_spaces_len_0: size_t = 0;
        tmp_spaces_len_0 = zend_spprintf(
            &raw mut tmp_spaces_0,
            0 as size_t,
            b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
            level + 1 as ::core::ffi::c_int,
            ' ' as i32,
        );
        smart_str_appendl(buf, tmp_spaces_0, tmp_spaces_len_0);
        _efree(tmp_spaces_0 as *mut ::core::ffi::c_void);
        smart_str_appendc(buf, '\'' as i32 as ::core::ffi::c_char);
        smart_str_append(buf, tmp_str);
        let lit =
            crate::var_core::export_arrow_literal(crate::var_core::ExportKeyKind::QuotedName);
        smart_str_appendl(
            buf,
            lit.as_ptr() as *const ::core::ffi::c_char,
            lit.len() as size_t,
        );
        zend_string_free(ckey as *mut zend_string);
        zend_string_free(tmp_str as *mut zend_string);
    }
    let mut result: zend_result = php_var_export_ex(zv, level + 2 as ::core::ffi::c_int, buf);
    smart_str_appendc(buf, ',' as i32 as ::core::ffi::c_char);
    smart_str_appendc(buf, '\n' as i32 as ::core::ffi::c_char);
    return result;
}
unsafe extern "C" fn php_object_element_export(
    mut zv: *mut zval,
    mut index: zend_ulong,
    mut key: *mut zend_string,
    mut level: ::core::ffi::c_int,
    mut buf: *mut smart_str,
) -> zend_result {
    let mut tmp_spaces: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp_spaces_len: size_t = 0;
    tmp_spaces_len = zend_spprintf(
        &raw mut tmp_spaces,
        0 as size_t,
        b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
        level + 2 as ::core::ffi::c_int,
        ' ' as i32,
    );
    smart_str_appendl(buf, tmp_spaces, tmp_spaces_len);
    _efree(tmp_spaces as *mut ::core::ffi::c_void);
    if crate::var_core::export_key_kind(php_zend_type_core::ptr_is_absent(key.is_null()))
        == crate::var_core::ExportKeyKind::QuotedName
    {
        let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut prop_name_len: size_t = 0;
        let mut pname_esc: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        zend_unmangle_property_name_ex(
            key,
            &raw mut class_name,
            &raw mut prop_name,
            &raw mut prop_name_len,
        );
        pname_esc = php_addcslashes_str(
            prop_name,
            prop_name_len,
            b"'\\\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        smart_str_appendc(buf, '\'' as i32 as ::core::ffi::c_char);
        smart_str_append(buf, pname_esc);
        smart_str_appendc(buf, '\'' as i32 as ::core::ffi::c_char);
        zend_string_release_ex(pname_esc as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    } else {
        smart_str_append_long(buf, index as zend_long);
    }
    let lit = crate::var_core::export_object_arrow_literal();
    smart_str_appendl(
        buf,
        lit.as_ptr() as *const ::core::ffi::c_char,
        lit.len() as size_t,
    );
    let mut result: zend_result = php_var_export_ex(zv, level + 2 as ::core::ffi::c_int, buf);
    smart_str_appendc(buf, ',' as i32 as ::core::ffi::c_char);
    smart_str_appendc(buf, '\n' as i32 as ::core::ffi::c_char);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_export_ex(
    mut struc: *mut zval,
    mut level: ::core::ffi::c_int,
    mut buf: *mut smart_str,
) -> zend_result {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ztmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ztmp2: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut index: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_call_stack_overflowed(executor_globals.stack_limit) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_call_stack_size_error();
        return FAILURE;
    }
    let mut current_block_250: u64;
    loop {
        match zval_get_type(struc) as ::core::ffi::c_int {
            IS_FALSE => {
                let lit = crate::var_core::export_scalar_literal(
                    zval_get_type(struc) as i32,
                )
                .expect("export scalar literal");
                smart_str_appendl(
                    buf,
                    lit.as_ptr() as *const ::core::ffi::c_char,
                    lit.len() as size_t,
                );
                current_block_250 = 14800950693471784367;
                break;
            }
            IS_TRUE => {
                let lit = crate::var_core::export_scalar_literal(
                    zval_get_type(struc) as i32,
                )
                .expect("export scalar literal");
                smart_str_appendl(
                    buf,
                    lit.as_ptr() as *const ::core::ffi::c_char,
                    lit.len() as size_t,
                );
                current_block_250 = 14800950693471784367;
                break;
            }
            IS_NULL => {
                let lit = crate::var_core::export_scalar_literal(
                    zval_get_type(struc) as i32,
                )
                .expect("export scalar literal");
                smart_str_appendl(
                    buf,
                    lit.as_ptr() as *const ::core::ffi::c_char,
                    lit.len() as size_t,
                );
                current_block_250 = 14800950693471784367;
                break;
            }
            IS_LONG => {
                if crate::var_core::export_long_decision((*struc).value.lval)
                        == crate::var_core::ExportLongDecision::MinPlusOneThenMinusOne
                    {
                    current_block_250 = 3640593987805443782;
                    break;
                } else {
                    current_block_250 = 5399440093318478209;
                    break;
                }
            }
            IS_DOUBLE => {
                smart_str_append_double(
                    buf,
                    (*struc).value.dval,
                    core_globals.serialize_precision as ::core::ffi::c_int,
                    php_zend_type_core::value_is_nonzero(true_0),
                );
                current_block_250 = 14800950693471784367;
                break;
            }
            IS_STRING => {
                ztmp = php_addcslashes(
                    (*struc).value.str_0 as *mut zend_string,
                    b"'\\\0" as *const u8 as *const ::core::ffi::c_char,
                    2 as size_t,
                );
                ztmp2 = php_str_to_str(
                    &raw mut (*ztmp).val as *mut ::core::ffi::c_char,
                    (*ztmp).len,
                    b"\0\0" as *const u8 as *const ::core::ffi::c_char,
                    1 as size_t,
                    b"' . \"\\0\" . '\0" as *const u8 as *const ::core::ffi::c_char,
                    12 as size_t,
                );
                smart_str_appendc(buf, '\'' as i32 as ::core::ffi::c_char);
                smart_str_append(buf, ztmp2);
                smart_str_appendc(buf, '\'' as i32 as ::core::ffi::c_char);
                zend_string_free(ztmp as *mut zend_string);
                zend_string_free(ztmp2 as *mut zend_string);
                current_block_250 = 14800950693471784367;
                break;
            }
            IS_ARRAY => {
                myht = (*struc).value.arr as *mut HashTable;
                if php_zend_type_core::flags_are_clear(zval_gc_flags((*myht).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                    if php_zend_type_core::flags_any_set(zval_gc_flags((*myht).gc.u.type_info), GC_PROTECTED as uint32_t) {
                        let lit = crate::var_core::export_circular_literal();
                        smart_str_appendl(
                            buf,
                            lit.as_ptr() as *const ::core::ffi::c_char,
                            lit.len() as size_t,
                        );
                        zend_error(
                            E_WARNING,
                            crate::var_core::export_circular_warning().as_ptr()
                                as *const ::core::ffi::c_char,
                        );
                        return SUCCESS;
                    }
                    zend_gc_addref(&raw mut (*myht).gc);
                    (*myht).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                if crate::var_core::export_indent(level) {
                    smart_str_appendc(buf, '\n' as i32 as ::core::ffi::c_char);
                    let mut tmp_spaces: *mut ::core::ffi::c_char =
                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                    let mut tmp_spaces_len: size_t = 0;
                    tmp_spaces_len = zend_spprintf(
                        &raw mut tmp_spaces,
                        0 as size_t,
                        b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
                        level - 1 as ::core::ffi::c_int,
                        ' ' as i32,
                    );
                    smart_str_appendl(buf, tmp_spaces, tmp_spaces_len);
                    _efree(tmp_spaces as *mut ::core::ffi::c_void);
                }
                let lit = crate::var_core::export_array_header();
                smart_str_appendl(
                    buf,
                    lit.as_ptr() as *const ::core::ffi::c_char,
                    lit.len() as size_t,
                );
                let mut __ht: *const HashTable = myht;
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
                let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
                    as *mut ::core::ffi::c_char)
                    .offset((_idx as size_t).wrapping_mul(_size) as isize)
                    as *mut zval;
                let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
                while php_zend_type_core::value_is_positive(_count) {
                    let mut _z: *mut zval = __z;
                    if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                        __z = __z.offset(1);
                        __h = _idx as zend_ulong;
                        _idx = _idx.wrapping_add(1);
                    } else {
                        let mut _p: *mut Bucket = __z as *mut Bucket;
                        __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                            as *mut zval;
                        __h = (*_p).h;
                        __key = (*_p).key as *mut zend_string;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z = (*_z).value.zv as *mut zval;
                        }
                    }
                    if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        index = __h;
                        key = __key;
                        val = _z;
                        if php_array_element_export(val, index, key, level, buf)
                            as ::core::ffi::c_int
                            == FAILURE as ::core::ffi::c_int
                        {
                            if php_zend_type_core::flags_are_clear(zval_gc_flags((*myht).gc.u.type_info), GC_IMMUTABLE as uint32_t)
                            {
                                (*myht).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                                    << 5 as ::core::ffi::c_int)
                                    << GC_FLAGS_SHIFT)
                                    as uint32_t;
                                zend_gc_delref(&raw mut (*myht).gc);
                            }
                            return FAILURE;
                        }
                    }
                    _count = _count.wrapping_sub(1);
                }
                if php_zend_type_core::flags_are_clear(zval_gc_flags((*myht).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                    (*myht).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                    zend_gc_delref(&raw mut (*myht).gc);
                }
                if crate::var_core::export_indent(level) {
                    let mut tmp_spaces_0: *mut ::core::ffi::c_char =
                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                    let mut tmp_spaces_len_0: size_t = 0;
                    tmp_spaces_len_0 = zend_spprintf(
                        &raw mut tmp_spaces_0,
                        0 as size_t,
                        b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
                        level - 1 as ::core::ffi::c_int,
                        ' ' as i32,
                    );
                    smart_str_appendl(buf, tmp_spaces_0, tmp_spaces_len_0);
                    _efree(tmp_spaces_0 as *mut ::core::ffi::c_void);
                }
                smart_str_appendc(buf, ')' as i32 as ::core::ffi::c_char);
                current_block_250 = 14800950693471784367;
                break;
            }
            IS_OBJECT => {
                let mut zobj: *mut zend_object = (*struc).value.obj as *mut zend_object;
                let mut guard: *mut uint32_t = zend_get_recursion_guard(zobj);
                if if php_zend_type_core::ptr_is_present(guard.is_null()) {
                    (php_zend_type_core::flags_any_set(*guard, ZEND_GUARD_RECURSION_EXPORT as uint32_t))
                        as ::core::ffi::c_int as uint32_t
                } else {
                    zval_gc_flags((*zobj).gc.u.type_info) & GC_PROTECTED as uint32_t
                } != 0
                {
                    let lit = crate::var_core::export_circular_literal();
                    smart_str_appendl(
                        buf,
                        lit.as_ptr() as *const ::core::ffi::c_char,
                        lit.len() as size_t,
                    );
                    zend_error(
                        E_WARNING,
                        crate::var_core::export_circular_warning().as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                    return SUCCESS;
                }
                if php_zend_type_core::ptr_is_present(guard.is_null()) {
                    *guard |= ZEND_GUARD_RECURSION_EXPORT as uint32_t;
                } else {
                    (*zobj).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                myht = zend_get_properties_for(struc as *mut zval, ZEND_PROP_PURPOSE_VAR_EXPORT);
                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    if php_zend_type_core::ptr_is_present(guard.is_null()) {
                        *guard &= !ZEND_GUARD_RECURSION_EXPORT as uint32_t;
                    } else {
                        (*zobj).gc.u.type_info &=
                            !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                    if php_zend_type_core::ptr_is_present(myht.is_null()) {
                        zend_array_release(myht as *mut zend_array);
                    }
                    return FAILURE;
                }
                if crate::var_core::export_indent(level) {
                    smart_str_appendc(buf, '\n' as i32 as ::core::ffi::c_char);
                    let mut tmp_spaces_1: *mut ::core::ffi::c_char =
                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                    let mut tmp_spaces_len_1: size_t = 0;
                    tmp_spaces_len_1 = zend_spprintf(
                        &raw mut tmp_spaces_1,
                        0 as size_t,
                        b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
                        level - 1 as ::core::ffi::c_int,
                        ' ' as i32,
                    );
                    smart_str_appendl(buf, tmp_spaces_1, tmp_spaces_len_1);
                    _efree(tmp_spaces_1 as *mut ::core::ffi::c_void);
                }
                let mut ce: *mut zend_class_entry =
                    (*(*struc).value.obj).ce as *mut zend_class_entry;
                let mut is_enum: bool = php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t);
                let header = crate::var_core::export_object_header(
                    ce == zend_standard_class_def,
                    is_enum,
                );
                if header == crate::var_core::ExportObjectHeader::StdClass {
                    let lit = crate::var_core::export_object_header_literal(header);
                    smart_str_appendl(
                        buf,
                        lit.as_ptr() as *const ::core::ffi::c_char,
                        lit.len() as size_t,
                    );
                } else {
                    smart_str_appendc(buf, '\\' as i32 as ::core::ffi::c_char);
                    smart_str_append(buf, (*ce).name);
                    if header == crate::var_core::ExportObjectHeader::EnumCase {
                        let mut zobj_0: *mut zend_object = (*struc).value.obj as *mut zend_object;
                        let mut case_name_zval: *mut zval = zend_enum_fetch_case_name(zobj_0);
                        let lit = crate::var_core::export_object_header_literal(header);
                        smart_str_appendl(
                            buf,
                            lit.as_ptr() as *const ::core::ffi::c_char,
                            lit.len() as size_t,
                        );
                        smart_str_append(buf, (*case_name_zval).value.str_0);
                    } else {
                        let lit = crate::var_core::export_object_header_literal(header);
                        smart_str_appendl(
                            buf,
                            lit.as_ptr() as *const ::core::ffi::c_char,
                            lit.len() as size_t,
                        );
                    }
                }
                if php_zend_type_core::ptr_is_present(myht.is_null()) {
                    if !is_enum {
                        let mut __ht_0: *const HashTable = myht;
                        let mut __h_0: zend_ulong = 0;
                        let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                        let mut _idx_0: uint32_t = 0 as uint32_t;
                        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_add(
                                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                    .wrapping_mul(
                                        (::core::mem::size_of::<Bucket>() as size_t)
                                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                                    ),
                            );
                        let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
                            as *mut ::core::ffi::c_char)
                            .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize)
                            as *mut zval;
                        let mut _count_0: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx_0);
                        let mut current_block_211: u64;
                        while php_zend_type_core::value_is_positive(_count_0) {
                            let mut _z_0: *mut zval = __z_0;
                            if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
                                __z_0 = __z_0.offset(1);
                                __h_0 = _idx_0 as zend_ulong;
                                _idx_0 = _idx_0.wrapping_add(1);
                            } else {
                                let mut _p_0: *mut Bucket = __z_0 as *mut Bucket;
                                __z_0 = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize))
                                    .val as *mut zval;
                                __h_0 = (*_p_0).h;
                                __key_0 = (*_p_0).key as *mut zend_string;
                                if 1 as ::core::ffi::c_int != 0
                                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                                {
                                    _z_0 = (*_z_0).value.zv as *mut zval;
                                }
                            }
                            if !((zval_get_type(_z_0) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0)
                            {
                                index = __h_0;
                                key = __key_0;
                                val = _z_0;
                                let mut tmp: zval = _zval_struct {
                                    value: _zend_value { lval: 0 },
                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                    u2: C2RustUnnamed { next: 0 },
                                };
                                if (zval_get_type(val) as ::core::ffi::c_int
                                    == 13 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    let mut prop_info: *mut zend_property_info =
                                        (*val).value.ptr as *mut zend_property_info;
                                    if php_zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_VIRTUAL as uint32_t)
                                        && (*(*prop_info).hooks.offset(
                                            ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as isize,
                                        ))
                                        .is_null()
                                    {
                                        current_block_211 = 1180384664817104288;
                                    } else {
                                        let mut unmangled_name_cstr: *const ::core::ffi::c_char =
                                            zend_get_unmangled_property_name((*prop_info).name);
                                        let mut unmangled_name: *mut zend_string = zend_string_init(
                                            unmangled_name_cstr,
                                            strlen(unmangled_name_cstr),
                                            php_zend_type_core::value_is_nonzero(false_0),
                                        )
                                            as *mut zend_string;
                                        val = zend_read_property_ex(
                                            (*prop_info).ce,
                                            zobj,
                                            unmangled_name,
                                            php_zend_type_core::value_is_nonzero(true_0),
                                            &raw mut tmp,
                                        );
                                        zend_string_release_ex(
                                            unmangled_name as *mut zend_string,
                                            php_zend_type_core::value_is_nonzero(false_0),
                                        );
                                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                            if php_zend_type_core::ptr_is_present(guard.is_null()) {
                                                *guard &= !ZEND_GUARD_RECURSION_EXPORT as uint32_t;
                                            } else {
                                                (*zobj).gc.u.type_info &= !(((1
                                                    as ::core::ffi::c_int)
                                                    << 5 as ::core::ffi::c_int)
                                                    << GC_FLAGS_SHIFT)
                                                    as uint32_t;
                                            }
                                            if php_zend_type_core::ptr_is_present(myht.is_null()) {
                                                zend_array_release(myht as *mut zend_array);
                                            }
                                            return FAILURE;
                                        }
                                        current_block_211 = 3151994457458062110;
                                    }
                                } else {
                                    current_block_211 = 3151994457458062110;
                                }
                                match current_block_211 {
                                    1180384664817104288 => {}
                                    _ => {
                                        let mut result: zend_result =
                                            php_object_element_export(val, index, key, level, buf);
                                        if val == &raw mut tmp {
                                            zval_ptr_dtor(val as *mut zval);
                                        }
                                        if (result as ::core::ffi::c_int
                                            == FAILURE as ::core::ffi::c_int)
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            if php_zend_type_core::ptr_is_present(guard.is_null()) {
                                                *guard &= !ZEND_GUARD_RECURSION_EXPORT as uint32_t;
                                            } else {
                                                (*zobj).gc.u.type_info &= !(((1
                                                    as ::core::ffi::c_int)
                                                    << 5 as ::core::ffi::c_int)
                                                    << GC_FLAGS_SHIFT)
                                                    as uint32_t;
                                            }
                                            if php_zend_type_core::ptr_is_present(myht.is_null()) {
                                                zend_array_release(myht as *mut zend_array);
                                            }
                                            return FAILURE;
                                        }
                                    }
                                }
                            }
                            _count_0 = _count_0.wrapping_sub(1);
                        }
                    }
                    if php_zend_type_core::ptr_is_present(myht.is_null()) {
                        zend_array_release(myht as *mut zend_array);
                    }
                }
                if php_zend_type_core::ptr_is_present(guard.is_null()) {
                    *guard &= !ZEND_GUARD_RECURSION_EXPORT as uint32_t;
                } else {
                    (*zobj).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                if crate::var_core::export_object_tail_indent(level, is_enum) {
                    let mut tmp_spaces_2: *mut ::core::ffi::c_char =
                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                    let mut tmp_spaces_len_2: size_t = 0;
                    tmp_spaces_len_2 = zend_spprintf(
                        &raw mut tmp_spaces_2,
                        0 as size_t,
                        b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
                        level - 1 as ::core::ffi::c_int,
                        ' ' as i32,
                    );
                    smart_str_appendl(buf, tmp_spaces_2, tmp_spaces_len_2);
                    _efree(tmp_spaces_2 as *mut ::core::ffi::c_void);
                }
                let tail = crate::var_core::export_object_tail(
                    ce == zend_standard_class_def,
                    is_enum,
                );
                if tail != crate::var_core::ExportObjectTail::None {
                    let lit = crate::var_core::export_object_tail_literal(tail);
                    smart_str_appendl(
                        buf,
                        lit.as_ptr() as *const ::core::ffi::c_char,
                        lit.len() as size_t,
                    );
                }
                current_block_250 = 14800950693471784367;
                break;
            }
            IS_REFERENCE => {
                struc = &raw mut (*(*struc).value.ref_0).val as *mut zval;
            }
            _ => {
                let lit = crate::var_core::export_circular_literal();
                smart_str_appendl(
                    buf,
                    lit.as_ptr() as *const ::core::ffi::c_char,
                    lit.len() as size_t,
                );
                current_block_250 = 14800950693471784367;
                break;
            }
        }
    }
    match current_block_250 {
        3640593987805443782 => {
            smart_str_append_long(buf, ZEND_LONG_MIN as zend_long + 1 as zend_long);
            smart_str_appends(buf, b"-1\0" as *const u8 as *const ::core::ffi::c_char);
        }
        5399440093318478209 => {
            smart_str_append_long(buf, (*struc).value.lval);
        }
        _ => {}
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_export(mut struc: *mut zval, mut level: ::core::ffi::c_int) {
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut result: zend_result = php_var_export_ex(struc, level, &raw mut buf);
    smart_str_0(&raw mut buf);
    if result as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int {
        php_output_write(
            &raw mut (*buf.s).val as *mut ::core::ffi::c_char,
            (*buf.s).len,
        );
    }
    smart_str_free(&raw mut buf);
}
#[no_mangle]
pub unsafe extern "C" fn zif_var_export(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut var: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut return_output: bool = 0 as ::core::ffi::c_int != 0;
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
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
                zend_parse_arg_zval_deref(_arg, &raw mut var, 0 as ::core::ffi::c_int != 0);
                _optional = 1 as ::core::ffi::c_int != 0;
                _i = _i.wrapping_add(1);
                if _optional {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        current_block_70 = 6367734732029634840;
                    } else {
                        current_block_70 = 10150597327160359210;
                    }
                } else {
                    current_block_70 = 10150597327160359210;
                }
                match current_block_70 {
                    6367734732029634840 => {}
                    _ => {
                        _real_arg = _real_arg.offset(1);
                        _arg = _real_arg;
                        if !zend_parse_arg_bool(
                            _arg,
                            &raw mut return_output,
                            &raw mut _dummy,
                            0 as ::core::ffi::c_int != 0,
                            _i,
                        ) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut result: zend_result = php_var_export_ex(var, 1 as ::core::ffi::c_int, &raw mut buf);
    smart_str_0(&raw mut buf);
    if result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        smart_str_free(&raw mut buf);
    } else if return_output {
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = smart_str_extract(&raw mut buf);
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    } else {
        php_output_write(
            &raw mut (*buf.s).val as *mut ::core::ffi::c_char,
            (*buf.s).len,
        );
        smart_str_free(&raw mut buf);
    };
}
#[inline]
unsafe extern "C" fn php_add_var_hash(
    mut data: php_serialize_data_t,
    mut var: *mut zval,
    mut in_rcn_array: bool,
) -> zend_long {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key: zend_ulong = 0;
    let mut is_ref: bool = zval_get_type(var) as ::core::ffi::c_int == IS_REFERENCE;
    (*data).n = (*data).n.wrapping_add(1 as uint32_t);
    if !is_ref {
        if zval_get_type(var) as ::core::ffi::c_int != IS_OBJECT {
            return 0 as zend_long;
        } else if !in_rcn_array
            && zval_refcount_p(var) == 1 as uint32_t
            && ((*(*var).value.obj).properties.is_null()
                || zend_gc_refcount(&raw mut (*(*(*var).value.obj).properties).gc) == 1 as uint32_t)
            && (*(*(*var).value.obj).ce).__serialize.is_null()
            && zend_hash_find_known_hash(
                &raw mut (*(*(*var).value.obj).ce).function_table,
                *zend_known_strings.offset(ZEND_STR_SLEEP as ::core::ffi::c_int as isize),
            )
            .is_null()
        {
            return 0 as zend_long;
        }
    }
    if php_zend_type_core::value_is_nonzero(is_ref as ::core::ffi::c_int)
        && zval_get_type(&raw mut (*(*var).value.ref_0).val) as ::core::ffi::c_int == IS_OBJECT
    {
        var = &raw mut (*(*var).value.ref_0).val as *mut zval;
    }
    key = (*var).value.counted as uintptr_t as zend_ulong;
    zv = zend_hash_index_find(&raw mut (*data).ht, key) as *mut zval;
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if php_zend_type_core::value_is_nonzero(is_ref as ::core::ffi::c_int)
            && (*zv).value.lval != -(1 as ::core::ffi::c_int) as zend_long
        {
            (*data).n = (*data).n.wrapping_sub(1 as uint32_t);
        }
        return (*zv).value.lval;
    } else {
        let mut zv_n: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z: *mut zval = &raw mut zv_n;
        (*__z).value.lval = (*data).n as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        zend_hash_index_add_new(&raw mut (*data).ht, key, &raw mut zv_n);
        zend_hash_index_add_new(
            &raw mut (*data).ht,
            key.wrapping_add(1 as zend_ulong),
            var as *mut zval,
        );
        zval_addref_p(var as *mut zval);
        return 0 as zend_long;
    };
}
#[inline]
unsafe extern "C" fn php_var_serialize_long(mut buf: *mut smart_str, mut val: zend_long) {
    // pure-Rust line: i:<digits>; formatting in forbid var_core.
    let (out, out_len) = crate::var_core::serialize_long(val);
    let mut res: *mut ::core::ffi::c_char = smart_str_extend(buf, out_len as size_t);
    memcpy(
        res as *mut ::core::ffi::c_void,
        out.as_ptr() as *const ::core::ffi::c_void,
        out_len as size_t,
    );
}

#[inline]
unsafe extern "C" fn php_var_serialize_string(
    mut buf: *mut smart_str,
    mut str: *mut ::core::ffi::c_char,
    mut len: size_t,
) {
    // pure-Rust line: s:<len>:" header in forbid var_core;
    // smart_str sizing keeps the original wrapping arithmetic
    // (header length = 2 + digits + 2).
    let (hdr, hdr_len) = crate::var_core::serialize_len_header(b's', len as zend_long);
    let mut res: *mut ::core::ffi::c_char = smart_str_extend(
        buf,
        (hdr_len as size_t).wrapping_add(len).wrapping_add(2 as size_t),
    );
    res = zend_mempcpy(
        res as *mut ::core::ffi::c_void,
        hdr.as_ptr() as *const ::core::ffi::c_void,
        hdr_len as size_t,
    ) as *mut ::core::ffi::c_char;
    res = zend_mempcpy(
        res as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    ) as *mut ::core::ffi::c_char;
    memcpy(
        res as *mut ::core::ffi::c_void,
        b"\";\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        2 as size_t,
    );
}

#[inline]
unsafe extern "C" fn php_var_serialize_class_name(
    mut buf: *mut smart_str,
    mut struc: *mut zval,
) -> bool {
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut incomplete_class: bool = 0 as ::core::ffi::c_int != 0;
    if (*(*struc).value.obj).ce == php_ce_incomplete_class {
        class_name = php_lookup_class_name((*struc).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent(class_name.is_null()) {
            class_name = zend_string_init(
                INCOMPLETE_CLASS.as_ptr(),
                (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                    .wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        }
        incomplete_class = 1 as ::core::ffi::c_int != 0;
    } else {
        class_name = zend_string_copy((*(*(*struc).value.obj).ce).name as *mut zend_string)
            as *mut zend_string;
    }
    let mut class_name_len: size_t = (*class_name).len;
    // pure-Rust line: O:<len>:" header in forbid var_core.
    let (hdr, hdr_len) =
        crate::var_core::serialize_len_header(b'O', class_name_len as zend_long);
    let mut res: *mut ::core::ffi::c_char = smart_str_extend(
        buf,
        (hdr_len as size_t)
            .wrapping_add(class_name_len)
            .wrapping_add(2 as size_t),
    );
    res = zend_mempcpy(
        res as *mut ::core::ffi::c_void,
        hdr.as_ptr() as *const ::core::ffi::c_void,
        hdr_len as size_t,
    ) as *mut ::core::ffi::c_char;
    res = zend_mempcpy(
        res as *mut ::core::ffi::c_void,
        &raw mut (*class_name).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        class_name_len,
    ) as *mut ::core::ffi::c_char;
    memcpy(
        res as *mut ::core::ffi::c_void,
        b"\":\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        2 as size_t,
    );
    zend_string_release_ex(class_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    return incomplete_class;
}
unsafe extern "C" fn php_var_serialize_incomplete_raw(
    mut buf: *mut smart_str,
    mut struc: *mut zval,
) -> bool {
    let mut props: *mut HashTable = (*(*struc).value.obj).properties;
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut member: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_absent(props.is_null()) {
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    member = zend_hash_str_find(
        props,
        MAGIC_MEMBER_SERIALIZED.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(member.is_null()) && zval_get_type(member) as ::core::ffi::c_int == IS_STRING {
        class_name = php_lookup_class_name((*struc).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent(class_name.is_null()) {
            return php_zend_type_core::value_is_nonzero(false_0);
        }
        smart_str_appendl(
            buf,
            b"C:\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        smart_str_append_unsigned(buf, (*class_name).len as zend_ulong);
        smart_str_appendl(
            buf,
            b":\"\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        smart_str_append(buf, class_name);
        smart_str_appendl(
            buf,
            b"\":\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        smart_str_append_unsigned(buf, (*(*member).value.str_0).len as zend_ulong);
        smart_str_appendl(
            buf,
            b":{\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        smart_str_append(buf, (*member).value.str_0);
        smart_str_appendc(buf, '}' as i32 as ::core::ffi::c_char);
        zend_string_release_ex(class_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        return php_zend_type_core::value_is_nonzero(true_0);
    }
    member = zend_hash_str_find(
        props,
        MAGIC_MEMBER_ENUM_CASE.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(member.is_null()) && zval_get_type(member) as ::core::ffi::c_int == IS_STRING {
        class_name = php_lookup_class_name((*struc).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent(class_name.is_null()) {
            return php_zend_type_core::value_is_nonzero(false_0);
        }
        smart_str_appendl(
            buf,
            b"E:\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        smart_str_append_unsigned(
            buf,
            ((*class_name).len as zend_ulong)
                .wrapping_add(
                    strlen(b":\0" as *const u8 as *const ::core::ffi::c_char) as zend_ulong
                )
                .wrapping_add((*(*member).value.str_0).len as zend_ulong),
        );
        smart_str_appendl(
            buf,
            b":\"\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        smart_str_append(buf, class_name);
        smart_str_appendc(buf, ':' as i32 as ::core::ffi::c_char);
        smart_str_append(buf, (*member).value.str_0);
        smart_str_appendl(
            buf,
            b"\";\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        zend_string_release_ex(class_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        return php_zend_type_core::value_is_nonzero(true_0);
    }
    return php_zend_type_core::value_is_nonzero(false_0);
}
unsafe extern "C" fn php_var_serialize_call_sleep(
    mut obj: *mut zend_object,
    mut fn_0: *mut zend_function,
) -> *mut HashTable {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_add(1);
    zend_call_known_instance_method(
        fn_0,
        obj,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_sub(1);
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF
        || php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
    {
        zval_ptr_dtor(&raw mut retval);
        return ::core::ptr::null_mut::<HashTable>();
    }
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_ARRAY {
        zval_ptr_dtor(&raw mut retval);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s::__sleep() should return an array only containing the names of instance-variables to serialize\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<HashTable>();
    }
    return retval.value.arr as *mut HashTable;
}
unsafe extern "C" fn php_var_serialize_call_magic_serialize(
    mut retval: *mut zval,
    mut obj: *mut zval,
) -> ::core::ffi::c_int {
    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_add(1);
    zend_call_known_instance_method_with_0_params(
        (*(*(*obj).value.obj).ce).__serialize as *mut zend_function,
        (*obj).value.obj as *mut zend_object,
        retval,
    );
    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_sub(1);
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        zval_ptr_dtor(retval as *mut zval);
        return FAILURE as ::core::ffi::c_int;
    }
    if zval_get_type(retval) as ::core::ffi::c_int != IS_ARRAY {
        zval_ptr_dtor(retval as *mut zval);
        zend_type_error(
            b"%s::__serialize() must return an array\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*obj).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_var_serialize_try_add_sleep_prop(
    mut ht: *mut HashTable,
    mut props: *mut HashTable,
    mut name: *mut zend_string,
    mut error_name: *mut zend_string,
    mut struc: *mut zval,
) -> ::core::ffi::c_int {
    let mut val: *mut zval = zend_hash_find(props, name as *mut zend_string) as *mut zval;
    if php_zend_type_core::ptr_is_absent(val.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    if zval_get_type(val) as ::core::ffi::c_int == IS_INDIRECT {
        val = (*val).value.zv as *mut zval;
        if zval_get_type(val) as ::core::ffi::c_int == IS_UNDEF {
            let mut info: *mut zend_property_info =
                zend_get_typed_property_info_for_slot((*struc).value.obj as *mut zend_object, val);
            if php_zend_type_core::ptr_is_present(info.is_null()) {
                return SUCCESS as ::core::ffi::c_int;
            }
            return FAILURE as ::core::ffi::c_int;
        }
    }
    if zend_hash_add(ht, name as *mut zend_string, val as *mut zval).is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"\"%s\" is returned from __sleep() multiple times\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*error_name).val as *mut ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    let mut _pz: *mut zval = val;
    if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
        zval_addref_p(_pz as *mut zval);
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_var_serialize_get_sleep_props(
    mut ht: *mut HashTable,
    mut struc: *mut zval,
    mut sleep_retval: *mut HashTable,
) -> ::core::ffi::c_int {
    let mut ce: *mut zend_class_entry = (*(*struc).value.obj).ce as *mut zend_class_entry;
    let mut props: *mut HashTable =
        zend_get_properties_for(struc as *mut zval, ZEND_PROP_PURPOSE_SERIALIZE);
    let mut name_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retval: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    _zend_hash_init(
        ht,
        zend_hash_num_elements(sleep_retval),
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    let mut __ht: *const HashTable = sleep_retval;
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
    while php_zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 1 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            name_val = _z;
            let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut tmp_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut priv_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut prot_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            if (zval_get_type(name_val) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                name_val = &raw mut (*(*name_val).value.ref_0).val as *mut zval;
            }
            if zval_get_type(name_val) as ::core::ffi::c_int != IS_STRING {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s::__sleep() should return an array only containing the names of instance-variables to serialize\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
            }
            name = zval_get_tmp_string(name_val as *mut zval, &raw mut tmp_name);
            if php_var_serialize_try_add_sleep_prop(ht, props, name, name, struc)
                == SUCCESS as ::core::ffi::c_int
            {
                zend_tmp_string_release(tmp_name);
            } else if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                zend_tmp_string_release(tmp_name);
                retval = FAILURE as ::core::ffi::c_int;
                break;
            } else {
                priv_name = zend_mangle_property_name(
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    (*(*ce).name).len,
                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                    (*name).len,
                    php_zend_type_core::flags_any_set((*ce).type_0 as ::core::ffi::c_int, ZEND_INTERNAL_CLASS),
                );
                if php_var_serialize_try_add_sleep_prop(ht, props, priv_name, name, struc)
                    == SUCCESS as ::core::ffi::c_int
                {
                    zend_tmp_string_release(tmp_name);
                    zend_string_release(priv_name as *mut zend_string);
                } else {
                    zend_string_release(priv_name as *mut zend_string);
                    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                        zend_tmp_string_release(tmp_name);
                        retval = FAILURE as ::core::ffi::c_int;
                        break;
                    } else {
                        prot_name = zend_mangle_property_name(
                            b"*\0" as *const u8 as *const ::core::ffi::c_char,
                            1 as size_t,
                            &raw mut (*name).val as *mut ::core::ffi::c_char,
                            (*name).len,
                            php_zend_type_core::flags_any_set((*ce).type_0 as ::core::ffi::c_int, ZEND_INTERNAL_CLASS),
                        );
                        if php_var_serialize_try_add_sleep_prop(ht, props, prot_name, name, struc)
                            == SUCCESS as ::core::ffi::c_int
                        {
                            zend_tmp_string_release(tmp_name);
                            zend_string_release(prot_name as *mut zend_string);
                        } else {
                            zend_string_release(prot_name as *mut zend_string);
                            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                zend_tmp_string_release(tmp_name);
                                retval = FAILURE as ::core::ffi::c_int;
                                break;
                            } else {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"\"%s\" returned as member variable from __sleep() but does not exist\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                                );
                                zend_tmp_string_release(tmp_name);
                            }
                        }
                    }
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    if php_zend_type_core::ptr_is_present(props.is_null()) {
        zend_array_release(props as *mut zend_array);
    }
    return retval;
}
unsafe extern "C" fn php_var_serialize_nested_data(
    mut buf: *mut smart_str,
    mut struc: *mut zval,
    mut ht: *mut HashTable,
    mut count: uint32_t,
    mut incomplete_class: bool,
    mut var_hash: php_serialize_data_t,
    mut in_rcn_array: bool,
) {
    smart_str_append_unsigned(buf, count as zend_ulong);
    smart_str_appendl(
        buf,
        b":{\0" as *const u8 as *const ::core::ffi::c_char,
        2 as size_t,
    );
    if php_zend_type_core::value_is_positive(count) {
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut index: zend_ulong = 0;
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
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 1 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                index = __h;
                key = __key;
                data = _z;
                if php_zend_type_core::value_is_nonzero(incomplete_class as ::core::ffi::c_int)
                    && zend_string_equals_cstr(
                        key,
                        b"__PHP_Incomplete_Class_Name\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as ::core::ffi::c_int
                        != 0
                {
                    incomplete_class = 0 as ::core::ffi::c_int != 0;
                } else {
                    if php_zend_type_core::ptr_is_absent(key.is_null()) {
                        php_var_serialize_long(buf, index as zend_long);
                    } else {
                        php_var_serialize_string(
                            buf,
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                            (*key).len,
                        );
                    }
                    if zval_get_type(data) as ::core::ffi::c_int == IS_REFERENCE
                        && zval_refcount_p(data) == 1 as uint32_t
                    {
                        data = &raw mut (*(*data).value.ref_0).val as *mut zval;
                    }
                    if zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY {
                        if (zval_get_type(struc) as ::core::ffi::c_int == 7 as ::core::ffi::c_int
                            && (*data).value.arr == (*struc).value.arr)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            php_add_var_hash(var_hash, struc, in_rcn_array);
                            smart_str_appendl(
                                buf,
                                b"N;\0" as *const u8 as *const ::core::ffi::c_char,
                                2 as size_t,
                            );
                        } else {
                            php_var_serialize_intern(
                                buf,
                                data,
                                var_hash,
                                in_rcn_array,
                                php_zend_type_core::value_is_nonzero(false_0),
                            );
                        }
                    } else {
                        php_var_serialize_intern(buf, data, var_hash, in_rcn_array, php_zend_type_core::value_is_nonzero(false_0));
                    }
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
    smart_str_appendc(buf, '}' as i32 as ::core::ffi::c_char);
}
unsafe extern "C" fn php_var_serialize_class(
    mut buf: *mut smart_str,
    mut struc: *mut zval,
    mut ht: *mut HashTable,
    mut var_hash: php_serialize_data_t,
) {
    let mut props: HashTable = _zend_array {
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
    };
    if php_var_serialize_get_sleep_props(&raw mut props, struc, ht) == SUCCESS as ::core::ffi::c_int
    {
        php_var_serialize_class_name(buf, struc);
        php_var_serialize_nested_data(
            buf,
            struc,
            &raw mut props,
            zend_hash_num_elements(&raw mut props),
            0 as ::core::ffi::c_int != 0,
            var_hash,
            zend_gc_refcount(&raw mut props.gc) > 1 as uint32_t,
        );
    }
    zend_hash_destroy(&raw mut props);
}
#[inline(always)]
unsafe extern "C" fn php_serialize_check_stack_limit() -> bool {
    if zend_call_stack_overflowed(executor_globals.stack_limit) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_call_stack_size_error();
        return php_zend_type_core::value_is_nonzero(true_0);
    }
    return php_zend_type_core::value_is_nonzero(false_0);
}
unsafe extern "C" fn php_var_serialize_intern(
    mut buf: *mut smart_str,
    mut struc: *mut zval,
    mut var_hash: php_serialize_data_t,
    mut in_rcn_array: bool,
    mut is_root: bool,
) {
    let mut var_already: zend_long = 0;
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if php_serialize_check_stack_limit() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    if php_zend_type_core::ptr_is_present(var_hash.is_null()) && {
        var_already = php_add_var_hash(var_hash, struc, in_rcn_array);
        php_zend_type_core::value_is_nonzero(var_already)
    } {
        // pure-Rust line: repeat dispatch in forbid var_core.
        let repeat = crate::var_core::serialize_repeat_decision(
            var_already,
            &|| zval_get_type(struc) as i32,
        );
        if repeat == crate::var_core::SerializeRepeatDecision::Null {
            smart_str_appendl(
                buf,
                b"N;\0" as *const u8 as *const ::core::ffi::c_char,
                2 as size_t,
            );
            return;
        } else if repeat == crate::var_core::SerializeRepeatDecision::Reference {
            smart_str_appendl(
                buf,
                b"R:\0" as *const u8 as *const ::core::ffi::c_char,
                2 as size_t,
            );
            smart_str_append_long(buf, var_already);
            smart_str_appendc(buf, ';' as i32 as ::core::ffi::c_char);
            return;
        } else if repeat == crate::var_core::SerializeRepeatDecision::ObjectRef {
            smart_str_appendl(
                buf,
                b"r:\0" as *const u8 as *const ::core::ffi::c_char,
                2 as size_t,
            );
            smart_str_append_long(buf, var_already);
            smart_str_appendc(buf, ';' as i32 as ::core::ffi::c_char);
            return;
        }
    }
    loop {
        match zval_get_type(struc) as ::core::ffi::c_int {
            IS_FALSE => {
                let lit = crate::var_core::serialize_scalar_literal(
                    zval_get_type(struc) as i32,
                )
                .expect("scalar literal");
                smart_str_appendl(
                    buf,
                    lit.as_ptr() as *const ::core::ffi::c_char,
                    lit.len() as size_t,
                );
                return;
            }
            IS_TRUE => {
                let lit = crate::var_core::serialize_scalar_literal(
                    zval_get_type(struc) as i32,
                )
                .expect("scalar literal");
                smart_str_appendl(
                    buf,
                    lit.as_ptr() as *const ::core::ffi::c_char,
                    lit.len() as size_t,
                );
                return;
            }
            IS_NULL => {
                let lit = crate::var_core::serialize_scalar_literal(
                    zval_get_type(struc) as i32,
                )
                .expect("scalar literal");
                smart_str_appendl(
                    buf,
                    lit.as_ptr() as *const ::core::ffi::c_char,
                    lit.len() as size_t,
                );
                return;
            }
            IS_LONG => {
                php_var_serialize_long(buf, (*struc).value.lval);
                return;
            }
            IS_DOUBLE => {
                let mut tmp_str: [::core::ffi::c_char; 1077] = [0; 1077];
                zend_gcvt(
                    (*struc).value.dval,
                    core_globals.serialize_precision as ::core::ffi::c_int,
                    '.' as i32 as ::core::ffi::c_char,
                    'E' as i32 as ::core::ffi::c_char,
                    &raw mut tmp_str as *mut ::core::ffi::c_char,
                );
                let mut len: size_t = strlen(&raw mut tmp_str as *mut ::core::ffi::c_char);
                let mut res: *mut ::core::ffi::c_char = smart_str_extend(
                    buf,
                    (2 as size_t).wrapping_add(len).wrapping_add(1 as size_t),
                );
                // pure-Rust line: double framing in forbid var_core.
                crate::var_core::serialize_double_frame(
                    ::core::slice::from_raw_parts_mut(
                        res as *mut u8,
                        (2 as size_t).wrapping_add(len).wrapping_add(1 as size_t),
                    ),
                    ::core::slice::from_raw_parts(
                        &raw mut tmp_str as *const u8,
                        len,
                    ),
                );
                return;
            }
            IS_STRING => {
                php_var_serialize_string(
                    buf,
                    &raw mut (*(*struc).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*struc).value.str_0).len,
                );
                return;
            }
            IS_OBJECT => {
                let mut ce: *mut zend_class_entry =
                    (*(*struc).value.obj).ce as *mut zend_class_entry;
                let mut incomplete_class: bool = false;
                let mut count: uint32_t = 0;
                if ce == php_ce_incomplete_class
                    && php_zend_type_core::value_is_nonzero((*var_hash).incomplete_classes_only as ::core::ffi::c_int)
                    && php_zend_type_core::value_is_nonzero(php_var_serialize_incomplete_raw(buf, struc) as ::core::ffi::c_int)
                {
                    return;
                }
                if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_NOT_SERIALIZABLE as uint32_t) {
                    zend_throw_exception_ex(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        0 as zend_long,
                        b"Serialization of '%s' is not allowed\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    );
                    return;
                }
                if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
                    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                    let mut incomplete_class_0: bool = 0 as ::core::ffi::c_int != 0;
                    let mut case_name_zval: *mut zval =
                        zend_enum_fetch_case_name((*struc).value.obj as *mut zend_object);
                    if (*(*struc).value.obj).ce == php_ce_incomplete_class {
                        class_name = php_lookup_class_name((*struc).value.obj as *mut zend_object);
                        if php_zend_type_core::ptr_is_absent(class_name.is_null()) {
                            class_name = zend_string_init(
                                INCOMPLETE_CLASS.as_ptr(),
                                (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                                    .wrapping_sub(1 as size_t),
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                        }
                        incomplete_class_0 = 1 as ::core::ffi::c_int != 0;
                    } else {
                        class_name =
                            zend_string_copy((*(*(*struc).value.obj).ce).name as *mut zend_string)
                                as *mut zend_string;
                    }
                    smart_str_appendl(
                        buf,
                        b"E:\0" as *const u8 as *const ::core::ffi::c_char,
                        2 as size_t,
                    );
                    smart_str_append_unsigned(
                        buf,
                        ((*class_name).len as zend_ulong)
                            .wrapping_add(strlen(b":\0" as *const u8 as *const ::core::ffi::c_char)
                                as zend_ulong)
                            .wrapping_add((*(*case_name_zval).value.str_0).len as zend_ulong),
                    );
                    smart_str_appendl(
                        buf,
                        b":\"\0" as *const u8 as *const ::core::ffi::c_char,
                        2 as size_t,
                    );
                    smart_str_append(buf, class_name);
                    smart_str_appendc(buf, ':' as i32 as ::core::ffi::c_char);
                    smart_str_append(buf, (*case_name_zval).value.str_0);
                    smart_str_appendl(
                        buf,
                        b"\";\0" as *const u8 as *const ::core::ffi::c_char,
                        2 as size_t,
                    );
                    zend_string_release_ex(
                        class_name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                    return;
                }
                if php_zend_type_core::ptr_is_present((*ce).__serialize.is_null()) {
                    let mut retval: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut obj: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut index: zend_ulong = 0;
                    let mut __z: *mut zval = &raw mut obj;
                    let mut __o: *mut zend_object = (*struc).value.obj as *mut zend_object;
                    zend_gc_addref(&raw mut (*__o).gc);
                    (*__z).value.obj = __o as *mut zend_object;
                    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
                    if php_var_serialize_call_magic_serialize(&raw mut retval, &raw mut obj)
                        == FAILURE as ::core::ffi::c_int
                    {
                        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                            smart_str_appendl(
                                buf,
                                b"N;\0" as *const u8 as *const ::core::ffi::c_char,
                                2 as size_t,
                            );
                        }
                        zval_ptr_dtor(&raw mut obj);
                        return;
                    }
                    php_var_serialize_class_name(buf, &raw mut obj);
                    smart_str_append_unsigned(
                        buf,
                        zend_hash_num_elements(retval.value.arr) as zend_ulong,
                    );
                    smart_str_appendl(
                        buf,
                        b":{\0" as *const u8 as *const ::core::ffi::c_char,
                        2 as size_t,
                    );
                    let mut __ht: *const HashTable = retval.value.arr;
                    let mut __h: zend_ulong = 0;
                    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                    let mut _idx: uint32_t = 0 as uint32_t;
                    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked
                        as *mut ::core::ffi::c_char)
                        .offset((_idx as size_t).wrapping_mul(_size) as isize)
                        as *mut zval;
                    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
                    while php_zend_type_core::value_is_positive(_count) {
                        let mut _z: *mut zval = __z_0;
                        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                            __z_0 = __z_0.offset(1);
                            __h = _idx as zend_ulong;
                            _idx = _idx.wrapping_add(1);
                        } else {
                            let mut _p: *mut Bucket = __z_0 as *mut Bucket;
                            __z_0 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                                as *mut zval;
                            __h = (*_p).h;
                            __key = (*_p).key as *mut zend_string;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z = (*_z).value.zv as *mut zval;
                            }
                        }
                        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            index = __h;
                            key = __key;
                            data = _z;
                            if php_zend_type_core::ptr_is_absent(key.is_null()) {
                                php_var_serialize_long(buf, index as zend_long);
                            } else {
                                php_var_serialize_string(
                                    buf,
                                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                                    (*key).len,
                                );
                            }
                            if zval_get_type(data) as ::core::ffi::c_int == IS_REFERENCE
                                && zval_refcount_p(data) == 1 as uint32_t
                            {
                                data = &raw mut (*(*data).value.ref_0).val as *mut zval;
                            }
                            php_var_serialize_intern(
                                buf,
                                data,
                                var_hash,
                                zval_refcount_p(&raw mut retval) > 1 as uint32_t,
                                php_zend_type_core::value_is_nonzero(false_0),
                            );
                        }
                        _count = _count.wrapping_sub(1);
                    }
                    smart_str_appendc(buf, '}' as i32 as ::core::ffi::c_char);
                    zval_ptr_dtor(&raw mut obj);
                    zval_ptr_dtor(&raw mut retval);
                    return;
                }
                if (*ce).serialize.is_some() {
                    let mut serialized_data: *mut ::core::ffi::c_uchar =
                        ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                    let mut serialized_length: size_t = 0;
                    if (*ce).serialize.expect("non-null function pointer")(
                        struc as *mut zval,
                        &raw mut serialized_data,
                        &raw mut serialized_length,
                        var_hash as *mut zend_serialize_data,
                    ) == SUCCESS as ::core::ffi::c_int
                    {
                        let mut b1: [::core::ffi::c_char; 32] = [0; 32];
                        let mut b2: [::core::ffi::c_char; 32] = [0; 32];
                        let mut s1: *mut ::core::ffi::c_char = zend_print_long_to_buf(
                            (&raw mut b1 as *mut ::core::ffi::c_char)
                                .offset(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize
                                        as isize,
                                )
                                .offset(-(1 as ::core::ffi::c_int as isize)),
                            (*(*(*(*struc).value.obj).ce).name).len as zend_long,
                        );
                        let mut l1: size_t = (&raw mut b1 as *mut ::core::ffi::c_char)
                            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize
                                as isize)
                            .offset(-(1 as ::core::ffi::c_int as isize))
                            .offset_from(s1)
                            as ::core::ffi::c_long
                            as size_t;
                        let mut s2: *mut ::core::ffi::c_char = zend_print_long_to_buf(
                            (&raw mut b2 as *mut ::core::ffi::c_char)
                                .offset(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize
                                        as isize,
                                )
                                .offset(-(1 as ::core::ffi::c_int as isize)),
                            serialized_length as zend_long,
                        );
                        let mut l2: size_t = (&raw mut b2 as *mut ::core::ffi::c_char)
                            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize
                                as isize)
                            .offset(-(1 as ::core::ffi::c_int as isize))
                            .offset_from(s2)
                            as ::core::ffi::c_long
                            as size_t;
                        let mut res_0: *mut ::core::ffi::c_char = smart_str_extend(
                            buf,
                            (2 as size_t)
                                .wrapping_add(l1)
                                .wrapping_add(2 as size_t)
                                .wrapping_add((*(*(*(*struc).value.obj).ce).name).len)
                                .wrapping_add(2 as size_t)
                                .wrapping_add(l2)
                                .wrapping_add(2 as size_t)
                                .wrapping_add(serialized_length)
                                .wrapping_add(1 as size_t),
                        );
                        res_0 = zend_mempcpy(
                            res_0 as *mut ::core::ffi::c_void,
                            b"C:\0" as *const u8 as *const ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            2 as size_t,
                        ) as *mut ::core::ffi::c_char;
                        res_0 = zend_mempcpy(
                            res_0 as *mut ::core::ffi::c_void,
                            s1 as *const ::core::ffi::c_void,
                            l1,
                        ) as *mut ::core::ffi::c_char;
                        res_0 = zend_mempcpy(
                            res_0 as *mut ::core::ffi::c_void,
                            b":\"\0" as *const u8 as *const ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            2 as size_t,
                        ) as *mut ::core::ffi::c_char;
                        res_0 = zend_mempcpy(
                            res_0 as *mut ::core::ffi::c_void,
                            &raw mut (*(*(*(*struc).value.obj).ce).name).val
                                as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (*(*(*(*struc).value.obj).ce).name).len,
                        ) as *mut ::core::ffi::c_char;
                        res_0 = zend_mempcpy(
                            res_0 as *mut ::core::ffi::c_void,
                            b"\":\0" as *const u8 as *const ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            2 as size_t,
                        ) as *mut ::core::ffi::c_char;
                        res_0 = zend_mempcpy(
                            res_0 as *mut ::core::ffi::c_void,
                            s2 as *const ::core::ffi::c_void,
                            l2,
                        ) as *mut ::core::ffi::c_char;
                        res_0 = zend_mempcpy(
                            res_0 as *mut ::core::ffi::c_void,
                            b":{\0" as *const u8 as *const ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            2 as size_t,
                        ) as *mut ::core::ffi::c_char;
                        memcpy(
                            res_0 as *mut ::core::ffi::c_void,
                            serialized_data as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            serialized_length,
                        );
                        *res_0.offset(serialized_length as isize) =
                            '}' as i32 as ::core::ffi::c_char;
                    } else {
                        let mut var_idx: *mut zval = zend_hash_index_find(
                            &raw mut (*var_hash).ht,
                            (*struc).value.counted as uintptr_t as zend_ulong,
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_present(var_idx.is_null()) {
                            let mut __z_1: *mut zval = var_idx;
                            (*__z_1).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
                            (*__z_1).u1.type_info = IS_LONG as uint32_t;
                        }
                        smart_str_appendl(
                            buf,
                            b"N;\0" as *const u8 as *const ::core::ffi::c_char,
                            2 as size_t,
                        );
                    }
                    if php_zend_type_core::ptr_is_present(serialized_data.is_null()) {
                        _efree(serialized_data as *mut ::core::ffi::c_void);
                    }
                    return;
                }
                if ce != php_ce_incomplete_class {
                    let mut zv: *mut zval = zend_hash_find_known_hash(
                        &raw mut (*ce).function_table,
                        *zend_known_strings.offset(ZEND_STR_SLEEP as ::core::ffi::c_int as isize),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(zv.is_null()) {
                        let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                        let mut tmp: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut __z_2: *mut zval = &raw mut tmp;
                        let mut __o_0: *mut zend_object = (*struc).value.obj as *mut zend_object;
                        zend_gc_addref(&raw mut (*__o_0).gc);
                        (*__z_2).value.obj = __o_0 as *mut zend_object;
                        (*__z_2).u1.type_info = IS_OBJECT_EX as uint32_t;
                        ht = php_var_serialize_call_sleep(
                            tmp.value.obj as *mut zend_object,
                            (*zv).value.func as *mut zend_function,
                        );
                        if php_zend_type_core::ptr_is_absent(ht.is_null()) {
                            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                smart_str_appendl(
                                    buf,
                                    b"N;\0" as *const u8 as *const ::core::ffi::c_char,
                                    2 as size_t,
                                );
                            }
                            zend_object_release(tmp.value.obj as *mut zend_object);
                            return;
                        }
                        php_var_serialize_class(buf, &raw mut tmp, ht, var_hash);
                        zend_array_release(ht as *mut zend_array);
                        zend_object_release(tmp.value.obj as *mut zend_object);
                        return;
                    }
                }
                incomplete_class = php_var_serialize_class_name(buf, struc);
                if (*(*struc).value.obj).properties.is_null()
                    && (*(*(*struc).value.obj).handlers)
                        .get_properties_for
                        .is_none()
                    && (*(*(*struc).value.obj).handlers).get_properties
                        == Some(
                            zend_std_get_properties
                                as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
                        )
                    && !zend_object_is_lazy((*struc).value.obj)
                {
                    let mut obj_0: *mut zend_object = (*struc).value.obj as *mut zend_object;
                    let mut ce_0: *mut zend_class_entry = (*obj_0).ce as *mut zend_class_entry;
                    let mut prop_info: *mut zend_property_info =
                        ::core::ptr::null_mut::<zend_property_info>();
                    let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut i: ::core::ffi::c_int = 0;
                    count = (*ce_0).default_properties_count as uint32_t;
                    i = 0 as ::core::ffi::c_int;
                    while i < (*ce_0).default_properties_count {
                        prop_info = *(*ce_0).properties_info_table.offset(i as isize)
                            as *mut zend_property_info;
                        if php_zend_type_core::ptr_is_absent(prop_info.is_null()) {
                            count = count.wrapping_sub(1);
                        } else {
                            prop = (obj_0 as *mut ::core::ffi::c_char)
                                .offset((*prop_info).offset as isize)
                                as *mut zval;
                            if zval_get_type(prop) as ::core::ffi::c_int == IS_UNDEF {
                                count = count.wrapping_sub(1);
                            }
                        }
                        i += 1;
                    }
                    if php_zend_type_core::value_is_nonzero(count) {
                        smart_str_append_unsigned(buf, count as zend_ulong);
                        smart_str_appendl(
                            buf,
                            b":{\0" as *const u8 as *const ::core::ffi::c_char,
                            2 as size_t,
                        );
                        i = 0 as ::core::ffi::c_int;
                        while i < (*ce_0).default_properties_count {
                            prop_info = *(*ce_0).properties_info_table.offset(i as isize)
                                as *mut zend_property_info;
                            if php_zend_type_core::ptr_is_present(prop_info.is_null()) {
                                prop = (obj_0 as *mut ::core::ffi::c_char)
                                    .offset((*prop_info).offset as isize)
                                    as *mut zval;
                                if !(zval_get_type(prop) as ::core::ffi::c_int == IS_UNDEF) {
                                    php_var_serialize_string(
                                        buf,
                                        &raw mut (*(*prop_info).name).val
                                            as *mut ::core::ffi::c_char,
                                        (*(*prop_info).name).len,
                                    );
                                    if zval_get_type(prop) as ::core::ffi::c_int == IS_REFERENCE
                                        && zval_refcount_p(prop) == 1 as uint32_t
                                    {
                                        prop = &raw mut (*(*prop).value.ref_0).val as *mut zval;
                                    }
                                    php_var_serialize_intern(
                                        buf,
                                        prop,
                                        var_hash,
                                        php_zend_type_core::value_is_nonzero(false_0),
                                        php_zend_type_core::value_is_nonzero(false_0),
                                    );
                                }
                            }
                            i += 1;
                        }
                        smart_str_appendc(buf, '}' as i32 as ::core::ffi::c_char);
                    } else {
                        smart_str_appendl(
                            buf,
                            b"0:{}\0" as *const u8 as *const ::core::ffi::c_char,
                            4 as size_t,
                        );
                    }
                    return;
                }
                myht = zend_get_properties_for(struc as *mut zval, ZEND_PROP_PURPOSE_SERIALIZE);
                count = zend_array_count(myht);
                if php_zend_type_core::value_is_positive(count) && php_zend_type_core::value_is_nonzero(incomplete_class as ::core::ffi::c_int) {
                    count = count.wrapping_sub(1);
                }
                php_var_serialize_nested_data(
                    buf,
                    struc,
                    myht,
                    count,
                    incomplete_class,
                    var_hash,
                    zend_gc_refcount(&raw mut (*myht).gc) > 1 as uint32_t,
                );
                if php_zend_type_core::ptr_is_present(myht.is_null()) {
                    zend_array_release(myht as *mut zend_array);
                }
                return;
            }
            IS_ARRAY => {
                smart_str_appendl(
                    buf,
                    b"a:\0" as *const u8 as *const ::core::ffi::c_char,
                    2 as size_t,
                );
                myht = (*struc).value.arr as *mut HashTable;
                php_var_serialize_nested_data(
                    buf,
                    struc,
                    myht,
                    zend_array_count(myht),
                    0 as ::core::ffi::c_int != 0,
                    var_hash,
                    crate::var_core::serialize_array_rcn(
                        is_root,
                        in_rcn_array,
                        &|| zend_gc_refcount(&raw mut (*myht).gc) > 1 as uint32_t,
                    ),
                );
                return;
            }
            IS_REFERENCE => {
                struc = &raw mut (*(*struc).value.ref_0).val as *mut zval;
            }
            _ => {
                let lit = crate::var_core::serialize_default_literal();
                smart_str_appendl(
                    buf,
                    lit.as_ptr() as *const ::core::ffi::c_char,
                    lit.len() as size_t,
                );
                return;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_var_serialize(
    mut buf: *mut smart_str,
    mut struc: *mut zval,
    mut data: *mut php_serialize_data_t,
) {
    php_var_serialize_intern(buf, struc, *data, php_zend_type_core::value_is_nonzero(false_0), php_zend_type_core::value_is_nonzero(true_0));
    smart_str_0(buf);
}
#[no_mangle]
pub unsafe extern "C" fn php_var_serialize_init() -> php_serialize_data_t {
    let mut d: *mut php_serialize_data = ::core::ptr::null_mut::<php_serialize_data>();
    if php_zend_type_core::value_is_nonzero(basic_globals.serialize_lock) || php_zend_type_core::value_is_zero(basic_globals.serialize.level) {
        d = (if 0 != 0 {
            if ::core::mem::size_of::<php_serialize_data>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<php_serialize_data>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<php_serialize_data>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<php_serialize_data>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<php_serialize_data>() as size_t)
        }) as *mut php_serialize_data;
        _zend_hash_init(
            &raw mut (*d).ht,
            16 as uint32_t,
            Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        (*d).n = 0 as uint32_t;
        (*d).incomplete_classes_only = php_zend_type_core::value_is_nonzero(false_0);
        if php_zend_type_core::value_is_zero(basic_globals.serialize_lock) {
            basic_globals.serialize.data = d as *mut php_serialize_data;
            basic_globals.serialize.level = 1 as ::core::ffi::c_uint;
        }
    } else {
        d = basic_globals.serialize.data as *mut php_serialize_data;
        basic_globals.serialize.level = basic_globals.serialize.level.wrapping_add(1);
    }
    return d as php_serialize_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_serialize_set_incomplete_classes_only(
    mut d: php_serialize_data_t,
    mut incomplete_classes_only: bool,
) {
    (*d).incomplete_classes_only = incomplete_classes_only;
}
#[no_mangle]
pub unsafe extern "C" fn php_var_serialize_destroy(mut d: php_serialize_data_t) {
    if php_zend_type_core::value_is_nonzero(basic_globals.serialize_lock) {
        zend_hash_destroy(&raw mut (*d).ht);
        _efree(d as *mut ::core::ffi::c_void);
    } else {
        basic_globals.serialize.level = basic_globals.serialize.level.wrapping_sub(1);
        if php_zend_type_core::value_is_zero(basic_globals.serialize.level) {
            basic_globals.serialize.data = ::core::ptr::null_mut::<php_serialize_data>();
            zend_hash_destroy(&raw mut (*d).ht);
            _efree(d as *mut ::core::ffi::c_void);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_serialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut struc: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut var_hash: php_serialize_data_t = ::core::ptr::null_mut::<php_serialize_data>();
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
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
    let mut current_block_40: u64;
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
                zend_parse_arg_zval_deref(_arg, &raw mut struc, 0 as ::core::ffi::c_int != 0);
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    var_hash = php_var_serialize_init();
    php_var_serialize(&raw mut buf, struc, &raw mut var_hash);
    php_var_serialize_destroy(var_hash);
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        smart_str_free(&raw mut buf);
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = smart_str_extract(&raw mut buf);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_unserialize_with_options(
    mut return_value: *mut zval,
    mut buf: *const ::core::ffi::c_char,
    buf_len: size_t,
    mut options: *mut HashTable,
    mut function_name: *const ::core::ffi::c_char,
) {
    let mut current_block: u64;
    let mut p: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut var_hash: php_unserialize_data_t = ::core::ptr::null_mut::<php_unserialize_data>();
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut class_hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut prev_class_hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut prev_max_depth: zend_long = 0;
    let mut prev_cur_depth: zend_long = 0;
    if php_zend_type_core::value_is_zero(buf_len) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    p = buf as *const ::core::ffi::c_uchar;
    var_hash = php_var_unserialize_init();
    prev_class_hash = php_var_unserialize_get_allowed_classes(var_hash);
    prev_max_depth = php_var_unserialize_get_max_depth(var_hash);
    prev_cur_depth = php_var_unserialize_get_cur_depth(var_hash);
    if php_zend_type_core::ptr_is_present(options.is_null()) {
        let mut classes: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut max_depth: *mut zval = ::core::ptr::null_mut::<zval>();
        classes = zend_hash_str_find_deref(
            options,
            b"allowed_classes\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(classes.is_null())
            && zval_get_type(classes) as ::core::ffi::c_int != IS_ARRAY
            && zval_get_type(classes) as ::core::ffi::c_int != IS_TRUE
            && zval_get_type(classes) as ::core::ffi::c_int != IS_FALSE
        {
            zend_type_error(
                b"%s(): Option \"allowed_classes\" must be of type array|bool, %s given\0"
                    as *const u8 as *const ::core::ffi::c_char,
                function_name,
                zend_zval_value_name(classes),
            );
            current_block = 13452207864038336298;
        } else {
            if php_zend_type_core::ptr_is_present(classes.is_null())
                && (zval_get_type(classes) as ::core::ffi::c_int == IS_ARRAY
                    || !zend_is_true(classes))
            {
                class_hash = (if 0 != 0 {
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
                    } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                    } else {
                        _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                }) as *mut HashTable;
                _zend_hash_init(
                    class_hash,
                    if zval_get_type(classes) as ::core::ffi::c_int == 7 as ::core::ffi::c_int {
                        zend_hash_num_elements((*classes).value.arr)
                    } else {
                        0 as uint32_t
                    },
                    None,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            if php_zend_type_core::ptr_is_present(class_hash.is_null()) && zval_get_type(classes) as ::core::ffi::c_int == IS_ARRAY {
                let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut __ht: *const HashTable = (*classes).value.arr;
                let mut _count: uint32_t = (*__ht).nNumUsed;
                let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
                    ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
                );
                let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
                loop {
                    if !(php_zend_type_core::value_is_positive(_count)) {
                        current_block = 7427571413727699167;
                        break;
                    }
                    if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        entry = _z;
                        if (zval_get_type(entry) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            entry = &raw mut (*(*entry).value.ref_0).val as *mut zval;
                        }
                        if (zval_get_type(entry) as ::core::ffi::c_int != 6 as ::core::ffi::c_int
                            && zval_get_type(entry) as ::core::ffi::c_int
                                != 8 as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            zend_type_error(
                                b"%s(): Option \"allowed_classes\" must be an array of class names, %s given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                function_name,
                                zend_zval_value_name(entry),
                            );
                            current_block = 13452207864038336298;
                            break;
                        } else {
                            let mut tmp_str: *mut zend_string =
                                ::core::ptr::null_mut::<zend_string>();
                            let mut name: *mut zend_string =
                                zval_try_get_tmp_string(entry as *mut zval, &raw mut tmp_str);
                            if php_zend_type_core::ptr_is_absent(name.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                                current_block = 13452207864038336298;
                                break;
                            }
                            if !zend_is_valid_class_name(name) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                zend_value_error(
                                    b"%s(): Option \"allowed_classes\" must be an array of class names, \"%s\" given\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    function_name,
                                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                                );
                                zend_tmp_string_release(tmp_str);
                                current_block = 13452207864038336298;
                                break;
                            } else {
                                let mut lcname: *mut zend_string = zend_string_tolower(name);
                                zend_hash_add_empty_element(class_hash, lcname as *mut zend_string);
                                zend_string_release_ex(lcname as *mut zend_string, php_zend_type_core::value_is_nonzero(false_0));
                                zend_tmp_string_release(tmp_str);
                            }
                        }
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
            } else {
                current_block = 7427571413727699167;
            }
            match current_block {
                13452207864038336298 => {}
                _ => {
                    php_var_unserialize_set_allowed_classes(var_hash, class_hash);
                    max_depth = zend_hash_str_find_deref(
                        options,
                        b"max_depth\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(max_depth.is_null()) {
                        if zval_get_type(max_depth) as ::core::ffi::c_int != IS_LONG {
                            zend_type_error(
                                b"%s(): Option \"max_depth\" must be of type int, %s given\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                function_name,
                                zend_zval_value_name(max_depth),
                            );
                            current_block = 13452207864038336298;
                        } else if php_zend_type_core::value_is_negative((*max_depth).value.lval) {
                            zend_value_error(
                                b"%s(): Option \"max_depth\" must be greater than or equal to 0\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                function_name,
                            );
                            current_block = 13452207864038336298;
                        } else {
                            php_var_unserialize_set_max_depth(var_hash, (*max_depth).value.lval);
                            php_var_unserialize_set_cur_depth(var_hash, 0 as zend_long);
                            current_block = 14220266465818359136;
                        }
                    } else {
                        current_block = 14220266465818359136;
                    }
                }
            }
        }
    } else {
        current_block = 14220266465818359136;
    }
    match current_block {
        14220266465818359136 => {
            if basic_globals.unserialize.level > 1 as ::core::ffi::c_uint {
                retval = var_tmp_var(&raw mut var_hash);
            } else {
                retval = return_value;
            }
            if php_var_unserialize(
                retval,
                &raw mut p,
                p.offset(buf_len as isize),
                &raw mut var_hash,
            ) == 0
            {
                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Error at offset %ld of %zd bytes\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (p as *mut ::core::ffi::c_char).offset_from(buf) as ::core::ffi::c_long
                            as zend_long,
                        buf_len,
                    );
                }
                if basic_globals.unserialize.level <= 1 as ::core::ffi::c_uint {
                    zval_ptr_dtor(return_value as *mut zval);
                }
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            } else {
                if (p as *mut ::core::ffi::c_char)
                    < buf.offset(buf_len as isize) as *mut ::core::ffi::c_char
                {
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Extra data starting at offset %ld of %zd bytes\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (p as *mut ::core::ffi::c_char).offset_from(buf) as ::core::ffi::c_long
                                as zend_long,
                            buf_len,
                        );
                    }
                }
                if basic_globals.unserialize.level > 1 as ::core::ffi::c_uint {
                    let mut _z1: *mut zval = return_value;
                    let mut _z2: *const zval = retval;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                } else if (*return_value).u1.v.type_flags as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int
                {
                    let mut ref_0: *mut zend_refcounted = (*return_value).value.counted;
                    gc_check_possible_root(ref_0);
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(class_hash.is_null()) {
        zend_hash_destroy(class_hash);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    class_hash as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    class_hash as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(class_hash as *mut ::core::ffi::c_void);
        }
    }
    php_var_unserialize_set_allowed_classes(var_hash, prev_class_hash);
    php_var_unserialize_set_max_depth(var_hash, prev_max_depth);
    php_var_unserialize_set_cur_depth(var_hash, prev_cur_depth);
    php_var_unserialize_destroy(var_hash);
    if zval_get_type(return_value) as ::core::ffi::c_int == IS_REFERENCE {
        zend_unwrap_reference(return_value as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_unserialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut buf_len: size_t = 0;
    let mut options: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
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
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut buf,
                    &raw mut buf_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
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
                            if !zend_parse_arg_array_ht(
                                _arg,
                                &raw mut options,
                                0 as ::core::ffi::c_int != 0,
                                0 as ::core::ffi::c_int != 0,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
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
    php_unserialize_with_options(
        return_value,
        buf,
        buf_len,
        options,
        b"unserialize\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_memory_get_usage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut real_usage: bool = 0 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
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
    let mut current_block_42: u64;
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
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_bool(
                    _arg,
                    &raw mut real_usage,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = zend_memory_usage(real_usage) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_memory_get_peak_usage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut real_usage: bool = 0 as ::core::ffi::c_int != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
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
    let mut current_block_42: u64;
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
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 11626999923138678822;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            11626999923138678822 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_bool(
                    _arg,
                    &raw mut real_usage,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = zend_memory_peak_usage(real_usage) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_memory_reset_peak_usage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    zend_memory_reset_peak_usage();
}
static mut ini_entries: [zend_ini_entry_def; 2] = [_zend_ini_entry_def {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    on_modify: None,
    mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    value: ::core::ptr::null::<::core::ffi::c_char>(),
    displayer: None,
    value_length: 0,
    name_length: 0,
    modifiable: 0,
}; 2];
#[no_mangle]
pub unsafe extern "C" fn zm_startup_var(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_register_ini_entries_ex(
        &raw const ini_entries as *const zend_ini_entry_def,
        module_number,
        type_0,
    );
    return SUCCESS;
}
pub const INCOMPLETE_CLASS: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"__PHP_Incomplete_Class\0")
};
pub const MAGIC_MEMBER_SERIALIZED: [::core::ffi::c_char; 34] = unsafe {
    ::core::mem::transmute::<[u8; 34], [::core::ffi::c_char; 34]>(
        *b"__PHP_Incomplete_Class_Serialized\0",
    )
};
pub const MAGIC_MEMBER_ENUM_CASE: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"__PHP_Incomplete_Enum_Case\0")
};
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 13071874193280556466;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 13071874193280556466;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        13071874193280556466 => {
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
    let mut result: size_t = smart_str_falloc(str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fextend_ex(
    mut dest: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut ::core::ffi::c_char {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut ret: *mut ::core::ffi::c_char =
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize);
    (*(*dest).s).len = new_len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn smart_str_extend_ex(
    mut dest: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> *mut ::core::ffi::c_char {
    return smart_str_fextend_ex(dest, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_extend(
    mut dest: *mut smart_str,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    return smart_str_extend_ex(dest, length, php_zend_type_core::value_is_nonzero(false_0));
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
    smart_str_free_ex(str, php_zend_type_core::value_is_nonzero(false_0));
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
    return smart_str_extract_ex(dest, php_zend_type_core::value_is_nonzero(false_0));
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
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return php_zend_type_core::value_is_nonzero(true_0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
    smart_str_append_long_ex(dest, num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned_ex(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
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
unsafe extern "C" fn smart_str_append_unsigned(mut dest: *mut smart_str, mut num: zend_ulong) {
    smart_str_append_unsigned_ex(dest, num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_name(mut zobj: *mut zend_object) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval).offset(0 as ::core::ffi::c_int as isize)
        as *mut zval;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"unserialize_max_depth\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 1352 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut basic_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"4096\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_0,
            mh_arg2: NULL_0,
            mh_arg3: NULL_0,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
